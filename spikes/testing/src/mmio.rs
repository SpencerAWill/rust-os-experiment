//! The library module that may contain `unsafe` (`#[allow(unsafe_code)]` in `lib.rs`): byte-wide
//! and 32-bit memory-mapped registers.

/// A write-only byte register at a fixed address.
pub struct ByteReg {
    addr: *mut u8,
}

impl ByteReg {
    /// # Safety
    ///
    /// `addr` must be valid for volatile one-byte writes for as long as the
    /// `ByteReg` is used, and nothing else may write through it concurrently.
    pub const unsafe fn new(addr: *mut u8) -> Self {
        Self { addr }
    }

    /// Writes one byte to the register.
    pub fn write(&self, byte: u8) {
        // SAFETY: `new`'s contract makes `addr` valid for a volatile one-byte write.
        unsafe {
            core::ptr::write_volatile(self.addr, byte);
        }
    }
}

/// A write-only 32-bit register at a fixed address.
pub struct WordReg {
    addr: *mut u32,
}

impl WordReg {
    /// # Safety
    ///
    /// `addr` must be aligned and valid for volatile four-byte writes for as long as the
    /// `WordReg` is used, and nothing else may write through it concurrently.
    pub const unsafe fn new(addr: *mut u32) -> Self {
        Self { addr }
    }

    /// Writes one 32-bit word to the register.
    pub fn write(&self, word: u32) {
        // SAFETY: `new`'s contract makes `addr` valid for a volatile four-byte write.
        unsafe {
            core::ptr::write_volatile(self.addr, word);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{ByteReg, WordReg};

    #[test]
    fn word_write_reaches_the_address() {
        let mut cell = 0u32;
        // SAFETY: `cell` outlives `reg` and nothing else touches it meanwhile.
        let reg = unsafe { WordReg::new(&mut cell) };
        reg.write(0x5555_3333);
        assert_eq!(cell, 0x5555_3333);
    }

    #[test]
    fn write_reaches_the_address() {
        let mut cell = 0u8;
        // SAFETY: `cell` outlives `reg` and nothing else touches it meanwhile.
        let reg = unsafe { ByteReg::new(&mut cell) };
        reg.write(0x5a);
        assert_eq!(cell, 0x5a);
    }
}
