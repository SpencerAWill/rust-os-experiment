//! Revocation in bounded, restartable steps (note E.3, E.4, E.8). The state between steps is the
//! mark on the target and the tree; re-issuing the same call continues.

use crate::cap::{CapError, CapRef, CapTable};

/// What a step did: the number of descendants it deleted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Progress {
    /// No descendant of the target remains; the mark is cleared.
    Done(u32),
    /// Descendants remain; re-issue the call.
    More(u32),
}

impl CapTable<'_> {
    /// Marks `target` "revoke in progress" and deletes at most `budget` of its descendants, each
    /// by deleting the target's first child and re-attaching that child's children to the target.
    /// With N descendants at the start and none derived since (derives below the target are
    /// refused while it is marked), a revoke finishes within max(1, ceil(N / budget)) steps.
    pub fn revoke_step(&mut self, target: CapRef, budget: u32) -> Result<Progress, CapError> {
        if budget == 0 {
            return Err(CapError::ZeroBudget);
        }
        let x = target.0 as usize;
        if !self.is_live(target) {
            return Err(CapError::BadRef);
        }
        self.slots[x].revoking = true;
        let mut units = 0;
        while units < budget {
            let Some(child) = self.first_child(x) else {
                break;
            };
            self.unlink(child);
            units += 1;
        }
        if self.first_child(x).is_none() {
            self.slots[x].revoking = false;
            Ok(Progress::Done(units))
        } else {
            Ok(Progress::More(units))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cap::{MAX_DERIVE_DEPTH, Rights, Slot};
    use std::{format, string::String, vec, vec::Vec};

    const P1: u8 = 1;
    const P2: u8 = 2;
    const P3: u8 = 4;
    const P6: u8 = 8;

    #[derive(Clone, Copy, Debug)]
    enum Op {
        Derive(u8),
        Delete(u8),
        /// A revoke step; one that follows an unfinished step is the restart (re-issue).
        Step,
    }

    type Step<'f> = &'f mut dyn FnMut(&mut CapTable, CapRef, u32) -> Result<Progress, CapError>;

    /// The reference model of P2: capabilities have identities and live in a plain tree; the
    /// revoke is one unbounded step applied when the stepped revoke completes.
    #[derive(Default)]
    struct Model {
        par: Vec<Option<usize>>,
        alive: Vec<bool>,
    }

    impl Model {
        fn add(&mut self, parent: Option<usize>) -> usize {
            self.par.push(parent);
            self.alive.push(true);
            self.par.len() - 1
        }
        fn delete(&mut self, id: usize) {
            self.alive[id] = false;
            for c in 0..self.par.len() {
                if self.alive[c] && self.par[c] == Some(id) {
                    self.par[c] = self.par[id];
                }
            }
        }
        /// `id` is `x` or lies below it.
        fn under(&self, x: usize, id: usize) -> bool {
            let mut cur = Some(id);
            while let Some(c) = cur {
                if c == x {
                    return true;
                }
                cur = self.par[c];
            }
            false
        }
        fn below(&self, x: usize) -> Vec<usize> {
            (0..self.par.len())
                .filter(|&c| c != x && self.alive[c] && self.under(x, c))
                .collect()
        }
        fn revoke(&mut self, x: usize) {
            while let Some(&c) = self.below(x).first() {
                self.delete(c);
            }
        }
    }

    struct Run<'a, 'f> {
        t: CapTable<'a>,
        m: Model,
        map: Vec<Option<usize>>,
        /// The target's id, steps taken, and the bound from P6.
        active: Option<(usize, u32, u32)>,
        mask: u8,
        budget: u32,
        step: Step<'f>,
    }

    impl Run<'_, '_> {
        fn snapshot(&self) -> Vec<Slot> {
            self.t.slots.to_vec()
        }

        fn op(&mut self, op: Op) {
            match op {
                Op::Derive(s) => {
                    let src = self.map[s as usize];
                    let refused = matches!((self.active, src), (Some((x, ..)), Some(id)) if self.m.under(x, id));
                    let before = self.snapshot();
                    match self.t.derive(CapRef(s), Rights::ALL) {
                        Ok(c) => {
                            self.mask |= if refused { P2 } else { 0 };
                            self.map[c.0 as usize] = Some(self.m.add(src));
                        }
                        Err(CapError::Revoking) => {
                            self.mask |= if !refused || self.snapshot() != before {
                                P2
                            } else {
                                0
                            };
                            if let Some(id) = src {
                                self.m.add(Some(id));
                            }
                        }
                        Err(_) => {}
                    }
                }
                Op::Delete(s) => {
                    let id = self.map[s as usize];
                    let target = matches!((self.active, id), (Some((x, ..)), Some(i)) if x == i);
                    // The harness expects only the revoke target's delete to be refused (note E.3); the model is left unchanged.
                    match self.t.delete(CapRef(s)) {
                        Ok(()) => {
                            self.mask |= if target { P2 } else { 0 };
                            if let Some(id) = id {
                                self.m.delete(id);
                            }
                            self.map[s as usize] = None;
                        }
                        Err(CapError::Revoking) => self.mask |= if target { 0 } else { P2 },
                        Err(_) => {}
                    }
                }
                Op::Step => self.do_step(),
            }
        }

        fn do_step(&mut self) {
            let slot = match self.active {
                Some((x, ..)) => self.map.iter().position(|&i| i == Some(x)),
                None => Some(1.min(self.map.len() - 1)),
            };
            let Some(slot) = slot else { return };
            let Some(id) = self.map[slot] else { return };
            let (_, steps, bound) = *self.active.get_or_insert_with(|| {
                let n = self.m.below(id).len() as u32;
                (id, 0, n.div_ceil(self.budget).max(1))
            });
            let before = self.t.live_count();
            let res = (self.step)(&mut self.t, CapRef(slot as u8), self.budget);
            let after = self.t.live_count();
            if after > before || (before - after) as u32 > self.budget {
                self.mask |= P1;
            }
            for i in 0..self.map.len() {
                if !self.t.is_live(CapRef(i as u8)) {
                    self.map[i] = None;
                }
            }
            self.active = Some((id, steps + 1, bound));
            match res {
                Ok(Progress::Done(_)) => {
                    if self
                        .m
                        .below(id)
                        .iter()
                        .any(|c| self.map.contains(&Some(*c)))
                    {
                        self.mask |= P3;
                    }
                    self.m.revoke(id);
                    if !self.same_as_model() {
                        self.mask |= P2;
                    }
                    self.active = None;
                }
                Ok(Progress::More(_)) if steps + 1 >= bound => self.mask |= P6,
                _ => {}
            }
        }

        fn same_as_model(&self) -> bool {
            let live = |c: usize| self.map.contains(&Some(c));
            (0..self.m.par.len()).all(|c| self.m.alive[c] == live(c))
                && self.map.iter().enumerate().all(|(i, id)| match id {
                    Some(id) => {
                        let p = self
                            .t
                            .parent(CapRef(i as u8))
                            .map(|p| self.map[p.0 as usize]);
                        self.m.par[*id].map(Some) == p || (self.m.par[*id].is_none() && p.is_none())
                    }
                    None => !self.t.is_live(CapRef(i as u8)),
                })
        }
    }

    /// Runs `ops` over a table of `size` slots holding a chain of up to `MAX_DERIVE_DEPTH`
    /// capabilities, the revoke target being slot 1; returns the properties violated.
    fn run(step: Step, ops: &[Op], size: usize, budget: u32) -> u8 {
        let mut slots = vec![Slot::EMPTY; size];
        let mut r = Run {
            t: CapTable::new(&mut slots).unwrap(),
            m: Model::default(),
            map: vec![None; size],
            active: None,
            mask: 0,
            budget,
            step,
        };
        for i in 0..size.min(MAX_DERIVE_DEPTH as usize) {
            let c = if i == 0 {
                r.t.insert_root(Rights::ALL)
            } else {
                r.t.derive(CapRef(i as u8 - 1), Rights::ALL)
            };
            assert_eq!(c, Ok(CapRef(i as u8)));
            r.map[i] = Some(r.m.add(if i == 0 { None } else { r.map[i - 1] }));
        }
        for &op in ops {
            r.op(op);
        }
        for _ in 0..size * 4 + 4 {
            if r.active.is_none() {
                break;
            }
            r.op(Op::Step);
        }
        r.mask
    }

    /// Every sequence of 1 to 5 operations, tables of 2 to 4 slots, budgets 1 to 3. Returns the
    /// properties violated and the first failing case.
    fn exhaustive(step: Step) -> (u8, Option<String>) {
        let (mut mask, mut first) = (0, None);
        for size in 2..=4usize {
            let kinds = 2 * size as u32 + 1;
            for budget in 1..=3 {
                for len in 1..=5u32 {
                    for code in 0..kinds.pow(len) {
                        let ops: Vec<Op> = (0..len)
                            .map(|k| {
                                let v = code / kinds.pow(k) % kinds;
                                match v {
                                    v if v < size as u32 => Op::Derive(v as u8),
                                    v if v < 2 * size as u32 => Op::Delete((v - size as u32) as u8),
                                    _ => Op::Step,
                                }
                            })
                            .collect();
                        let m = run(step, &ops, size, budget);
                        if m != 0 && first.is_none() {
                            first = Some(format!("size {size} budget {budget} ops {ops:?}"));
                        }
                        mask |= m;
                    }
                }
            }
        }
        (mask, first)
    }

    fn real(t: &mut CapTable, c: CapRef, b: u32) -> Result<Progress, CapError> {
        t.revoke_step(c, b)
    }

    fn broken_ignores_budget(t: &mut CapTable, c: CapRef, _: u32) -> Result<Progress, CapError> {
        t.revoke_step(c, u32::MAX)
    }

    /// Deletes only the descendants present at its first step. It never marks the target, so
    /// derives below it are allowed.
    fn broken_skips_later_derives()
    -> impl FnMut(&mut CapTable, CapRef, u32) -> Result<Progress, CapError> {
        let mut left: Option<u32> = None;
        move |t, c, b| {
            let x = c.0 as usize;
            let mut n = left.unwrap_or_else(|| {
                (0..t.slots.len())
                    .filter(|&i| i != x && t.slots[i].used)
                    .count() as u32
            });
            let mut units = 0;
            while units < b && n > 0 {
                let Some(ch) = t.first_child(x) else { break };
                t.unlink(ch);
                (units, n) = (units + 1, n - 1);
            }
            left = if n == 0 { None } else { Some(n) };
            Ok(if n == 0 {
                Progress::Done(units)
            } else {
                Progress::More(units)
            })
        }
    }

    /// Re-attaches a deleted child's children to the target's parent: they escape the revoke.
    fn broken_leaves_grandchild(t: &mut CapTable, c: CapRef, b: u32) -> Result<Progress, CapError> {
        let x = c.0 as usize;
        let up = t.slots[x].parent;
        let mut units = 0;
        while units < b {
            let Some(ch) = t.first_child(x) else { break };
            for s in t
                .slots
                .iter_mut()
                .filter(|s| s.used && s.parent == ch as u8)
            {
                s.parent = up;
            }
            t.slots[ch] = Slot::EMPTY;
            units += 1;
        }
        Ok(if t.first_child(x).is_none() {
            Progress::Done(units)
        } else {
            Progress::More(units)
        })
    }

    fn broken_never_done(t: &mut CapTable, c: CapRef, b: u32) -> Result<Progress, CapError> {
        match t.revoke_step(c, b)? {
            Progress::Done(n) | Progress::More(n) => Ok(Progress::More(n)),
        }
    }

    fn rejected(name: &str, bit: u8, mask: u8) {
        assert!(mask & bit != 0, "{name} was not rejected");
        std::println!("{name}: rejected");
    }

    #[test]
    fn p1_a_step_does_at_most_its_budget() {
        let (mask, first) = exhaustive(&mut real);
        assert_eq!(mask & P1, 0, "{first:?}");
    }

    #[test]
    fn p2_stepped_revoke_ends_as_the_reference_model_does() {
        let (mask, first) = exhaustive(&mut real);
        assert_eq!(mask & P2, 0, "{first:?}");
    }

    #[test]
    fn p3_no_descendant_remains_after_a_revoke_completes() {
        let (mask, first) = exhaustive(&mut real);
        assert_eq!(mask & P3, 0, "{first:?}");
    }

    #[test]
    fn p6_a_reissued_revoke_completes_within_the_bound() {
        let (mask, first) = exhaustive(&mut real);
        assert_eq!(mask & P6, 0, "{first:?}");
    }

    #[test]
    fn p1_broken_step_that_ignores_its_budget_is_rejected() {
        rejected(
            "P1 broken variant (ignores budget)",
            P1,
            exhaustive(&mut broken_ignores_budget).0,
        );
    }

    #[test]
    fn p2_broken_revoke_that_skips_derives_between_steps_is_rejected() {
        rejected(
            "P2 broken variant (skips later derives)",
            P2,
            exhaustive(&mut broken_skips_later_derives()).0,
        );
    }

    #[test]
    fn p3_broken_revoke_that_leaves_a_grandchild_is_rejected() {
        rejected(
            "P3 broken variant (leaves a grandchild)",
            P3,
            exhaustive(&mut broken_leaves_grandchild).0,
        );
    }

    #[test]
    fn p6_broken_step_that_never_reports_done_is_rejected() {
        rejected(
            "P6 broken variant (never Done)",
            P6,
            exhaustive(&mut broken_never_done).0,
        );
    }

    #[test]
    fn zero_budget_and_bad_target_are_errors() {
        let mut s = vec![Slot::EMPTY; 2];
        let mut t = CapTable::new(&mut s).unwrap();
        let r = t.insert_root(Rights::ALL).unwrap();
        assert_eq!(t.revoke_step(r, 0), Err(CapError::ZeroBudget));
        assert_eq!(t.revoke_step(CapRef(1), 1), Err(CapError::BadRef));
        assert_eq!(t.revoke_step(r, 1), Ok(Progress::Done(0)));
    }

    /// xorshift64 (Marsaglia 2003, the three shifts 13, 7, 17).
    struct Rng(u64);
    impl Rng {
        fn next(&mut self) -> u64 {
            self.0 ^= self.0 << 13;
            self.0 ^= self.0 >> 7;
            self.0 ^= self.0 << 17;
            self.0
        }
    }

    #[test]
    fn seeded_sequences_hold_p1_p2_p3_p6() {
        const SEED: u64 = 0x9E37_79B9_7F4A_7C15;
        let mut rng = Rng(SEED);
        for n in 0..10_000 {
            let size = 2 + rng.next() as usize % 7;
            let budget = 1 + rng.next() as u32 % 3;
            let ops: Vec<Op> = (0..20)
                .map(|_| match rng.next() % 5 {
                    0 | 1 => Op::Derive((rng.next() % size as u64) as u8),
                    2 => Op::Delete((rng.next() % size as u64) as u8),
                    _ => Op::Step,
                })
                .collect();
            let mask = run(&mut real, &ops, size, budget);
            assert_eq!(
                mask, 0,
                "seed {SEED:#x}, sequence {n}: size {size} budget {budget} ops {ops:?}"
            );
        }
    }
}
