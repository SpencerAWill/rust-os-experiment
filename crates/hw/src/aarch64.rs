//! `AArch64` hardware access: the PL011 UART of the QEMU `virt` machine.

use core::fmt;

/// Where QEMU `virt` maps the first PL011 (an assumption about the machine, not read from the
/// device tree).
const UART_BASE: usize = 0x0900_0000;
/// Offset of the flag register, `UARTFR`.
const UARTFR: usize = 0x18;
/// `UARTFR` bit 5, `TXFF`: the transmit FIFO (or holding register) is full.
const UARTFR_TXFF: u32 = 1 << 5;
/// The most polls `write_byte` makes while waiting for room in the transmitter.
const POLL_LIMIT: u32 = 1_000_000;

/// The write side of the `virt` PL011.
#[derive(Debug)]
pub struct Uart(());

impl Uart {
    /// A handle on the PL011 at its fixed `virt` address.
    ///
    /// # Safety
    ///
    /// The code must run on the QEMU `virt` machine, where the PL011 is mapped at
    /// `0x0900_0000` (data register at offset 0, flag register at offset `0x18`, both
    /// 4-byte aligned) and nothing else uses that range.
    pub unsafe fn new() -> Self {
        Uart(())
    }

    /// Writes one byte once the transmitter has room.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the transmitter was still full after 1,000,000 polls; nothing is
    /// written.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error> {
        let ready = kernel::poll::poll_until(POLL_LIMIT, || {
            // SAFETY: `Uart::new`'s contract holds for any `Uart`: the PL011 is mapped at
            // `UART_BASE` and nothing else uses that range; `UARTFR` is a readable, 4-byte
            // aligned 32-bit register at a non-null address.
            let fr = unsafe { ((UART_BASE + UARTFR) as *const u32).read_volatile() };
            fr & UARTFR_TXFF == 0
        });
        if !ready {
            return Err(fmt::Error);
        }
        // SAFETY: as above, by `Uart::new`'s contract; offset 0 is `UARTDR`, a writable,
        // 4-byte aligned register of which the low byte is the data.
        unsafe { (UART_BASE as *mut u32).write_volatile(u32::from(byte)) };
        Ok(())
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().try_for_each(|b| self.write_byte(b))
    }
}

/// Suspends the core until an interrupt is pending (`wfi`).
pub fn wait_for_interrupt() {
    // SAFETY: `wfi` reads and writes no memory and no registers the compiler uses; it may
    // return at any time, including at once, which the callers' loops allow for.
    unsafe { core::arch::asm!("wfi", options(nomem, nostack)) };
}
