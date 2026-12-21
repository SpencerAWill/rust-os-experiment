//! The schedule explorer (spec §4.2, §4.4): a depth-first enumeration of every order of the
//! cores' steps, with a visited-state set that also holds the number of schedules from each
//! state. Test-only: it uses `std`.
//!
//! A run is cut, never completed, when it reaches the state cap or the deadline: the explorer
//! prints which and returns the failure, so a cut run cannot be reported as a verdict.

use crate::invariants::{Violation, check_all};
use crate::model::{
    Domain, Error, Kind, Link, MAX_DEPTH, NDOM, NIL, NREC, NSLOTS, SLOTS_PER_DOM, Slot, State,
    dom_of,
};
use crate::notify::q3;
use crate::program::{Pool, Programs, for_each_set};
use crate::steps::{Config, Opts, StepInfo, enabled, step};
use std::collections::HashMap;
use std::collections::HashSet;
use std::fmt;
use std::hash::{BuildHasherDefault, Hash, Hasher};
use std::prelude::rust_2024::*;
use std::time::{Duration, Instant};
use std::{eprintln, format, println, vec};

/// The state cap of spec §4.4.
pub const SPEC_STATE_CAP: usize = 20_000_000;
/// The memory the visited set may take, in bytes.
pub const MEMORY_BUDGET: usize = 4 << 30;

/// The visited set's entry: the configuration, the schedule count, and a byte of table control,
/// doubled for the table's load factor and the moment of a resize.
pub fn entry_bytes() -> usize {
    2 * (core::mem::size_of::<Config>() + core::mem::size_of::<Entry>() + 1)
}

/// The state cap in force: 20 million (§4.4), or what [`MEMORY_BUDGET`] holds at
/// [`entry_bytes`] if that is less.
pub fn state_cap() -> usize {
    SPEC_STATE_CAP.min(MEMORY_BUDGET / entry_bytes())
}

/// The bounds of a run.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The most states one run's visited set may hold.
    pub max_states: usize,
    /// How long the whole exploration may take.
    pub deadline: Duration,
}

impl Limits {
    /// The cap of [`state_cap`] and a deadline.
    pub fn new(deadline: Duration) -> Self {
        Limits {
            max_states: state_cap(),
            deadline,
        }
    }
}

/// Why a run did not finish with a verdict.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Failure {
    /// The visited set reached the cap.
    StateCap(usize),
    /// The deadline passed.
    Deadline,
    /// An invariant failed, after this schedule (the core taking each step).
    Violation(Violation, Vec<u8>),
    /// Q7: an unfinished state with no enabled step, after this schedule.
    Deadlock(Vec<u8>),
    /// The state graph has a cycle (the exploring run stops; whether it is a progress failure is
    /// judged by [`crate::progress`] under fairness).
    Cycle(Vec<u8>),
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Failure::StateCap(n) => write!(f, "CUT: state cap of {n} states reached"),
            Failure::Deadline => write!(f, "CUT: wall-clock deadline reached"),
            Failure::Violation(v, s) => write!(f, "VIOLATION {v:?} after schedule {s:?}"),
            Failure::Deadlock(s) => write!(f, "Q7 DEADLOCK after schedule {s:?}"),
            Failure::Cycle(s) => write!(f, "CYCLE after schedule {s:?}"),
        }
    }
}

impl Failure {
    /// Whether the run was cut (a bound), not refuted.
    pub fn is_cut(&self) -> bool {
        matches!(self, Failure::StateCap(_) | Failure::Deadline)
    }
}

/// What the explored states and steps reached, to compare with the bounds the code enforces
/// (spikes-8).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Bounds {
    /// The deepest derivation chain seen.
    pub max_depth: u8,
    /// The most live slots seen in one table.
    pub max_live: u8,
    /// The most mapping records seen.
    pub max_records: u8,
    /// The longest program run.
    pub max_program: u8,
    /// A revoke or destroy unit returned *not finished*.
    pub not_finished: bool,
    /// The errors seen, one bit each (see [`err_bit`]).
    pub errors: u16,
    /// Locks taken, over the explored steps.
    pub locks: u64,
    /// Calls (iterations of stepped calls) ended, over the explored steps.
    pub calls: u64,
    /// Try-lock steps that found a lock held.
    pub retries: u64,
}

fn err_bit(e: Error) -> u16 {
    1 << match e {
        Error::BadSlot => 0,
        Error::Occupied => 1,
        Error::NoWindow => 2,
        Error::BeingDestroyed => 3,
        Error::RevokeInProgress => 4,
        Error::DepthLimit => 5,
        Error::RightsExceed => 6,
        Error::NoRight => 7,
        Error::HasChildren => 8,
        Error::UseDestroy => 9,
        Error::BadKind => 10,
        Error::Full => 11,
        Error::BadRecord => 12,
        Error::NotDestroyed => 13,
    }
}

impl Bounds {
    fn see_state(&mut self, s: &State) {
        let mut live = [0u8; NDOM];
        for i in 0..NSLOTS {
            if s.slots[i].live() {
                live[dom_of(i)] += 1;
                self.max_depth = self.max_depth.max(s.depth(i));
            }
        }
        self.max_live = self.max_live.max(live[0]).max(live[1]);
        let recs = s.records.iter().filter(|r| r.live).count() as u8;
        self.max_records = self.max_records.max(recs);
    }

    fn see_step(&mut self, info: &StepInfo) {
        self.not_finished |= info.not_finished;
        self.locks += info.acquired as u64;
        self.calls += info.call_done as u64;
        self.retries += info.retry as u64;
        if let Some(e) = info.error {
            self.errors |= err_bit(e);
        }
    }

    /// Fold in another run's bounds.
    pub fn merge(&mut self, o: &Bounds) {
        self.max_depth = self.max_depth.max(o.max_depth);
        self.max_live = self.max_live.max(o.max_live);
        self.max_records = self.max_records.max(o.max_records);
        self.max_program = self.max_program.max(o.max_program);
        self.not_finished |= o.not_finished;
        self.errors |= o.errors;
        self.locks += o.locks;
        self.calls += o.calls;
        self.retries += o.retries;
    }

    /// Mean locks taken per call (counted over the explored steps, not timed).
    pub fn locks_per_call(&self) -> f64 {
        self.locks as f64 / self.calls.max(1) as f64
    }

    /// The bounds the code enforces that no explored state or step reached.
    pub fn never_reached(&self) -> Vec<&'static str> {
        let mut out = Vec::new();
        if self.max_depth < MAX_DEPTH {
            out.push("derivation depth limit (state)");
        }
        if (self.max_live as usize) < SLOTS_PER_DOM {
            out.push("a full table of 6 slots");
        }
        if (self.max_records as usize) < NREC {
            out.push("a full mapping-record table");
        }
        if (self.max_program as usize) < crate::program::MAX_ITEMS {
            out.push("a program of 3 items");
        }
        if !self.not_finished {
            out.push("a revoke or destroy unit out of budget (not finished)");
        }
        for (e, name) in [
            (Error::DepthLimit, "a derive refused at the depth limit"),
            (Error::Full, "a map refused for a full record table"),
            (Error::Occupied, "a derive refused: slot occupied"),
            (Error::NoWindow, "a derive refused: window closed"),
            (Error::RevokeInProgress, "a derive refused during a revoke"),
            (
                Error::BeingDestroyed,
                "a call refused: domain being destroyed",
            ),
        ] {
            if self.errors & err_bit(e) == 0 {
                out.push(name);
            }
        }
        out
    }
}

/// The result of exploring one program set.
#[derive(Clone, Debug)]
pub struct Totals {
    /// Program sets explored (a run each).
    pub runs: u64,
    /// Complete schedules, summed over the runs.
    pub schedules: u64,
    /// Distinct states visited, summed over the runs.
    pub states: u64,
    /// The most states in any one run.
    pub max_run_states: usize,
    /// Distinct final configurations, summed over the runs.
    pub finals: u64,
    /// The bounds reached.
    pub bounds: Bounds,
}

impl Totals {
    /// No runs yet.
    pub fn new() -> Self {
        Totals {
            runs: 0,
            schedules: 0,
            states: 0,
            max_run_states: 0,
            finals: 0,
            bounds: Bounds::default(),
        }
    }

    /// The printed report: counts, then each bound the generator never reached.
    pub fn report(&self, name: &str) -> String {
        let unreached = self.bounds.never_reached();
        format!(
            "{name}: {} runs, {} schedules, {} states (largest run {}), {} distinct final states; \
             bounds reached: depth {}/{}, live slots {}/{}, records {}/{}, program {}/{}; \
             never reached: {}",
            self.runs,
            self.schedules,
            self.states,
            self.max_run_states,
            self.finals,
            self.bounds.max_depth,
            MAX_DEPTH,
            self.bounds.max_live,
            SLOTS_PER_DOM,
            self.bounds.max_records,
            NREC,
            self.bounds.max_program,
            crate::program::MAX_ITEMS,
            if unreached.is_empty() {
                "none".to_string()
            } else {
                unreached.join("; ")
            }
        )
    }
}

impl Default for Totals {
    fn default() -> Self {
        Self::new()
    }
}

// The visited set hashes the whole configuration. The model types do not derive `Hash`, so the
// key writes their fields.

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) struct Key(pub(crate) Config);

fn hash_slot<H: Hasher>(s: &Slot, h: &mut H) {
    let kind = match s.kind {
        Kind::Empty => 0u8,
        Kind::Memory => 1,
        Kind::Frame => 2,
        Kind::Domain(d) => 3 + d,
    };
    h.write(&[
        kind,
        s.parent,
        s.parent_gen,
        s.first_child,
        s.next_sibling,
        s.gen_,
        s.rights,
        s.mark as u8 | (s.original as u8) << 1 | (s.added_after_mark as u8) << 2,
    ]);
}

fn hash_domain<H: Hasher>(d: &Domain, h: &mut H) {
    h.write(&[
        d.being_destroyed as u8
            | (d.destroyed as u8) << 1
            | (d.freed as u8) << 2
            | (d.window as u8) << 3
            | (d.stale as u8) << 4,
        d.original,
        d.copy_slot,
    ]);
}

fn hash_link<H: Hasher>(l: &Link, h: &mut H) {
    h.write(&[l.live as u8, l.slot, l.gen_]);
}

impl Hash for Key {
    fn hash<H: Hasher>(&self, h: &mut H) {
        let c = &self.0;
        for s in &c.state.slots {
            hash_slot(s, h);
        }
        for d in &c.state.domains {
            hash_domain(d, h);
        }
        for l in c.state.records.iter().chain(&c.state.bindings) {
            hash_link(l, h);
        }
        let n = &c.state.notify;
        for w in [
            n.word,
            n.ring_prod,
            n.ring_cons,
            n.unpublished,
            n.last_record,
            n.core_prod,
        ] {
            h.write_u32(w);
        }
        h.write_u8(n.late_write as u8);
        h.write(&c.pc);
        for cs in &c.cs {
            let kind = match cs.kind {
                Kind::Empty => 0u8,
                Kind::Memory => 1,
                Kind::Frame => 2,
                Kind::Domain(d) => 3 + d,
            };
            h.write(&[cs.ph, cs.units, kind, cs.parent, cs.parent_gen]);
            h.write(&cs.held.to_le_bytes());
        }
        h.write(&c.reclaim);
        let q = &c.queue;
        for r in &q.recs {
            h.write_u32(r.bits);
            h.write_u8(r.kind as u8);
        }
        h.write(&[q.overflow as u8, q.lock]);
        h.write_u32(q.sent);
        h.write_u32(q.seen);
        for l in &c.nl {
            h.write(&[
                l.ph,
                l.active as u8,
                l.attempts,
                l.publish as u8,
                l.word_changed as u8,
                l.intent,
                l.bound,
                l.bound_gen,
            ]);
            for w in [l.bits, l.run_bits, l.old, l.idx] {
                h.write_u32(w);
            }
        }
    }
}

/// A small multiplicative hasher: the keys are already well mixed bytes and the visited set is
/// large, so SipHash's cost is not worth it.
#[derive(Default)]
pub struct Fx(u64);

impl Hasher for Fx {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0.rotate_left(5) ^ b as u64).wrapping_mul(0x517c_c1b7_2722_0a95);
        }
    }
}

#[derive(Clone, Copy)]
enum Entry {
    /// On the DFS stack; meeting it again is a cycle.
    Open,
    /// Explored: the number of complete schedules from here.
    Done(u64),
}

/// The explorer for one lock structure.
pub struct Explorer {
    opts: Opts,
    limits: Limits,
    started: Instant,
    enabled: fn(Opts, &Config, &Programs, usize) -> bool,
    collect: bool,
    /// With collecting on: the first counterexample schedule of each property of this run.
    pub found: Found,
    memo: HashMap<Key, Entry, BuildHasherDefault<Fx>>,
    path: Vec<u8>,
    nodes: u64,
    bounds: Bounds,
    /// The distinct final configurations of the last run.
    pub finals: HashSet<Config2, BuildHasherDefault<Fx>>,
}

/// The property a violation belongs to, as an index into [`Found::q`]: Q1, Q2, Q5, Q6.
pub fn property(v: Violation) -> usize {
    match v {
        Violation::Dangling => 0,
        Violation::AddedAfterMark | Violation::StillNamed => 1,
        Violation::OrphanRecord => 2,
        Violation::Q3Lost | Violation::Q3Duplicate | Violation::Q3Bound => 4,
        _ => 3,
    }
}

/// The names of [`Found::q`], in order.
pub const PROPS: [&str; 5] = ["Q1", "Q2", "Q5", "Q6", "Q3"];

/// The shortest counterexample seen for each property (a violation and the core taking each
/// step to it), when collecting.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Found {
    /// Q1, Q2, Q5, Q6 (see [`PROPS`]).
    pub q: [Option<(Violation, Vec<u8>)>; 5],
    /// Q7: a deadlock after this schedule.
    pub q7: Option<Vec<u8>>,
    /// A cycle in the state graph (a try-lock retry loop; `progress` judges it under fairness).
    pub cycle: Option<Vec<u8>>,
}

/// A final configuration, hashable (the key of [`Explorer::finals`]).
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Config2(Config);

impl Config2 {
    /// The final model state.
    pub fn state(&self) -> &State {
        &self.0.state
    }
}

impl Hash for Config2 {
    fn hash<H: Hasher>(&self, h: &mut H) {
        Key(self.0).hash(h)
    }
}

impl Explorer {
    /// An explorer for `structure` within `limits`; the deadline counts from now.
    pub fn new(opts: impl Into<Opts>, limits: Limits) -> Self {
        Explorer {
            opts: opts.into(),
            collect: false,
            found: Found::default(),
            limits,
            started: Instant::now(),
            enabled,
            memo: HashMap::default(),
            path: Vec::new(),
            nodes: 0,
            bounds: Bounds::default(),
            finals: HashSet::default(),
        }
    }

    /// Replace the rule that says which steps are enabled (Q7's test).
    pub fn with_enabled(mut self, f: fn(Opts, &Config, &Programs, usize) -> bool) -> Self {
        self.enabled = f;
        self
    }

    /// Record the first counterexample of each property and go on (pruning below it) instead of
    /// stopping at the first one.
    pub fn collecting(mut self) -> Self {
        self.collect = true;
        self
    }

    /// Explore every schedule of `progs` from `init`. Returns the number of complete schedules.
    /// On a bound, an invariant failure or a deadlock it prints the cause and returns it.
    pub fn run(&mut self, init: State, progs: &Programs) -> Result<(u64, usize), Failure> {
        self.memo.clear();
        self.found = Found::default();
        self.finals.clear();
        self.path.clear();
        let p = progs.progs[..progs.cores]
            .iter()
            .map(|p| p.len)
            .max()
            .unwrap_or(0);
        self.bounds.max_program = self.bounds.max_program.max(p);
        let r = self.dfs(Config::new(init), progs);
        match r {
            Ok(n) => Ok((n, self.memo.len())),
            Err(f) => {
                eprintln!("explorer: {f}");
                Err(f)
            }
        }
    }

    fn dfs(&mut self, cfg: Config, progs: &Programs) -> Result<u64, Failure> {
        let key = Key(cfg);
        match self.memo.get(&key) {
            Some(Entry::Done(n)) => return Ok(*n),
            Some(Entry::Open) => {
                if self.collect {
                    self.found.cycle.get_or_insert_with(|| self.path.clone());
                    return Ok(0);
                }
                return Err(Failure::Cycle(self.path.clone()));
            }
            None => {}
        }
        if self.memo.len() >= self.limits.max_states {
            return Err(Failure::StateCap(self.limits.max_states));
        }
        if self.nodes.is_multiple_of(1024) && self.started.elapsed() >= self.limits.deadline {
            return Err(Failure::Deadline);
        }
        self.nodes += 1;
        self.memo.insert(key, Entry::Open);
        self.bounds.see_state(&cfg.state);
        if let Err(v) = check_all(&cfg.state).and_then(|()| q3(&cfg, &self.opts)) {
            if !self.collect {
                return Err(Failure::Violation(v, self.path.clone()));
            }
            let slot = &mut self.found.q[property(v)];
            if slot.as_ref().is_none_or(|(_, s)| s.len() > self.path.len()) {
                *slot = Some((v, self.path.clone()));
            }
            self.memo.insert(key, Entry::Done(0));
            return Ok(0);
        }
        let mut total: u64 = 0;
        let mut any = false;
        for c in 0..progs.cores {
            if !(self.enabled)(self.opts, &cfg, progs, c) {
                continue;
            }
            let mut next = cfg;
            let info = step(self.opts, &mut next, progs, c);
            self.bounds.see_step(&info);
            if next == cfg {
                // a try-lock that found nothing to do and changed nothing
                continue;
            }
            any = true;
            self.path.push(c as u8);
            let n = self.dfs(next, progs)?;
            self.path.pop();
            total = total.saturating_add(n);
        }
        if !any {
            // Q7: an unfinished state needs an enabled step
            if !cfg.all_finished(progs) {
                if self.collect {
                    let p = &self.path;
                    if self.found.q7.as_ref().is_none_or(|s| s.len() > p.len()) {
                        self.found.q7 = Some(p.clone());
                    }
                    self.memo.insert(key, Entry::Done(0));
                    return Ok(0);
                }
                return Err(Failure::Deadlock(self.path.clone()));
            }
            self.finals.insert(Config2(cfg));
            total = 1;
        }
        self.memo.insert(key, Entry::Done(total));
        Ok(total)
    }

    /// The bounds reached by the runs so far.
    pub fn bounds(&self) -> Bounds {
        self.bounds
    }
}

/// Explore every program set of `cores` programs of up to `max_len` calls from `pool`, from each
/// of `inits`. Stops at the first failure (printing it).
pub fn explore_all(
    opts: impl Into<Opts>,
    inits: &[State],
    pool: &Pool,
    max_len: usize,
    cores: usize,
    limits: Limits,
) -> Result<Totals, Failure> {
    let mut ex = Explorer::new(opts, limits);
    let mut totals = Totals::new();
    let mut failure = None;
    for init in inits {
        let ok = for_each_set(
            pool,
            max_len,
            cores,
            &mut |progs| match ex.run(*init, progs) {
                Ok((n, states)) => {
                    totals.runs += 1;
                    totals.schedules = totals.schedules.saturating_add(n);
                    totals.states += states as u64;
                    totals.max_run_states = totals.max_run_states.max(states);
                    totals.finals += ex.finals.len() as u64;
                    true
                }
                Err(f) => {
                    failure = Some(f);
                    false
                }
            },
        );
        if !ok {
            break;
        }
    }
    totals.bounds = ex.bounds();
    match failure {
        Some(f) => Err(f),
        None => Ok(totals),
    }
}

/// A counterexample: the program set, its initial state and the core taking each step.
#[derive(Clone, Debug)]
pub struct Cx {
    /// Which initial state (index into the survey's list).
    pub init: usize,
    /// The programs.
    pub progs: Programs,
    /// The violation, for Q1, Q2, Q5 and Q6.
    pub violation: Option<Violation>,
    /// The core taking each step.
    pub sched: Vec<u8>,
}

impl fmt::Display for Cx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "init {} ", self.init)?;
        for (c, p) in self.progs.progs[..self.progs.cores].iter().enumerate() {
            write!(f, "core{c}={:?} ", &p.items[..p.len as usize])?;
        }
        if let Some(v) = self.violation {
            write!(f, "{v:?} ")?;
        }
        write!(f, "schedule {:?}", self.sched)
    }
}

/// The verdicts of one structure over a set of programs.
#[derive(Clone, Debug)]
pub struct Verdicts {
    /// The options surveyed.
    pub opts: Opts,
    /// Program sets explored.
    pub runs: u64,
    /// Complete schedules.
    pub schedules: u64,
    /// The shortest counterexample of Q1, Q2, Q5 and Q6 (see [`PROPS`]).
    pub q: [Option<Cx>; 5],
    /// Q7.
    pub q7: Option<Cx>,
    /// A cycle in the state graph.
    pub cycle: Option<Cx>,
    /// The run was cut (a verdict is not given).
    pub cut: Option<Failure>,
    /// The bounds and counts reached.
    pub bounds: Bounds,
}

impl Verdicts {
    /// The report: one line per property, held or the counterexample, then the lock counts.
    pub fn report(&self) -> String {
        let mut out = format!(
            "{:?} {:?} {:?}: {} program sets, {} schedules; locks/call {:.2} ({} locks, {} calls, {} retries)\n",
            self.opts.structure,
            self.opts.mode,
            self.opts.reclaim,
            self.runs,
            self.schedules,
            self.bounds.locks_per_call(),
            self.bounds.locks,
            self.bounds.calls,
            self.bounds.retries,
        );
        if let Some(c) = &self.cut {
            out += &format!("  {c}: no verdict\n");
            return out;
        }
        for (name, cx) in PROPS.iter().zip(&self.q) {
            match cx {
                None => out += &format!("  {name}: held\n"),
                Some(c) => out += &format!("  {name}: COUNTEREXAMPLE {c}\n"),
            }
        }
        match &self.q7 {
            None => out += "  Q7: held\n",
            Some(c) => out += &format!("  Q7: COUNTEREXAMPLE {c}\n"),
        }
        if let Some(c) = &self.cycle {
            out += &format!(
                "  cycle (a retry loop; whether it starves the revoker is judged under fairness by progress.rs): {c}\n"
            );
        }
        out
    }
}

/// Explore every program set as [`explore_all`] does, but collect the shortest counterexample of
/// each property instead of stopping at the first.
pub fn survey(
    opts: impl Into<Opts>,
    inits: &[State],
    pool: &Pool,
    max_len: usize,
    cores: usize,
    limits: Limits,
) -> Verdicts {
    let opts = opts.into();
    let mut ex = Explorer::new(opts, limits).collecting();
    let mut v = Verdicts {
        opts,
        runs: 0,
        schedules: 0,
        q: [None, None, None, None, None],
        q7: None,
        cycle: None,
        cut: None,
        bounds: Bounds::default(),
    };
    fn keep(slot: &mut Option<Cx>, cx: Cx) {
        if slot.as_ref().is_none_or(|o| o.sched.len() > cx.sched.len()) {
            *slot = Some(cx);
        }
    }
    'outer: for (k, init) in inits.iter().enumerate() {
        let ok = for_each_set(
            pool,
            max_len,
            cores,
            &mut |progs| match ex.run(*init, progs) {
                Ok((n, _)) => {
                    v.runs += 1;
                    v.schedules = v.schedules.saturating_add(n);
                    let mk = |violation, sched: &Vec<u8>| Cx {
                        init: k,
                        progs: *progs,
                        violation,
                        sched: sched.clone(),
                    };
                    for (slot, f) in v.q.iter_mut().zip(&ex.found.q) {
                        if let Some((viol, s)) = f {
                            keep(slot, mk(Some(*viol), s));
                        }
                    }
                    if let Some(s) = &ex.found.q7 {
                        keep(&mut v.q7, mk(None, s));
                    }
                    if let Some(s) = &ex.found.cycle {
                        keep(&mut v.cycle, mk(None, s));
                    }
                    true
                }
                Err(f) => {
                    v.cut = Some(f);
                    false
                }
            },
        );
        if !ok {
            break 'outer;
        }
    }
    v.bounds = ex.bounds();
    v
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{R_ALL, R_MAP, R_READ};
    use crate::program::{Call, Program};
    use crate::steps::{LockMode, Reclaim, Structure};

    fn limits() -> Limits {
        Limits::new(Duration::from_secs(60))
    }

    fn derive(src: u8, dst: u8, rights: u8) -> Call {
        Call::Derive { src, dst, rights }
    }

    #[test]
    fn one_core_gives_the_sequential_result_in_one_schedule() {
        let pool = Pool::full(1);
        let mut checked = 0;
        for init in [State::base(), State::chain(), State::fan(), State::mixed()] {
            for_each_set(&pool, 2, 1, &mut |progs| {
                let mut ex = Explorer::new(Structure::A, limits());
                let (n, _) = ex.run(init, progs).expect("no failure");
                assert_eq!(n, 1, "{progs:?}");
                assert_eq!(ex.finals.len(), 1);
                // the same calls run one after another by the steps themselves
                let mut cfg = Config::new(init);
                while !cfg.all_finished(progs) {
                    step(Structure::A, &mut cfg, progs, 0);
                }
                assert_eq!(ex.finals.iter().next().unwrap().state(), &cfg.state);
                checked += 1;
                true
            });
        }
        assert!(checked > 100);
    }

    #[test]
    fn two_derives_into_one_slot_reach_both_orders() {
        let a = derive(2, 5, R_READ);
        let b = derive(2, 5, R_MAP);
        let progs = Programs::new(&[Program::new(&[a]), Program::new(&[b])]);
        let mut ex = Explorer::new(Structure::A, limits());
        let (n, _) = ex.run(State::base(), &progs).unwrap();
        assert_eq!(n, 2, "one schedule per order");
        let rights: HashSet<u8> = ex
            .finals
            .iter()
            .map(|f| f.state().slots[5].rights)
            .collect();
        assert_eq!(rights, HashSet::from([R_READ, R_MAP]), "both orders");
    }

    #[test]
    fn a_two_core_schedule_count_is_the_interleavings() {
        // two items each: C(4,2) = 6 interleavings of independent calls
        let p = Program::new(&[Call::Map(2), Call::Unmap(0)]);
        let progs = Programs::new(&[p, p]);
        let (n, _) = Explorer::new(Structure::A, limits())
            .run(State::base(), &progs)
            .unwrap();
        assert_eq!(n, 6);
    }

    #[test]
    fn a_state_cap_cuts_the_run() {
        let p = Program::new(&[Call::Map(2), Call::Unmap(0)]);
        let progs = Programs::new(&[p, p]);
        let l = Limits {
            max_states: 3,
            ..limits()
        };
        let r = Explorer::new(Structure::A, l).run(State::base(), &progs);
        assert_eq!(r, Err(Failure::StateCap(3)));
        assert!(r.unwrap_err().is_cut());
    }

    #[test]
    fn a_deadline_cuts_the_run() {
        let p = Program::new(&[Call::Map(2)]);
        let progs = Programs::new(&[p, p]);
        let l = Limits {
            deadline: Duration::ZERO,
            ..limits()
        };
        let r = Explorer::new(Structure::A, l).run(State::base(), &progs);
        assert_eq!(r, Err(Failure::Deadline));
    }

    #[test]
    fn the_cap_follows_the_state_size() {
        assert!(state_cap() <= SPEC_STATE_CAP);
        assert!(state_cap() * entry_bytes() <= MEMORY_BUDGET);
        assert!(state_cap() > 1_000_000);
    }

    #[test]
    fn q7_no_enabled_step_in_an_unfinished_state_is_reported() {
        let p = Program::new(&[Call::Map(2)]);
        let progs = Programs::new(&[p, p]);
        let r = Explorer::new(Structure::A, limits())
            .with_enabled(|_, _, _, _| false)
            .run(State::base(), &progs);
        assert_eq!(r, Err(Failure::Deadlock(vec![])));
    }

    #[test]
    fn an_invariant_failure_prints_its_schedule() {
        // a state that already breaks Q6 is rejected at the first state, with an empty schedule
        let mut s = State::base();
        s.slots[2].parent_gen = 9;
        let p = Program::new(&[Call::Map(2)]);
        let r = Explorer::new(Structure::A, limits()).run(s, &Programs::new(&[p]));
        assert_eq!(
            r,
            Err(Failure::Violation(Violation::StaleGeneration, vec![]))
        );
    }

    #[test]
    fn a_small_program_set_on_two_cores_reports_its_count_and_bounds() {
        let pool = Pool::new(&[
            derive(2, 9, R_ALL),
            Call::Delete(2),
            Call::Revoke { x: 2, budget: 1 },
            Call::Map(2),
        ]);
        let inits = [State::base(), State::chain(), State::fan(), State::mixed()];
        let t = explore_all(Structure::A, &inits, &pool, 2, 2, limits()).unwrap();
        println!("{}", t.report("A, two cores, 4 calls, up to 2 items"));
        assert_eq!(t.runs, 4 * 20 * 20);
        assert!(t.schedules > t.runs);
        assert!(t.bounds.not_finished, "a revoke ran out of budget");
        assert_eq!(t.bounds.max_depth, MAX_DEPTH);
        assert!(t.bounds.never_reached().contains(&"a program of 3 items"));
    }

    /// The small program set of the report: six calls, programs of up to two, two cores, from
    /// the mixed and the chain initial state. (The full pool and length 3 are the full run's.)
    fn small_pool() -> Pool {
        Pool::new(&[
            derive(6, 5, R_ALL),
            derive(3, 7, R_ALL),
            Call::Delete(3),
            Call::Revoke { x: 2, budget: 1 },
            Call::Destroy { d: 1, via: NIL },
            Call::Map(6),
        ])
    }

    fn all_opts() -> Vec<Opts> {
        let mut v = Vec::new();
        for st in [Structure::A, Structure::B1, Structure::B2, Structure::B3] {
            for mode in [LockMode::Blocking, LockMode::Try] {
                if st == Structure::A && mode == LockMode::Try {
                    continue;
                }
                for r in [Reclaim::Immediate, Reclaim::Quiescent] {
                    v.push(Opts::new(st, r).with_mode(mode));
                }
            }
        }
        v
    }

    #[test]
    fn the_small_report_lists_each_property_per_structure_and_reclamation() {
        let inits = [State::mixed(), State::chain()];
        let pool = small_pool();
        for o in all_opts() {
            let v = survey(o, &inits, &pool, 2, 2, limits());
            println!("{}", v.report());
            assert!(v.cut.is_none(), "{o:?}");
            assert_eq!(v.runs, 2 * 42 * 42);
            assert!(v.q7.is_none(), "no deadlock in this set: {o:?}");
            let expect_q6 = o.structure == Structure::B1;
            assert_eq!(v.q[3].is_some(), expect_q6, "{o:?}");
            assert!(v.q[..3].iter().all(Option::is_none), "{o:?}");
            if o.mode == LockMode::Blocking {
                assert!(v.cycle.is_none(), "{o:?}");
            }
            assert!(v.bounds.locks_per_call() >= 1.0);
        }
    }

    #[test]
    fn nil_is_not_a_slot() {
        assert_eq!(NIL, 255);
    }
}
