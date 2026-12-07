//! The one module that may contain `unsafe`: a byte-wide memory-mapped register.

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

#[cfg(test)]
mod tests {
    use super::ByteReg;

    #[test]
    fn write_reaches_the_address() {
        let mut cell = 0u8;
        // SAFETY: `cell` outlives `reg` and nothing else touches it meanwhile.
        let reg = unsafe { ByteReg::new(&mut cell) };
        reg.write(0x5a);
        assert_eq!(cell, 0x5a);
    }
}
