//! The table: slots, the one lookup, root insertion and inspect.

use super::{Kind, Rights};
use abi::{CapRef, Error};
#[cfg(test)]
use core::cell::Cell;

/// The reserved index meaning "no slot" in a link.
const NONE: u32 = u32::MAX;

/// The deepest derivation depth a capability may have; a source at this depth cannot derive.
/// Revisit with revoke, whose walk it bounds.
pub const MAX_DEPTH: u8 = 8;

/// What a slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(Hash))]
enum State {
    /// No capability; `generation` is the one the next capability will have.
    Empty,
    /// Used up its generations: never refilled.
    Retired,
    /// Holds a capability.
    Full,
}

/// One slot of a [`Table`]: empty, retired or full. Opaque; make empty ones with
/// [`Slot::EMPTY`] and let [`Table::new`] reset them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(Hash))]
pub struct Slot {
    state: State,
    generation: u32,
    kind: Kind,
    base: u64,
    length: u64,
    rights: Rights,
    parent: u32,
    first_child: u32,
    prev: u32,
    next: u32,
    depth: u8,
    carved: u64,
}

impl Slot {
    /// An empty slot, to fill a slice with before [`Table::new`].
    pub const EMPTY: Self = Self::empty(1);

    const fn empty(generation: u32) -> Self {
        Self {
            state: State::Empty,
            generation,
            kind: Kind::MemoryRange,
            base: 0,
            length: 0,
            rights: Rights::EMPTY,
            parent: NONE,
            first_child: NONE,
            prev: NONE,
            next: NONE,
            depth: 0,
            carved: 0,
        }
    }
}

/// What [`Table::inspect`] reports about a live capability.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Info {
    /// The kind.
    pub kind: Kind,
    /// First address of the range; `Some` only if the rights contain the address right.
    pub base: Option<u64>,
    /// Length of the range.
    pub length: u64,
    /// The rights.
    pub rights: Rights,
    /// The sum of the lengths of the children's ranges.
    pub carved: u64,
    /// The parent's slot index in this table; `None` for a root. Not a working reference.
    pub parent: Option<u32>,
    /// Derivation depth; a root is 0.
    pub depth: u8,
}

/// A capability table over a slice of slots the caller owns.
#[derive(Debug)]
pub struct Table<'a> {
    slots: &'a mut [Slot],
    #[cfg(test)]
    accesses: Cell<u32>,
    #[cfg(test)]
    fault: Fault,
}

/// Test only: a deliberate defect of the table, for the reference-model comparison to find.
/// Production code has no such field.
#[cfg(test)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Fault {
    /// Correct behaviour.
    None,
    /// Delete skips the children check.
    DeleteSkipsChildrenCheck,
    /// Derive skips the overlap check.
    DeriveSkipsOverlap,
    /// Derive skips the rights subset check.
    DeriveSkipsRightsSubset,
    /// Delete does not raise the generation.
    DeleteKeepsGeneration,
    /// The lookup ignores the generation.
    LookupIgnoresGeneration,
    /// Delete does not lower the parent's `carved`.
    DeleteKeepsCarved,
    /// Derive ignores the missing derive right.
    DeriveIgnoresDeriveRight,
    /// Derive skips the inside-the-source check.
    DeriveSkipsInsideSource,
    /// Derive stores a child without the address right one unit above its true base when that
    /// stays inside the source; `inspect` hides the base of such a child.
    DeriveStoresWrongBase,
}

#[cfg(test)]
impl Table<'_> {
    fn faulted(&self, fault: Fault) -> bool {
        self.fault == fault
    }
}

/// True if a slice of `len` slots is too long: an index must not equal the none value.
const fn too_long(len: usize) -> bool {
    len >= NONE as usize
}

/// The end of `start..start+length` (a base or an offset), after the argument checks
/// `insert_root` and `derive` share.
///
/// # Errors
///
/// `InvalidArgument` for a wrapping or zero-length range or rights outside the five.
fn checked_end(start: u64, length: u64, rights: Rights) -> Result<u64, Error> {
    let end = start.checked_add(length).ok_or(Error::InvalidArgument)?;
    if length == 0 || Rights::from_bits(rights.bits()).is_none() {
        return Err(Error::InvalidArgument);
    }
    Ok(end)
}

impl<'a> Table<'a> {
    /// Fills `slots` with empty slots of generation 1 and borrows them.
    ///
    /// # Errors
    ///
    /// `InvalidArgument` if the slice has `u32::MAX` slots or more.
    pub fn new(slots: &'a mut [Slot]) -> Result<Self, Error> {
        Self::with_start(slots, 1)
    }

    /// # Errors
    ///
    /// As [`Table::new`].
    fn with_start(slots: &'a mut [Slot], generation: u32) -> Result<Self, Error> {
        if too_long(slots.len()) {
            return Err(Error::InvalidArgument);
        }
        slots.fill(Slot::empty(generation));
        Ok(Self {
            slots,
            #[cfg(test)]
            accesses: Cell::new(0),
            #[cfg(test)]
            fault: Fault::None,
        })
    }

    /// Test only: borrows slots as they are, without resetting them.
    #[cfg(test)]
    pub(super) fn adopt(slots: &'a mut [Slot]) -> Self {
        Self {
            slots,
            accesses: Cell::new(0),
            fault: Fault::None,
        }
    }

    /// Test only: breaks the table in the way `fault` says.
    #[cfg(test)]
    pub(super) fn set_fault(&mut self, fault: Fault) {
        self.fault = fault;
    }

    /// Test only: the generation slot `i` holds or will hand out.
    #[cfg(test)]
    pub(super) fn generation_of(&self, i: usize) -> u32 {
        self.slots[i].generation
    }

    /// Test only: the stored base of slot `i`, whatever its rights.
    #[cfg(test)]
    pub(super) fn raw_base(&self, i: usize) -> u64 {
        self.slots[i].base
    }

    /// Checks the invariants of the derivation tree (reads the slots directly).
    ///
    /// # Errors
    ///
    /// A description of the first broken invariant: a full slot's `carved` is not the sum of
    /// its children's lengths or exceeds its length; a child's range is outside its parent's
    /// or overlaps a sibling's; a child's rights are not a subset of its parent's or its depth
    /// is not the parent's plus one; the parent links and the child lists disagree; a root
    /// has a depth; an empty or retired slot is linked or holds data.
    #[cfg(any(test, kani))]
    pub(super) fn check(&self) -> Result<(), &'static str> {
        let n = self.slots.len();
        for (i, s) in self.slots.iter().enumerate() {
            if s.state != State::Full {
                let linked =
                    s.parent != NONE || s.first_child != NONE || s.prev != NONE || s.next != NONE;
                if linked || s.carved != 0 || s.depth != 0 {
                    return Err("an empty or retired slot is linked or holds data");
                }
                continue;
            }
            if s.carved > s.length {
                return Err("carved exceeds the length");
            }
            if s.parent == NONE {
                if s.depth != 0 || s.prev != NONE || s.next != NONE {
                    return Err("a root has a depth or siblings");
                }
            } else {
                let p = s.parent as usize;
                if p >= n || self.slots[p].state != State::Full {
                    return Err("the parent is not a full slot");
                }
                let parent = &self.slots[p];
                if !s.rights.is_subset_of(parent.rights) {
                    return Err("a child's rights exceed its parent's");
                }
                if s.depth != parent.depth + 1 {
                    return Err("a child's depth is not its parent's plus one");
                }
                if s.base < parent.base || s.base + s.length > parent.base + parent.length {
                    return Err("a child's range is outside its parent's");
                }
                // The parent's list must hold this slot (the other direction is below).
                let (mut c, mut seen_here, mut walked) = (parent.first_child, false, 0);
                while c != NONE {
                    if c as usize >= n || walked > n {
                        return Err("a child list leaves the table or loops");
                    }
                    seen_here |= c as usize == i;
                    c = self.slots[c as usize].next;
                    walked += 1;
                }
                if !seen_here {
                    return Err("the parent's child list lacks a child");
                }
            }
            // The child list of this slot.
            let (mut c, mut prev, mut sum, mut walked) = (s.first_child, NONE, 0u64, 0);
            while c != NONE {
                if c as usize >= n || walked > n {
                    return Err("a child list leaves the table or loops");
                }
                let child = &self.slots[c as usize];
                if child.state != State::Full || child.parent as usize != i || child.prev != prev {
                    return Err("a listed child is empty, has another parent or a wrong prev");
                }
                sum += child.length;
                let mut d = child.next;
                let mut inner = 0;
                while d != NONE {
                    if d as usize >= n || inner > n {
                        return Err("a child list leaves the table or loops");
                    }
                    let other = &self.slots[d as usize];
                    if child.base < other.base + other.length
                        && other.base < child.base + child.length
                    {
                        return Err("two children overlap");
                    }
                    d = other.next;
                    inner += 1;
                }
                prev = c;
                c = child.next;
                walked += 1;
            }
            if s.carved != sum {
                return Err("carved is not the sum of the children's lengths");
            }
        }
        Ok(())
    }

    /// Test constructor: empty slots start at generation `generation`.
    ///
    /// # Errors
    ///
    /// As [`Table::new`].
    #[cfg(test)]
    fn with_generation(slots: &'a mut [Slot], generation: u32) -> Result<Self, Error> {
        Self::with_start(slots, generation)
    }

    /// Slot accesses since the last [`Table::reset_accesses`] (test only).
    #[cfg(test)]
    fn accesses(&self) -> u32 {
        self.accesses.get()
    }

    #[cfg(test)]
    fn reset_accesses(&self) {
        self.accesses.set(0);
    }

    /// The one bounds check for a guest-supplied slot index; any index mask goes here only.
    ///
    /// # Errors
    ///
    /// `BadReference` for an index past the table.
    fn index(&self, raw: u32) -> Result<usize, Error> {
        let i = raw as usize;
        if i < self.slots.len() {
            Ok(i)
        } else {
            Err(Error::BadReference)
        }
    }

    /// Reads slot `i` (already bounds-checked); the only read path.
    fn slot(&self, i: usize) -> &Slot {
        #[cfg(test)]
        self.accesses.set(self.accesses.get() + 1);
        &self.slots[i]
    }

    /// Writes slot `i` (already bounds-checked); the only write path.
    fn slot_mut(&mut self, i: usize) -> &mut Slot {
        #[cfg(test)]
        self.accesses.set(self.accesses.get() + 1);
        &mut self.slots[i]
    }

    /// Turns a reference into the index of a full slot of that generation; the only code that
    /// does so.
    ///
    /// # Errors
    ///
    /// `BadReference` for a word that cannot name a slot; `StaleReference` for an empty,
    /// retired or other-generation slot.
    fn lookup(&self, cap: CapRef) -> Result<usize, Error> {
        if cap.raw() == u64::MAX || cap.generation() == 0 {
            return Err(Error::BadReference);
        }
        let i = self.index(cap.index())?;
        let s = self.slot(i);
        #[cfg(test)]
        let ignore_generation = self.faulted(Fault::LookupIgnoresGeneration);
        #[cfg(not(test))]
        let ignore_generation = false;
        if s.state != State::Full || (s.generation != cap.generation() && !ignore_generation) {
            return Err(Error::StaleReference);
        }
        Ok(i)
    }

    /// Fills the empty slot `slot` with a root capability (no parent) over `base..base+length`.
    /// For the boot code that builds the initial domain; never reachable from a call path.
    ///
    /// # Errors
    ///
    /// `InvalidArgument` for a zero length, a wrapping range, rights outside the five, a slot
    /// past the table or a range overlapping another root's; `SlotOccupied` for a full or
    /// retired slot.
    pub(crate) fn insert_root(
        &mut self,
        slot: u32,
        base: u64,
        length: u64,
        rights: Rights,
    ) -> Result<CapRef, Error> {
        let end = checked_end(base, length, rights)?;
        let dest = self.index(slot).map_err(|_| Error::InvalidArgument)?;
        for i in 0..self.slots.len() {
            let s = self.slot(i);
            if s.state == State::Full && s.parent == NONE {
                // Both ranges are non-empty and cannot wrap (the stored one was checked).
                if base < s.base + s.length && s.base < end {
                    return Err(Error::InvalidArgument);
                }
            }
        }
        let generation = {
            let d = self.slot(dest);
            if d.state != State::Empty {
                return Err(Error::SlotOccupied);
            }
            d.generation
        };
        *self.slot_mut(dest) = Slot {
            state: State::Full,
            generation,
            kind: Kind::MemoryRange,
            base,
            length,
            rights,
            ..Slot::empty(generation)
        };
        CapRef::new(slot, generation).ok_or(Error::BadReference)
    }

    /// Carves a child of `source` into the empty slot `dest_slot`, over `length` bytes starting
    /// `offset` bytes into the source's range. The caller never names an absolute address, so
    /// no refusal depends on the source's base (031-R17). Refusals come in this order, and a
    /// refusal changes nothing.
    ///
    /// # Errors
    ///
    /// `BadReference` or `StaleReference` as the lookup decides; `MissingRight` if the source
    /// lacks derive; `InvalidArgument` for a zero length, a wrapping `offset + length`, rights
    /// outside the five or a destination past the table; `RightsExceedSource` if the rights
    /// are not a subset of the source's; `OutsideSource` if the range is not inside the
    /// source's or overlaps a child's; `SlotOccupied` if the destination is full or retired;
    /// `TooDeep` if the source is at [`MAX_DEPTH`].
    pub fn derive(
        &mut self,
        source: CapRef,
        dest_slot: u32,
        offset: u64,
        length: u64,
        rights: Rights,
    ) -> Result<CapRef, Error> {
        let src = self.lookup(source)?;
        let (src_base, src_len, src_rights, src_depth, mut child) = {
            let s = self.slot(src);
            (s.base, s.length, s.rights, s.depth, s.first_child)
        };
        #[cfg(test)]
        let skip_derive_right = self.faulted(Fault::DeriveIgnoresDeriveRight);
        #[cfg(not(test))]
        let skip_derive_right = false;
        if !src_rights.contains(Rights::DERIVE) && !skip_derive_right {
            return Err(Error::MissingRight);
        }
        let end = checked_end(offset, length, rights)?;
        let dest = self.index(dest_slot).map_err(|_| Error::InvalidArgument)?;
        #[cfg(test)]
        let skip_subset = self.faulted(Fault::DeriveSkipsRightsSubset);
        #[cfg(not(test))]
        let skip_subset = false;
        if !rights.is_subset_of(src_rights) && !skip_subset {
            return Err(Error::RightsExceedSource);
        }
        #[cfg(test)]
        let skip_inside = self.faulted(Fault::DeriveSkipsInsideSource);
        #[cfg(not(test))]
        let skip_inside = false;
        if end > src_len && !skip_inside {
            return Err(Error::OutsideSource);
        }
        // Past the check above both sums are inside the source's range, which cannot wrap
        // (checked when it was made); only the broken test variant can fail here.
        let base = src_base.checked_add(offset).ok_or(Error::OutsideSource)?;
        let end = src_base.checked_add(end).ok_or(Error::OutsideSource)?;
        #[cfg_attr(not(test), allow(unused_mut))]
        let mut stored_base = base;
        #[cfg(test)]
        if self.faulted(Fault::DeriveStoresWrongBase)
            && !rights.contains(Rights::ADDRESS)
            && offset + length < src_len
        {
            stored_base += 1;
        }
        let mut walked = 0;
        #[cfg(test)]
        if self.faulted(Fault::DeriveSkipsOverlap) {
            child = NONE;
        }
        while child != NONE {
            let c = self.slot(child as usize);
            // Stored ranges are non-empty and cannot wrap.
            if base < c.base + c.length && c.base < end {
                return Err(Error::OutsideSource);
            }
            child = c.next;
            walked += 1;
            if walked > self.slots.len() {
                // A cycle in the child list: an invariant is broken; refuse rather than spin.
                return Err(Error::OutsideSource);
            }
        }
        let (generation, state) = {
            let d = self.slot(dest);
            (d.generation, d.state)
        };
        if state != State::Empty {
            return Err(Error::SlotOccupied);
        }
        if src_depth >= MAX_DEPTH {
            return Err(Error::TooDeep);
        }
        let new_ref = CapRef::new(dest_slot, generation).ok_or(Error::BadReference)?;
        let old_first = self.slot(src).first_child;
        *self.slot_mut(dest) = Slot {
            state: State::Full,
            generation,
            kind: Kind::MemoryRange,
            base: stored_base,
            length,
            rights,
            parent: source.index(),
            next: old_first,
            depth: src_depth + 1,
            ..Slot::empty(generation)
        };
        if old_first != NONE {
            self.slot_mut(old_first as usize).prev = dest_slot;
        }
        let s = self.slot_mut(src);
        s.first_child = dest_slot;
        s.carved += length;
        Ok(new_ref)
    }

    /// Deletes the capability `cap`, returning its range to its parent's unused space.
    ///
    /// # Errors
    ///
    /// `BadReference` or `StaleReference` as the lookup decides; `HasChildren` if it has a
    /// child.
    pub fn delete(&mut self, cap: CapRef) -> Result<(), Error> {
        let i = self.lookup(cap)?;
        let (generation, length, parent, prev, next, first_child) = {
            let s = self.slot(i);
            (
                s.generation,
                s.length,
                s.parent,
                s.prev,
                s.next,
                s.first_child,
            )
        };
        #[cfg(test)]
        let skip_children = self.faulted(Fault::DeleteSkipsChildrenCheck);
        #[cfg(not(test))]
        let skip_children = false;
        if first_child != NONE && !skip_children {
            return Err(Error::HasChildren);
        }
        // Unlink from the parent's doubly linked child list and give the range back.
        if parent != NONE {
            if prev == NONE {
                self.slot_mut(parent as usize).first_child = next;
            } else {
                self.slot_mut(prev as usize).next = next;
            }
            if next != NONE {
                self.slot_mut(next as usize).prev = prev;
            }
            #[cfg(test)]
            let keep_carved = self.faulted(Fault::DeleteKeepsCarved);
            #[cfg(not(test))]
            let keep_carved = false;
            let p = self.slot_mut(parent as usize);
            if !keep_carved {
                p.carved -= length;
            }
        }
        // Raise the generation so earlier references go stale; retire a slot that has none left.
        #[cfg(test)]
        let generation_step = u32::from(!self.faulted(Fault::DeleteKeepsGeneration));
        #[cfg(not(test))]
        let generation_step = 1;
        *self.slot_mut(i) = match generation.checked_add(generation_step) {
            Some(next_generation) => Slot::empty(next_generation),
            None => Slot {
                state: State::Retired,
                ..Slot::empty(generation)
            },
        };
        Ok(())
    }

    /// Reports the capability `cap` names.
    ///
    /// # Errors
    ///
    /// `BadReference` or `StaleReference` as the lookup decides.
    pub fn inspect(&self, cap: CapRef) -> Result<Info, Error> {
        let s = self.slot(self.lookup(cap)?);
        Ok(Info {
            kind: s.kind,
            base: s.rights.contains(Rights::ADDRESS).then_some(s.base),
            length: s.length,
            rights: s.rights,
            carved: s.carved,
            parent: (s.parent != NONE).then_some(s.parent),
            depth: s.depth,
        })
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    fn cap(i: u32, g: u32) -> CapRef {
        CapRef::new(i, g).unwrap()
    }

    #[test]
    fn slot_fits_the_boot_stack() {
        assert!(core::mem::size_of::<Slot>() * 8 <= 1024);
    }

    #[test]
    fn new_limit() {
        assert!(!too_long(0));
        assert!(!too_long(u32::MAX as usize - 1));
        assert!(too_long(u32::MAX as usize));
        assert!(too_long(u32::MAX as usize + 1));
        let mut slots = [Slot::EMPTY; 3];
        assert!(Table::new(&mut slots).is_ok());
    }

    #[test]
    fn new_resets_generations() {
        let mut slots = [Slot::EMPTY; 3];
        slots[1].generation = 9;
        let _ = Table::new(&mut slots).unwrap();
        assert!(slots.iter().all(|s| *s == Slot::EMPTY));
    }

    fn rooted(slots: &mut [Slot]) -> (Table<'_>, CapRef) {
        let mut t = Table::new(slots).unwrap();
        let r = t.insert_root(0, 0x1000, 0x1000, Rights::ALL).unwrap();
        (t, r)
    }

    #[test]
    fn lookup_refusals() {
        let mut slots = [Slot::EMPTY; 4];
        let (t, root) = rooted(&mut slots);
        t.slots[2].state = State::Retired;
        assert_eq!(t.lookup(root), Ok(0));
        let bad = [
            CapRef::from_raw(0),
            CapRef::from_raw(u64::MAX),
            CapRef::from_raw(1), // generation 0, valid index
            cap(4, 1),           // past the table
            cap(u32::MAX, 1),
        ];
        for r in bad {
            assert_eq!(t.lookup(r), Err(Error::BadReference), "{r:?}");
        }
        let stale = [cap(1, 1), cap(2, 1), cap(0, 2), cap(0, u32::MAX)];
        for r in stale {
            assert_eq!(t.lookup(r), Err(Error::StaleReference), "{r:?}");
        }
    }

    #[test]
    fn insert_root_and_inspect() {
        let mut slots = [Slot::EMPTY; 4];
        let (t, root) = rooted(&mut slots);
        assert_eq!((root.index(), root.generation()), (0, 1));
        let info = t.inspect(root).unwrap();
        assert_eq!(
            info,
            Info {
                kind: Kind::MemoryRange,
                base: Some(0x1000),
                length: 0x1000,
                rights: Rights::ALL,
                carved: 0,
                parent: None,
                depth: 0,
            }
        );
        assert_eq!(t.inspect(cap(1, 1)), Err(Error::StaleReference));
        assert_eq!(t.inspect(CapRef::from_raw(0)), Err(Error::BadReference));
    }

    #[test]
    fn insert_root_refusals() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, _) = rooted(&mut slots);
        t.slots[3].state = State::Retired;
        let a = Rights::ALL;
        let inv = Err(Error::InvalidArgument);
        assert_eq!(t.insert_root(1, 0x5000, 0, a), inv);
        assert_eq!(t.insert_root(1, u64::MAX, 2, a), inv);
        assert_eq!(t.insert_root(1, 0x5000, 0x10, Rights(0x20)), inv);
        assert_eq!(t.insert_root(4, 0x5000, 0x10, a), inv);
        assert_eq!(t.insert_root(1, 0x1800, 0x10, a), inv); // inside the root
        assert_eq!(t.insert_root(1, 0xf00, 0x200, a), inv); // straddles its start
        assert_eq!(t.insert_root(1, 0x1f00, 0x200, a), inv); // straddles its end
        assert_eq!(t.insert_root(0, 0x5000, 0x10, a), Err(Error::SlotOccupied));
        assert_eq!(t.insert_root(3, 0x5000, 0x10, a), Err(Error::SlotOccupied));
        // Touching ranges do not overlap.
        assert!(t.insert_root(1, 0x2000, 0x10, a).is_ok());
        assert!(t.insert_root(2, 0xff0, 0x10, a).is_ok());
    }

    #[test]
    fn insert_root_into_raised_generation() {
        let mut slots = [Slot::EMPTY; 2];
        let mut t = Table::with_generation(&mut slots, 7).unwrap();
        let r = t.insert_root(1, 0, 8, Rights::READ).unwrap();
        assert_eq!((r.index(), r.generation()), (1, 7));
    }

    /// Every slot of the table, for "nothing changed" checks.
    fn snapshot(t: &Table<'_>) -> [Slot; 16] {
        let mut a = [Slot::EMPTY; 16];
        a[..t.slots.len()].copy_from_slice(t.slots);
        a
    }

    /// Asserts `derive` refuses with `err` and leaves every slot as it was.
    fn refuses(table: &mut Table<'_>, args: (CapRef, u32, u64, u64, Rights), err: Error) {
        let before = snapshot(table);
        let (src, dest, offset, len, rights) = args;
        assert_eq!(
            table.derive(src, dest, offset, len, rights),
            Err(err),
            "{args:?}"
        );
        assert!(
            before == snapshot(table),
            "slots changed on refusal {args:?}"
        );
    }

    const R: Rights = Rights::READ;

    #[test]
    fn derive_bad_and_stale_source() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, _) = rooted(&mut slots);
        refuses(
            &mut t,
            (CapRef::from_raw(0), 1, 0, 8, R),
            Error::BadReference,
        );
        refuses(&mut t, (cap(9, 1), 1, 0, 8, R), Error::BadReference);
        refuses(&mut t, (cap(2, 1), 1, 0, 8, R), Error::StaleReference);
        refuses(&mut t, (cap(0, 2), 1, 0, 8, R), Error::StaleReference);
    }

    #[test]
    fn derive_missing_right() {
        let mut slots = [Slot::EMPTY; 4];
        let mut t = Table::new(&mut slots).unwrap();
        let no_derive = Rights::from_bits(Rights::ALL.bits() & !Rights::DERIVE.bits()).unwrap();
        let src = t.insert_root(0, 0x1000, 0x1000, no_derive).unwrap();
        refuses(&mut t, (src, 1, 0, 8, R), Error::MissingRight);
    }

    #[test]
    fn derive_invalid_argument() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        let inv = Error::InvalidArgument;
        refuses(&mut t, (root, 1, 0, 0, R), inv);
        refuses(&mut t, (root, 1, u64::MAX, 2, R), inv);
        refuses(&mut t, (root, 1, 0, 8, Rights(0x20)), inv);
        refuses(&mut t, (root, 1, 0, 8, Rights(0x80)), inv);
        refuses(&mut t, (root, 4, 0, 8, R), inv);
        refuses(&mut t, (root, u32::MAX, 0, 8, R), inv);
    }

    #[test]
    fn derive_rights_exceed_source() {
        let mut slots = [Slot::EMPTY; 4];
        let mut t = Table::new(&mut slots).unwrap();
        let src = t
            .insert_root(0, 0x1000, 0x1000, R.union(Rights::DERIVE))
            .unwrap();
        refuses(
            &mut t,
            (src, 1, 0, 8, Rights::WRITE),
            Error::RightsExceedSource,
        );
        refuses(
            &mut t,
            (src, 1, 0, 8, Rights::ALL),
            Error::RightsExceedSource,
        );
    }

    #[test]
    fn derive_outside_source_or_overlapping_a_child() {
        let mut slots = [Slot::EMPTY; 6];
        let (mut t, root) = rooted(&mut slots);
        let out = Error::OutsideSource;
        refuses(&mut t, (root, 1, 0x1000, 8, R), out); // after
        refuses(&mut t, (root, 1, 0xff8, 0x10, R), out); // straddles end
        refuses(&mut t, (root, 1, 0, 0x1001, R), out); // too long
        t.derive(root, 1, 0x100, 0x100, R).unwrap();
        t.derive(root, 2, 0x400, 0x100, R).unwrap();
        refuses(&mut t, (root, 3, 0x100, 0x100, R), out); // equal
        refuses(&mut t, (root, 3, 0x180, 0x10, R), out); // inside a child
        refuses(&mut t, (root, 3, 0x80, 0x100, R), out); // straddles a child's start
        refuses(&mut t, (root, 3, 0x1f0, 0x20, R), out); // straddles a child's end
        refuses(&mut t, (root, 3, 0, 0x1000, R), out); // contains both
        // Touching is not overlapping.
        assert!(t.derive(root, 3, 0x200, 0x200, R).is_ok());
        assert!(t.derive(root, 4, 0, 0x100, R).is_ok());
    }

    #[test]
    fn derive_slot_occupied() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        t.slots[3].state = State::Retired;
        t.derive(root, 1, 0, 0x100, R).unwrap();
        let occ = Error::SlotOccupied;
        refuses(&mut t, (root, 0, 0x100, 8, R), occ); // the source's own slot
        refuses(&mut t, (root, 1, 0x100, 8, R), occ); // full
        refuses(&mut t, (root, 3, 0x100, 8, R), occ); // retired
    }

    #[test]
    fn derive_too_deep() {
        let mut slots = [Slot::EMPTY; 16];
        let (mut t, mut cur) = rooted(&mut slots);
        for d in 1..=MAX_DEPTH {
            cur = t.derive(cur, u32::from(d), 0, 0x100, Rights::ALL).unwrap();
            assert_eq!(t.inspect(cur).unwrap().depth, d);
        }
        refuses(&mut t, (cur, 9, 0, 8, R), Error::TooDeep);
    }

    #[test]
    fn derive_succeeds_and_links() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        let a = t.derive(root, 2, 0x100, 0x100, R).unwrap();
        assert_eq!((a.index(), a.generation()), (2, 1));
        let info = t.inspect(a).unwrap();
        assert_eq!(
            info,
            Info {
                kind: Kind::MemoryRange,
                base: None, // no address right
                length: 0x100,
                rights: R,
                carved: 0,
                parent: Some(0),
                depth: 1,
            }
        );
        let r = t.inspect(root).unwrap();
        assert_eq!((r.carved, r.rights, r.length), (0x100, Rights::ALL, 0x1000));
        assert_eq!(t.slots[0].first_child, 2);
        let b = t.derive(root, 1, 0x400, 0x200, R).unwrap();
        assert_eq!(t.inspect(root).unwrap().carved, 0x300);
        // The newest child is first; links are doubly linked.
        assert_eq!(t.slots[0].first_child, 1);
        assert_eq!((t.slots[1].prev, t.slots[1].next), (NONE, 2));
        assert_eq!((t.slots[2].prev, t.slots[2].next), (1, NONE));
        assert_eq!(t.inspect(b).unwrap().parent, Some(0));
    }

    #[test]
    fn derive_allows_empty_rights_and_a_whole_range() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        let c = t.derive(root, 1, 0, 0x1000, Rights::EMPTY).unwrap();
        assert_eq!(t.inspect(c).unwrap().rights, Rights::EMPTY);
        assert_eq!(t.inspect(root).unwrap().carved, 0x1000);
        // A child without derive cannot carve.
        refuses(&mut t, (c, 2, 0, 8, Rights::EMPTY), Error::MissingRight);
    }

    #[test]
    fn derive_reports_the_earlier_refusal() {
        let mut slots = [Slot::EMPTY; 4];
        let mut t = Table::new(&mut slots).unwrap();
        let no_derive = Rights::READ;
        let src = t.insert_root(0, 0x1000, 0x1000, no_derive).unwrap();
        // Missing right and invalid length and outside and occupied: the first wins.
        refuses(&mut t, (src, 0, 0, 0, Rights(0x20)), Error::MissingRight);
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        // Invalid (bad rights) before exceeds/outside/occupied.
        refuses(
            &mut t,
            (root, 0, 0x9000, 8, Rights(0x20)),
            Error::InvalidArgument,
        );
        // Outside before occupied.
        refuses(&mut t, (root, 0, 0x9000, 8, R), Error::OutsideSource);
        // Rights exceed before outside.
        let mut slots = [Slot::EMPTY; 4];
        let mut t = Table::new(&mut slots).unwrap();
        let src = t
            .insert_root(0, 0x1000, 0x1000, R.union(Rights::DERIVE))
            .unwrap();
        refuses(
            &mut t,
            (src, 1, 0x9000, 8, Rights::WRITE),
            Error::RightsExceedSource,
        );
        // Occupied before too deep.
        let mut slots = [Slot::EMPTY; 16];
        let (mut t, mut cur) = rooted(&mut slots);
        for d in 1..=MAX_DEPTH {
            cur = t.derive(cur, u32::from(d), 0, 0x100, Rights::ALL).unwrap();
        }
        refuses(&mut t, (cur, 8, 0, 8, R), Error::SlotOccupied);
    }

    #[test]
    fn derive_with_most_children_does_bounded_work() {
        let mut slots = [Slot::EMPTY; 16];
        let (mut t, root) = rooted(&mut slots);
        // Root plus 14 children leaves one slot for the last derive.
        for i in 0..14u32 {
            t.derive(root, i + 1, u64::from(i) * 0x10, 0x10, R).unwrap();
        }
        t.reset_accesses();
        t.derive(root, 15, 0xf00, 0x10, R).unwrap();
        let children = 14;
        assert!(t.accesses() <= children + 8, "{}", t.accesses());
    }

    #[test]
    fn inspect_hides_the_base_without_the_address_right() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        let plain = t.derive(root, 1, 0x100, 0x100, R).unwrap();
        let with = t
            .derive(root, 2, 0x400, 0x100, R.union(Rights::ADDRESS))
            .unwrap();
        let (a, b) = (t.inspect(plain).unwrap(), t.inspect(with).unwrap());
        assert_eq!((a.base, a.length), (None, 0x100));
        assert_eq!((b.base, b.length), (Some(0x1400), 0x100));
        // The child of an address-less source is stored at its true base.
        let mid = t.derive(root, 3, 0x800, 0x100, Rights::ALL).unwrap();
        t.delete(plain).unwrap();
        let leaf = t.derive(mid, 1, 0x10, 0x10, Rights::ADDRESS).unwrap();
        assert_eq!(t.inspect(leaf).unwrap().base, Some(0x1810));
    }

    /// What one derive gave, as far as a holder of address-less ranges may see it.
    type Seen = Result<(u64, u64, u8, u8), Error>;

    /// Runs one sequence of operations on an address-less child in a table whose root starts at
    /// `root_base`, and records every result (R17).
    fn blind_trace(root_base: u64) -> std::vec::Vec<Seen> {
        let mut slots = [Slot::EMPTY; 6];
        let mut t = Table::new(&mut slots).unwrap();
        let root = t.insert_root(0, root_base, 0x1000, Rights::ALL).unwrap();
        let rw = R.union(Rights::WRITE).union(Rights::DERIVE);
        let c = t.derive(root, 1, 0x100, 0x400, rw).unwrap();
        assert_eq!(t.inspect(c).unwrap().base, None);
        let ops: [(u32, u64, u64, Rights); 8] = [
            (2, 0, 0x100, R),               // ok
            (3, 0x80, 0x100, R),            // overlaps the first child
            (3, 0x400, 0x100, R),           // past the end
            (2, 0x300, 0x80, R),            // slot occupied
            (2, 0x500, 0x80, R),            // occupied and outside: outside wins
            (3, u64::MAX, 2, R),            // wraps
            (3, 0x100, 0x100, Rights::ALL), // rights exceed
            (3, 0x200, 0x100, R),           // ok
        ];
        let mut out = std::vec::Vec::new();
        for (dest, off, len, rights) in ops {
            out.push(t.derive(c, dest, off, len, rights).map(|n| {
                let i = t.inspect(n).unwrap();
                assert_eq!(i.base, None);
                (
                    i.length,
                    t.inspect(c).unwrap().carved,
                    i.rights.bits(),
                    i.depth,
                )
            }));
        }
        out.push(t.delete(c).map(|()| (0, 0, 0, 0)));
        out
    }

    #[test]
    fn a_range_without_address_gives_the_same_results_whatever_its_base() {
        let a = blind_trace(0x1000);
        for base in [0, 0x2000, 0x8000_0000, u64::MAX - 0x1000] {
            assert_eq!(blind_trace(base), a, "root base {base:#x}");
        }
        // The trace is not trivially all refusals.
        assert!(a.iter().any(Result::is_ok));
        assert!(a.contains(&Err(Error::OutsideSource)));
        assert!(a.contains(&Err(Error::SlotOccupied)));
        assert!(a.contains(&Err(Error::HasChildren)));
    }

    #[test]
    fn delete_refuses_with_children_and_bad_references() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        t.derive(root, 1, 0, 0x100, R).unwrap();
        let before = snapshot(&t);
        assert_eq!(t.delete(root), Err(Error::HasChildren));
        assert_eq!(before, snapshot(&t));
        assert_eq!(t.delete(CapRef::from_raw(0)), Err(Error::BadReference));
        assert_eq!(t.delete(cap(2, 1)), Err(Error::StaleReference));
        assert_eq!(before, snapshot(&t));
    }

    #[test]
    fn delete_returns_the_range_and_stales_the_reference() {
        let mut slots = [Slot::EMPTY; 4];
        let (mut t, root) = rooted(&mut slots);
        let c = t.derive(root, 1, 0, 0x100, R).unwrap();
        assert_eq!(t.inspect(root).unwrap().carved, 0x100);
        assert_eq!(t.delete(c), Ok(()));
        assert_eq!(t.inspect(root).unwrap().carved, 0);
        assert_eq!(t.inspect(c), Err(Error::StaleReference));
        assert_eq!(t.delete(c), Err(Error::StaleReference));
        let again = t.derive(root, 1, 0, 0x100, R).unwrap();
        assert_eq!((again.index(), again.generation()), (1, 2));
        assert_eq!(t.inspect(root).unwrap().carved, 0x100);
        // A root can be deleted too, and its slot is reusable.
        t.delete(again).unwrap();
        assert_eq!(t.delete(root), Ok(()));
        assert_eq!(t.insert_root(0, 0, 8, R).unwrap().generation(), 2);
    }

    #[test]
    fn delete_unlinks_first_middle_and_last_child() {
        for victim in 1..=3u32 {
            let mut slots = [Slot::EMPTY; 5];
            let (mut t, root) = rooted(&mut slots);
            // Slots 1, 2, 3 in order; the list is 3, 2, 1 (newest first).
            let mut refs = [root; 4];
            for i in 1..=3u32 {
                refs[i as usize] = t.derive(root, i, u64::from(i) * 0x100, 0x100, R).unwrap();
            }
            t.delete(refs[victim as usize]).unwrap();
            assert_eq!(t.inspect(root).unwrap().carved, 0x200);
            let mut order = [0u32; 2];
            let mut n = 0;
            let mut cur = t.slots[0].first_child;
            let mut prev = NONE;
            while cur != NONE {
                assert_ne!(cur, victim);
                assert_eq!(t.slots[cur as usize].prev, prev);
                assert_eq!(t.inspect(refs[cur as usize]).unwrap().parent, Some(0));
                order[n] = cur;
                n += 1;
                prev = cur;
                cur = t.slots[cur as usize].next;
            }
            assert_eq!(n, 2);
            let expect: [u32; 2] = match victim {
                1 => [3, 2],
                2 => [3, 1],
                _ => [2, 1],
            };
            assert_eq!(order, expect);
        }
    }

    #[test]
    fn delete_retires_a_slot_at_the_last_generation() {
        let mut slots = [Slot::EMPTY; 3];
        let mut t = Table::with_generation(&mut slots, u32::MAX).unwrap();
        let root = t.insert_root(0, 0x1000, 0x1000, Rights::ALL).unwrap();
        let c = t.derive(root, 1, 0, 0x100, R).unwrap();
        assert_eq!(c.generation(), u32::MAX);
        t.delete(c).unwrap();
        assert_eq!(t.slots[1].state, State::Retired);
        assert_eq!(t.inspect(c), Err(Error::StaleReference));
        assert_eq!(t.derive(root, 1, 0, 0x100, R), Err(Error::SlotOccupied));
        // An ordinary slot raises by one and stays usable.
        let mut slots = [Slot::EMPTY; 2];
        let mut t = Table::with_generation(&mut slots, 5).unwrap();
        let r = t.insert_root(0, 0, 8, R).unwrap();
        t.delete(r).unwrap();
        assert_eq!((t.slots[0].state, t.slots[0].generation), (State::Empty, 6));
    }

    #[test]
    fn delete_does_a_fixed_number_of_accesses() {
        let mut counts = [0; 2];
        for (k, n) in [4, 64].into_iter().enumerate() {
            let mut slots = [Slot::EMPTY; 64];
            let (mut t, root) = rooted(&mut slots[..n]);
            let a = t.derive(root, 1, 0, 0x100, R).unwrap();
            let b = t.derive(root, 2, 0x100, 0x100, R).unwrap();
            t.derive(root, 3, 0x200, 0x100, R).unwrap();
            let _ = a;
            t.reset_accesses();
            t.delete(b).unwrap(); // the middle of three children
            counts[k] = t.accesses();
        }
        assert_eq!(counts[0], counts[1]);
        assert!(counts[0] <= 8, "{}", counts[0]);
    }

    #[test]
    fn inspect_does_a_fixed_number_of_accesses() {
        for n in [4, 64] {
            let mut slots = [Slot::EMPTY; 64];
            let (t, root) = rooted(&mut slots[..n]);
            t.reset_accesses();
            t.inspect(root).unwrap();
            assert_eq!(t.accesses(), 2); // lookup, then the read
        }
    }
}
