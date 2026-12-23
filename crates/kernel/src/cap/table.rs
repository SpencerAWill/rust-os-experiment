//! The table: slots, the one lookup, root insertion and inspect.

use super::{Kind, Rights};
use abi::{CapRef, Error};
#[cfg(test)]
use core::cell::Cell;

/// The reserved index meaning "no slot" in a link.
const NONE: u32 = u32::MAX;

/// What a slot holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum State {
    /// No capability; `generation` is the one the next capability will have.
    Empty,
    /// Used up its generations: never refilled.
    #[allow(dead_code)] // `delete` constructs it in a later step
    Retired,
    /// Holds a capability.
    Full,
}

/// One slot of a [`Table`]: empty, retired or full. Opaque; make empty ones with
/// [`Slot::EMPTY`] and let [`Table::new`] reset them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
    /// First address of the range.
    pub base: u64,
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
}

/// True if a slice of `len` slots is too long: an index must not equal the none value.
const fn too_long(len: usize) -> bool {
    len >= NONE as usize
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
        })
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
    #[allow(dead_code)] // `derive` and `delete` use it in later steps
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
    #[allow(dead_code)] // `derive` and `delete` use it in later steps
    fn lookup(&self, cap: CapRef) -> Result<usize, Error> {
        if cap.raw() == u64::MAX || cap.generation() == 0 {
            return Err(Error::BadReference);
        }
        let i = self.index(cap.index())?;
        let s = self.slot(i);
        if s.state != State::Full || s.generation != cap.generation() {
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
    #[allow(dead_code)] // the boot demo uses it in a later step
    pub(crate) fn insert_root(
        &mut self,
        slot: u32,
        base: u64,
        length: u64,
        rights: Rights,
    ) -> Result<CapRef, Error> {
        let end = base.checked_add(length).ok_or(Error::InvalidArgument)?;
        if length == 0 || Rights::from_bits(rights.bits()).is_none() {
            return Err(Error::InvalidArgument);
        }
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

    /// Reports the capability `cap` names.
    ///
    /// # Errors
    ///
    /// `BadReference` or `StaleReference` as the lookup decides.
    pub fn inspect(&self, cap: CapRef) -> Result<Info, Error> {
        let s = self.slot(self.lookup(cap)?);
        Ok(Info {
            kind: s.kind,
            base: s.base,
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
                base: 0x1000,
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
