//! Atomic steps. A call is split into steps at the points where a structure's serialisation can
//! be released (spec §4.2).
//!
//! Structure A has one lock over everything, so a call, or one iteration of a re-issued call, is
//! one step and no lock can be held between steps. In B1 to B3 a call is a sequence of steps and
//! holds its locks from the step that takes them to its last step (two-phase). The step list, one
//! line per step (interfaces-1):
//!
//! - derive: check (take the locks, then every refusal of `State::derive`, with the ancestor walk
//!   to a marked slot), add (the new slot, with the parent link; releases)
//! - peek (the variant tests' lookup outside every lock): look up (no lock), then touch the
//!   slot's table
//! - delete, map, unmap, set event queue, destroy unit: one step (take the locks, act, release)
//! - revoke iteration: mark (take the locks, set the revoke mark), then one step per unit (take
//!   the locks the leaf needs, delete it) up to the budget, then finish (unmark when no
//!   descendant is left; releases)
//!
//! A step takes the locks it needs and does its work at one atomic point: the locks it takes at
//! once are not an ordering the model can get wrong, but two cores that each hold locks and wait
//! for the other's are a deadlock (Q7). In try-lock mode a step that finds a lock held by
//! another core releases what the call holds and the call starts again (it returns *retry*).
//!
//! The reclamation point (spec §4.3): *immediate* frees a destroyed domain's object at the
//! destroy's last unit; *quiescent* frees it once every core that was inside a call at that unit
//! has left it (a core outside a call, and a core that has finished, is quiescent already). The
//! per-core quiescent counters of §4.2 are kept as the set of cores yet to pass: a counter
//! compared with its snapshot carries the same information, but counting up would make every
//! path reach a distinct state and the visited set could not merge them.

use crate::locks;
use crate::model::{Error, Kind, NDOM, NIL, NSLOTS, Progress, State, dom_of};
use crate::notify::{self, Local, NotifyOpts, Queue};
use crate::program::{Call, MAX_CORES, Programs};
use crate::variants::Variant;

/// The lock structure under test.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Structure {
    /// One lock over all tables: a call is one atomic step.
    A,
    /// One lock per domain table (ADR 0007 decision 7): a derive takes its destination's table.
    B1,
    /// One lock per derivation tree, and the destination table's lock for an add.
    B2,
    /// A lock per slot, over the slots a call reads or changes, ancestor path included.
    B3,
}

/// How a step finds a lock that another core holds.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum LockMode {
    /// The core waits: the step is not enabled (a state where no core's step is enabled is Q7).
    Blocking,
    /// The core releases what its call holds and starts the call again, without progress.
    Try,
    /// No lock is taken (a baseline for the hand-written schedules of the tests).
    Off,
}

/// When a destroyed domain's object is freed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reclaim {
    /// At the destroy's last unit.
    Immediate,
    /// After every core inside a call at that unit has left it.
    Quiescent,
}

/// What a run is checked against.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Opts {
    /// The lock structure.
    pub structure: Structure,
    /// Blocking or try-lock.
    pub mode: LockMode,
    /// The reclamation point.
    pub reclaim: Reclaim,
    /// The notify parameters (*N*, the ring, the unpublished path).
    pub nfy: NotifyOpts,
    /// The broken variant switched on (spec §4.5), [`Variant::None`] for the real protocol.
    pub variant: Variant,
}

impl Opts {
    /// `structure` with blocking locks and the given reclamation point.
    pub fn new(structure: Structure, reclaim: Reclaim) -> Self {
        Opts {
            structure,
            mode: LockMode::Blocking,
            reclaim,
            nfy: NotifyOpts::new(2, 2),
            variant: Variant::None,
        }
    }

    /// The same with a broken variant switched on.
    pub fn with_variant(mut self, variant: Variant) -> Self {
        self.variant = variant;
        self
    }

    /// The same with other notify parameters.
    pub fn with_notify(mut self, nfy: NotifyOpts) -> Self {
        self.nfy = nfy;
        self
    }

    /// The same with another lock mode.
    pub fn with_mode(mut self, mode: LockMode) -> Self {
        self.mode = mode;
        self
    }
}

impl From<Structure> for Opts {
    fn from(structure: Structure) -> Self {
        Opts::new(structure, Reclaim::Immediate)
    }
}

/// Where a core is inside its current call.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct CallState {
    /// The next step of the call; 0 outside a call (the core is quiescent).
    pub ph: u8,
    /// Revoke units done in this iteration.
    pub units: u8,
    /// The locks the call holds (a bit per lock, see [`locks`]).
    pub held: u16,
    /// The kind a derive's check found in its source, for its add.
    pub kind: Kind,
    /// The parent a delete read at its first step (the split delete of the Q6 variant).
    pub parent: u8,
    /// That parent's generation.
    pub parent_gen: u8,
}

impl CallState {
    /// A core outside a call.
    pub const fn new() -> Self {
        CallState {
            ph: 0,
            units: 0,
            held: 0,
            kind: Kind::Empty,
            parent: NIL,
            parent_gen: 0,
        }
    }
}

impl Default for CallState {
    fn default() -> Self {
        Self::new()
    }
}

/// The reclamation wait of a domain: bit 7 set while a free waits, the low bits the cores yet to
/// leave their call.
pub const WAITING: u8 = 0x80;

/// The state of a run: the model state and where each core is in its program. The programs are
/// fixed for a run and are not part of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    /// The model state.
    pub state: State,
    /// Each core's position: the index of the item it is on; a core with `pc == len` is done.
    pub pc: [u8; MAX_CORES],
    /// Each core's place inside its call.
    pub cs: [CallState; MAX_CORES],
    /// Each domain's reclamation wait ([`WAITING`] and the cores yet to pass).
    pub reclaim: [u8; NDOM],
    /// The notify queue: ring records, per-queue lock, Q3's ledger.
    pub queue: Queue,
    /// Each core's place inside a notify or consume.
    pub nl: [Local; MAX_CORES],
}

impl Config {
    /// A run starting from `state`, every core at its first item.
    pub fn new(state: State) -> Self {
        Config {
            state,
            pc: [0; MAX_CORES],
            cs: [CallState::new(); MAX_CORES],
            reclaim: [0; NDOM],
            queue: Queue::new(),
            nl: [Local::new(); MAX_CORES],
        }
    }

    /// Whether core `c` has finished its program.
    pub fn finished(&self, progs: &Programs, c: usize) -> bool {
        self.pc[c] >= progs.progs[c].len
    }

    /// Whether every core has finished.
    pub fn all_finished(&self, progs: &Programs) -> bool {
        (0..progs.cores).all(|c| self.finished(progs, c))
    }

    /// The locks held by cores other than `c`.
    pub fn held_by_others(&self, c: usize) -> u16 {
        (0..MAX_CORES)
            .filter(|&o| o != c)
            .fold(0, |m, o| m | self.cs[o].held)
    }
}

/// What a step did, for the explorer's report.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StepInfo {
    /// The call failed with this error (and the core goes on to its next item).
    pub error: Option<Error>,
    /// A stepped call returned *not finished*: the core re-issues it.
    pub not_finished: bool,
    /// Locks the step took.
    pub acquired: u8,
    /// A call (an iteration of a stepped call) ended at this step.
    pub call_done: bool,
    /// A try-lock step found a lock held and the call started over.
    pub retry: bool,
}

impl StepInfo {
    pub(crate) const fn new() -> Self {
        StepInfo {
            error: None,
            not_finished: false,
            acquired: 0,
            call_done: false,
            retry: false,
        }
    }
}

/// The locks core `c`'s next step needs (none in A, and none with locks off).
fn need(o: Opts, cfg: &Config, progs: &Programs, c: usize) -> u16 {
    if o.structure == Structure::A || o.mode == LockMode::Off {
        return 0;
    }
    let call = progs.progs[c].items[cfg.pc[c] as usize];
    locks::need(o.structure, o.variant, &cfg.state, call, &cfg.cs[c])
}

/// How a step of `call` finds a lock another core holds: the variant of an unfair revoke tries
/// where every other call waits.
fn mode_for(o: Opts, call: Call) -> LockMode {
    if o.variant == Variant::TryRevoke && matches!(call, Call::Revoke { .. }) {
        LockMode::Try
    } else {
        o.mode
    }
}

/// Whether core `c`'s next step may remove an event-queue binding and must wait while a delivery
/// holds the per-queue lock (spec Q5: the unbind is serialised with a delivery).
fn unbind_waits(o: Opts, cfg: &Config, c: usize, call: Call) -> bool {
    let unbinds = match call {
        Call::Delete(_) | Call::Destroy { .. } | Call::SetEventQueue(_) => true,
        // in A a revoke is one step that removes units, so it always unbinds; in B the mark
        // (ph 0) removes nothing and the unit steps (ph != 0) do
        Call::Revoke { .. } => o.structure == Structure::A || cfg.cs[c].ph != 0,
        _ => false,
    };
    unbinds
        && o.variant != Variant::UnbindUnserialised
        && cfg.queue.lock != 0
        && cfg.queue.lock != c as u8 + 1
}

/// Whether core `c` can take a step now. Blocking: not while a lock the step needs is held by
/// another core (Q7 is checked against this by the explorer). In A there is no lock to wait on.
pub fn enabled(o: impl Into<Opts>, cfg: &Config, progs: &Programs, c: usize) -> bool {
    let o = o.into();
    if cfg.finished(progs, c) {
        return false;
    }
    let call = progs.progs[c].items[cfg.pc[c] as usize];
    if notify::is_notify_call(call) {
        return notify::enabled(cfg, c, call);
    }
    if unbind_waits(o, cfg, c, call) {
        return false;
    }
    mode_for(o, call) != LockMode::Blocking || need(o, cfg, progs, c) & cfg.held_by_others(c) == 0
}

/// Core `c` takes one step (it must be enabled).
pub fn step(o: impl Into<Opts>, cfg: &mut Config, progs: &Programs, c: usize) -> StepInfo {
    let o = o.into();
    let call = progs.progs[c].items[cfg.pc[c] as usize];
    if notify::is_notify_call(call) {
        return notify::step(o, cfg, c, call);
    }
    match o.structure {
        Structure::A => step_a(o, cfg, progs, c),
        _ => step_b(o, cfg, progs, c),
    }
}

/// Free domain `d`'s object (the destroy's last unit has run).
fn free(cfg: &mut Config, d: usize) {
    // a destroy's last unit has run, so this does not fail
    let _ = cfg.state.free_object(d);
    cfg.reclaim[d] = 0;
}

/// The destroy unit of domain `d` finished the destruction: free now or arm the quiescent wait.
fn destroyed(o: Opts, cfg: &mut Config, c: usize, d: usize) {
    if cfg.state.domains[d].freed || cfg.reclaim[d] != 0 {
        return;
    }
    let reclaim = if o.variant == Variant::FreeEarly {
        Reclaim::Immediate
    } else {
        o.reclaim
    };
    match reclaim {
        Reclaim::Immediate => free(cfg, d),
        Reclaim::Quiescent => {
            let mut mask = WAITING | 1 << c;
            for (k, cs) in cfg.cs.iter().enumerate() {
                if cs.ph != 0 {
                    mask |= 1 << k;
                }
            }
            cfg.reclaim[d] = mask;
        }
    }
}

/// Core `c` has left its call: a quiescent point. A free waiting on it goes ahead when the last
/// core has passed.
pub(crate) fn quiesce(cfg: &mut Config, c: usize) {
    for d in 0..NDOM {
        if cfg.reclaim[d] & WAITING != 0 {
            cfg.reclaim[d] &= !(1 << c);
            if cfg.reclaim[d] == WAITING {
                free(cfg, d);
            }
        }
    }
}

/// `State::derive`, except that the variant of Q4's first clause does not refuse a derive under
/// a slot with a revoke mark: the derive goes through and the revoke must sweep it up.
fn derive_checked(o: Opts, s: &mut State, src: usize, dst: usize, rights: u8) -> Result<(), Error> {
    if o.variant != Variant::SweptDerive {
        return s.derive(src, dst, rights);
    }
    let marks = s.slots.map(|sl| sl.mark);
    for sl in &mut s.slots {
        sl.mark = false;
    }
    let r = s.derive(src, dst, rights);
    for (sl, m) in s.slots.iter_mut().zip(marks) {
        sl.mark = m;
    }
    r
}

fn step_a(o: Opts, cfg: &mut Config, progs: &Programs, c: usize) -> StepInfo {
    let call = progs.progs[c].items[cfg.pc[c] as usize];
    let mut destroy_done = None;
    let s = &mut cfg.state;
    let result: Result<Progress, Error> = match call {
        Call::Derive { src, dst, rights } => {
            derive_checked(o, s, src as usize, dst as usize, rights).map(|()| Progress::Done)
        }
        Call::Delete(i) => s.delete(i as usize).map(|()| Progress::Done),
        Call::Revoke { x, budget } => s.revoke_unit(x as usize, budget as usize),
        Call::Destroy { d, via } => s.destroy_unit(d as usize, via).inspect(|&p| {
            if p == Progress::Done {
                destroy_done = Some(d as usize);
            }
        }),
        Call::Peek(i) if (i as usize) < NSLOTS && !s.domains[dom_of(i as usize)].destroyed => {
            s.touch(i as usize);
            Ok(Progress::Done)
        }
        Call::Peek(_) => Err(Error::BadSlot),
        Call::Map(i) => s.map(i as usize).map(|()| Progress::Done),
        Call::Unmap(r) => s.unmap(r as usize).map(|()| Progress::Done),
        Call::SetEventQueue(i) => s.set_event_queue(i as usize).map(|()| Progress::Done),
        _ => unreachable!("notify-protocol calls take notify::step"),
    };
    if let Some(d) = destroy_done {
        // no core is inside a call between A's steps, so both points coincide
        destroyed(o, cfg, c, d);
    }
    let mut info = StepInfo::new();
    info.acquired = 1;
    info.call_done = true;
    match result {
        Ok(Progress::NotFinished) => info.not_finished = true,
        Ok(Progress::Done) => cfg.pc[c] += 1,
        Err(e) => {
            cfg.pc[c] += 1;
            info.error = Some(e);
        }
    }
    quiesce(cfg, c);
    info
}

/// What the body of a step of a B structure did.
enum Body {
    /// The call goes on to its next step.
    Next(u8),
    /// The call ended.
    End(Result<Progress, Error>),
}

fn step_b(o: Opts, cfg: &mut Config, progs: &Programs, c: usize) -> StepInfo {
    let call = progs.progs[c].items[cfg.pc[c] as usize];
    let mut info = StepInfo::new();
    let want = need(o, cfg, progs, c);
    let missing = want & !cfg.cs[c].held;
    if missing & cfg.held_by_others(c) != 0 {
        // try-lock: give up what the call holds and start it again
        debug_assert_eq!(
            mode_for(o, call),
            LockMode::Try,
            "a blocked step is not enabled"
        );
        cfg.cs[c] = CallState::new();
        info.retry = true;
        return info;
    }
    cfg.cs[c].held |= missing;
    info.acquired = missing.count_ones() as u8;
    let body = body(o, cfg, c, call);
    match body {
        Body::Next(ph) => cfg.cs[c].ph = ph,
        Body::End(result) => {
            cfg.cs[c] = CallState::new();
            info.call_done = true;
            match result {
                Ok(Progress::NotFinished) => info.not_finished = true,
                Ok(Progress::Done) => cfg.pc[c] += 1,
                Err(e) => {
                    cfg.pc[c] += 1;
                    info.error = Some(e);
                }
            }
            quiesce(cfg, c);
        }
    }
    info
}

fn body(o: Opts, cfg: &mut Config, c: usize, call: Call) -> Body {
    let ph = cfg.cs[c].ph;
    match call {
        Call::Derive { src, dst, rights } => {
            if ph == 0 {
                // the check: every refusal, on a copy; the add comes at the next step
                let mut t = cfg.state;
                match derive_checked(o, &mut t, src as usize, dst as usize, rights) {
                    Ok(()) => {
                        cfg.cs[c].kind = cfg.state.slots[src as usize].kind;
                        Body::Next(1)
                    }
                    Err(e) => Body::End(Err(e)),
                }
            } else {
                let kind = cfg.cs[c].kind;
                cfg.state
                    .raw_add(dst as usize, kind, Some(src as usize), rights);
                Body::End(Ok(Progress::Done))
            }
        }
        Call::Delete(i) if o.variant == Variant::ReattachDeleted => split_delete(cfg, c, i),
        Call::Delete(i) => Body::End(cfg.state.delete(i as usize).map(|()| Progress::Done)),
        Call::Revoke { x, budget } => revoke_body(o, cfg, c, x as usize, budget),
        Call::Destroy { d, via } => {
            let r = cfg.state.destroy_unit(d as usize, via);
            if r == Ok(Progress::Done) {
                destroyed(o, cfg, c, d as usize);
            }
            Body::End(r)
        }
        Call::Peek(i) => {
            if cfg.cs[c].ph == 0 {
                if i as usize >= NSLOTS {
                    return Body::End(Err(Error::BadSlot));
                }
                // the lookup: no lock, the core only holds its place in the call; a table of a
                // destroyed domain is not found
                if cfg.state.domains[dom_of(i as usize)].destroyed {
                    return Body::End(Err(Error::BadSlot));
                }
                Body::Next(1)
            } else {
                cfg.state.touch(i as usize);
                Body::End(Ok(Progress::Done))
            }
        }
        Call::Map(i) => Body::End(cfg.state.map(i as usize).map(|()| Progress::Done)),
        Call::Unmap(r) => Body::End(cfg.state.unmap(r as usize).map(|()| Progress::Done)),
        Call::SetEventQueue(i) => Body::End(
            cfg.state
                .set_event_queue(i as usize)
                .map(|()| Progress::Done),
        ),
        _ => unreachable!("notify-protocol calls take notify::step"),
    }
}

/// The delete of the Q6 variant: it reads the slot's parent, lets go of its locks, and then
/// re-attaches the children to the parent it read, which another core may have deleted.
fn split_delete(cfg: &mut Config, c: usize, i: u8) -> Body {
    let i = i as usize;
    if cfg.cs[c].ph == 0 {
        let mut t = cfg.state;
        if let Err(e) = t.delete(i) {
            return Body::End(Err(e));
        }
        cfg.cs[c].parent = cfg.state.slots[i].parent;
        cfg.cs[c].parent_gen = cfg.state.slots[i].parent_gen;
        cfg.cs[c].held = 0;
        return Body::Next(1);
    }
    if i >= NSLOTS || !cfg.state.slots[i].live() {
        return Body::End(Err(Error::BadSlot));
    }
    let (p, g) = (cfg.cs[c].parent, cfg.cs[c].parent_gen);
    cfg.state.remove_slot_under(i, p, g);
    Body::End(Ok(Progress::Done))
}

fn revoke_body(o: Opts, cfg: &mut Config, c: usize, x: usize, budget: u8) -> Body {
    let s = &mut cfg.state;
    if cfg.cs[c].ph == 0 {
        if x >= NSLOTS || !s.slots[x].live() {
            return Body::End(Err(Error::BadSlot));
        }
        s.slots[x].mark = true;
        cfg.cs[c].units = 0;
        return Body::Next(1);
    }
    if cfg.cs[c].units < budget
        && x < NSLOTS
        && let Some(leaf) = locks::leaf_below(s, x)
    {
        cfg.cs[c].units += 1;
        match s.slots[leaf].kind {
            Kind::Domain(d) if !s.domains[d as usize].destroyed => {
                let via = if s.slots[leaf].original {
                    NIL
                } else {
                    leaf as u8
                };
                match s.destroy_unit(d as usize, via) {
                    Ok(Progress::Done) => destroyed(o, cfg, c, d as usize),
                    Ok(Progress::NotFinished) => {}
                    Err(e) => return Body::End(Err(e)),
                }
            }
            _ => s.remove_slot(leaf),
        }
        return Body::Next(1);
    }
    // finish
    if x >= NSLOTS || !s.slots[x].live() {
        return Body::End(Err(Error::BadSlot));
    }
    if s.slots[x].first_child == NIL {
        s.slots[x].mark = false;
        Body::End(Ok(Progress::Done))
    } else {
        Body::End(Ok(Progress::NotFinished))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::{Violation, check_all};
    use crate::model::{Kind, NIL, R_ALL, State};
    use crate::program::Program;
    use crate::variants::Variant;
    use std::prelude::rust_2024::*;

    /// Run the given cores' steps in order. `Err(k)` if step `k` was not enabled.
    fn replay(o: Opts, init: State, progs: &Programs, sched: &[u8]) -> Result<Config, usize> {
        let mut cfg = Config::new(init);
        for (k, &c) in sched.iter().enumerate() {
            if !enabled(o, &cfg, progs, c as usize) {
                return Err(k);
            }
            step(o, &mut cfg, progs, c as usize);
        }
        Ok(cfg)
    }

    fn opts(structure: Structure, mode: LockMode) -> Opts {
        Opts::new(structure, Reclaim::Immediate).with_mode(mode)
    }

    /// Core 0 derives from `src` into `dst`; core 1 revokes slot 2 (an ancestor of `src`) with
    /// `budget`. `sched` interleaves them (I.6: the walk and the revoke cross).
    fn derive_against_revoke(src: u8, dst: u8, budget: u8) -> Programs {
        let d = Program::new(&[Call::Derive {
            src,
            dst,
            rights: R_ALL,
        }]);
        let r = Program::new(&[Call::Revoke { x: 2, budget }]);
        Programs::new(&[d, r])
    }

    /// Slots 3 (owner's table) and 6 (child's table), both frames derived from slot 2.
    fn two_branches() -> State {
        let mut s = State::base();
        s.raw_add(3, Kind::Frame, Some(2), R_ALL);
        s.raw_add(6, Kind::Frame, Some(2), R_ALL);
        s
    }

    /// check; mark; two units; finish; add.
    const LATE_ADD: [u8; 6] = [0, 1, 1, 1, 1, 0];

    #[test]
    fn without_a_lock_the_derive_adds_under_a_deleted_parent() {
        // chain 2 -> 3 -> 4: derive 3 -> 5 while 2 is revoked, deleting 4 and 3
        let progs = derive_against_revoke(3, 5, 2);
        for st in [Structure::B1, Structure::B2, Structure::B3] {
            let cfg = replay(opts(st, LockMode::Off), State::chain(), &progs, &LATE_ADD)
                .expect("no lock");
            assert!(cfg.all_finished(&progs));
            let v = check_all(&cfg.state);
            assert!(
                matches!(v, Err(Violation::BadLink | Violation::StaleGeneration)),
                "{st:?}: {v:?}"
            );
        }
    }

    #[test]
    fn b1_the_destination_table_lock_stops_the_revoke_between_check_and_add() {
        // derive 6 -> 7 holds the child's table, so the revoke's unit on slot 6 waits
        let progs = derive_against_revoke(6, 7, 2);
        let off = replay(
            opts(Structure::B1, LockMode::Off),
            two_branches(),
            &progs,
            &LATE_ADD,
        )
        .unwrap();
        assert!(
            check_all(&off.state).is_err(),
            "no lock: the add is under a dead slot"
        );
        let r = replay(
            opts(Structure::B1, LockMode::Blocking),
            two_branches(),
            &progs,
            &LATE_ADD,
        );
        assert!(
            matches!(r, Err(2)),
            "the unit on slot 6 must wait: {:?}",
            r.map(|_| ())
        );
    }

    #[test]
    fn b1_does_not_cover_a_source_in_another_table_than_the_destination() {
        // derive 3 -> 7: B1 holds the child's table only; slot 3 is in the owner's, which the
        // revoke holds from its mark, so the revoke deletes slot 3 unopposed (a derive's walk
        // crossing tables: the weakness the spec expects of B1)
        let mut s = State::base();
        s.raw_add(3, Kind::Frame, Some(2), R_ALL);
        let progs = derive_against_revoke(3, 7, 1);
        let sched = [0, 1, 1, 1, 0];
        let cfg = replay(opts(Structure::B1, LockMode::Blocking), s, &progs, &sched)
            .expect("B1 lets it through");
        assert!(check_all(&cfg.state).is_err());
    }

    #[test]
    fn b2_the_tree_lock_stops_the_revoke_between_check_and_add() {
        let progs = derive_against_revoke(3, 5, 2);
        let r = replay(
            opts(Structure::B2, LockMode::Blocking),
            State::chain(),
            &progs,
            &LATE_ADD,
        );
        assert!(
            matches!(r, Err(1)),
            "the mark waits on the tree: {:?}",
            r.map(|_| ())
        );
    }

    #[test]
    fn b3_the_slot_locks_stop_the_revoke_between_check_and_add() {
        let progs = derive_against_revoke(3, 5, 2);
        let r = replay(
            opts(Structure::B3, LockMode::Blocking),
            State::chain(),
            &progs,
            &LATE_ADD,
        );
        assert!(
            matches!(r, Err(1)),
            "the mark waits on slot 2: {:?}",
            r.map(|_| ())
        );
    }

    #[test]
    fn the_quiescent_free_waits_for_a_core_inside_a_call() {
        // core 1 is between a derive's check and its add when core 0's destroy ends
        let d = Program::new(&[Call::Derive {
            src: 2,
            dst: 5,
            rights: R_ALL,
        }]);
        let x = Program::new(&[Call::Destroy { d: 1, via: NIL }]);
        let progs = Programs::new(&[x, d]);
        let imm = Opts::new(Structure::B3, Reclaim::Immediate).with_mode(LockMode::Off);
        let qui = Opts::new(Structure::B3, Reclaim::Quiescent).with_mode(LockMode::Off);
        let cfg = replay(imm, State::base(), &progs, &[1, 0]).unwrap();
        assert!(
            cfg.state.domains[1].freed,
            "immediate frees at the last unit"
        );
        let cfg = replay(qui, State::base(), &progs, &[1, 0]).unwrap();
        assert!(
            !cfg.state.domains[1].freed,
            "core 1 is still inside its call"
        );
        assert_eq!(cfg.reclaim[1], WAITING | 1 << 1);
        let cfg = replay(qui, State::base(), &progs, &[1, 0, 1]).unwrap();
        assert!(
            cfg.state.domains[1].freed,
            "the free runs when core 1 leaves its call"
        );
        // a core outside a call (not yet started, or finished) does not hold the free back
        let cfg = replay(qui, State::base(), &progs, &[0]).unwrap();
        assert!(cfg.state.domains[1].freed);
    }

    /// Core 0 revokes slot 2 of the mixed tree (it removes the bound frame 6); core 1 notifies.
    fn revoke_against_notify() -> Programs {
        let r = Program::new(&[Call::Revoke { x: 2, budget: 1 }]);
        let n = Program::new(&[Call::Notify { bits: 1 }]);
        Programs::new(&[r, n])
    }

    #[test]
    fn a_revoke_unbinds_in_its_only_step_so_it_waits_for_a_delivery() {
        // A's call is one step (ph is always 0), which removes the leaf and its binding; it must
        // wait while the notify holds the queue lock (the schedule of the first two-core run)
        let progs = revoke_against_notify();
        let real = opts(Structure::A, LockMode::Blocking);
        let r = replay(real, State::mixed(), &progs, &[1, 0]);
        assert!(matches!(r, Err(1)), "{:?}", r.map(|_| ()));
        let bad = real.with_variant(Variant::UnbindUnserialised);
        assert!(replay(bad, State::mixed(), &progs, &[1, 0]).is_ok());
    }

    #[test]
    fn a_b_revoke_unbinds_at_its_unit_steps_not_at_its_mark() {
        let progs = revoke_against_notify();
        for st in [Structure::B1, Structure::B2, Structure::B3] {
            let real = opts(st, LockMode::Blocking);
            // the mark (step 0 of the revoke) goes ahead while the notify holds the queue
            let r = replay(real, State::mixed(), &progs, &[1, 0]);
            assert!(r.is_ok(), "{st:?}: the mark does not unbind");
            // the unit that removes the bound frame waits
            let r = replay(real, State::mixed(), &progs, &[1, 0, 0]);
            assert!(matches!(r, Err(2)), "{st:?}: {:?}", r.map(|_| ()));
            let bad = real.with_variant(Variant::UnbindUnserialised);
            assert!(
                replay(bad, State::mixed(), &progs, &[1, 0, 0]).is_ok(),
                "{st:?}"
            );
        }
    }

    #[test]
    fn b3_revokes_take_locks_in_step_order_and_deadlock() {
        // chain 0 - 2 - 3 - 4. Core 0 marks 2 (holds {2}); core 1 marks 0 (holds {0}); core 1's
        // first unit takes {3, 4} for leaf 4 and keeps {0, 3, 4}; its next unit would need {2, 3}
        // (leaf 3), and core 0's unit needs {3, 4}: each waits for the other (Q7). The locks are
        // taken as the steps come, not in one fixed order: slot 2 is asked for after 3 and 4.
        let a = Program::new(&[Call::Revoke { x: 2, budget: 2 }]);
        let b = Program::new(&[Call::Revoke { x: 0, budget: 2 }]);
        let progs = Programs::new(&[a, b]);
        let o = opts(Structure::B3, LockMode::Blocking);
        let cfg = replay(o, State::chain(), &progs, &[0, 1, 1]).expect("enabled");
        assert_eq!(cfg.cs[0].held, 1 << 2);
        assert_eq!(cfg.cs[1].held, 1 << 0 | 1 << 3 | 1 << 4);
        assert!(!enabled(o, &cfg, &progs, 0), "core 0 waits for 3, 4");
        assert!(!enabled(o, &cfg, &progs, 1), "core 1 waits for 2");
        assert!(!cfg.all_finished(&progs));
    }
}
