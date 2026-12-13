//! Hardware access. `unsafe_code` is denied here; the one module that needs it is named.

#![no_std]
#![deny(unsafe_code)]

/// The only module allowed `unsafe`. A new `allow` elsewhere shows in review.
#[allow(unsafe_code)]
pub mod mmio {
    /// Reads a 32-bit register, or returns `default` for a null address.
    ///
    /// Not a real MMIO read: the spike only needs a confined `unsafe` block to lint.
    pub fn read_reg_or(addr: usize, default: u32) -> u32 {
        if addr == 0 {
            return default;
        }
        // SAFETY: the caller of this spike function passes an address of a live `u32`.
        unsafe { core::ptr::read_volatile(addr as *const u32) }
    }

    /// Reads through a pointer.
    ///
    /// # Safety
    ///
    /// `p` must be valid for a volatile read of a `u32`.
    pub unsafe fn read_ptr(p: *const u32) -> u32 {
        // SAFETY: the caller guarantees `p` is valid, per the contract above.
        unsafe { core::ptr::read_volatile(p) }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn null_gives_default() {
            assert_eq!(read_reg_or(0, 7), 7);
        }

        #[test]
        fn reads_a_live_value() {
            let x: u32 = 42;
            // SAFETY: `&x` is a valid, aligned pointer to a live `u32`.
            assert_eq!(unsafe { read_ptr(&raw const x) }, 42);
        }
    }
}
