//! The full runs (spec §4.4, R1, R3): ignored tests that survey every program set of the call
//! pool, per row of the verdict matrix. Run them one row at a time with the environment
//! variables in the README; none runs under a plain `cargo test`.

use crate::explore::{
    Bounds, Cx, Explorer, Failure, Limits, MEMORY_BUDGET, PROPS, SPEC_STATE_CAP, Verdicts,
    entry_bytes, survey,
};
use crate::model::State;
use crate::notify::NotifyOpts;
use crate::program::{Call, Pool, Program, Programs, for_each_set};
use crate::progress::{
    Fairness, Verdict, bound, build, derive_stream, descendants, endless_stream, judge, summary,
};
use crate::steps::{LockMode, Opts, Reclaim, Structure};
use std::prelude::rust_2024::*;
use std::time::{Duration, Instant};
use std::{env, format, println, vec};

/// The default wall-clock deadline of one row, in seconds.
const DEFAULT_DEADLINE_SECS: u64 = 600;

/// One row of the verdict matrix.
pub type Row = (Structure, Reclaim, LockMode);

/// The row's name as `INTERLEAVINGS_ROW` spells it, for example `B2,quiescent,try`.
pub fn row_name(r: &Row) -> String {
    format!("{:?},{:?},{:?}", r.0, r.1, r.2).to_lowercase()
}

/// What the environment asks of a full run.
#[derive(Clone, Debug)]
pub struct Run {
    /// Wall-clock deadline of one row (`INTERLEAVINGS_DEADLINE_SECS`, default 600).
    pub deadline: Duration,
    /// State cap of one program set's visited set (`INTERLEAVINGS_STATE_CAP`; the default fits
    /// half of [`MEMORY_BUDGET`], and at most the spec's 20 million).
    pub cap: usize,
    /// The one row to run (`INTERLEAVINGS_ROW`, such as `A,quiescent,blocking`), or all.
    pub row: Option<String>,
    /// The program length (`INTERLEAVINGS_LEN`), or the spec's 3.
    pub len: Option<usize>,
    /// One (B, N, ring) combination (`INTERLEAVINGS_PARAMS`, such as `1,1,2`), or all eight.
    pub params: Option<(u8, u8, u8)>,
    /// The commit (`INTERLEAVINGS_COMMIT`), `unset` if absent.
    pub commit: String,
}

impl Run {
    /// Read the settings through `get` (the process environment, or a test's map).
    pub fn parse(get: &dyn Fn(&str) -> Option<String>) -> Self {
        let num = |k: &str| get(k).and_then(|v| v.trim().parse::<u64>().ok());
        let default_cap = (MEMORY_BUDGET / 2 / entry_bytes()).min(SPEC_STATE_CAP);
        let params = get("INTERLEAVINGS_PARAMS").and_then(|v| {
            let p: Vec<u8> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
            (p.len() == 3).then(|| (p[0], p[1], p[2]))
        });
        Run {
            deadline: Duration::from_secs(
                num("INTERLEAVINGS_DEADLINE_SECS").unwrap_or(DEFAULT_DEADLINE_SECS),
            ),
            cap: num("INTERLEAVINGS_STATE_CAP")
                .map_or(default_cap, |c| (c as usize).min(SPEC_STATE_CAP)),
            row: get("INTERLEAVINGS_ROW").filter(|r| !r.trim().is_empty() && r != "all"),
            len: num("INTERLEAVINGS_LEN").map(|l| l as usize),
            params,
            commit: get("INTERLEAVINGS_COMMIT").unwrap_or_else(|| "unset".to_string()),
        }
    }

    /// From the process environment.
    pub fn from_env() -> Self {
        Run::parse(&|k| env::var(k).ok())
    }

    /// The rows to run: structure A has no try mode; the selected row alone if one is named.
    pub fn rows(&self) -> Vec<Row> {
        let mut v = Vec::new();
        for st in [Structure::A, Structure::B1, Structure::B2, Structure::B3] {
            for r in [Reclaim::Quiescent, Reclaim::Immediate] {
                for m in [LockMode::Blocking, LockMode::Try] {
                    if st == Structure::A && m == LockMode::Try {
                        continue;
                    }
                    let row = (st, r, m);
                    if self
                        .row
                        .as_ref()
                        .is_none_or(|w| w.trim().to_lowercase() == row_name(&row))
                    {
                        v.push(row);
                    }
                }
            }
        }
        assert!(
            !v.is_empty(),
            "INTERLEAVINGS_ROW names no row (such as A,quiescent,blocking)"
        );
        v
    }

    /// The (B, N, ring) combinations of §4.4 (three cores: B only, the pool has no notify calls).
    pub fn combos(&self, cores: usize) -> Vec<(u8, u8, u8)> {
        match self.params {
            Some(p) => vec![p],
            None => {
                let mut v = Vec::new();
                for b in [1, 2] {
                    if cores > 2 {
                        // the three-core pool has no notify calls: N and the ring change nothing
                        v.push((b, 2, 2));
                        continue;
                    }
                    for n in [1, 2] {
                        for ring in [1, 2] {
                            v.push((b, n, ring));
                        }
                    }
                }
                v
            }
        }
    }

    /// The header printed first: the commit, the parameters, the limits in force.
    pub fn header(&self, what: &str, cores: usize, len: usize, pool: &Pool) -> String {
        let per_core: u64 = (1..=len as u32).map(|l| (pool.n as u64).pow(l)).sum();
        let combos = self.combos(cores);
        format!(
            "=== {what} ===\ncommit {}\ncores {cores}; program length up to {len}; pool {} calls; \
             B in {{1, 2}}, N in {{1, 2}}, ring in {{1, 2}} ({} combination(s) run: {:?}); \
             initial states chain, fan, mixed\nprogram sets per combination and initial state: {}\n\
             state cap {} per program set; deadline {} s per row (and again for its Q4 part); row {}\n",
            self.commit,
            pool.n,
            combos.len(),
            combos,
            per_core.pow(cores as u32),
            self.cap,
            self.deadline.as_secs(),
            self.row.as_deref().unwrap_or("all"),
        )
    }
}

fn inits() -> [State; 3] {
    [State::chain(), State::fan(), State::mixed()]
}

fn opts(row: &Row, n: u8, ring: u8) -> Opts {
    Opts::new(row.0, row.1)
        .with_mode(row.2)
        .with_notify(NotifyOpts::new(n, ring))
}

/// The verdict of one property over a row's combinations.
#[derive(Default)]
struct Cell {
    cx: Option<Cx>,
    cut: bool,
}

impl Cell {
    fn show(&self) -> String {
        match (&self.cx, self.cut) {
            (Some(c), _) => format!("COUNTEREXAMPLE {c}"),
            (None, true) => "CUT (no verdict)".to_string(),
            (None, false) => "held".to_string(),
        }
    }
}

fn shortest(slot: &mut Cell, cx: &Option<Cx>) {
    if let Some(c) = cx
        && slot
            .cx
            .as_ref()
            .is_none_or(|o| o.sched.len() > c.sched.len())
    {
        slot.cx = Some(c.clone());
    }
}

/// Survey one row on `cores` cores over every (B, N, ring) combination, print each combination's
/// report, then the row of the matrix for `props` (indexes into [`PROPS`], 4 is Q3; `q7` adds Q7).
fn survey_row(
    run: &Run,
    row: &Row,
    cores: usize,
    len: usize,
    props: &[usize],
    q7: bool,
    started: Instant,
) -> Bounds {
    let mut cells: Vec<Cell> = (0..5).map(|_| Cell::default()).collect();
    let mut dead = Cell::default();
    let mut bounds = Bounds::default();
    for (b, n, ring) in run.combos(cores) {
        let pool = if cores == 2 {
            Pool::run(b)
        } else {
            Pool::full(b)
        };
        let left = run.deadline.saturating_sub(started.elapsed());
        println!(
            "--- row {} B={b} N={n} ring={ring}, {} s left",
            row_name(row),
            left.as_secs()
        );
        let limits = Limits {
            max_states: run.cap,
            deadline: left,
        };
        let v: Verdicts = if left.is_zero() {
            let mut v = survey(opts(row, n, ring), &[], &pool, len, cores, limits);
            v.cut = Some(Failure::Deadline);
            v
        } else {
            survey(opts(row, n, ring), &inits(), &pool, len, cores, limits)
        };
        print!("{}", v.report());
        let cut = v.cut.is_some();
        if cut {
            println!(
                "CUT: {} program sets finished before it; a cut run is never a verdict",
                v.runs
            );
            for (name, cx) in PROPS.iter().zip(&v.q) {
                if let Some(c) = cx {
                    println!("  {name}: COUNTEREXAMPLE found before the cut: {c}");
                }
            }
        }
        for (cell, cx) in cells.iter_mut().zip(&v.q) {
            shortest(cell, cx);
            cell.cut |= cut;
        }
        shortest(&mut dead, &v.q7);
        dead.cut |= cut;
        bounds.merge(&v.bounds);
    }
    print!("MATRIX {} ({cores} cores):", row_name(row));
    for &p in props {
        print!(" {} {};", PROPS[p], cells[p].show());
    }
    if q7 {
        print!(" Q7 {};", dead.show());
    }
    println!();
    bounds
}

/// Q4 (and Q3's delivery) on a row: the finite derive stream of K = ceil(D/B)+2 derives and the
/// endless one, B in {1, 2}, from each initial state; both fairness readings from one graph.
/// With two cores the stream is one core's program, with three it is two cores'.
fn q4_row(run: &Run, row: &Row, cores: usize, started: Instant) {
    let o = opts(row, 2, 2);
    let mut total = [Verdict::default(), Verdict::default()];
    let mut endless = [Verdict::default(), Verdict::default()];
    let mut q3 = [Verdict::default(), Verdict::default()];
    let mut cut: Option<Failure> = None;
    let fair = [Fairness::Eventually, Fairness::Weak];
    let limits = || Limits {
        max_states: run.cap,
        deadline: run.deadline.saturating_sub(started.elapsed()),
    };
    let mut go = |progs: &Programs, init: State, looped: u8, into: &mut [Verdict; 2]| {
        if cut.is_some() {
            return;
        }
        match build(o, init, progs, looped, limits()) {
            Ok(b) => {
                for (v, f) in into.iter_mut().zip(fair) {
                    v.merge(&judge(&b, f));
                }
            }
            Err(f) => cut = Some(f),
        }
    };
    for init in inits() {
        for b in [1u8, 2] {
            let k = bound(descendants(&init, 2), b) as usize + 2;
            let mut p = vec![Program::new(&[Call::Revoke { x: 2, budget: b }])];
            p.extend(derive_stream(2, k).into_iter().take(cores - 1));
            go(&Programs::new(&p), init, 0, &mut total);
            let mut p = vec![Program::new(&[Call::Revoke { x: 2, budget: b }])];
            p.push(endless_stream(2, 5));
            let mut looped = 0b10;
            if cores == 3 {
                p.push(endless_stream(2, 9));
                looped = 0b110;
            }
            go(&Programs::new(&p), init, looped, &mut endless);
        }
    }
    if cores == 2 {
        let sets = [
            Programs::new(&[
                Program::new(&[Call::Notify { bits: 1 }, Call::Notify { bits: 2 }]),
                Program::new(&[Call::Consume, Call::GuestSwap]),
            ]),
            Programs::new(&[
                Program::new(&[Call::Notify { bits: 1 }, Call::Notify { bits: 2 }]),
                Program::new(&[Call::GuestOr { bits: 4 }]),
            ]),
        ];
        for (progs, looped) in sets.iter().flat_map(|p| [(p, 0u8), (p, 0b10)]) {
            go(progs, State::base(), looped, &mut q3);
        }
    }
    for (i, f) in fair.iter().enumerate() {
        if let Some(c) = &cut {
            println!("Q4 {f:?} fairness: {c}: no verdict (a cut run is never a verdict)");
            continue;
        }
        let held = total[i].q4_holds() && endless[i].q4_holds();
        println!(
            "MATRIX {} ({cores} cores): Q4 under {f:?} fairness {}\n  finite stream: {}\n  endless stream: {}",
            row_name(row),
            if held { "held" } else { "VIOLATED" },
            summary(&total[i]),
            summary(&endless[i]),
        );
        if cores == 2 {
            println!("  Q3 delivery (cycle search): {}", summary(&q3[i]));
        }
    }
}

fn never_reached(bounds: &Bounds) {
    let miss = bounds.never_reached();
    if miss.is_empty() {
        println!("bounds never reached: none");
    } else {
        println!("bounds never reached (spikes-8): {}", miss.join("; "));
    }
}

/// The whole run for `cores` cores.
fn full_run(cores: usize, props: &[usize], q7: bool) {
    let run = Run::from_env();
    let len = run.len.unwrap_or(3);
    let pool = if cores == 2 {
        Pool::run(1)
    } else {
        Pool::full(1)
    };
    print!(
        "{}",
        run.header(&std::format!("full run, {cores} cores"), cores, len, &pool)
    );
    for row in run.rows() {
        let started = Instant::now();
        let bounds = survey_row(&run, &row, cores, len, props, q7, started);
        q4_row(&run, &row, cores, Instant::now());
        never_reached(&bounds);
        println!(
            "row {} took {} s",
            row_name(&row),
            started.elapsed().as_secs()
        );
    }
}

/// Two cores, Q1 to Q7 (Q4 by [`q4_row`]; the indexes are into [`PROPS`]).
#[test]
#[ignore = "a full run: see the README for the environment variables and the watchdog"]
fn full_two_cores() {
    full_run(2, &[0, 1, 4, 2, 3], true);
}

/// Three cores, Q1, Q2 and Q4 only; the pool leaves out the notify side, which no table call
/// touches.
#[test]
#[ignore = "a full run: see the README for the environment variables and the watchdog"]
fn full_three_cores() {
    full_run(3, &[0, 1], false);
}

/// Sample the cost of a row without running it: every stride-th program set of the run's pool,
/// from the three initial states, extrapolated to the whole row at lengths 2 and 3.
#[test]
#[ignore = "a sampling run: see the README"]
fn sample_cost() {
    let run = Run::from_env();
    let cores: usize = env::var("INTERLEAVINGS_CORES")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2);
    let row = run.rows()[0];
    let pool = if cores == 2 {
        Pool::run(1)
    } else {
        Pool::full(1)
    };
    for len in [2usize, 3] {
        let per_core: u64 = (1..=len as u32).map(|l| (pool.n as u64).pow(l)).sum();
        let total = per_core.pow(cores as u32);
        if total > 4_000_000_000 {
            println!("len {len}: {total} program sets (too many to enumerate for a sample)");
            continue;
        }
        let want = 400u64;
        let stride = (total / want).max(1) | 1;
        let mut i = 0u64;
        let (mut runs, mut states, mut worst) = (0u64, 0u64, 0usize);
        let t = Instant::now();
        let mut cut = false;
        for_each_set(&pool, len, cores, &mut |progs| {
            i += 1;
            if !i.is_multiple_of(stride) {
                return true;
            }
            for init in inits() {
                let mut ex = Explorer::new(
                    opts(&row, 2, 2),
                    Limits {
                        max_states: run.cap,
                        deadline: run.deadline.saturating_sub(t.elapsed()),
                    },
                )
                .collecting();
                match ex.run(init, progs) {
                    Ok((_, n)) => {
                        runs += 1;
                        states += n as u64;
                        worst = worst.max(n);
                    }
                    Err(_) => {
                        cut = true;
                        return false;
                    }
                }
            }
            true
        });
        let secs = t.elapsed().as_secs_f64();
        let sets = total * 3;
        println!(
            "len {len}, {cores} cores, row {}, N=2 ring=2 B=1: {total} program sets x 3 initial states = {sets} runs; \
             sampled {runs} runs in {secs:.1} s{}: {:.0} states/run mean (largest {worst}), {:.0} states/s, {:.2} ms/run; \
             one combination of the whole row: about {:.2e} states, {:.1} hours",
            row_name(&row),
            if cut { " (CUT)" } else { "" },
            states as f64 / runs.max(1) as f64,
            states as f64 / secs,
            secs * 1000.0 / runs.max(1) as f64,
            states as f64 / runs.max(1) as f64 * sets as f64,
            secs / runs.max(1) as f64 * sets as f64 / 3600.0,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::program::{Call, Pool};

    fn env(pairs: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| {
            pairs
                .iter()
                .find(|(n, _)| *n == k)
                .map(|(_, v)| (*v).to_string())
        }
    }

    #[test]
    fn the_run_pool_has_the_notify_and_consume_calls() {
        let p = Pool::run(1);
        let calls = &p.calls[..p.n];
        assert!(calls.iter().any(|c| matches!(c, Call::Notify { .. })));
        assert!(calls.contains(&Call::Consume));
        assert!(calls.contains(&Call::GuestSwap));
        assert!(calls.contains(&Call::GuestStoreCons));
        assert!(calls.iter().any(|c| matches!(c, Call::GuestOr { .. })));
        assert!(
            calls
                .iter()
                .any(|c| matches!(c, Call::Revoke { budget: 1, .. }))
        );
        assert!(!calls.iter().any(|c| matches!(c, Call::Peek(_))));
        assert!(p.n > Pool::full(1).n);
    }

    #[test]
    fn the_defaults_are_a_ten_minute_row_and_a_cap_under_the_budget() {
        let r = Run::parse(&env(&[]));
        assert_eq!(r.deadline.as_secs(), 600);
        assert!(r.cap * crate::explore::entry_bytes() < crate::explore::MEMORY_BUDGET);
        assert!(r.row.is_none() && r.commit == "unset");
    }

    #[test]
    fn the_environment_sets_the_deadline_cap_row_and_commit() {
        let r = Run::parse(&env(&[
            ("INTERLEAVINGS_DEADLINE_SECS", "20"),
            ("INTERLEAVINGS_STATE_CAP", "1000"),
            ("INTERLEAVINGS_ROW", "B2,Quiescent,Try"),
            ("INTERLEAVINGS_COMMIT", "abc123"),
        ]));
        assert_eq!(r.deadline.as_secs(), 20);
        assert_eq!(r.cap, 1000);
        assert_eq!(r.commit, "abc123");
        let rows = r.rows();
        assert_eq!(rows.len(), 1);
        assert_eq!(row_name(&rows[0]), "b2,quiescent,try");
    }

    #[test]
    fn without_a_row_every_row_runs() {
        // A has no try mode: A x 2 reclamations, B1..B3 x 2 x 2
        assert_eq!(Run::parse(&env(&[])).rows().len(), 2 + 12);
    }

    #[test]
    fn the_header_names_the_parameters_and_the_limits() {
        let r = Run::parse(&env(&[("INTERLEAVINGS_COMMIT", "abc123")]));
        let h = r.header("two cores", 2, 3, &Pool::run(1));
        for want in [
            "commit abc123",
            "cores 2",
            "program length up to 3",
            "B in {1, 2}",
            "N in {1, 2}",
            "ring in {1, 2}",
            "initial states chain, fan, mixed",
            "pool 18 calls",
            "state cap",
            "deadline 600 s",
        ] {
            assert!(h.contains(want), "{want:?} missing from {h}");
        }
        assert!(
            Run::parse(&env(&[]))
                .header("x", 2, 3, &Pool::run(1))
                .contains("commit unset")
        );
    }
}
