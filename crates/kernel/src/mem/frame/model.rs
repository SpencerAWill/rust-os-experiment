//! Test only: a reference model of the frame allocator (the set of allocated frame indices as
//! plain data) and a breadth-first comparison of the allocator against it, over every state
//! reachable in at most `DEPTH` operations on a 4-frame arena. Each broken variant of the
//! allocator ([`Fault`]) must be rejected by the same comparison.
// Test-only code: its helpers assert; none of it is API.
#![allow(clippy::missing_panics_doc, clippy::missing_errors_doc)]

use super::{AllocError, Allocator, FRAME_SIZE, FreeError};
use std::collections::{BTreeSet, HashSet};
use std::string::String;
use std::vec::Vec;

const FRAMES: usize = 4;
const BASE: u64 = 0x10_0000;
/// Operations in the full run; the state space is 16 states, so this reaches all of them.
const DEPTH: usize = 8;

type A = Allocator<FRAMES>;

/// A deliberate bug in the allocator under test.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Fault {
    None,
    /// `free` accepts an unaligned address inside the arena (rounds down).
    FreeAcceptsUnaligned,
    /// `free` of a frame past the arena end is accepted (and ignored).
    FreeAcceptsOutOfRange,
    /// A second `free` of the same frame succeeds.
    DoubleFreeSucceeds,
    /// `alloc` returns frame 0 even when it is allocated.
    AllocReturnsAllocated,
    /// `alloc` skips the lowest free frame when a higher one is free.
    AllocSkipsFree,
    /// A refused `free` of an unallocated frame marks it allocated.
    RefusedFreeMutates,
    /// `alloc` returns an address one byte past the frame start.
    AllocUnaligned,
}

const FAULTS: [Fault; 7] = [
    Fault::FreeAcceptsUnaligned,
    Fault::FreeAcceptsOutOfRange,
    Fault::DoubleFreeSucceeds,
    Fault::AllocReturnsAllocated,
    Fault::AllocSkipsFree,
    Fault::RefusedFreeMutates,
    Fault::AllocUnaligned,
];

/// The reference model: which frame indices are allocated.
#[derive(Clone, Debug, Default)]
struct Model {
    allocated: BTreeSet<usize>,
}

impl Model {
    fn alloc(&mut self) -> Result<u64, AllocError> {
        let i = (0..FRAMES)
            .find(|i| !self.allocated.contains(i))
            .ok_or(AllocError::Exhausted)?;
        self.allocated.insert(i);
        Ok(BASE + i as u64 * FRAME_SIZE)
    }

    fn free(&mut self, phys: u64) -> Result<(), FreeError> {
        let in_arena = (BASE..BASE + FRAMES as u64 * FRAME_SIZE).contains(&phys);
        if !in_arena || !(phys - BASE).is_multiple_of(FRAME_SIZE) {
            return Err(FreeError::OutOfRange);
        }
        let i = ((phys - BASE) / FRAME_SIZE) as usize;
        if self.allocated.remove(&i) {
            Ok(())
        } else {
            Err(FreeError::NotAllocated)
        }
    }
}

#[derive(Clone, Copy, Debug)]
enum Op {
    Alloc,
    Free(u64),
}

/// Every operation tried in every state: alloc, free of each frame, and free of addresses
/// unaligned, below, just past and far past the arena.
fn ops() -> Vec<Op> {
    let mut v = std::vec![Op::Alloc];
    for i in 0..FRAMES as u64 {
        v.push(Op::Free(BASE + i * FRAME_SIZE));
    }
    for addr in [
        BASE + 1,
        BASE + FRAME_SIZE + 0xfff,
        BASE - FRAME_SIZE,
        0,
        BASE + FRAMES as u64 * FRAME_SIZE,
        u64::MAX,
    ] {
        v.push(Op::Free(addr));
    }
    v
}

/// The allocator with `fault` applied; `Fault::None` is the real allocator.
fn alloc(a: &mut A, fault: Fault) -> Result<u64, AllocError> {
    match fault {
        Fault::AllocReturnsAllocated => {
            a.used[0] = true;
            Ok(BASE)
        }
        Fault::AllocSkipsFree => {
            let mut free = (0..FRAMES).filter(|&i| !a.used[i]);
            let first = free.next().ok_or(AllocError::Exhausted)?;
            let i = free.next().unwrap_or(first);
            a.used[i] = true;
            Ok(BASE + i as u64 * FRAME_SIZE)
        }
        Fault::AllocUnaligned => a.alloc().map(|f| f + 1),
        _ => a.alloc(),
    }
}

fn free(a: &mut A, fault: Fault, phys: u64) -> Result<(), FreeError> {
    let end = BASE + FRAMES as u64 * FRAME_SIZE;
    match fault {
        Fault::FreeAcceptsUnaligned if (BASE..end).contains(&phys) => {
            let i = ((phys - BASE) / FRAME_SIZE) as usize;
            if a.used[i] {
                a.used[i] = false;
                Ok(())
            } else {
                Err(FreeError::NotAllocated)
            }
        }
        Fault::FreeAcceptsOutOfRange if phys == end => Ok(()),
        Fault::DoubleFreeSucceeds => match a.free(phys) {
            Err(FreeError::NotAllocated) => Ok(()),
            r => r,
        },
        Fault::RefusedFreeMutates => {
            let r = a.free(phys);
            if r == Err(FreeError::NotAllocated) {
                a.used[((phys - BASE) / FRAME_SIZE) as usize] = true;
            }
            r
        }
        _ => a.free(phys),
    }
}

/// Run one operation on both and compare the result and the resulting state.
fn step(a: &mut A, m: &mut Model, fault: Fault, op: Op) -> Result<(), String> {
    match op {
        Op::Alloc => {
            let (got, want) = (alloc(a, fault), m.alloc());
            if got != want {
                return Err(std::format!("{op:?}: allocator {got:?}, model {want:?}"));
            }
        }
        Op::Free(p) => {
            let (got, want) = (free(a, fault, p), m.free(p));
            if got != want {
                return Err(std::format!("{op:?}: allocator {got:?}, model {want:?}"));
            }
        }
    }
    let state: BTreeSet<usize> = (0..FRAMES).filter(|&i| a.used[i]).collect();
    if state != m.allocated {
        return Err(std::format!(
            "{op:?}: allocator state {state:?}, model {:?}",
            m.allocated
        ));
    }
    if a.allocated() != m.allocated.len() {
        return Err(std::format!("{op:?}: allocated() disagrees"));
    }
    Ok(())
}

/// Breadth-first search to `depth` operations; returns the number of distinct states reached,
/// or the first difference.
fn search(fault: Fault, depth: usize) -> Result<usize, String> {
    let start = A::new(BASE).unwrap();
    let mut seen: HashSet<[bool; FRAMES]> = HashSet::new();
    seen.insert(start.used);
    let mut frontier = std::vec![(start, Model::default())];
    for level in 1..=depth {
        let mut next = Vec::new();
        for (a, m) in &frontier {
            for op in ops() {
                let (mut a2, mut m2) = (a.clone(), m.clone());
                step(&mut a2, &mut m2, fault, op)
                    .map_err(|e| std::format!("depth {level}: {e}"))?;
                if seen.insert(a2.used) {
                    next.push((a2, m2));
                }
            }
        }
        frontier = next;
    }
    Ok(seen.len())
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    #[test]
    fn allocator_matches_the_model() {
        // Not vacuous: every one of the 2^4 bitmaps is reached.
        assert_eq!(search(Fault::None, DEPTH), Ok(1 << FRAMES));
    }

    fn rejected(fault: Fault) {
        assert!(search(fault, DEPTH).is_err(), "{fault:?} was not rejected");
    }

    #[test]
    fn rejects_free_accepting_an_unaligned_address() {
        rejected(Fault::FreeAcceptsUnaligned);
    }

    #[test]
    fn rejects_free_accepting_an_out_of_range_address() {
        rejected(Fault::FreeAcceptsOutOfRange);
    }

    #[test]
    fn rejects_a_double_free_succeeding() {
        rejected(Fault::DoubleFreeSucceeds);
    }

    #[test]
    fn rejects_alloc_returning_an_allocated_frame() {
        rejected(Fault::AllocReturnsAllocated);
    }

    #[test]
    fn rejects_alloc_skipping_a_free_frame() {
        rejected(Fault::AllocSkipsFree);
    }

    #[test]
    fn rejects_a_refused_free_mutating() {
        rejected(Fault::RefusedFreeMutates);
    }

    #[test]
    fn rejects_alloc_returning_an_unaligned_frame() {
        rejected(Fault::AllocUnaligned);
    }

    #[test]
    fn every_fault_is_listed() {
        // The match is exhaustive, so a new `Fault` variant fails to compile until whoever adds
        // it edits this match; the length assertion below then reminds them to extend `FAULTS`.
        fn index(fault: Fault) -> Option<usize> {
            match fault {
                Fault::None => None,
                Fault::FreeAcceptsUnaligned => Some(0),
                Fault::FreeAcceptsOutOfRange => Some(1),
                Fault::DoubleFreeSucceeds => Some(2),
                Fault::AllocReturnsAllocated => Some(3),
                Fault::AllocSkipsFree => Some(4),
                Fault::RefusedFreeMutates => Some(5),
                Fault::AllocUnaligned => Some(6),
            }
        }
        const _: () = assert!(FAULTS.len() == 7);
        for (i, fault) in FAULTS.into_iter().enumerate() {
            assert_eq!(index(fault), Some(i));
            rejected(fault);
        }
    }
}
