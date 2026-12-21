//! The invariants of spec §4.1 that hold on a single state: Q1, Q2, Q5 and Q6. Each returns the
//! first violation it finds.

use crate::model::{Kind, NDOM, NIL, NSLOTS, State, dom_of};

/// A violated invariant, with the row of §4.1 it belongs to.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Violation {
    /// Q1: a live slot, record or binding names an object whose memory was freed.
    Dangling,
    /// Q2: a slot was added after the destruction mark.
    AddedAfterMark,
    /// Q2: a destroyed domain is still named by a slot, record or binding.
    StillNamed,
    /// Q5: a record or binding outlived the slot it was made from.
    OrphanRecord,
    /// Q6: a slot is in two parents' child lists.
    TwoParents,
    /// Q6: the parent links form a cycle.
    Cycle,
    /// Q6: a parent link carries a stale generation.
    StaleGeneration,
    /// Q6: a parent or child link is not mirrored by the other end.
    BadLink,
    /// Q3: a notify bit is in no place the guest can find it.
    Q3Lost,
    /// Q3: more than one notify record is unread.
    Q3Duplicate,
    /// Q3: a run of the OR made more than *N* attempts.
    Q3Bound,
}

/// Q1: no live slot, record or binding names an object whose memory has been freed.
pub fn q1_no_dangling(s: &State) -> Result<(), Violation> {
    if s.domains.iter().any(|d| d.stale) {
        return Err(Violation::Dangling);
    }
    for (i, sl) in s.slots.iter().enumerate() {
        if !sl.live() {
            continue;
        }
        if s.domains[dom_of(i)].freed {
            return Err(Violation::Dangling);
        }
        if let Kind::Domain(d) = sl.kind
            && s.domains[d as usize].freed
        {
            return Err(Violation::Dangling);
        }
    }
    for l in s.records.iter().chain(s.bindings.iter()) {
        if l.live && s.domains[dom_of(l.slot as usize)].freed {
            return Err(Violation::Dangling);
        }
    }
    Ok(())
}

/// Q2: no add between the mark and the sweep, and nothing names a destroyed domain.
pub fn q2_no_add_after_mark(s: &State) -> Result<(), Violation> {
    if s.slots.iter().any(|sl| sl.live() && sl.added_after_mark) {
        return Err(Violation::AddedAfterMark);
    }
    for d in (0..NDOM).filter(|&d| s.domains[d].destroyed) {
        let named = s
            .slots
            .iter()
            .enumerate()
            .any(|(i, sl)| sl.live() && (sl.kind == Kind::Domain(d as u8) || dom_of(i) == d));
        let recorded = s
            .records
            .iter()
            .chain(s.bindings.iter())
            .any(|l| l.live && dom_of(l.slot as usize) == d);
        if named || recorded {
            return Err(Violation::StillNamed);
        }
    }
    Ok(())
}

/// Q5: every record and binding is backed by the live frame slot, at the generation, it was
/// made from.
pub fn q5_records_removed(s: &State) -> Result<(), Violation> {
    if s.notify.late_write {
        return Err(Violation::OrphanRecord);
    }
    for l in s.records.iter().chain(s.bindings.iter()).filter(|l| l.live) {
        let sl = &s.slots[l.slot as usize];
        if sl.kind != Kind::Frame || sl.gen_ != l.gen_ {
            return Err(Violation::OrphanRecord);
        }
    }
    Ok(())
}

/// Q6: one parent per live slot, no cycle, generations match.
pub fn q6_tree_consistent(s: &State) -> Result<(), Violation> {
    for i in 0..NSLOTS {
        let sl = &s.slots[i];
        if !sl.live() {
            continue;
        }
        if sl.parent != NIL {
            let p = sl.parent as usize;
            if p >= NSLOTS || !s.slots[p].live() {
                return Err(Violation::BadLink);
            }
            if sl.parent_gen != s.slots[p].gen_ {
                return Err(Violation::StaleGeneration);
            }
        }
        // the slot appears in exactly the child list of its parent
        let mut appearances = 0;
        let mut in_parents = false;
        for j in 0..NSLOTS {
            if !s.slots[j].live() {
                continue;
            }
            let mut c = s.slots[j].first_child;
            let mut n = 0;
            while c != NIL {
                if c as usize >= NSLOTS || !s.slots[c as usize].live() || n > NSLOTS {
                    return Err(Violation::BadLink);
                }
                if c as usize == i {
                    appearances += 1;
                    in_parents |= sl.parent as usize == j;
                }
                c = s.slots[c as usize].next_sibling;
                n += 1;
            }
        }
        if appearances > 1 {
            return Err(Violation::TwoParents);
        }
        if appearances != usize::from(sl.parent != NIL) || (appearances == 1 && !in_parents) {
            return Err(Violation::BadLink);
        }
        // no cycle through the parent links
        let mut p = sl.parent;
        let mut steps = 0;
        while p != NIL {
            if p as usize == i || steps > NSLOTS {
                return Err(Violation::Cycle);
            }
            p = s.slots[p as usize].parent;
            steps += 1;
        }
    }
    Ok(())
}

/// Every invariant of this module, in the order Q1, Q2, Q5, Q6.
pub fn check_all(s: &State) -> Result<(), Violation> {
    q1_no_dangling(s)?;
    q2_no_add_after_mark(s)?;
    q5_records_removed(s)?;
    q6_tree_consistent(s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::{Kind, NIL, R_ALL, State};

    #[test]
    fn q1_slot_naming_a_freed_object() {
        let mut s = State::mixed();
        assert_eq!(q1_no_dangling(&s), Ok(()));
        s.domains[1].freed = true; // the object is freed with slot 4 and the table still live
        assert_eq!(q1_no_dangling(&s), Err(Violation::Dangling));
    }

    #[test]
    fn q1_record_in_a_freed_domains_table() {
        let mut s = State::mixed();
        s.domains[1].freed = true;
        s.slots[1] = crate::model::Slot::empty(1);
        s.slots[4] = crate::model::Slot::empty(1);
        s.slots[6] = crate::model::Slot::empty(1);
        // slots gone, but the record and binding of domain 1's table remain
        s.records[0].gen_ = 1;
        assert_eq!(q1_no_dangling(&s), Err(Violation::Dangling));
    }

    #[test]
    fn q2_slot_added_after_the_mark() {
        let mut s = State::base();
        s.domains[1].being_destroyed = true;
        s.raw_add(6, Kind::Frame, Some(2), R_ALL);
        assert_eq!(q2_no_add_after_mark(&s), Err(Violation::AddedAfterMark));
    }

    #[test]
    fn q2_destroyed_domain_still_named() {
        let mut s = State::mixed();
        s.domains[1].being_destroyed = true;
        s.domains[1].destroyed = true;
        assert_eq!(q2_no_add_after_mark(&s), Err(Violation::StillNamed));
    }

    #[test]
    fn q5_record_outlives_its_slot() {
        let mut s = State::mixed();
        assert_eq!(q5_records_removed(&s), Ok(()));
        s.slots[6] = crate::model::Slot::empty(1); // deleted without removing the record
        assert_eq!(q5_records_removed(&s), Err(Violation::OrphanRecord));
    }

    #[test]
    fn q5_binding_outlives_its_slot() {
        let mut s = State::mixed();
        s.records[0].live = false;
        s.slots[6] = crate::model::Slot::empty(1);
        assert_eq!(q5_records_removed(&s), Err(Violation::OrphanRecord));
    }

    #[test]
    fn q6_two_parents() {
        let mut s = State::fan();
        assert_eq!(q6_tree_consistent(&s), Ok(()));
        // slot 3 is also in slot 4's child list
        s.slots[4].first_child = 3;
        s.slots[3].next_sibling = NIL;
        assert_eq!(q6_tree_consistent(&s), Err(Violation::TwoParents));
    }

    #[test]
    fn q6_cycle() {
        let mut s = State::base();
        s.raw_add(3, Kind::Frame, Some(2), R_ALL);
        s.raw_add(4, Kind::Frame, Some(3), R_ALL);
        // cut slots 3 and 4 from the tree and make each the other's parent and only child
        s.slots[2].first_child = NIL;
        s.slots[3].parent = 4;
        s.slots[3].first_child = 4;
        s.slots[3].next_sibling = NIL;
        s.slots[4].parent = 3;
        s.slots[4].first_child = 3;
        s.slots[4].next_sibling = NIL;
        assert_eq!(q6_tree_consistent(&s), Err(Violation::Cycle));
    }

    #[test]
    fn q6_stale_generation() {
        let mut s = State::chain();
        s.slots[2].gen_ += 1; // the parent was emptied and refilled; the link was not updated
        assert_eq!(q6_tree_consistent(&s), Err(Violation::StaleGeneration));
    }
}
