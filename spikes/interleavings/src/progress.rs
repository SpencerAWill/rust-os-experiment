//! Progress by cycle search (spec §4.2, R1): Q4's two clauses and Q3's delivery are judged on
//! the state graph, under weak fairness. Test-only: it uses `std`.

use crate::explore::{Failure, Fx, Key, Limits};
use crate::model::{NIL, NSLOTS, R_ALL, State};
use crate::notify::is_notify_call;
use crate::program::{Call, MAX_CORES, Program, Programs};
use crate::steps::{Config, Opts, enabled, step};
use std::collections::HashMap;
use std::fmt;
use std::hash::BuildHasherDefault;
use std::prelude::rust_2024::*;
use std::{format, vec};

/// What a core was doing when it took an edge's step.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Class {
    /// A step of a revoke call.
    Revoke,
    /// A step of the notify protocol or the guest.
    Notify,
    /// Any other call.
    Other,
}

/// One state of the graph.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Node {
    /// The cores (a bit each) with an enabled step here.
    pub enabled: u8,
    /// The cores whose program is at an unfinished revoke call.
    pub pend_revoke: u8,
    /// The cores whose program is at an unfinished notify-protocol call.
    pub pend_notify: u8,
}

/// One step: a core takes it from one state to another (possibly the same).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Edge {
    /// The state before.
    pub from: u32,
    /// The state after.
    pub to: u32,
    /// The core that took the step.
    pub core: u8,
    /// What the step belongs to.
    pub class: Class,
    /// A try-lock step that found a lock held (a step without progress).
    pub retry: bool,
}

/// The visited-state graph.
#[derive(Clone, Debug, Default)]
pub struct Graph {
    /// The states.
    pub nodes: Vec<Node>,
    /// The steps.
    pub edges: Vec<Edge>,
}

/// A strongly connected component that holds a cycle, and what is true of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Scc {
    /// The state numbers (ascending).
    pub nodes: Vec<u32>,
    /// The cores that take a step inside the component.
    pub stepping: u8,
    /// The cores enabled in every state of the component.
    pub enabled_all: u8,
    /// The cores enabled in some state of the component.
    pub enabled_any: u8,
    /// The cores at an unfinished revoke in every state of the component.
    pub pend_revoke: u8,
    /// The cores at an unfinished notify-protocol call in every state of the component.
    pub pend_notify: u8,
    /// A revoke step inside is a try-lock retry.
    pub revoke_retry: bool,
}

/// The fairness a run is held to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Fairness {
    /// Textbook weak fairness: a core enabled in every state of the run steps in it.
    Weak,
    /// Spec §4.2's wording, "every core with an enabled step eventually takes one": a core
    /// enabled in some state that the run keeps returning to steps in it (what a fair queue
    /// lock gives; textbook strong fairness).
    Eventually,
}

impl Scc {
    /// Whether a run that stays in the component can be fair under `f`.
    pub fn fair(&self, f: Fairness) -> bool {
        let must = match f {
            Fairness::Weak => self.enabled_all,
            Fairness::Eventually => self.enabled_any,
        };
        must & !self.stepping == 0
    }
}

/// Every component of `g` that holds a cycle (more than one state, or a step from a state to
/// itself), by Tarjan's algorithm without recursion.
pub fn cycles(g: &Graph) -> Vec<Scc> {
    let n = g.nodes.len();
    let mut out_edges: Vec<Vec<usize>> = vec![Vec::new(); n];
    for (i, e) in g.edges.iter().enumerate() {
        out_edges[e.from as usize].push(i);
    }
    const UNSEEN: u32 = u32::MAX;
    let mut index = vec![UNSEEN; n];
    let mut low = vec![0u32; n];
    let mut on_stack = vec![false; n];
    let mut comp = vec![UNSEEN; n];
    let mut stack: Vec<u32> = Vec::new();
    let mut next_index = 0u32;
    let mut ncomp = 0u32;
    for root in 0..n {
        if index[root] != UNSEEN {
            continue;
        }
        // (node, next edge to look at)
        let mut work: Vec<(usize, usize)> = vec![(root, 0)];
        index[root] = next_index;
        low[root] = next_index;
        next_index += 1;
        stack.push(root as u32);
        on_stack[root] = true;
        while let Some(&mut (v, ref mut k)) = work.last_mut() {
            if *k < out_edges[v].len() {
                let w = g.edges[out_edges[v][*k]].to as usize;
                *k += 1;
                if index[w] == UNSEEN {
                    index[w] = next_index;
                    low[w] = next_index;
                    next_index += 1;
                    stack.push(w as u32);
                    on_stack[w] = true;
                    work.push((w, 0));
                } else if on_stack[w] {
                    low[v] = low[v].min(index[w]);
                }
            } else {
                work.pop();
                if let Some(&(p, _)) = work.last() {
                    low[p] = low[p].min(low[v]);
                }
                if low[v] == index[v] {
                    while let Some(w) = stack.pop() {
                        on_stack[w as usize] = false;
                        comp[w as usize] = ncomp;
                        if w as usize == v {
                            break;
                        }
                    }
                    ncomp += 1;
                }
            }
        }
    }
    let mut members: Vec<Vec<u32>> = vec![Vec::new(); ncomp as usize];
    for (v, &c) in comp.iter().enumerate() {
        members[c as usize].push(v as u32);
    }
    let mut out = Vec::new();
    for (c, nodes) in members.into_iter().enumerate() {
        let mut stepping = 0u8;
        let mut revoke_retry = false;
        let mut any_edge = false;
        for &v in &nodes {
            for &ei in &out_edges[v as usize] {
                let e = &g.edges[ei];
                if comp[e.to as usize] == c as u32 {
                    any_edge = true;
                    stepping |= 1 << e.core;
                    revoke_retry |= e.retry && e.class == Class::Revoke;
                }
            }
        }
        if !any_edge {
            continue;
        }
        let all = |f: fn(&Node) -> u8| nodes.iter().fold(0xff, |m, &v| m & f(&g.nodes[v as usize]));
        let enabled_any = nodes
            .iter()
            .fold(0, |m, &v| m | g.nodes[v as usize].enabled);
        out.push(Scc {
            enabled_all: all(|n| n.enabled),
            enabled_any,
            stepping,
            pend_revoke: all(|n| n.pend_revoke),
            pend_notify: all(|n| n.pend_notify),
            revoke_retry,
            nodes,
        });
    }
    out
}

/// The counters Q4's first clause needs, per core: not part of the model state, part of a node
/// of the search.
#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
struct Aux {
    /// Descendants of the revoked slot at the first mark of the call ([`NIL`]: none yet).
    d: [u8; MAX_CORES],
    /// Revoke iterations so far that deleted a descendant.
    iters: [u8; MAX_CORES],
    /// The current iteration has deleted a descendant.
    del: [bool; MAX_CORES],
}

impl Aux {
    fn new() -> Self {
        Aux {
            d: [NIL; MAX_CORES],
            iters: [0; MAX_CORES],
            del: [false; MAX_CORES],
        }
    }
}

/// Live descendants of slot `x` (by the child lists).
pub(crate) fn descendants(s: &State, x: usize) -> u8 {
    let mut n = 0u8;
    let mut stack = vec![x];
    let mut seen = 0;
    while let Some(i) = stack.pop() {
        for c in s.children(i) {
            if c != NIL && seen < 4 * NSLOTS {
                seen += 1;
                n += 1;
                stack.push(c as usize);
            }
        }
    }
    n
}

/// The bound of Q4's first clause: the steps that delete a descendant, at most ceil(D/B).
pub fn bound(d: u8, budget: u8) -> u8 {
    d.div_ceil(budget.max(1))
}

/// The derive stream of spec §4.2: `k` = ceil(D/B) + 2 derives, in programs for up to two
/// cores of up to three calls each (derive, delete, derive), into distinct empty slots of the
/// owner's table (slot 5) and of the child's (slot 9, through the window). At most four derives
/// fit; the number actually given is `min(k, 4)`.
pub fn derive_stream(src: u8, k: usize) -> Vec<Program> {
    let d = |dst| Call::Derive {
        src,
        dst,
        rights: R_ALL,
    };
    let mut out = Vec::new();
    for (dst, take) in [(5, k.min(2)), (9, k.saturating_sub(2).min(2))] {
        match take {
            1 => out.push(Program::new(&[d(dst)])),
            2 => out.push(Program::new(&[d(dst), Call::Delete(dst), d(dst)])),
            _ => {}
        }
    }
    out
}

/// A derive stream that never ends: derive, then delete, over and over.
pub fn endless_stream(src: u8, dst: u8) -> Program {
    Program::new(&[
        Call::Derive {
            src,
            dst,
            rights: R_ALL,
        },
        Call::Delete(dst),
    ])
}

/// A counterexample: the cores taking each step to a state of the cycle, and the cores that
/// step inside it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pcx {
    /// The core taking each step.
    pub sched: Vec<u8>,
    /// The cores that take a step in the cycle (a bit each).
    pub cycle_cores: u8,
}

impl fmt::Display for Pcx {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "schedule {:?} then a cycle of cores {:#05b}",
            self.sched, self.cycle_cores
        )
    }
}

/// How Q4's second clause failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Starved {
    /// A fair cycle in which the revoker's steps are try-lock retries.
    Retry(Pcx),
    /// A fair cycle in which the revoker never steps because a lock it waits for is
    /// held again and again (weak fairness does not help a core that is not enabled throughout).
    Blocked(Pcx),
}

/// The progress verdict for one program set.
#[derive(Clone, Debug, Default)]
pub struct Verdict {
    /// States and steps of the graph.
    pub states: usize,
    /// Steps of the graph.
    pub edges: usize,
    /// Q4 clause 1: a revoke iteration count above ceil(D/B), or a fair cycle in which the
    /// revoker re-issues without end. The schedule reaches the first such state.
    pub q4_count: Option<Pcx>,
    /// Q4 clause 1: a fair cycle of revoke steps without a retry.
    pub q4_loop: Option<Pcx>,
    /// Q4 clause 2.
    pub q4_starved: Option<Starved>,
    /// Q3's delivery: a fair cycle with the notify or consume pending.
    pub q3: Option<Pcx>,
    /// Fair cycles of other cores only.
    pub other_cycles: usize,
    /// Cycles that no weakly fair run can stay in (a core enabled throughout never steps).
    pub unfair_cycles: usize,
    /// The most revoke iterations that deleted a descendant, and the bound of that call.
    pub worst: (u8, u8),
}

impl Verdict {
    /// Whether both clauses of Q4 hold.
    pub fn q4_holds(&self) -> bool {
        self.q4_count.is_none() && self.q4_loop.is_none() && self.q4_starved.is_none()
    }

    /// Fold in a verdict of another program set, keeping the first counterexample of each.
    pub fn merge(&mut self, o: &Verdict) {
        self.states += o.states;
        self.edges += o.edges;
        if self.q4_count.is_none() {
            self.q4_count.clone_from(&o.q4_count);
        }
        if self.q4_loop.is_none() {
            self.q4_loop.clone_from(&o.q4_loop);
        }
        if self.q4_starved.is_none() {
            self.q4_starved.clone_from(&o.q4_starved);
        }
        if self.q3.is_none() {
            self.q3.clone_from(&o.q3);
        }
        self.other_cycles += o.other_cycles;
        self.unfair_cycles += o.unfair_cycles;
        if o.worst.0 > self.worst.0 {
            self.worst = o.worst;
        }
    }
}

/// The graph of one run, with the way to each state.
pub struct Built {
    /// The graph.
    pub graph: Graph,
    parent: Vec<(u32, u8)>,
    count_at: Option<(u32, u8)>,
    worst: (u8, u8),
}

impl Built {
    fn path_to(&self, mut v: u32) -> Vec<u8> {
        let mut out = Vec::new();
        while v != 0 {
            let (p, c) = self.parent[v as usize];
            out.push(c);
            v = p;
        }
        out.reverse();
        out
    }
}

/// Build the state graph of `progs` from `init`, every step of every enabled core, with the
/// cores in `looped` (a bit each) starting their program again when they finish it. Stops with
/// a cut failure at the state cap or the deadline.
pub fn build(
    opts: impl Into<Opts>,
    init: State,
    progs: &Programs,
    looped: u8,
    limits: Limits,
) -> Result<Built, Failure> {
    let opts = opts.into();
    let started = std::time::Instant::now();
    let mut ids: HashMap<(Key, Aux), u32, BuildHasherDefault<Fx>> = HashMap::default();
    let mut cfgs: Vec<(Config, Aux)> = Vec::new();
    let mut b = Built {
        graph: Graph::default(),
        parent: vec![(0, 0)],
        count_at: None,
        worst: (0, 0),
    };
    let start = (Config::new(init), Aux::new());
    ids.insert((Key(start.0), start.1), 0);
    cfgs.push(start);
    let mut i = 0;
    while i < cfgs.len() {
        if cfgs.len() >= limits.max_states {
            return Err(Failure::StateCap(limits.max_states));
        }
        if i % 1024 == 0 && started.elapsed() >= limits.deadline {
            return Err(Failure::Deadline);
        }
        let (cfg, aux) = cfgs[i];
        let mut node = Node::default();
        for c in 0..progs.cores {
            // a looped core is a stream, not a call waiting to finish
            if cfg.finished(progs, c) || looped & 1 << c != 0 {
                continue;
            }
            match progs.progs[c].items[cfg.pc[c] as usize] {
                Call::Revoke { .. } => node.pend_revoke |= 1 << c,
                call if is_notify_call(call) => node.pend_notify |= 1 << c,
                _ => {}
            }
        }
        for c in 0..progs.cores {
            if !enabled(opts, &cfg, progs, c) {
                continue;
            }
            node.enabled |= 1 << c;
            let call = progs.progs[c].items[cfg.pc[c] as usize];
            let mut next = cfg;
            let mut na = aux;
            let before = match call {
                Call::Revoke { x, .. } => descendants(&cfg.state, x as usize),
                _ => 0,
            };
            let info = step(opts, &mut next, progs, c);
            // D is read at the first step that marks (a try-lock retry marks nothing)
            if matches!(call, Call::Revoke { .. })
                && cfg.cs[c].ph == 0
                && na.d[c] == NIL
                && !info.retry
            {
                na.d[c] = before;
            }
            let mut bad = false;
            if let Call::Revoke { x, budget } = call {
                if descendants(&next.state, x as usize) < before {
                    na.del[c] = true;
                }
                if info.call_done {
                    if na.del[c] {
                        na.iters[c] += 1;
                        let lim = bound(na.d[c], budget);
                        if na.iters[c] > lim {
                            bad = true;
                        }
                        if na.iters[c] > b.worst.0 {
                            b.worst = (na.iters[c], lim);
                        }
                    }
                    na.del[c] = false;
                }
                if next.pc[c] != cfg.pc[c] {
                    na.d[c] = NIL;
                    na.iters[c] = 0;
                    na.del[c] = false;
                }
            }
            if looped & 1 << c != 0 && next.pc[c] >= progs.progs[c].len {
                next.pc[c] = 0;
            }
            let key = (Key(next), na);
            let to = match ids.get(&key) {
                Some(&t) => t,
                None => {
                    let t = cfgs.len() as u32;
                    ids.insert(key, t);
                    cfgs.push((next, na));
                    b.parent.push((i as u32, c as u8));
                    t
                }
            };
            if bad && b.count_at.is_none() {
                b.count_at = Some((i as u32, c as u8));
            }
            b.graph.edges.push(Edge {
                from: i as u32,
                to,
                core: c as u8,
                class: match call {
                    Call::Revoke { .. } => Class::Revoke,
                    call if is_notify_call(call) => Class::Notify,
                    _ => Class::Other,
                },
                retry: info.retry,
            });
        }
        b.graph.nodes.push(node);
        i += 1;
    }
    Ok(b)
}

/// The verdict on a built graph.
pub fn judge(b: &Built, f: Fairness) -> Verdict {
    let mut v = Verdict {
        states: b.graph.nodes.len(),
        edges: b.graph.edges.len(),
        worst: b.worst,
        ..Verdict::default()
    };
    if let Some((at, core)) = b.count_at {
        let mut sched = b.path_to(at);
        sched.push(core);
        v.q4_count = Some(Pcx {
            sched,
            cycle_cores: 0,
        });
    }
    for scc in cycles(&b.graph) {
        if !scc.fair(f) {
            v.unfair_cycles += 1;
            continue;
        }
        let pcx = Pcx {
            sched: b.path_to(scc.nodes[0]),
            cycle_cores: scc.stepping,
        };
        if scc.pend_revoke != 0 {
            if scc.revoke_retry {
                v.q4_starved.get_or_insert(Starved::Retry(pcx));
            } else if scc.stepping & scc.pend_revoke != 0 {
                v.q4_loop.get_or_insert(pcx);
            } else {
                v.q4_starved.get_or_insert(Starved::Blocked(pcx));
            }
        } else if scc.pend_notify != 0 {
            v.q3.get_or_insert(pcx);
        } else {
            v.other_cycles += 1;
        }
    }
    v
}

/// Build and judge in one go.
pub fn check(
    opts: impl Into<Opts>,
    init: State,
    progs: &Programs,
    looped: u8,
    limits: Limits,
    f: Fairness,
) -> Result<Verdict, Failure> {
    build(opts, init, progs, looped, limits).map(|b| judge(&b, f))
}

/// One line for a verdict.
pub fn summary(v: &Verdict) -> String {
    let q4 = |name: &str, x: &Option<Pcx>| match x {
        None => format!("{name} held"),
        Some(c) => format!("{name} VIOLATED {c}"),
    };
    let starved = match &v.q4_starved {
        None => "Q4 clause 2 held".to_string(),
        Some(Starved::Retry(c)) => format!("Q4 clause 2 VIOLATED (retry loop) {c}"),
        Some(Starved::Blocked(c)) => {
            format!("Q4 clause 2 VIOLATED (revoker starved while blocked) {c}")
        }
    };
    format!(
        "{}; {}; {}; {}; {} states, {} fair other cycles, {} unfair cycles; worst count {}/{}",
        q4("Q4 clause 1 count", &v.q4_count),
        q4("Q4 clause 1 loop", &v.q4_loop),
        starved,
        q4("Q3 delivery", &v.q3),
        v.states,
        v.other_cycles,
        v.unfair_cycles,
        v.worst.0,
        v.worst.1,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ring(n: u32, close: bool) -> Graph {
        let mut g = Graph::default();
        for _ in 0..n {
            g.nodes.push(Node {
                enabled: 1,
                pend_revoke: 1,
                pend_notify: 0,
            });
        }
        let last = if close { n } else { n - 1 };
        for i in 0..last {
            g.edges.push(Edge {
                from: i,
                to: (i + 1) % n,
                core: 0,
                class: Class::Revoke,
                retry: false,
            });
        }
        g
    }

    #[test]
    fn a_cycle_with_the_revoker_stepping_is_reported() {
        let found = cycles(&ring(3, true));
        assert_eq!(found.len(), 1);
        let c = &found[0];
        assert_eq!(c.nodes, vec![0, 1, 2]);
        assert!(
            c.fair(Fairness::Weak)
                && c.fair(Fairness::Eventually)
                && c.stepping == 1
                && c.pend_revoke == 1
        );
    }

    #[test]
    fn a_cycle_a_waiting_core_could_leave_is_not_a_fair_one() {
        // core 1 is enabled in every state and never steps: no weakly fair run stays here
        let mut g = ring(3, true);
        for n in &mut g.nodes {
            n.enabled |= 2;
        }
        let c = &cycles(&g)[0];
        assert!(!c.fair(Fairness::Weak) && !c.fair(Fairness::Eventually));
    }

    #[test]
    fn a_core_enabled_only_between_the_others_steps_needs_the_stronger_reading() {
        let mut g = ring(3, true);
        g.nodes[1].enabled |= 2;
        let c = &cycles(&g)[0];
        assert!(c.fair(Fairness::Weak) && !c.fair(Fairness::Eventually));
    }

    #[test]
    fn the_derive_stream_has_k_derives() {
        for k in 1..=4 {
            let n: usize = derive_stream(2, k)
                .iter()
                .map(|p| {
                    p.items[..p.len as usize]
                        .iter()
                        .filter(|c| matches!(c, Call::Derive { .. }))
                        .count()
                })
                .sum();
            assert_eq!(n, k);
        }
        assert_eq!(bound(5, 2), 3);
        assert_eq!(bound(0, 1), 0);
    }

    #[test]
    fn the_same_graph_without_the_cycle_is_not() {
        assert!(cycles(&ring(3, false)).is_empty());
    }

    use crate::explore::Limits;
    use crate::steps::{LockMode, Reclaim, Structure};
    use std::println;
    use std::time::Duration;

    fn limits() -> Limits {
        Limits::new(Duration::from_secs(120))
    }

    /// Each structure and mode of the report (structure A has no locks to try).
    fn all_opts() -> Vec<Opts> {
        let mut v = Vec::new();
        for st in [Structure::A, Structure::B1, Structure::B2, Structure::B3] {
            for mode in [LockMode::Blocking, LockMode::Try] {
                if st != Structure::A || mode == LockMode::Blocking {
                    v.push(Opts::new(st, Reclaim::Immediate).with_mode(mode));
                }
            }
        }
        v
    }

    const INITS: [fn() -> State; 2] = [State::chain, State::mixed];

    /// The revoker on core 0 (slot 2, budget `b`) and the derive stream of `k` derives from
    /// slot 2 on up to two more cores.
    fn finite_set(b: u8, k: usize) -> Programs {
        let mut p = vec![Program::new(&[Call::Revoke { x: 2, budget: b }])];
        p.extend(derive_stream(2, k));
        Programs::new(&p)
    }

    /// Run the Q4 sets of one structure and mode: the finite stream of K = ceil(D/B) + 2
    /// derives (D read from each initial state's tree under slot 2), B in {1, 2}.
    fn q4_finite(o: Opts, f: Fairness) -> Verdict {
        let mut total = Verdict::default();
        for init in INITS {
            let init = init();
            for b in [1u8, 2] {
                let k = bound(descendants(&init, 2), b) as usize + 2;
                total.merge(&check(o, init, &finite_set(b, k), 0, limits(), f).unwrap());
            }
        }
        total
    }

    /// The same with a stream of derives that never ends (derive, delete, derive, ...).
    fn q4_endless(o: Opts, f: Fairness) -> Verdict {
        let mut total = Verdict::default();
        for init in INITS {
            for b in [1u8, 2] {
                let p = Programs::new(&[
                    Program::new(&[Call::Revoke { x: 2, budget: b }]),
                    endless_stream(2, 5),
                ]);
                total.merge(&check(o, init(), &p, 0b10, limits(), f).unwrap());
            }
        }
        total
    }

    fn name(o: Opts) -> std::string::String {
        format!("{:?} {:?}", o.structure, o.mode)
    }

    #[test]
    fn q4_with_a_finite_stream_of_derives() {
        for o in all_opts() {
            let v = q4_finite(o, Fairness::Eventually);
            println!(
                "Q4, derive stream of K = ceil(D/B)+2, {}: {}",
                name(o),
                summary(&v)
            );
            // the retry loop needs a stream that does not stop
            assert!(v.q4_loop.is_none() && v.q4_starved.is_none(), "{o:?}");
            assert_eq!(
                v.q4_count.is_some(),
                o.structure == Structure::B1,
                "only B1 lets a derive add under a marked slot: {o:?}"
            );
            assert_eq!(v.worst.0 <= v.worst.1, o.structure != Structure::B1);
            assert!(
                v.worst.0 >= 3,
                "the count of iterations that delete was reached: {o:?}"
            );
        }
    }

    #[test]
    fn q4_with_a_stream_of_derives_that_never_ends() {
        for o in all_opts() {
            for f in [Fairness::Eventually, Fairness::Weak] {
                let v = q4_endless(o, f);
                println!(
                    "Q4, endless derive stream, {f:?} fairness, {}: {}",
                    name(o),
                    summary(&v)
                );
                assert!(v.q4_loop.is_none(), "{o:?}");
                assert!(v.q4_count.is_none(), "{o:?}");
                let lock_free = o.structure == Structure::A;
                let starved_by_retry = matches!(v.q4_starved, Some(Starved::Retry(_)));
                let starved_blocked = matches!(v.q4_starved, Some(Starved::Blocked(_)));
                assert_eq!(
                    starved_by_retry,
                    !lock_free && o.mode == LockMode::Try,
                    "{o:?}"
                );
                // blocked while the lock is free only between the stream's calls: weak fairness
                // does not rule it out, the spec's wording does
                assert_eq!(
                    starved_blocked,
                    !lock_free && o.mode == LockMode::Blocking && f == Fairness::Weak,
                    "{o:?} {f:?}"
                );
            }
        }
    }

    #[test]
    fn q3_delivery_has_no_fair_cycle() {
        // a notifier, a consumer, and a guest that stores into its own word without end
        let o = Opts::new(Structure::A, Reclaim::Immediate);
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
        for (k, progs) in sets.iter().enumerate() {
            for (looped, f) in [
                (0, Fairness::Eventually),
                (0b10, Fairness::Weak),
                (0b10, Fairness::Eventually),
            ] {
                let v = check(o, State::base(), progs, looped, limits(), f).unwrap();
                println!(
                    "Q3 delivery, set {k}, looped {looped:#b}, {f:?}: {}",
                    summary(&v)
                );
                assert!(v.q3.is_none(), "set {k}");
            }
        }
    }

    #[test]
    fn a_state_cap_cuts_the_graph() {
        let p = finite_set(1, 3);
        let l = Limits {
            max_states: 5,
            ..limits()
        };
        let r = build(Structure::A, State::chain(), &p, 0, l);
        assert_eq!(r.err(), Some(Failure::StateCap(5)));
    }
}
