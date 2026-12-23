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

/// The trap handler `install` takes: called with the saved frame, never returns.
pub type Handler = extern "C" fn(&mut kernel::trap::Riscv64Frame) -> !;

/// The handler `install` was given, as an address; 0 until then.
static HANDLER: core::sync::atomic::AtomicUsize = core::sync::atomic::AtomicUsize::new(0);

/// Installs the trap entry so that an exception reaches `handler` (spec 032 R1).
///
/// Placeholder: it records `handler` and installs no vector yet (plan steps 7 to 9).
pub fn install(handler: Handler) {
    HANDLER.store(handler as usize, core::sync::atomic::Ordering::Relaxed);
}

/// The address of the faulting instruction of [`test_fault`] (spec 032 §4.6).
///
/// Placeholder until the assembly routine exists: the address of [`test_fault`].
#[cfg(feature = "test-fault")]
#[must_use]
pub fn test_fault_address() -> usize {
    test_fault as fn() as usize
}

/// Performs the test fault (spec 032 §4.6).
///
/// Placeholder until the assembly routine exists: parks without faulting.
#[cfg(feature = "test-fault")]
pub fn test_fault() {
    loop {
        wait_for_interrupt();
    }
}
