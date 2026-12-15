//! RISC-V 64 hardware access: the NS16550A UART of the QEMU `virt` machine.

use core::fmt;

/// Where QEMU `virt` maps the NS16550A (an assumption about the machine, not read from the
/// device tree).
const UART_BASE: usize = 0x1000_0000;
/// Offset of the line status register.
const LSR: usize = 5;
/// Line status bit: the transmit holding register is empty.
const LSR_TX_EMPTY: u8 = 1 << 5;
/// The most polls `write_byte` makes while waiting for the transmitter.
const POLL_LIMIT: u32 = 1_000_000;

/// The write side of the `virt` UART.
#[derive(Debug)]
pub struct Uart(());

impl Uart {
    /// A handle on the UART at its fixed `virt` address.
    ///
    /// # Safety
    ///
    /// The code must run on the QEMU `virt` machine, where the NS16550A is mapped at
    /// `0x1000_0000` and nothing else uses that range.
    pub unsafe fn new() -> Self {
        Uart(())
    }

    /// Writes one byte once the transmitter is ready.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the transmitter was not ready after 1,000,000 polls; nothing is written.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error> {
        let ready = kernel::poll::poll_until(POLL_LIMIT, || {
            // SAFETY: `Uart::new`'s contract holds for any `Uart`: the NS16550A is mapped at
            // `UART_BASE` and nothing else uses that range; the line status register is a
            // readable byte.
            let lsr = unsafe { ((UART_BASE + LSR) as *const u8).read_volatile() };
            lsr & LSR_TX_EMPTY != 0
        });
        if !ready {
            return Err(fmt::Error);
        }
        // SAFETY: as above, by `Uart::new`'s contract; offset 0 is the transmit holding register, a writable byte.
        unsafe { (UART_BASE as *mut u8).write_volatile(byte) };
        Ok(())
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().try_for_each(|b| self.write_byte(b))
    }
}

/// Suspends the hart until an interrupt is pending (`wfi`).
pub fn wait_for_interrupt() {
    // SAFETY: `wfi` reads and writes no memory and no registers the compiler uses; it may
    // return at any time, including at once, which the callers' loops allow for.
    unsafe { core::arch::asm!("wfi", options(nomem, nostack)) };
}
