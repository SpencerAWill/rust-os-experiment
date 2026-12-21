//! Lock identities and the locks each call needs (spec §4.3). Lock ids are bits of a `u16`: ids
//! `0..NSLOTS` are slot locks (B3) or tree locks named by the tree's root slot (B2), and
//! `NSLOTS + d` is domain `d`'s table lock (B1, and the add serialisation of B2).

use crate::model::{NDOM, NIL, NREC, NSLOTS, State, dom_of};
use crate::program::Call;
use crate::steps::{CallState, Structure};
use crate::variants::Variant;

/// A set of locks or slots, a bit each.
pub type Mask = u16;

fn bit(i: usize) -> Mask {
    1 << i
}

/// Domain `d`'s table lock.
pub fn table_lock(d: usize) -> Mask {
    bit(NSLOTS + d)
}

/// The root of the tree slot `i` is in.
pub fn root_of(s: &State, i: usize) -> usize {
    let mut r = i;
    let mut n = 0;
    while s.slots[r].parent != NIL && n < NSLOTS {
        r = s.slots[r].parent as usize;
        n += 1;
    }
    r
}

/// Slot `i` and its ancestors.
pub fn path(s: &State, i: usize) -> Mask {
    let mut m = 0;
    let mut p = i as u8;
    let mut n = 0;
    while p != NIL && n <= NSLOTS {
        m |= bit(p as usize);
        p = s.slots[p as usize].parent;
        n += 1;
    }
    m
}

/// Slot `i`, its parent and its children: what a removal of `i` writes.
pub fn closure1(s: &State, i: usize) -> Mask {
    let mut m = bit(i);
    if s.slots[i].parent != NIL {
        m |= bit(s.slots[i].parent as usize);
    }
    for c in s.children(i) {
        if c != NIL {
            m |= bit(c as usize);
        }
    }
    m
}

/// What a destroy unit of domain `d` may touch: every slot naming it, every slot of its table
/// (empty ones too, an add may be aimed at them), and the neighbours of the live ones.
pub fn destroy_touched(s: &State, d: usize) -> Mask {
    let mut m = 0;
    for (i, sl) in s.slots.iter().enumerate() {
        if sl.kind == crate::model::Kind::Domain(d as u8) || dom_of(i) == d {
            m |= bit(i);
        }
    }
    let base = m;
    for i in 0..NSLOTS {
        if base & bit(i) != 0 && s.slots[i].live() {
            m |= closure1(s, i);
        }
    }
    m
}

/// A leaf of the subtree under `x` (not `x` itself), or `None`.
pub fn leaf_below(s: &State, x: usize) -> Option<usize> {
    let mut c = s.slots[x].first_child;
    if c == NIL {
        return None;
    }
    let mut n = 0;
    while s.slots[c as usize].first_child != NIL && n < NSLOTS {
        c = s.slots[c as usize].first_child;
        n += 1;
    }
    Some(c as usize)
}

/// The locks of `structure` that cover the slots in `slots`.
pub fn to_locks(structure: Structure, s: &State, slots: Mask) -> Mask {
    let mut m = 0;
    for i in (0..NSLOTS).filter(|&i| slots & bit(i) != 0) {
        match structure {
            Structure::A => {}
            Structure::B1 => m |= table_lock(dom_of(i)),
            Structure::B2 => {
                if s.slots[i].live() {
                    m |= bit(root_of(s, i));
                }
            }
            Structure::B3 => m |= bit(i),
        }
    }
    m
}

/// The locks the next step of `call` needs, with `cs` its place in the call. A call holds what
/// it took until its last step, so a step needs only what it has not taken.
///
/// B1 (ADR 0007 decision 7): a derive takes its destination's table, which serialises the add
/// with a destroy's mark; it reads the source and the ancestors without a lock (I.6). Every other
/// call takes the tables of the slots it changes. B2: the tree of the source or slot, and for an
/// add the destination's table. B3: the slots a call reads or changes, ancestor path of a
/// derive's source included.
pub fn need(structure: Structure, variant: Variant, s: &State, call: Call, cs: &CallState) -> Mask {
    use Structure::{B1, B2, B3};
    let ok = |i: u8| (i as usize) < NSLOTS;
    let slot = |i: u8| to_locks(structure, s, bit(i as usize));
    match call {
        Call::Derive { src, dst, .. } => {
            if !ok(src) || !ok(dst) {
                return 0;
            }
            if cs.ph != 0 {
                // the variant of Q7 takes the source's table second, after the destination's
                return if variant == Variant::OppositeOrder && structure == B1 {
                    table_lock(dom_of(src as usize))
                } else {
                    0
                };
            }
            match structure {
                B1 => table_lock(dom_of(dst as usize)),
                B2 => slot(src) | table_lock(dom_of(dst as usize)),
                B3 => path(s, src as usize) | bit(dst as usize),
                Structure::A => 0,
            }
        }
        Call::Delete(i) => {
            if !ok(i) {
                return 0;
            }
            to_locks(structure, s, closure1(s, i as usize))
        }
        Call::Revoke { x, budget } => {
            if !ok(x) {
                return 0;
            }
            if cs.ph == 0 {
                return slot(x);
            }
            if cs.units >= budget {
                return 0;
            }
            let Some(leaf) = leaf_below(s, x as usize) else {
                return 0;
            };
            let mut slots = closure1(s, leaf);
            let mut extra = 0;
            if let crate::model::Kind::Domain(d) = s.slots[leaf].kind
                && !s.domains[d as usize].destroyed
            {
                slots |= destroy_touched(s, d as usize);
                if structure != B3 {
                    extra = table_lock(d as usize);
                }
            }
            to_locks(structure, s, slots) | extra
        }
        Call::Destroy { d, .. } => {
            // the variant of Q2 sets the mark with no lock taken
            if d as usize >= NDOM || variant == Variant::MarkOutside {
                return 0;
            }
            let extra = if structure == B3 {
                0
            } else {
                table_lock(d as usize)
            };
            to_locks(structure, s, destroy_touched(s, d as usize)) | extra
        }
        Call::Map(i) | Call::SetEventQueue(i) => {
            if !ok(i) {
                return 0;
            }
            match structure {
                B2 => slot(i) | table_lock(dom_of(i as usize)),
                _ => slot(i),
            }
        }
        Call::Unmap(r) => {
            if r as usize >= NREC || !s.records[r as usize].live {
                return 0;
            }
            slot(s.records[r as usize].slot)
        }
        // the lookup is the access outside the locks
        Call::Peek(_) => 0,
        // the notify protocol has its own per-queue lock (`notify`), not a structure's
        Call::Notify { .. }
        | Call::Consume
        | Call::GuestSwap
        | Call::GuestStoreCons
        | Call::GuestOr { .. } => 0,
    }
}
