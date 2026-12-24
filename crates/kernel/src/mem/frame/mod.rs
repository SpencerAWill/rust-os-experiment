//! The frame allocator: 4 KiB physical frames over one fixed arena, tracked by a bitmap.

use core::fmt;

/// The size of a frame in bytes.
pub const FRAME_SIZE: u64 = 4096;

/// Why [`Allocator::new`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NewError {
    /// The base is not 4 KiB aligned, or the arena would run past the end of the address space.
    BadBase,
}

impl fmt::Display for NewError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::BadBase => f.write_str("arena base is unaligned or the arena overflows"),
        }
    }
}

impl core::error::Error for NewError {}

/// Why [`Allocator::alloc`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AllocError {
    /// Every frame is allocated.
    Exhausted,
}

impl fmt::Display for AllocError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exhausted => f.write_str("no free frame"),
        }
    }
}

impl core::error::Error for AllocError {}

/// Why [`Allocator::free`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreeError {
    /// The address is unaligned or outside the arena.
    OutOfRange,
    /// The frame is not allocated (never allocated, or already freed).
    NotAllocated,
}

impl fmt::Display for FreeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::OutOfRange => f.write_str("address is unaligned or outside the arena"),
            Self::NotAllocated => f.write_str("frame is not allocated"),
        }
    }
}

impl core::error::Error for FreeError {}

/// A frame allocator over `FRAMES` contiguous frames starting at a physical base address.
///
/// Single owner, `&mut self`, no lock. A returned frame is not cleared.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Allocator<const FRAMES: usize> {
    base: u64,
    used: [bool; FRAMES],
}

impl<const FRAMES: usize> Allocator<FRAMES> {
    /// An allocator with every frame free. `base` must be 4 KiB aligned and the arena must not
    /// overflow `u64`.
    ///
    /// # Errors
    ///
    /// [`NewError::BadBase`] if the base is unaligned or the arena overflows.
    pub fn new(base: u64) -> Result<Self, NewError> {
        let bytes = (FRAMES as u64).checked_mul(FRAME_SIZE);
        let fits = bytes.is_some_and(|b| base.checked_add(b).is_some());
        if !base.is_multiple_of(FRAME_SIZE) || !fits {
            return Err(NewError::BadBase);
        }
        Ok(Self {
            base,
            used: [false; FRAMES],
        })
    }

    /// The physical address of the lowest free frame, now marked allocated.
    ///
    /// # Errors
    ///
    /// [`AllocError::Exhausted`] if every frame is allocated.
    pub fn alloc(&mut self) -> Result<u64, AllocError> {
        let index = self
            .used
            .iter()
            .position(|used| !used)
            .ok_or(AllocError::Exhausted)?;
        self.used[index] = true;
        Ok(self.base + index as u64 * FRAME_SIZE)
    }

    /// Return a frame. Refuses an unaligned or out-of-arena address and a frame not allocated;
    /// a refused call changes nothing.
    ///
    /// # Errors
    ///
    /// [`FreeError::OutOfRange`] or [`FreeError::NotAllocated`].
    pub fn free(&mut self, phys: u64) -> Result<(), FreeError> {
        let offset = phys.checked_sub(self.base).ok_or(FreeError::OutOfRange)?;
        if !offset.is_multiple_of(FRAME_SIZE) {
            return Err(FreeError::OutOfRange);
        }
        let index = usize::try_from(offset / FRAME_SIZE).map_err(|_| FreeError::OutOfRange)?;
        let slot = self.used.get_mut(index).ok_or(FreeError::OutOfRange)?;
        if !*slot {
            return Err(FreeError::NotAllocated);
        }
        *slot = false;
        Ok(())
    }

    /// Whether `phys` is the address of a frame of this arena that is allocated now.
    pub fn is_allocated(&self, phys: u64) -> bool {
        let Some(offset) = phys.checked_sub(self.base) else {
            return false;
        };
        if !offset.is_multiple_of(FRAME_SIZE) {
            return false;
        }
        usize::try_from(offset / FRAME_SIZE)
            .ok()
            .and_then(|index| self.used.get(index))
            .is_some_and(|used| *used)
    }

    /// How many frames are allocated.
    pub fn allocated(&self) -> usize {
        self.used.iter().filter(|used| **used).count()
    }
}

/// Whether `phys` lies in the `frames` frames from `base` (any byte of them, aligned or not).
#[must_use]
pub fn arena_contains(base: u64, frames: usize, phys: u64) -> bool {
    let len = (frames as u64).saturating_mul(FRAME_SIZE);
    phys.checked_sub(base).is_some_and(|offset| offset < len)
}

/// Whether `phys` lies in the half-open range `[start, end)`; an empty or inverted range
/// contains nothing.
#[must_use]
pub fn range_contains(start: u64, end: u64, phys: u64) -> bool {
    start <= phys && phys < end
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    const BASE: u64 = 0x10_0000;
    type A = Allocator<4>;

    fn arena() -> A {
        A::new(BASE).unwrap()
    }

    #[test]
    fn new_rejects_unaligned_base() {
        assert_eq!(A::new(BASE + 1), Err(NewError::BadBase));
        assert_eq!(A::new(BASE + 0xfff), Err(NewError::BadBase));
        assert!(A::new(0).is_ok());
    }

    #[test]
    fn new_rejects_overflowing_arena() {
        assert_eq!(A::new(u64::MAX - 0xfff), Err(NewError::BadBase));
    }

    #[test]
    fn alloc_to_exhaustion_then_exhausted() {
        let mut a = arena();
        let mut got = [0u64; 4];
        for (i, slot) in got.iter_mut().enumerate() {
            let f = a.alloc().unwrap();
            assert_eq!(f % FRAME_SIZE, 0);
            assert!((BASE..BASE + 4 * FRAME_SIZE).contains(&f));
            assert_eq!(f, BASE + i as u64 * FRAME_SIZE, "lowest free first");
            *slot = f;
        }
        for i in 0..4 {
            for j in i + 1..4 {
                assert_ne!(got[i], got[j]);
            }
        }
        assert_eq!(a.allocated(), 4);
        let before = a.clone();
        assert_eq!(a.alloc(), Err(AllocError::Exhausted));
        assert_eq!(a, before);
    }

    #[test]
    fn freed_frame_is_reused_lowest_first() {
        let mut a = arena();
        for _ in 0..4 {
            a.alloc().unwrap();
        }
        a.free(BASE + 2 * FRAME_SIZE).unwrap();
        a.free(BASE + FRAME_SIZE).unwrap();
        assert_eq!(a.allocated(), 2);
        assert_eq!(a.alloc(), Ok(BASE + FRAME_SIZE));
        assert_eq!(a.alloc(), Ok(BASE + 2 * FRAME_SIZE));
    }

    #[test]
    fn free_out_of_range() {
        let mut a = arena();
        a.alloc().unwrap();
        let before = a.clone();
        for addr in [
            BASE + 1,
            BASE + 0xfff,
            BASE - FRAME_SIZE,
            0,
            BASE + 4 * FRAME_SIZE,
            u64::MAX,
        ] {
            assert_eq!(a.free(addr), Err(FreeError::OutOfRange), "{addr:#x}");
            assert_eq!(a, before);
        }
    }

    #[test]
    fn free_not_allocated() {
        let mut a = arena();
        let before = a.clone();
        assert_eq!(a.free(BASE), Err(FreeError::NotAllocated));
        assert_eq!(a, before);
        let f = a.alloc().unwrap();
        a.free(f).unwrap();
        let after = a.clone();
        assert_eq!(a.free(f), Err(FreeError::NotAllocated));
        assert_eq!(a, after);
    }

    #[test]
    fn zero_frame_arena_is_always_exhausted() {
        let mut a = Allocator::<0>::new(BASE).unwrap();
        assert_eq!(a.alloc(), Err(AllocError::Exhausted));
        assert_eq!(a.free(BASE), Err(FreeError::OutOfRange));
    }

    #[test]
    fn is_allocated_answers_only_for_allocated_frame_addresses() {
        let mut a = arena();
        let first = a.alloc().unwrap();
        assert_eq!(first, BASE);
        assert!(a.is_allocated(BASE));
        assert!(!a.is_allocated(BASE + FRAME_SIZE), "a free frame");
        assert!(!a.is_allocated(BASE - FRAME_SIZE), "below the arena");
        assert!(!a.is_allocated(BASE + 8), "not frame-aligned");
        assert!(!a.is_allocated(BASE + 4 * FRAME_SIZE), "past the arena");
        a.free(BASE).unwrap();
        assert!(!a.is_allocated(BASE), "freed again");
    }

    #[test]
    fn arena_contains_covers_exactly_the_frames() {
        let end = BASE + 4 * FRAME_SIZE;
        assert!(!arena_contains(BASE, 4, BASE - 1));
        assert!(arena_contains(BASE, 4, BASE));
        assert!(arena_contains(BASE, 4, BASE + 0xfff));
        assert!(arena_contains(BASE, 4, end - 1));
        assert!(!arena_contains(BASE, 4, end));
        assert!(!arena_contains(BASE, 0, BASE));
        assert!(arena_contains(0, usize::MAX, u64::MAX - 1));
    }

    #[test]
    fn range_contains_is_half_open() {
        assert!(!range_contains(0x1000, 0x3000, 0xfff));
        assert!(range_contains(0x1000, 0x3000, 0x1000));
        assert!(range_contains(0x1000, 0x3000, 0x1001));
        assert!(range_contains(0x1000, 0x3000, 0x2fff));
        assert!(!range_contains(0x1000, 0x3000, 0x3000));
        assert!(!range_contains(0x1000, 0x3000, 0x3001));
        // Empty and inverted ranges contain nothing.
        assert!(!range_contains(0x1000, 0x1000, 0x1000));
        assert!(!range_contains(0x3000, 0x1000, 0x2000));
        // The top of the address space: `end` is exclusive, so `u64::MAX` is never inside.
        assert!(range_contains(0, u64::MAX, u64::MAX - 1));
        assert!(!range_contains(0, u64::MAX, u64::MAX));
        assert!(!range_contains(u64::MAX, u64::MAX, u64::MAX));
    }

    #[test]
    fn errors_display() {
        use std::string::ToString;
        assert_ne!(NewError::BadBase.to_string(), "");
        assert_ne!(AllocError::Exhausted.to_string(), "");
        assert_ne!(FreeError::OutOfRange.to_string(), "");
        assert_ne!(FreeError::NotAllocated.to_string(), "");
    }
}

#[cfg(test)]
mod model;

#[cfg(kani)]
mod kani;
