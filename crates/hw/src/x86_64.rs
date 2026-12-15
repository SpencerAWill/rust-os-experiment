//! `x86_64` hardware access: the 16550 UART at COM1 (I/O port `0x3F8`) of the QEMU `q35` machine.
//!
//! Write side only, with no setup: QEMU's UART works at reset without baud or line-control
//! programming, which is not true of a real machine, so this driver is not valid on hardware.

use core::fmt;

/// The I/O port of COM1's transmit holding register (`THR`).
const COM1_DATA: u16 = 0x3F8;
/// The I/O port of COM1's line status register (`LSR`).
const COM1_LSR: u16 = 0x3FD;
/// `LSR` bit 5, `THRE`: the transmit holding register is empty, so a byte may be written.
const LSR_THRE: u8 = 1 << 5;
/// The most polls `write_byte` makes while waiting for the transmit holding register.
const POLL_LIMIT: u32 = 1_000_000;

/// The write side of COM1 on `q35`.
#[derive(Debug)]
pub struct Uart(());

impl Uart {
    /// A handle on the 16550 at COM1.
    ///
    /// # Safety
    ///
    /// The code must run on the QEMU `q35` machine in ring 0 (or with I/O privilege), where
    /// a 16550 answers at I/O ports `0x3F8` to `0x3FF` and nothing else uses them.
    pub unsafe fn new() -> Self {
        Uart(())
    }

    /// Writes one byte once the transmit holding register is empty.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the register was still full after 1,000,000 polls; nothing is written.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error> {
        let ready = kernel::poll::poll_until(POLL_LIMIT, || {
            let lsr: u8;
            // SAFETY: `Uart::new`'s contract holds for any `Uart`: a 16550 answers at COM1 and
            // nothing else uses its ports; `in` from the `LSR` port only reads the device.
            unsafe {
                core::arch::asm!(
                    "in al, dx",
                    in("dx") COM1_LSR,
                    out("al") lsr,
                    options(nomem, nostack, preserves_flags),
                );
            }
            lsr & LSR_THRE != 0
        });
        if !ready {
            return Err(fmt::Error);
        }
        // SAFETY: as above, by `Uart::new`'s contract; the `THR` port takes one data byte once
        // `LSR` bit 5 is set, which the poll above saw.
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") COM1_DATA,
                in("al") byte,
                options(nomem, nostack, preserves_flags),
            );
        }
        Ok(())
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().try_for_each(|b| self.write_byte(b))
    }
}

/// Halts the core until an interrupt is pending (`hlt`).
pub fn wait_for_interrupt() {
    // SAFETY: `hlt` reads and writes no memory and no registers the compiler uses; it may
    // return at any time (an interrupt or NMI), which the callers' loops allow for. It needs
    // ring 0, which Limine's entry state has (`PROTOCOL.md`, "Machine State at Entry").
    unsafe { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)) };
}
