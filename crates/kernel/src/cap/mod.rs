//! The capability table: memory-range capabilities in a flat table of slots, named by
//! generation-checked references ([`abi::CapRef`]). Safe code, no allocation, no lock.
//! Invariant: a range is carved, never copied, and a stale reference fails its generation check.
//! The book page "Exokernel interface" (book/src/exokernel-interface.md) explains the model.

mod demo;
#[cfg(test)]
mod model;
mod table;

#[cfg(kani)]
mod kani;

pub use demo::boot_demo;
pub use table::{Info, MAX_DEPTH, Slot, Table};

/// The kind of a capability. Only the memory range exists so far.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(Hash))]
pub enum Kind {
    /// A range of memory, carved and never copied.
    MemoryRange,
}

/// A set of rights: five defined bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(test, derive(Hash))]
pub struct Rights(u8);

impl Rights {
    /// No rights.
    pub const EMPTY: Self = Self(0);
    /// Read the memory.
    pub const READ: Self = Self(1);
    /// Write the memory.
    pub const WRITE: Self = Self(1 << 1);
    /// Execute the memory.
    pub const EXECUTE: Self = Self(1 << 2);
    /// Derive (carve) a child.
    pub const DERIVE: Self = Self(1 << 3);
    /// Learn the address.
    pub const ADDRESS: Self = Self(1 << 4);
    /// All five.
    pub const ALL: Self = Self(0b1_1111);

    /// The bits.
    #[must_use]
    pub const fn bits(self) -> u8 {
        self.0
    }

    /// Reads bits as rights; `None` if a bit outside the five is set.
    #[must_use]
    pub const fn from_bits(bits: u8) -> Option<Self> {
        if bits & !Self::ALL.0 == 0 {
            Some(Self(bits))
        } else {
            None
        }
    }

    /// True if every right in `other` is also in `self`.
    #[must_use]
    pub const fn contains(self, other: Self) -> bool {
        other.0 & !self.0 == 0
    }

    /// True if every right in `self` is also in `other`.
    #[must_use]
    pub const fn is_subset_of(self, other: Self) -> bool {
        other.contains(self)
    }

    /// The rights in either set.
    #[must_use]
    pub const fn union(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    #[test]
    fn rights_bits() {
        assert_eq!(Rights::ALL.bits(), 0b1_1111);
        assert_eq!(Rights::from_bits(0b1_1111), Some(Rights::ALL));
        assert_eq!(Rights::from_bits(0), Some(Rights::EMPTY));
        assert_eq!(Rights::from_bits(0b10_0000), None);
        assert_eq!(Rights::from_bits(0x80), None);
    }

    #[test]
    fn rights_subset() {
        assert!(Rights::EMPTY.is_subset_of(Rights::READ));
        assert!(Rights::READ.is_subset_of(Rights::ALL));
        assert!(!Rights::ALL.is_subset_of(Rights::READ));
        assert!(Rights::ALL.contains(Rights::READ.union(Rights::WRITE)));
        assert!(!Rights::READ.contains(Rights::WRITE));
    }
}
