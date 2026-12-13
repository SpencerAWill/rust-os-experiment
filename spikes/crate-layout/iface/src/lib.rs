//! The shared interface: types a guest and the core agree on. Safe code only.

#![no_std]
#![forbid(unsafe_code)]

/// Interface version.
pub const VERSION: u32 = 1;

/// A badge naming a capability slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot(pub u32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slot_equality() {
        assert_eq!(Slot(VERSION), Slot(1));
    }
}
