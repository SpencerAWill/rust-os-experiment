//! The notify protocol and the guest actor (spec §4.2, §4.1 Q3; R1).
//!
//! The protocol is G.3 item 3 and items C1 to C5 and G1 to G3 of item 4
//! (`docs/research/exokernel-interface/g2-event-queue.md`, [ADR 0007] decision 9). One line per
//! step (interfaces-1); "modelled" says which step a model step stands for.
//!
//! The core, delivering a notify (per-queue serialisation of item 2 held for the whole call: a
//! second core's notify waits for the lock):
//!
//! - item 3, publish run: first, if the core holds unpublished bits, a run of at most *N*
//!   attempts to OR them into the word; success clears them and writes no record (modelled: the
//!   start of every notify call, a delivery being the one publish point the model has)
//! - item 3, the run: at most *N* attempts at the OR, each a load of the word and a
//!   compare-and-swap that fails if the word changed in between (the x86_64 loop); the model's
//!   LOAD and CAS steps
//! - item 3, failed run: the bits go into the core's unpublished bits (modelled; the variant
//!   with no unpublished path drops them)
//! - item 3, the gate: a record is written only if the OR's old value was zero (or the run
//!   failed or the held bits are non-zero) and no earlier notify record is outstanding, that is
//!   `(p - c) mod 2^32 < (P - c) mod 2^32` with *p* the last record's position, *c* the
//!   consumer index loaded at C1 and *P* the core's producer index (modelled: step C2)
//! - C1: load the consumer index (modelled)
//! - C2: if the ring has room, write the record and store the producer index with release; if
//!   full, drop the record and set the overflow mark (modelled as two steps, the slot write and
//!   the producer index store; a dropped record keeps held bits held; writing an *unpublished*
//!   record clears them)
//! - C3: store the pending flag (not modelled: Q3 reads neither the flag nor the mask)
//! - C4: full fence (not modelled: steps are sequentially consistent)
//! - C5: load the mask and upcall (not modelled, as C3)
//!
//! The guest, taking events:
//!
//! - G1: swap the pending flag to 0 (not modelled, as C3)
//! - G2: swap the overflow mark to 0 (not modelled; the model only sets the mark)
//! - G3: load the producer index; read the records it covers; store the consumer index; then
//!   swap the notify word to 0, in that order (modelled by `Call::Consume`, one step each; the
//!   single steps `GuestStoreCons` and `GuestSwap` are the toys' pieces of it)
//!
//! The guest actor also has `GuestOr`: a store of bits into its own word (a context on another
//! core notifying its own word, interfaces-1). It changes the word between the core's load and
//! its compare-and-swap, which is how a run fails.
//!
//! Ordering claims in this module (the acquire and release of the OR, the swap and the indices,
//! item 3's "the swap came after the OR") are **unverified**: every step is sequentially
//! consistent here, and weak memory is out of scope for this spike.
//!
//! Not modelled, so Q3 says nothing about them: the unbinding of the queue by a delete, revoke
//! or destroy unit (item 2's serialisation with it), the publish points other than a delivery
//! (an upcall, resume, or the guest's core calls), wait, and a hostile guest's arbitrary stores
//! to the consumer index (it misleads only itself, G.3 item 3).
//!
//! [ADR 0007]: ../../../../docs/adr/0007-exokernel-interface.md

use crate::invariants::Violation;
use crate::program::{Call, MAX_CORES};
use crate::steps::{CallState, Config, Opts, StepInfo};
use crate::variants::Variant;

/// The domain whose event-queue binding names the frame a delivery writes to (the child's: the
/// owner's context is not a guest).
pub const QUEUE_DOM: usize = 1;

/// The most records a ring holds (§4.4: a ring of 2).
pub const MAX_RING: usize = 2;

/// The notify parameters of a run: the attempt limit *N*, the ring size, and whether the core
/// has a path that holds bits it could not OR in (the variant with none is the first of Q3's
/// toys).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct NotifyOpts {
    /// *N*, the most attempts at the OR in one run.
    pub n: u8,
    /// The ring's record count (at most [`MAX_RING`]).
    pub ring: u8,
    /// The core's unpublished bits and records exist.
    pub unpublished: bool,
}

impl NotifyOpts {
    /// *N* and the ring size, with the unpublished path.
    pub const fn new(n: u8, ring: u8) -> Self {
        assert!(ring as usize <= MAX_RING && ring > 0 && n > 0);
        NotifyOpts {
            n,
            ring,
            unpublished: true,
        }
    }
}

impl Default for NotifyOpts {
    fn default() -> Self {
        NotifyOpts::new(2, 2)
    }
}

/// What a ring record carries.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RecKind {
    /// No record.
    Empty,
    /// A notify record written when the word went from zero (its bits are in the word).
    Word,
    /// A record flagged *unpublished*, carrying the held bits in its payload.
    Unpublished,
}

/// One ring record.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rec {
    /// Its kind.
    pub kind: RecKind,
    /// The payload (non-zero for an unpublished record).
    pub bits: u32,
}

/// The queue's state beyond `State::notify`: the ring's records, the overflow mark, the
/// per-queue lock and the bit ledger Q3 reads. The ledger is not part of the protocol: it is the
/// checker's own record of what was sent and what the guest has taken.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Queue {
    /// The ring's records, at position mod the ring size.
    pub recs: [Rec; MAX_RING],
    /// The overflow mark.
    pub overflow: bool,
    /// The per-queue lock: 0 free, else the holding core plus one.
    pub lock: u8,
    /// Every bit a notify or the guest put in (checker only).
    pub sent: u32,
    /// Every bit the guest has taken, from the word or from an unpublished record (checker only).
    pub seen: u32,
}

impl Queue {
    /// An empty queue.
    pub const fn new() -> Self {
        Queue {
            recs: [Rec {
                kind: RecKind::Empty,
                bits: 0,
            }; MAX_RING],
            overflow: false,
            lock: 0,
            sent: 0,
            seen: 0,
        }
    }
}

impl Default for Queue {
    fn default() -> Self {
        Self::new()
    }
}

/// What a core is in the middle of while it runs a notify or a consume.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Local {
    /// The next step (see the `P_*` and `G_*` constants); 0 outside such a call.
    pub ph: u8,
    /// A notify call is in flight (its bits count as located for Q3).
    pub active: bool,
    /// The bits of the notify call.
    pub bits: u32,
    /// The bits the current run ORs in.
    pub run_bits: u32,
    /// The word as the run's last load saw it.
    pub old: u32,
    /// Attempts made in the current run.
    pub attempts: u8,
    /// The current run is the publish run.
    pub publish: bool,
    /// The notify run's old value was zero.
    pub word_changed: bool,
    /// The record to write: 0 none, 1 word, 2 unpublished.
    pub intent: u8,
    /// The consumer index C1 loaded (notify) or the producer index G3 loaded (consume).
    pub idx: u32,
    /// The slot plus one of the frame the queue was bound to when the delivery began, or 0.
    pub bound: u8,
    /// That slot's generation.
    pub bound_gen: u8,
}

impl Local {
    /// Outside a call.
    pub const fn new() -> Self {
        Local {
            ph: 0,
            active: false,
            bits: 0,
            run_bits: 0,
            old: 0,
            attempts: 0,
            publish: false,
            word_changed: false,
            intent: 0,
            idx: 0,
            bound: 0,
            bound_gen: 0,
        }
    }
}

impl Default for Local {
    fn default() -> Self {
        Self::new()
    }
}

// notify phases
const P_START: u8 = 0;
const P_LOAD: u8 = 1;
const P_CAS: u8 = 2;
const P_C1: u8 = 3;
const P_C2: u8 = 4;
const P_C2B: u8 = 5;
// consume phases (G3)
const G_LOAD_PROD: u8 = 0;
const G_READ: u8 = 1;
const G_STORE_CONS: u8 = 2;
const G_SWAP: u8 = 3;

/// Whether `call` is one of the notify protocol's and the guest's, which `steps::step` hands to
/// [`step`].
pub fn is_notify_call(call: Call) -> bool {
    matches!(
        call,
        Call::Notify { .. }
            | Call::Consume
            | Call::GuestSwap
            | Call::GuestStoreCons
            | Call::GuestOr { .. }
    )
}

/// Whether core `c` can take its next step of a notify-protocol call: a notify waits for the
/// per-queue lock; the guest's steps are always enabled.
pub fn enabled(cfg: &Config, c: usize, call: Call) -> bool {
    match call {
        Call::Notify { .. } => cfg.nl[c].ph != P_START || cfg.queue.lock == 0,
        _ => true,
    }
}

/// The unread positions `[cons, core_prod)` as ring slots, at most the ring's size.
fn unread(cfg: &Config, ring: u8) -> impl Iterator<Item = usize> + use<> {
    let n = &cfg.state.notify;
    let cons = n.ring_cons;
    let len = n.core_prod.wrapping_sub(cons).min(ring as u32);
    (0..len).map(move |k| (cons.wrapping_add(k) % ring as u32) as usize)
}

/// Fold the payload of the unpublished records in `[cons, to)` into what the guest has seen.
fn read_records(cfg: &mut Config, ring: u8, to: u32) {
    let cons = cfg.state.notify.ring_cons;
    let len = to.wrapping_sub(cons).min(ring as u32);
    for k in 0..len {
        let pos = (cons.wrapping_add(k) % ring as u32) as usize;
        let r = cfg.queue.recs[pos];
        if r.kind == RecKind::Unpublished {
            cfg.queue.seen |= r.bits;
        }
    }
}

fn end(cfg: &mut Config, c: usize, info: &mut StepInfo) {
    if cfg.queue.lock == c as u8 + 1 {
        cfg.queue.lock = 0;
    }
    cfg.nl[c] = Local::new();
    cfg.cs[c] = CallState::new();
    cfg.pc[c] += 1;
    crate::steps::quiesce(cfg, c);
    info.call_done = true;
}

/// Core `c` takes one step of the notify-protocol `call` (it must be enabled).
pub fn step(o: Opts, cfg: &mut Config, c: usize, call: Call) -> StepInfo {
    let mut info = StepInfo::new();
    let ring = o.nfy.ring;
    match call {
        Call::GuestOr { bits } => {
            cfg.state.notify.word |= bits as u32;
            cfg.queue.sent |= bits as u32;
            cfg.queue.seen &= !(bits as u32); // a new send: the old sight of the badge is no cover
            end(cfg, c, &mut info);
        }
        Call::GuestSwap => {
            cfg.queue.seen |= cfg.state.notify.word;
            cfg.state.notify.word = 0;
            end(cfg, c, &mut info);
        }
        Call::GuestStoreCons => {
            let to = cfg.state.notify.ring_prod;
            read_records(cfg, ring, to);
            cfg.state.notify.ring_cons = to;
            end(cfg, c, &mut info);
        }
        Call::Consume => {
            let nl = &mut cfg.nl[c];
            match nl.ph {
                G_LOAD_PROD => {
                    nl.idx = cfg.state.notify.ring_prod;
                    nl.ph = G_READ;
                }
                G_READ => {
                    let to = nl.idx;
                    nl.ph = G_STORE_CONS;
                    read_records(cfg, ring, to);
                }
                G_STORE_CONS => {
                    cfg.state.notify.ring_cons = nl.idx;
                    nl.ph = G_SWAP;
                }
                _ => {
                    cfg.queue.seen |= cfg.state.notify.word;
                    cfg.state.notify.word = 0;
                    end(cfg, c, &mut info);
                }
            }
        }
        Call::Notify { bits } => notify_step(o, cfg, c, bits as u32, &mut info),
        _ => unreachable!("not a notify-protocol call"),
    }
    info
}

/// Start a run of at most *N* attempts at the OR of `bits`.
fn start_run(nl: &mut Local, bits: u32, publish: bool) {
    nl.run_bits = bits;
    nl.attempts = 0;
    nl.publish = publish;
    nl.ph = P_LOAD;
}

/// After the notify's own run: which record, if any, to write.
fn after_runs(cfg: &mut Config, c: usize) {
    let held = cfg.state.notify.unpublished;
    let nl = &mut cfg.nl[c];
    nl.intent = if held != 0 {
        2
    } else if nl.word_changed {
        1
    } else {
        0
    };
    nl.ph = P_C1;
}

fn notify_step(o: Opts, cfg: &mut Config, c: usize, bits: u32, info: &mut StepInfo) {
    let n = o.nfy.n;
    let ring = o.nfy.ring as u32;
    match cfg.nl[c].ph {
        P_START => {
            cfg.queue.lock = c as u8 + 1;
            cfg.cs[c].ph = 1; // inside a core call, for the quiescent point
            cfg.queue.sent |= bits;
            cfg.queue.seen &= !bits; // a new send: the old sight of the badge is no cover
            let held = cfg.state.notify.unpublished;
            // the queue's frame, which the record and the producer index are written to
            let b = cfg.state.bindings[QUEUE_DOM];
            let nl = &mut cfg.nl[c];
            nl.active = true;
            nl.bound = if b.live { b.slot + 1 } else { 0 };
            nl.bound_gen = b.gen_;
            nl.bits = bits;
            nl.word_changed = false;
            nl.intent = 0;
            if held != 0 {
                start_run(nl, held, true);
            } else {
                start_run(nl, bits, false);
            }
        }
        P_LOAD => {
            cfg.nl[c].old = cfg.state.notify.word;
            cfg.nl[c].ph = P_CAS;
        }
        P_CAS => {
            let word = cfg.state.notify.word;
            let nl = &mut cfg.nl[c];
            nl.attempts = nl.attempts.saturating_add(1);
            if word == nl.old {
                cfg.state.notify.word = word | nl.run_bits;
                if nl.publish {
                    cfg.state.notify.unpublished = 0;
                    start_run(nl, bits, false);
                } else {
                    nl.word_changed = word == 0;
                    after_runs(cfg, c);
                }
            } else if nl.attempts < n || o.variant == Variant::UnboundedOr {
                nl.ph = P_LOAD;
            } else if nl.publish {
                // the publish run failed: the bits stay held, the notify makes its own run
                start_run(nl, bits, false);
            } else if o.nfy.unpublished {
                cfg.state.notify.unpublished |= bits;
                after_runs(cfg, c);
            } else {
                // no unpublished path: the bits are dropped
                end(cfg, c, info);
            }
        }
        P_C1 => {
            let nl = &mut cfg.nl[c];
            if nl.intent == 0 {
                end(cfg, c, info);
            } else {
                nl.idx = cfg.state.notify.ring_cons;
                nl.ph = P_C2;
            }
        }
        P_C2 => {
            let nt = &mut cfg.state.notify;
            let cons = cfg.nl[c].idx;
            let outstanding = nt.last_record.wrapping_sub(cons) < nt.core_prod.wrapping_sub(cons);
            if outstanding && o.variant != Variant::GateRemoved {
                // the gate: bits stay in the word or held
                end(cfg, c, info);
            } else if nt.core_prod.wrapping_sub(cons) >= ring {
                // full: drop, set the overflow mark; held bits stay held
                cfg.queue.overflow = true;
                end(cfg, c, info);
            } else {
                write_to_frame(cfg, c);
                let nt = &mut cfg.state.notify;
                let pos = (nt.core_prod % ring) as usize;
                if cfg.nl[c].intent == 2 {
                    cfg.queue.recs[pos] = Rec {
                        kind: RecKind::Unpublished,
                        bits: nt.unpublished,
                    };
                    nt.unpublished = 0;
                } else {
                    cfg.queue.recs[pos] = Rec {
                        kind: RecKind::Word,
                        bits: 0,
                    };
                }
                nt.last_record = nt.core_prod;
                nt.core_prod = nt.core_prod.wrapping_add(1);
                cfg.nl[c].ph = P_C2B;
            }
        }
        _ => {
            write_to_frame(cfg, c);
            cfg.state.notify.ring_prod = cfg.state.notify.core_prod;
            end(cfg, c, info);
        }
    }
}

/// Core `c` writes to the frame its delivery found the queue bound to. If the binding has been
/// removed since (or replaced), the write lands after the unbind returned: the violation of Q5.
fn write_to_frame(cfg: &mut Config, c: usize) {
    let l = cfg.nl[c];
    if l.bound == 0 {
        return;
    }
    let b = cfg.state.bindings[QUEUE_DOM];
    if !(b.live && b.slot + 1 == l.bound && b.gen_ == l.bound_gen) {
        cfg.state.notify.late_write = true;
    }
}

/// Q3, on one configuration: every bit sent is in the guest's hands, the word, the core's held
/// bits, an unread record or a notify call still under way; at most one notify record is unread;
/// no run has made more than *N* attempts.
pub fn q3(cfg: &Config, o: &Opts) -> Result<(), Violation> {
    let n = &cfg.state.notify;
    let ring = o.nfy.ring;
    let mut located = cfg.queue.seen | n.word | n.unpublished;
    let mut records = 0;
    for pos in unread(cfg, ring) {
        let r = cfg.queue.recs[pos];
        located |= r.bits;
        records += usize::from(r.kind != RecKind::Empty);
    }
    for l in &cfg.nl[..MAX_CORES] {
        if l.active {
            located |= l.bits;
        }
        if l.attempts > o.nfy.n {
            return Err(Violation::Q3Bound);
        }
    }
    if cfg.queue.sent & !located != 0 {
        return Err(Violation::Q3Lost);
    }
    if records > 1 {
        return Err(Violation::Q3Duplicate);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explore::{Explorer, Failure, Limits};
    use crate::model::State;
    use crate::program::{Pool, Program, Programs, for_each_set};
    use crate::steps::{Reclaim, Structure};
    use std::prelude::rust_2024::*;
    use std::time::Duration;

    fn opts(nfy: NotifyOpts) -> Opts {
        Opts::new(Structure::A, Reclaim::Immediate).with_notify(nfy)
    }

    fn run(o: Opts, progs: &Programs) -> Result<(u64, usize), Failure> {
        Explorer::new(o, Limits::new(Duration::from_secs(30))).run(State::base(), progs)
    }

    /// The toy of the plan: the guest changes the word between the core's load and its
    /// compare-and-swap; with *N* = 1 the run fails, and with no unpublished path the bit is
    /// lost. Q3 must say so.
    #[test]
    fn a_failed_run_with_no_unpublished_path_loses_a_bit() {
        let core = Program::new(&[Call::Notify { bits: 1 }]);
        let guest = Program::new(&[Call::GuestOr { bits: 2 }]);
        let progs = Programs::new(&[core, guest]);
        let mut nfy = NotifyOpts::new(1, 2);
        nfy.unpublished = false;
        let r = run(opts(nfy), &progs);
        assert!(
            matches!(r, Err(Failure::Violation(Violation::Q3Lost, _))),
            "{r:?}"
        );
    }

    /// The loss on the second send of one badge: the first was consumed, so the guest has seen
    /// the badge, and the second send is then dropped. A ledger that never forgets a seen badge
    /// cannot tell (hand-built: no schedule of a small program isolates the repeat from a loss
    /// of the first send).
    #[test]
    fn a_lost_repeat_of_a_consumed_badge_is_caught() {
        let mut nfy = NotifyOpts::new(1, 2);
        nfy.unpublished = false;
        let o = opts(nfy);
        let mut cfg = Config::new(State::base());
        // the first send of badge 1, taken by the guest
        cfg.queue.sent = 1;
        cfg.queue.seen = 1;
        // the second send starts: the badge is in the core's hands
        step(o, &mut cfg, 0, Call::Notify { bits: 1 });
        assert!(cfg.nl[0].active);
        assert_eq!(q3(&cfg, &o), Ok(()));
        // and is dropped: the core's call is gone, no word, no record
        cfg.nl[0] = Local::new();
        assert_eq!(q3(&cfg, &o), Err(Violation::Q3Lost));
    }

    /// The calls Q3's small program set is built from: two notifies with different badges, the
    /// guest taking events, and the guest's own steps.
    fn pool() -> Pool {
        Pool::new(&[
            Call::Notify { bits: 1 },
            Call::Notify { bits: 2 },
            Call::Consume,
            Call::GuestSwap,
            Call::GuestStoreCons,
            Call::GuestOr { bits: 4 },
        ])
    }

    /// Q3's verdict for two cores, every program of up to `len` calls from [`pool`], *N* of 1
    /// and 2 and rings of 1 and 2 records (§4.4 has a ring of 2; 1 is the smaller case that
    /// fills at once). *B* does not enter: no program here revokes.
    fn verdict(len: usize) -> (u64, u64) {
        let mut runs = 0;
        let mut schedules = 0;
        for n in [1, 2] {
            for ring in [1, 2] {
                let o = opts(NotifyOpts::new(n, ring));
                let mut ex = Explorer::new(o, Limits::new(Duration::from_secs(120)));
                let mut bad = None;
                for_each_set(&pool(), len, 2, &mut |p| match ex.run(State::base(), p) {
                    Ok((k, _)) => {
                        runs += 1;
                        schedules += k;
                        true
                    }
                    Err(f) => {
                        bad = Some((*p, f));
                        false
                    }
                });
                assert!(bad.is_none(), "N={n} ring={ring}: {bad:?}");
            }
        }
        (runs, schedules)
    }

    #[test]
    fn q3_holds_for_two_cores_over_programs_of_two_calls() {
        let (runs, schedules) = verdict(2);
        std::println!("Q3 held: {runs} program sets, {schedules} schedules (2 cores, <=2 calls)");
    }

    fn replay(o: Opts, progs: &Programs, sched: &[u8]) -> Config {
        let mut cfg = Config::new(State::base());
        for &c in sched {
            assert!(crate::steps::enabled(o, &cfg, progs, c as usize));
            crate::steps::step(o, &mut cfg, progs, c as usize);
        }
        cfg
    }

    #[test]
    fn a_failed_run_holds_the_bits_in_an_unpublished_record() {
        let core = Program::new(&[Call::Notify { bits: 1 }]);
        let guest = Program::new(&[Call::GuestOr { bits: 2 }]);
        let progs = Programs::new(&[core, guest]);
        let o = opts(NotifyOpts::new(1, 2));
        // start, load, the guest's OR, cas fails, C1, C2, C2b
        let cfg = replay(o, &progs, &[0, 0, 1, 0, 0, 0, 0]);
        assert!(cfg.all_finished(&progs));
        assert_eq!(cfg.queue.recs[0].kind, RecKind::Unpublished);
        assert_eq!(cfg.queue.recs[0].bits, 1);
        assert_eq!(cfg.state.notify.unpublished, 0);
        assert_eq!(cfg.state.notify.ring_prod, 1);
        assert_eq!(q3(&cfg, &o), Ok(()));
    }

    #[test]
    fn the_gate_writes_no_second_record() {
        // two notifies of different badges: the second finds the word non-zero
        let two = Program::new(&[Call::Notify { bits: 1 }, Call::Notify { bits: 2 }]);
        let progs = Programs::new(&[two]);
        let o = opts(NotifyOpts::new(2, 2));
        let cfg = replay(o, &progs, &[0; 6 + 4]);
        assert!(cfg.all_finished(&progs));
        assert_eq!(cfg.state.notify.word, 3);
        assert_eq!(cfg.state.notify.core_prod, 1, "one record");
        // a held-back second record: the guest swapped the word but has not stored the index
        let w = Program::new(&[
            Call::Notify { bits: 1 },
            Call::GuestSwap,
            Call::Notify { bits: 2 },
        ]);
        let progs = Programs::new(&[w]);
        let cfg = replay(o, &progs, &[0; 6 + 1 + 5]);
        assert_eq!(
            cfg.state.notify.core_prod, 1,
            "the gate held the second back"
        );
        assert_eq!(q3(&cfg, &o), Ok(()));
    }
}
