//! Test only: a reference model of the capability table (the derivation tree as plain data)
//! and a breadth-first comparison of the table against it, over every state reachable in at
//! most `DEPTH` operations from one root. Each broken variant of the table ([`Fault`]) must be
//! rejected by the same comparison.
// Test-only code: it prints its results and its helpers assert; none of it is API.
#![allow(
    clippy::print_stdout,
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    clippy::many_single_char_names,
    clippy::cast_possible_truncation
)]

use super::table::{Fault, Info, MAX_DEPTH, Slot, Table};
use super::{Kind, Rights};
use abi::{CapRef, Error};
use std::collections::{BTreeSet, HashSet};
use std::string::String;
use std::vec::Vec;

/// Slots in the table under test.
const SLOTS: usize = 4;
/// The depth *n* of the full run: every state reachable in at most this many operations is
/// compared. Run by `cargo xtask test --release --include-ignored` (and CI).
const DEPTH: usize = 6;
/// The depth of the default run, short enough for `cargo xtask test`.
const QUICK_DEPTH: usize = 5;
/// The root: base and length (4 units).
const ROOT: (u64, u64) = (4, 4);
/// The ranges tried, as (offset, length) into the source: inside, overlapping, and straddling
/// or past the end of a 4-unit source. (Straddling the start is no longer expressible.)
const RANGES: [(u64, u64); 8] = [
    (0, 1),
    (1, 1),
    (2, 2),
    (0, 2),
    (1, 2),
    (0, 4),
    (3, 2),
    (4, 1),
];
/// The rights tried: all, read, derive only, and a set no read-and-derive source has.
const RIGHTS: [Rights; 4] = [
    Rights::ALL,
    Rights::READ,
    Rights::DERIVE,
    Rights::READ.union(Rights::WRITE),
];

/// A node of the derivation tree.
#[derive(Clone, Debug)]
struct Node {
    base: u64,
    length: u64,
    rights: Rights,
    parent: Option<u32>,
    children: BTreeSet<u32>,
    depth: u8,
}

/// The reference model: per slot the generation the next (or current) capability has, and the
/// node if one is live. An empty slot is a free slot.
#[derive(Clone, Debug)]
struct Model {
    generations: Vec<u32>,
    nodes: Vec<Option<Node>>,
}

impl Model {
    fn with_root(base: u64, length: u64) -> Self {
        let mut m = Self {
            generations: std::vec![1; SLOTS],
            nodes: std::vec![None; SLOTS],
        };
        m.nodes[0] = Some(Node {
            base,
            length,
            rights: Rights::ALL,
            parent: None,
            children: BTreeSet::new(),
            depth: 0,
        });
        m
    }

    fn lookup(&self, cap: CapRef) -> Result<usize, Error> {
        if cap.raw() == u64::MAX || cap.generation() == 0 {
            return Err(Error::BadReference);
        }
        let i = cap.index() as usize;
        if i >= SLOTS {
            return Err(Error::BadReference);
        }
        if self.nodes[i].is_none() || self.generations[i] != cap.generation() {
            return Err(Error::StaleReference);
        }
        Ok(i)
    }

    fn node(&self, i: u32) -> &Node {
        self.nodes[i as usize].as_ref().expect("a linked node")
    }

    fn carved(&self, n: &Node) -> u64 {
        n.children.iter().map(|&c| self.node(c).length).sum()
    }

    fn derive(
        &mut self,
        source: CapRef,
        dest: u32,
        offset: u64,
        length: u64,
        rights: Rights,
    ) -> Result<CapRef, Error> {
        let src = self.lookup(source)?;
        let s = self.nodes[src].as_ref().unwrap();
        if !s.rights.contains(Rights::DERIVE) {
            return Err(Error::MissingRight);
        }
        let end = offset.checked_add(length).ok_or(Error::InvalidArgument)?;
        if length == 0 || Rights::from_bits(rights.bits()).is_none() || dest as usize >= SLOTS {
            return Err(Error::InvalidArgument);
        }
        if !rights.is_subset_of(s.rights) {
            return Err(Error::RightsExceedSource);
        }
        if end > s.length {
            return Err(Error::OutsideSource);
        }
        let (base, end) = (s.base + offset, s.base + end);
        for &c in &s.children {
            let c = self.node(c);
            if base < c.base + c.length && c.base < end {
                return Err(Error::OutsideSource);
            }
        }
        if self.nodes[dest as usize].is_some() {
            return Err(Error::SlotOccupied);
        }
        if s.depth >= MAX_DEPTH {
            return Err(Error::TooDeep);
        }
        let depth = s.depth + 1;
        self.nodes[dest as usize] = Some(Node {
            base,
            length,
            rights,
            parent: Some(src as u32),
            children: BTreeSet::new(),
            depth,
        });
        self.nodes[src].as_mut().unwrap().children.insert(dest);
        Ok(CapRef::new(dest, self.generations[dest as usize]).unwrap())
    }

    fn delete(&mut self, cap: CapRef) -> Result<(), Error> {
        let i = self.lookup(cap)?;
        let n = self.nodes[i].as_ref().unwrap();
        if !n.children.is_empty() {
            return Err(Error::HasChildren);
        }
        if let Some(p) = n.parent {
            self.nodes[p as usize]
                .as_mut()
                .unwrap()
                .children
                .remove(&(i as u32));
        }
        self.nodes[i] = None;
        self.generations[i] += 1;
        Ok(())
    }

    /// What `inspect` must report for the slot's current reference, or the refusal.
    fn info(&self, i: usize) -> Result<Info, Error> {
        let Some(n) = &self.nodes[i] else {
            return Err(Error::StaleReference);
        };
        Ok(Info {
            kind: Kind::MemoryRange,
            base: n.rights.contains(Rights::ADDRESS).then_some(n.base),
            length: n.length,
            rights: n.rights,
            carved: self.carved(n),
            parent: n.parent,
            depth: n.depth,
        })
    }
}

/// One operation of the search.
#[derive(Clone, Copy, Debug)]
enum Op {
    Derive(CapRef, u32, u64, u64, Rights),
    Delete(CapRef),
}

fn cap(i: u32, g: u32) -> CapRef {
    CapRef::new(i, g).unwrap()
}

/// The operations tried from a state. A reference that names a live capability gets every
/// derive; one that does not (stale, future, past the table) gets a delete and one derive,
/// since the lookup refuses it first.
fn ops(model: &Model) -> Vec<Op> {
    let mut out = Vec::new();
    for i in 0..SLOTS as u32 {
        let g = model.generations[i as usize];
        let mut refs = std::vec![cap(i, g), cap(i, g + 1)];
        if g > 1 {
            refs.push(cap(i, g - 1));
        }
        for r in refs {
            out.push(Op::Delete(r));
            if model.lookup(r).is_ok() {
                for dest in 0..SLOTS as u32 {
                    for (b, l) in RANGES {
                        for rights in RIGHTS {
                            out.push(Op::Derive(r, dest, b, l, rights));
                        }
                    }
                }
            } else {
                out.push(Op::Derive(r, 0, RANGES[0].0, RANGES[0].1, Rights::ALL));
            }
        }
    }
    out.push(Op::Delete(cap(SLOTS as u32, 1)));
    out.push(Op::Delete(CapRef::from_raw(0)));
    out.push(Op::Derive(
        cap(SLOTS as u32, 1),
        0,
        RANGES[0].0,
        RANGES[0].1,
        Rights::ALL,
    ));
    out
}

/// Runs `op` on the table and the model and compares everything observable.
fn step(t: &mut Table<'_>, m: &mut Model, op: Op) -> Result<(bool, bool), String> {
    let (mut derived, mut deleted) = (false, false);
    match op {
        Op::Derive(s, d, b, l, r) => {
            let (got, want) = (t.derive(s, d, b, l, r), m.derive(s, d, b, l, r));
            if got != want {
                return Err(std::format!("{op:?}: table {got:?}, model {want:?}"));
            }
            derived = got.is_ok();
        }
        Op::Delete(c) => {
            let (got, want) = (t.delete(c), m.delete(c));
            if got != want {
                return Err(std::format!("{op:?}: table {got:?}, model {want:?}"));
            }
            deleted = got.is_ok();
        }
    }
    if let Err(why) = t.check() {
        return Err(std::format!("{op:?}: invariant broken: {why}"));
    }
    for i in 0..SLOTS {
        if t.generation_of(i) != m.generations[i] {
            return Err(std::format!("{op:?}: slot {i} generation differs"));
        }
        if let Some(n) = &m.nodes[i]
            && t.raw_base(i) != n.base
        {
            return Err(std::format!(
                "{op:?}: slot {i}: stored base {:#x}, model {:#x}",
                t.raw_base(i),
                n.base
            ));
        }
        let r = cap(i as u32, m.generations[i]);
        let (got, want) = (t.inspect(r), m.info(i));
        if got != want {
            return Err(std::format!(
                "{op:?}: slot {i}: table {got:?}, model {want:?}"
            ));
        }
    }
    Ok((derived, deleted))
}

/// What a clean search covered.
#[derive(Debug)]
struct Stats {
    /// New states first reached at each depth (index 0 is the start state).
    states: Vec<usize>,
    /// Operations run in all.
    ops_run: usize,
}

/// Breadth-first search to `depth` operations with `fault` set; the first difference between
/// the table and the model is the error.
fn search(fault: Fault, depth: usize) -> Result<Stats, String> {
    let mut start = [Slot::EMPTY; SLOTS];
    {
        let mut t = Table::new(&mut start).unwrap();
        t.insert_root(0, ROOT.0, ROOT.1, Rights::ALL).unwrap();
    }
    let mut seen: HashSet<[Slot; SLOTS]> = HashSet::new();
    seen.insert(start);
    let mut frontier = std::vec![(start, Model::with_root(ROOT.0, ROOT.1))];
    let mut stats = Stats {
        states: std::vec![1],
        ops_run: 0,
    };
    for level in 1..=depth {
        let (mut next, mut level_derive, mut level_delete) = (Vec::new(), false, false);
        for (slots, model) in &frontier {
            for op in ops(model) {
                let mut s = *slots;
                let mut m = model.clone();
                let mut t = Table::adopt(&mut s);
                t.set_fault(fault);
                let (d, x) =
                    step(&mut t, &mut m, op).map_err(|e| std::format!("depth {level}: {e}"))?;
                (level_derive, level_delete) = (level_derive | d, level_delete | x);
                stats.ops_run += 1;
                if seen.insert(s) {
                    next.push((s, m));
                }
            }
        }
        if level == 1 {
            // Not vacuous: the first level has a successful derive and a successful delete.
            assert!(
                level_derive && level_delete,
                "level 1: {level_derive} {level_delete}"
            );
        }
        stats.states.push(next.len());
        frontier = next;
    }
    Ok(stats)
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use std::time::Instant;

    fn agrees(depth: usize) {
        let began = Instant::now();
        let stats = search(Fault::None, depth).expect("the table agrees with the model");
        std::println!(
            "model: depth {depth}, states per depth {:?}, operations {}, {:.1?}",
            stats.states,
            stats.ops_run,
            began.elapsed()
        );
        assert!(stats.states.iter().all(|&n| n > 0));
    }

    #[test]
    fn table_matches_the_model_to_the_quick_depth() {
        agrees(QUICK_DEPTH);
    }

    #[test]
    #[ignore = "full model run; cargo xtask test --release --include-ignored"]
    fn table_matches_the_model() {
        agrees(DEPTH);
    }

    /// Runs the search with `fault` set and requires the comparison to reject it.
    fn rejected(name: &str, fault: Fault) {
        let err = search(fault, QUICK_DEPTH).expect_err("the comparison accepted a broken table");
        std::println!("rejected {name}: {err}");
    }

    #[test]
    fn rejects_delete_skipping_the_children_check() {
        rejected(
            "delete-skips-children-check",
            Fault::DeleteSkipsChildrenCheck,
        );
    }

    #[test]
    fn rejects_derive_skipping_the_overlap_check() {
        rejected("derive-skips-overlap", Fault::DeriveSkipsOverlap);
    }

    #[test]
    fn rejects_derive_skipping_the_rights_subset() {
        rejected("derive-skips-rights-subset", Fault::DeriveSkipsRightsSubset);
    }

    #[test]
    fn rejects_delete_keeping_the_generation() {
        rejected("delete-keeps-generation", Fault::DeleteKeepsGeneration);
    }

    #[test]
    fn rejects_lookup_ignoring_the_generation() {
        rejected("lookup-ignores-generation", Fault::LookupIgnoresGeneration);
    }

    #[test]
    fn rejects_delete_keeping_carved() {
        rejected("delete-keeps-carved", Fault::DeleteKeepsCarved);
    }

    #[test]
    fn rejects_derive_ignoring_the_derive_right() {
        rejected(
            "derive-ignores-derive-right",
            Fault::DeriveIgnoresDeriveRight,
        );
    }

    #[test]
    fn rejects_derive_storing_a_wrong_base() {
        rejected("derive-stores-wrong-base", Fault::DeriveStoresWrongBase);
    }

    #[test]
    fn rejects_derive_skipping_the_inside_check() {
        rejected("derive-skips-inside-source", Fault::DeriveSkipsInsideSource);
    }
}
