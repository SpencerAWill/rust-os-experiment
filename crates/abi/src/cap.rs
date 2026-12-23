//! The capability reference: one word naming a slot of a capability table.

/// A reference to a capability: a `u64` with the slot index in bits 0 to 31 and the slot's
/// generation in bits 32 to 63.
///
/// The generation of a live slot is in 1 to `u32::MAX`, so the word 0 is never a valid
/// reference, and the word `u64::MAX` is reserved for [`CapRef::SELF`]. Whether a reference
/// names a live capability is for the table to decide.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapRef(u64);

impl CapRef {
    /// The reserved word for the caller's own domain (`u64::MAX`). No table accepts it yet.
    pub const SELF: Self = Self(u64::MAX);

    /// Builds a reference from a slot index and a generation; `None` if the generation is 0 or
    /// the word would be [`CapRef::SELF`] (index and generation both `u32::MAX`).
    #[must_use]
    pub const fn new(index: u32, generation: u32) -> Option<Self> {
        let word = (generation as u64) << 32 | index as u64;
        if generation == 0 || word == u64::MAX {
            None
        } else {
            Some(Self(word))
        }
    }

    /// Reads a word as a reference; every word is accepted, including 0.
    #[must_use]
    pub const fn from_raw(raw: u64) -> Self {
        Self(raw)
    }

    /// The word.
    #[must_use]
    pub const fn raw(self) -> u64 {
        self.0
    }

    /// The slot index (bits 0 to 31).
    #[must_use]
    #[allow(clippy::cast_possible_truncation)] // the low 32 bits are the index
    pub const fn index(self) -> u32 {
        self.0 as u32
    }

    /// The generation (bits 32 to 63); 0 for a word that cannot name a live slot.
    #[must_use]
    pub const fn generation(self) -> u32 {
        (self.0 >> 32) as u32
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    const EDGES: [u32; 4] = [0, 1, 2, u32::MAX];

    #[test]
    fn generation_zero_is_none() {
        assert_eq!(CapRef::new(0, 0), None);
        assert_eq!(CapRef::new(u32::MAX, 0), None);
    }

    #[test]
    fn the_self_word_is_none() {
        assert_eq!(CapRef::new(u32::MAX, u32::MAX), None);
        assert!(CapRef::new(u32::MAX - 1, u32::MAX).is_some());
        assert!(CapRef::new(u32::MAX, u32::MAX - 1).is_some());
    }

    #[test]
    fn round_trips() {
        for &i in &EDGES {
            for &g in &EDGES {
                let Some(r) = CapRef::new(i, g) else {
                    assert!(g == 0 || (i, g) == (u32::MAX, u32::MAX));
                    continue;
                };
                assert_eq!(r.index(), i);
                assert_eq!(r.generation(), g);
                assert_eq!(r.raw(), (u64::from(g) << 32) | u64::from(i));
                assert_eq!(CapRef::from_raw(r.raw()), r);
            }
        }
    }

    #[test]
    fn from_raw_is_total() {
        let r = CapRef::from_raw(0);
        assert_eq!((r.index(), r.generation(), r.raw()), (0, 0, 0));
        let r = CapRef::from_raw(u64::MAX);
        assert_eq!((r.index(), r.generation()), (u32::MAX, u32::MAX));
        assert_eq!(CapRef::SELF, r);
        assert_eq!(CapRef::SELF.raw(), u64::MAX);
    }
}
