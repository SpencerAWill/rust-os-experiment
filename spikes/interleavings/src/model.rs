//! The capability table, the derivation tree and the domain object (spec §4.2), with the
//! sequential operations of ADR 0007 decisions 4, 5, 7 and 9. A slot is a flat index over both
//! domains' tables; a slot reference is that index plus a generation. Types are this spike's own.

/// Number of domains: the owner (0) and a child (1).
pub const NDOM: usize = 2;
/// Slots in each domain's table.
pub const SLOTS_PER_DOM: usize = 6;
/// Slots over all tables; a slot is named by its index in `0..NSLOTS`.
pub const NSLOTS: usize = NDOM * SLOTS_PER_DOM;
/// Mapping records the model has room for.
pub const NREC: usize = 4;
/// The derivation depth limit: a root has depth 0, and a derive below depth `MAX_DEPTH` fails.
pub const MAX_DEPTH: u8 = 3;
/// "No slot" in a link field.
pub const NIL: u8 = 255;

/// Right to derive from a slot.
pub const R_DERIVE: u8 = 1;
/// Right to map a frame.
pub const R_MAP: u8 = 2;
/// Right to read a frame.
pub const R_READ: u8 = 4;
/// Right to write a frame.
pub const R_WRITE: u8 = 8;
/// Every right.
pub const R_ALL: u8 = 15;

/// What a slot names.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    /// Nothing; the slot is free.
    Empty,
    /// A memory range.
    Memory,
    /// A frame (a mapping record and a queue binding hang off it).
    Frame,
    /// A domain, by index (the original capability or a copy).
    Domain(u8),
}

/// One table slot, with its place in the derivation tree.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Slot {
    /// What the slot names.
    pub kind: Kind,
    /// Parent slot, or `NIL` for a root.
    pub parent: u8,
    /// The parent's generation when the link was made.
    pub parent_gen: u8,
    /// First child, or `NIL`.
    pub first_child: u8,
    /// Next sibling in the parent's child list, or `NIL`.
    pub next_sibling: u8,
    /// Generation, bumped each time the slot is emptied.
    pub gen_: u8,
    /// Rights (`R_*` bits).
    pub rights: u8,
    /// A revoke of this slot is unfinished.
    pub mark: bool,
    /// This is a domain's original capability.
    pub original: bool,
    /// The slot was added after its domain's destruction mark was set (a violation, Q2).
    pub added_after_mark: bool,
}

impl Slot {
    /// An empty slot of generation `gen_`.
    pub const fn empty(gen_: u8) -> Self {
        Slot {
            kind: Kind::Empty,
            parent: NIL,
            parent_gen: 0,
            first_child: NIL,
            next_sibling: NIL,
            gen_,
            rights: 0,
            mark: false,
            original: false,
            added_after_mark: false,
        }
    }

    /// Whether the slot holds a capability.
    pub fn live(&self) -> bool {
        self.kind != Kind::Empty
    }
}

/// A domain object (spec §4.2).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Domain {
    /// The destruction mark: set by the first destroy unit.
    pub being_destroyed: bool,
    /// The sweep's last unit has run.
    pub destroyed: bool,
    /// The object's memory has been freed (an access after this is the Q1 violation).
    pub freed: bool,
    /// A step touched the object's memory after it was freed (Q1; see [`State::touch`]).
    pub stale: bool,
    /// The domain's insert window is open (others may derive into its table).
    pub window: bool,
    /// The slot of the original capability, or `NIL`.
    pub original: u8,
    /// The copy slot the first destroy came through, or `NIL`.
    pub copy_slot: u8,
}

impl Domain {
    const fn new() -> Self {
        Domain {
            being_destroyed: false,
            destroyed: false,
            freed: false,
            stale: false,
            window: true,
            original: NIL,
            copy_slot: NIL,
        }
    }
}

/// A record or binding about a frame slot, kept in the table of the domain that holds the slot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Link {
    /// In use.
    pub live: bool,
    /// The frame's slot.
    pub slot: u8,
    /// The slot's generation when the record was made.
    pub gen_: u8,
}

impl Link {
    /// An unused record.
    pub const fn none() -> Self {
        Link {
            live: false,
            slot: NIL,
            gen_: 0,
        }
    }
}

/// The notify word, the ring and the core's own notify state (G.3 item 3). Operations on these
/// come with the notify protocol, a later step.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct Notify {
    /// The guest-visible pending word.
    pub word: u32,
    /// The ring's producer index, as the guest sees it.
    pub ring_prod: u32,
    /// The ring's consumer index, stored by the guest.
    pub ring_cons: u32,
    /// Bits the core holds, not yet in the word or a record.
    pub unpublished: u32,
    /// Position of the last notify record the core wrote.
    pub last_record: u32,
    /// The core's own producer index.
    pub core_prod: u32,
    /// A delivery wrote to the frame its queue was bound to after the binding was removed (Q5).
    pub late_write: bool,
}

/// A failed call.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Error {
    /// The slot is empty or out of range.
    BadSlot,
    /// The destination slot is not empty.
    Occupied,
    /// The destination domain's insert window is closed.
    NoWindow,
    /// The domain is being destroyed, or the capability names one that is.
    BeingDestroyed,
    /// A revoke of the slot or an ancestor is unfinished.
    RevokeInProgress,
    /// The derivation depth limit.
    DepthLimit,
    /// The derive asks for rights the source lacks.
    RightsExceed,
    /// The slot lacks the right the call needs.
    NoRight,
    /// A memory range with children: revoke it first.
    HasChildren,
    /// A domain's original capability: use destroy.
    UseDestroy,
    /// The slot is not of the kind the call needs.
    BadKind,
    /// No room for another record.
    Full,
    /// No such record.
    BadRecord,
    /// The domain is not destroyed yet.
    NotDestroyed,
}

/// How far a stepped call got.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Progress {
    /// Finished.
    Done,
    /// Re-issue the call.
    NotFinished,
}

/// The whole model state. `Copy`, fixed-size.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct State {
    /// The two tables, flat.
    pub slots: [Slot; NSLOTS],
    /// The domain objects.
    pub domains: [Domain; NDOM],
    /// Mapping records.
    pub records: [Link; NREC],
    /// The event-queue binding of each domain's context.
    pub bindings: [Link; NDOM],
    /// The notify word, ring and core state.
    pub notify: Notify,
}

/// The domain whose table holds slot `i`.
pub fn dom_of(i: usize) -> usize {
    i / SLOTS_PER_DOM
}

impl State {
    /// Empty tables, two domains.
    pub fn empty() -> Self {
        State {
            slots: [Slot::empty(0); NSLOTS],
            domains: [Domain::new(); NDOM],
            records: [Link::none(); NREC],
            bindings: [Link::none(); NDOM],
            notify: Notify {
                word: 0,
                ring_prod: 0,
                ring_cons: 0,
                unpublished: 0,
                last_record: 0,
                core_prod: 0,
                late_write: false,
            },
        }
    }

    /// Put a capability in slot `idx` under `parent`, with no checks (a constructor for initial
    /// states and hand-built tests; broken variants use it to add past a refusal).
    pub fn raw_add(&mut self, idx: usize, kind: Kind, parent: Option<usize>, rights: u8) {
        let gen_ = self.slots[idx].gen_;
        let mut slot = Slot::empty(gen_);
        slot.kind = kind;
        slot.rights = rights;
        slot.added_after_mark = self.domains[dom_of(idx)].being_destroyed;
        if let Some(p) = parent {
            slot.parent = p as u8;
            slot.parent_gen = self.slots[p].gen_;
            slot.next_sibling = self.slots[p].first_child;
            self.slots[p].first_child = idx as u8;
        }
        self.slots[idx] = slot;
    }

    /// A step reads or writes the memory of slot `i`'s table. After the free that is the Q1
    /// violation, recorded in the domain.
    pub fn touch(&mut self, i: usize) {
        let d = &mut self.domains[dom_of(i)];
        if d.freed {
            d.stale = true;
        }
    }

    /// Add a mapping record for the frame in `slot`, with no checks.
    pub fn raw_record(&mut self, slot: usize) {
        let link = Link {
            live: true,
            slot: slot as u8,
            gen_: self.slots[slot].gen_,
        };
        if let Some(r) = self.records.iter_mut().find(|r| !r.live) {
            *r = link;
        }
    }

    /// Bind the event queue of `slot`'s domain to the frame in `slot`, with no checks.
    pub fn raw_bind(&mut self, slot: usize) {
        self.bindings[dom_of(slot)] = Link {
            live: true,
            slot: slot as u8,
            gen_: self.slots[slot].gen_,
        };
    }

    /// Depth of the slot's chain of parents (a root is 0). Stops at `NSLOTS` on a cycle.
    pub fn depth(&self, i: usize) -> u8 {
        let mut d = 0;
        let mut p = self.slots[i].parent;
        while p != NIL && (d as usize) < NSLOTS {
            d += 1;
            p = self.slots[p as usize].parent;
        }
        d
    }

    /// Whether `i` or an ancestor has its revoke mark set.
    pub fn marked_above(&self, i: usize) -> bool {
        let mut p = i as u8;
        let mut steps = 0;
        while p != NIL && steps <= NSLOTS {
            if self.slots[p as usize].mark {
                return true;
            }
            p = self.slots[p as usize].parent;
            steps += 1;
        }
        false
    }

    /// The children of `i`, in list order, `NIL`-padded.
    pub fn children(&self, i: usize) -> [u8; NSLOTS] {
        let mut out = [NIL; NSLOTS];
        let mut c = self.slots[i].first_child;
        let mut n = 0;
        while c != NIL && n < NSLOTS {
            out[n] = c;
            n += 1;
            c = self.slots[c as usize].next_sibling;
        }
        out
    }

    fn unlink_from_parent(&mut self, i: usize) {
        let p = self.slots[i].parent;
        if p == NIL {
            return;
        }
        let next = self.slots[i].next_sibling;
        if self.slots[p as usize].first_child == i as u8 {
            self.slots[p as usize].first_child = next;
            return;
        }
        let mut c = self.slots[p as usize].first_child;
        let mut n = 0;
        while c != NIL && n < NSLOTS {
            if self.slots[c as usize].next_sibling == i as u8 {
                self.slots[c as usize].next_sibling = next;
                return;
            }
            c = self.slots[c as usize].next_sibling;
            n += 1;
        }
    }

    /// Take the slot out of its parent's list and empty it, re-attaching its children to its
    /// parent and removing the records and bindings recorded in it (ADR 0007 decision 4).
    pub fn remove_slot(&mut self, i: usize) {
        let old = self.slots[i];
        self.remove_slot_under(i, old.parent, old.parent_gen);
    }

    /// [`State::remove_slot`] with the children re-attached to `parent` (generation
    /// `parent_gen`) instead of the slot's own parent. A parent that was read earlier and has
    /// been deleted since is the broken variant of Q6.
    pub fn remove_slot_under(&mut self, i: usize, parent: u8, parent_gen: u8) {
        let old = self.slots[i];
        let mut c = old.first_child;
        while c != NIL {
            let ci = c as usize;
            let next = self.slots[ci].next_sibling;
            self.slots[ci].parent = parent;
            self.slots[ci].parent_gen = parent_gen;
            if parent != NIL {
                let p = parent as usize;
                self.slots[ci].next_sibling = self.slots[p].first_child;
                self.slots[p].first_child = c;
            } else {
                self.slots[ci].next_sibling = NIL;
            }
            c = next;
        }
        // the children were pushed in front of the parent's list, `i` is still in it
        self.slots[i].first_child = NIL;
        self.unlink_from_parent(i);
        for r in self.records.iter_mut() {
            if r.live && r.slot as usize == i {
                r.live = false;
            }
        }
        for b in self.bindings.iter_mut() {
            if b.live && b.slot as usize == i {
                b.live = false;
            }
        }
        for d in self.domains.iter_mut() {
            if d.original == i as u8 {
                d.original = NIL;
            }
            if d.copy_slot == i as u8 {
                d.copy_slot = NIL;
            }
        }
        self.slots[i] = Slot::empty(old.gen_.wrapping_add(1));
    }

    fn add_frame(&mut self, kind: Kind, idx: usize, parent: usize) {
        self.raw_add(idx, kind, Some(parent), R_ALL);
    }

    /// The base state: the owner holds a memory range (slot 0), the child domain's original
    /// capability (slot 1, with the domain's object and table drawn from the range) and a frame
    /// capability (slot 2), all children of the range. Both windows are open.
    pub fn base() -> Self {
        let mut s = Self::empty();
        s.raw_add(0, Kind::Memory, None, R_ALL);
        s.raw_add(1, Kind::Domain(1), Some(0), R_ALL);
        s.slots[1].original = true;
        s.domains[1].original = 1;
        s.raw_add(2, Kind::Frame, Some(0), R_ALL);
        s
    }

    /// A chain of frames to the depth limit: slots 2, 3, 4 (depths 1 to 3).
    pub fn chain() -> Self {
        let mut s = Self::base();
        s.add_frame(Kind::Frame, 3, 2);
        s.add_frame(Kind::Frame, 4, 3);
        s
    }

    /// A fan of six children under slot 2: owner slots 3 to 5 and child slots 6 to 8.
    pub fn fan() -> Self {
        let mut s = Self::base();
        for i in [3, 4, 5, 6, 7, 8] {
            s.add_frame(Kind::Frame, i, 2);
        }
        s
    }

    /// A mixed tree: a copy of the child's domain capability held by the owner (slot 4), a frame
    /// in the child's table (slot 6) with a mapping record and an event-queue binding.
    pub fn mixed() -> Self {
        let mut s = Self::base();
        s.add_frame(Kind::Frame, 3, 2);
        s.raw_add(4, Kind::Domain(1), Some(1), R_ALL);
        s.add_frame(Kind::Frame, 6, 3);
        s.raw_record(6);
        s.raw_bind(6);
        s
    }

    /// Derive `dst` from `src` with `rights` (decisions 4, 5, 7).
    pub fn derive(&mut self, src: usize, dst: usize, rights: u8) -> Result<(), Error> {
        if src >= NSLOTS || dst >= NSLOTS || !self.slots[src].live() {
            return Err(Error::BadSlot);
        }
        if self.slots[dst].live() {
            return Err(Error::Occupied);
        }
        let dd = dom_of(dst);
        if dd != dom_of(src) && !self.domains[dd].window {
            return Err(Error::NoWindow);
        }
        if self.domains[dd].being_destroyed {
            return Err(Error::BeingDestroyed);
        }
        if let Kind::Domain(d) = self.slots[src].kind
            && self.domains[d as usize].being_destroyed
        {
            return Err(Error::BeingDestroyed);
        }
        if self.marked_above(src) {
            return Err(Error::RevokeInProgress);
        }
        if self.depth(src) >= MAX_DEPTH {
            return Err(Error::DepthLimit);
        }
        let have = self.slots[src].rights;
        if have & R_DERIVE == 0 {
            return Err(Error::NoRight);
        }
        if rights & !have != 0 {
            return Err(Error::RightsExceed);
        }
        let kind = self.slots[src].kind;
        self.raw_add(dst, kind, Some(src), rights);
        Ok(())
    }

    /// Delete the capability in `i`; its children go to its parent (decision 4).
    pub fn delete(&mut self, i: usize) -> Result<(), Error> {
        if i >= NSLOTS || !self.slots[i].live() {
            return Err(Error::BadSlot);
        }
        if self.slots[i].original {
            return Err(Error::UseDestroy);
        }
        if self.slots[i].kind == Kind::Memory && self.slots[i].first_child != NIL {
            return Err(Error::HasChildren);
        }
        self.remove_slot(i);
        Ok(())
    }

    /// A leaf of the subtree under `x` (not `x` itself), or `None`.
    pub fn leaf_below(&self, x: usize) -> Option<usize> {
        let mut c = self.slots[x].first_child;
        if c == NIL {
            return None;
        }
        let mut n = 0;
        while self.slots[c as usize].first_child != NIL && n < NSLOTS {
            c = self.slots[c as usize].first_child;
            n += 1;
        }
        Some(c as usize)
    }

    /// One revoke call on `x`: mark it, delete up to `budget` descendants, leaves first. A
    /// descendant that names a domain not yet destroyed is destroyed, one unit per step.
    pub fn revoke_unit(&mut self, x: usize, budget: usize) -> Result<Progress, Error> {
        if x >= NSLOTS || !self.slots[x].live() {
            return Err(Error::BadSlot);
        }
        self.slots[x].mark = true;
        for _ in 0..budget {
            let Some(leaf) = self.leaf_below(x) else {
                break;
            };
            match self.slots[leaf].kind {
                Kind::Domain(d) if !self.domains[d as usize].destroyed => {
                    let via = if self.slots[leaf].original {
                        NIL
                    } else {
                        leaf as u8
                    };
                    self.destroy_unit(d as usize, via)?;
                }
                _ => self.remove_slot(leaf),
            }
        }
        if self.slots[x].first_child == NIL {
            self.slots[x].mark = false;
            Ok(Progress::Done)
        } else {
            Ok(Progress::NotFinished)
        }
    }

    /// One unit of destroying domain `d`; `via` is the slot of the copy the call came through, or
    /// `NIL` when it came through the original.
    pub fn destroy_unit(&mut self, d: usize, via: u8) -> Result<Progress, Error> {
        if d >= NDOM {
            return Err(Error::BadSlot);
        }
        if self.domains[d].destroyed {
            return Ok(Progress::Done);
        }
        if via != NIL {
            let v = via as usize;
            if v >= NSLOTS || self.slots[v].kind != Kind::Domain(d as u8) {
                return Err(Error::BadSlot);
            }
        }
        if !self.domains[d].being_destroyed {
            self.domains[d].being_destroyed = true;
            if via != NIL && !self.slots[via as usize].original {
                self.domains[d].copy_slot = via;
            }
        }
        let keep = |s: &State, i: usize| s.slots[i].original || s.domains[d].copy_slot == i as u8;
        // 1: a copy of the domain capability in any table, except the one recorded
        for i in 0..NSLOTS {
            if self.slots[i].kind == Kind::Domain(d as u8) && !keep(self, i) {
                self.remove_slot(i);
                return Ok(Progress::NotFinished);
            }
        }
        // 2: whatever the domain's own table still holds
        for i in d * SLOTS_PER_DOM..(d + 1) * SLOTS_PER_DOM {
            if self.slots[i].live() && !keep(self, i) {
                self.remove_slot(i);
                return Ok(Progress::NotFinished);
            }
        }
        // 3: the recorded copy and the original go last, with the sweep
        for i in 0..NSLOTS {
            if self.slots[i].kind == Kind::Domain(d as u8) {
                self.remove_slot(i);
            }
        }
        self.domains[d].destroyed = true;
        Ok(Progress::Done)
    }

    /// Free the destroyed domain's object (the reclamation point; the choice of when is a later
    /// step's).
    pub fn free_object(&mut self, d: usize) -> Result<(), Error> {
        if d >= NDOM || !self.domains[d].destroyed {
            return Err(Error::NotDestroyed);
        }
        self.domains[d].freed = true;
        Ok(())
    }

    /// Map the frame in `i`: add a record in its domain's table.
    pub fn map(&mut self, i: usize) -> Result<(), Error> {
        self.check_frame(i, R_MAP)?;
        if self.records.iter().all(|r| r.live) {
            return Err(Error::Full);
        }
        self.raw_record(i);
        Ok(())
    }

    fn check_frame(&self, i: usize, right: u8) -> Result<(), Error> {
        if i >= NSLOTS || !self.slots[i].live() {
            return Err(Error::BadSlot);
        }
        if self.slots[i].kind != Kind::Frame {
            return Err(Error::BadKind);
        }
        if self.slots[i].rights & right == 0 {
            return Err(Error::NoRight);
        }
        if self.domains[dom_of(i)].being_destroyed {
            return Err(Error::BeingDestroyed);
        }
        Ok(())
    }

    /// Remove mapping record `r`.
    pub fn unmap(&mut self, r: usize) -> Result<(), Error> {
        if r >= NREC || !self.records[r].live {
            return Err(Error::BadRecord);
        }
        self.records[r].live = false;
        Ok(())
    }

    /// Bind the event queue of `i`'s domain to the frame in `i`.
    pub fn set_event_queue(&mut self, i: usize) -> Result<(), Error> {
        self.check_frame(i, R_READ)?;
        self.raw_bind(i);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::invariants::check_all;

    #[test]
    fn initial_states_hold_every_invariant() {
        for s in [State::base(), State::chain(), State::fan(), State::mixed()] {
            assert_eq!(check_all(&s), Ok(()));
        }
        // the bounds the code enforces are reached by an initial state (spikes-8)
        assert_eq!(State::chain().depth(4), MAX_DEPTH);
        assert_eq!(
            State::fan().children(2)[..6]
                .iter()
                .filter(|&&c| c != NIL)
                .count(),
            6
        );
        let m = State::mixed();
        assert_eq!(m.slots[4].kind, Kind::Domain(1));
        assert!(m.records[0].live && m.bindings[1].live);
    }

    #[test]
    fn derive_refused_below_a_marked_slot() {
        let mut s = State::chain();
        s.slots[2].mark = true;
        // the marked slot itself and a descendant: refused
        assert_eq!(s.derive(2, 5, R_ALL), Err(Error::RevokeInProgress));
        assert_eq!(s.derive(3, 5, R_ALL), Err(Error::RevokeInProgress));
        assert_eq!(s.slots[5].kind, Kind::Empty);
        // not below it: allowed
        assert_eq!(s.derive(0, 5, R_ALL), Ok(()));
        assert_eq!(s.slots[5].parent, 0);
    }

    #[test]
    fn derive_refusals() {
        let mut s = State::chain();
        assert_eq!(s.derive(4, 5, R_ALL), Err(Error::DepthLimit));
        assert_eq!(s.derive(2, 3, R_ALL), Err(Error::Occupied));
        assert_eq!(s.derive(9, 5, R_ALL), Err(Error::BadSlot));
        s.slots[3].rights = R_DERIVE | R_MAP;
        assert_eq!(s.derive(3, 5, R_READ), Err(Error::RightsExceed));
        assert_eq!(s.derive(3, 5, R_MAP), Ok(()));
        assert_eq!(s.slots[5].rights, R_MAP);
        s.domains[1].window = false;
        assert_eq!(s.derive(2, 6, R_ALL), Err(Error::NoWindow));
        s.domains[1].window = true;
        s.domains[1].being_destroyed = true;
        assert_eq!(s.derive(2, 6, R_ALL), Err(Error::BeingDestroyed));
        // a copy of the domain capability of a domain being destroyed
        let mut s = State::chain();
        s.domains[1].being_destroyed = true;
        assert_eq!(s.derive(1, 5, R_ALL), Err(Error::BeingDestroyed));
    }

    #[test]
    fn delete_reattaches_children_to_the_parent() {
        let mut s = State::chain();
        assert_eq!(s.delete(3), Ok(()));
        assert_eq!(s.slots[3].kind, Kind::Empty);
        assert_eq!(s.slots[3].gen_, 1);
        assert_eq!(s.slots[4].parent, 2);
        assert_eq!(s.slots[4].parent_gen, s.slots[2].gen_);
        assert!(s.children(2).contains(&4));
        assert!(!s.children(2).contains(&3));
        assert_eq!(check_all(&s), Ok(()));
    }

    #[test]
    fn delete_of_a_root_child_makes_roots() {
        let mut s = State::base();
        s.raw_add(5, Kind::Frame, None, R_ALL);
        s.raw_add(3, Kind::Frame, Some(5), R_ALL);
        assert_eq!(s.delete(5), Ok(()));
        assert_eq!(s.slots[3].parent, NIL);
        assert_eq!(check_all(&s), Ok(()));
    }

    #[test]
    fn delete_of_an_original_fails_use_destroy() {
        let mut s = State::base();
        assert_eq!(s.delete(1), Err(Error::UseDestroy));
        assert_eq!(s.slots[1].kind, Kind::Domain(1));
    }

    #[test]
    fn delete_of_a_memory_range_with_children_fails() {
        let mut s = State::base();
        assert_eq!(s.delete(0), Err(Error::HasChildren));
        assert!(s.slots[0].live());
    }

    #[test]
    fn delete_removes_the_records_of_the_slot() {
        let mut s = State::mixed();
        assert_eq!(s.delete(6), Ok(()));
        assert!(!s.records[0].live);
        assert!(!s.bindings[1].live);
        assert_eq!(check_all(&s), Ok(()));
    }

    #[test]
    fn revoke_deletes_descendants_in_bounded_units() {
        let mut s = State::fan();
        assert_eq!(s.revoke_unit(2, 2), Ok(Progress::NotFinished));
        assert!(s.slots[2].mark);
        assert_eq!(s.children(2).iter().filter(|&&c| c != NIL).count(), 4);
        assert_eq!(s.revoke_unit(2, 2), Ok(Progress::NotFinished));
        assert_eq!(s.revoke_unit(2, 2), Ok(Progress::Done));
        assert!(!s.slots[2].mark);
        assert!(s.slots[2].live());
        assert_eq!(s.children(2)[0], NIL);
        assert_eq!(check_all(&s), Ok(()));
    }

    #[test]
    fn destroy_sweeps_copies_table_and_original() {
        let mut s = State::mixed();
        s.raw_add(7, Kind::Frame, Some(6), R_ALL);
        assert_eq!(s.destroy_unit(1, 4), Ok(Progress::NotFinished));
        assert!(s.domains[1].being_destroyed);
        assert_eq!(s.domains[1].copy_slot, 4);
        // from the mark on, adds to the domain fail
        assert_eq!(s.derive(2, 8, R_ALL), Err(Error::BeingDestroyed));
        let live = (6..NSLOTS)
            .find(|&i| s.slots[i].kind == Kind::Frame)
            .unwrap();
        assert_eq!(s.map(live), Err(Error::BeingDestroyed));
        let mut units = 0;
        while s.destroy_unit(1, 4) == Ok(Progress::NotFinished) {
            units += 1;
            assert!(units < 20);
        }
        assert!(s.domains[1].destroyed);
        assert_eq!(s.slots[1].kind, Kind::Empty);
        assert_eq!(s.slots[4].kind, Kind::Empty);
        assert!(s.slots[6..].iter().all(|x| !x.live()));
        assert!(s.records.iter().all(|r| !r.live));
        assert_eq!(check_all(&s), Ok(()));
        assert_eq!(s.free_object(1), Ok(()));
        assert!(s.domains[1].freed);
        assert_eq!(check_all(&s), Ok(()));
    }

    #[test]
    fn free_needs_a_finished_destroy() {
        let mut s = State::base();
        assert_eq!(s.free_object(1), Err(Error::NotDestroyed));
        assert!(!s.domains[1].freed);
    }

    #[test]
    fn revoke_of_a_memory_range_destroys_the_domain() {
        let mut s = State::mixed();
        let mut calls = 0;
        while s.revoke_unit(0, 1) == Ok(Progress::NotFinished) {
            calls += 1;
            assert!(calls < 40);
            assert_eq!(check_all(&s), Ok(()));
        }
        assert!(s.domains[1].destroyed);
        assert!(s.slots[1..].iter().all(|x| !x.live()));
    }

    #[test]
    fn map_and_set_event_queue_record_the_frame() {
        let mut s = State::base();
        assert_eq!(s.map(2), Ok(()));
        assert!(s.records[0].live && s.records[0].slot == 2);
        assert_eq!(s.map(1), Err(Error::BadKind));
        assert_eq!(s.set_event_queue(2), Ok(()));
        assert!(s.bindings[0].live && s.bindings[0].slot == 2);
        assert_eq!(s.unmap(0), Ok(()));
        assert!(!s.records[0].live);
        assert_eq!(s.unmap(0), Err(Error::BadRecord));
    }
}
