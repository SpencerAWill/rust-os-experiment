//! Safe core logic. Host-testable; no hardware access.

#![no_std]
#![forbid(unsafe_code)]

/// Adds with saturation; with the `interpose` feature it adds one more.
pub fn add_saturating(a: u32, b: u32) -> u32 {
    let sum = a.saturating_add(b);
    if cfg!(feature = "interpose") {
        sum.saturating_add(1)
    } else {
        sum
    }
}

/// Maps a slot to the next one.
pub fn next_slot(s: iface::Slot) -> iface::Slot {
    iface::Slot(s.0.wrapping_add(1))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[cfg(not(feature = "interpose"))]
    fn adds_and_saturates() {
        assert_eq!(add_saturating(1, 2), 3);
        assert_eq!(add_saturating(u32::MAX, 1), u32::MAX);
    }

    #[test]
    fn next_slot_wraps() {
        assert_eq!(next_slot(iface::Slot(u32::MAX)), iface::Slot(0));
    }
}
