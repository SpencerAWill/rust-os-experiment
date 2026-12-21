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
use crate::program::{Pool, Programs, for_each_set};
use crate::steps::{Config, StepInfo, Structure, enabled, step};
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
    /// The state graph has a cycle (progress is checked by a later step; here it is a defect).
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
struct Key(Config);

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
            | (d.window as u8) << 3,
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
        h.write(&c.pc);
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
    structure: Structure,
    limits: Limits,
    started: Instant,
    enabled: fn(Structure, &Config, &Programs, usize) -> bool,
    memo: HashMap<Key, Entry, BuildHasherDefault<Fx>>,
    path: Vec<u8>,
    nodes: u64,
    bounds: Bounds,
    /// The distinct final configurations of the last run.
    pub finals: HashSet<Config2, BuildHasherDefault<Fx>>,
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
    pub fn new(structure: Structure, limits: Limits) -> Self {
        Explorer {
            structure,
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
    pub fn with_enabled(mut self, f: fn(Structure, &Config, &Programs, usize) -> bool) -> Self {
        self.enabled = f;
        self
    }

    /// Explore every schedule of `progs` from `init`. Returns the number of complete schedules.
    /// On a bound, an invariant failure or a deadlock it prints the cause and returns it.
    pub fn run(&mut self, init: State, progs: &Programs) -> Result<(u64, usize), Failure> {
        self.memo.clear();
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
            Some(Entry::Open) => return Err(Failure::Cycle(self.path.clone())),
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
        check_all(&cfg.state).map_err(|v| Failure::Violation(v, self.path.clone()))?;
        let mut total: u64 = 0;
        let mut any = false;
        for c in 0..progs.cores {
            if !(self.enabled)(self.structure, &cfg, progs, c) {
                continue;
            }
            any = true;
            let mut next = cfg;
            let info = step(self.structure, &mut next, progs, c);
            self.bounds.see_step(&info);
            self.path.push(c as u8);
            let n = self.dfs(next, progs)?;
            self.path.pop();
            total = total.saturating_add(n);
        }
        if !any {
            // Q7: an unfinished state needs an enabled step
            if !cfg.all_finished(progs) {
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
    structure: Structure,
    inits: &[State],
    pool: &Pool,
    max_len: usize,
    cores: usize,
    limits: Limits,
) -> Result<Totals, Failure> {
    let mut ex = Explorer::new(structure, limits);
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{R_ALL, R_MAP, R_READ};
    use crate::program::{Call, Program};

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

    #[test]
    fn nil_is_not_a_slot() {
        assert_eq!(NIL, 255);
    }
}
