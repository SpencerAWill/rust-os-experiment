//! `AArch64` hardware access: the PL011 UART of the QEMU `virt` machine.

use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::trap::Aarch64Frame;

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

/// The trap handler `install` takes: called with the saved frame, never returns.
pub type Handler = extern "C" fn(&mut Aarch64Frame) -> !;

/// The handler `install` was given, as an address; 0 until then.
static HANDLER: AtomicUsize = AtomicUsize::new(0);

/// Bytes the stub reserves for the frame: its size rounded up to the 16-byte stack alignment.
const FRAME_BYTES: usize = size_of::<Aarch64Frame>().next_multiple_of(16);

// The vector table and trap stub (spec 032 R1, §4.4). `VBAR_EL1` needs 2 KiB alignment; each of
// the 16 entries is 0x80 bytes. Every entry reserves the frame on the current stack, saves
// x0 and x1, puts its index (0 to 15) in x0 and branches to the common stub, which saves the
// rest into an `Aarch64Frame` (offsets from `offset_of!`) and calls the installed handler with
// a pointer to it. The handler does not return, so there is no restore path. Entries 0 to 3
// interrupt code running on `SP_EL0` (the current EL with `SPSel` 0) and entries 8 to 15 come
// from a lower EL (its `SP_EL0`); the frame records `SP_EL0` for both. Only entries 4 to 7
// (current EL on `SP_ELx`) interrupt code on the stack the stub is using.
core::arch::global_asm!(
    ".section .text.trap_entry,\"ax\"",
    ".macro hw_vec idx",
    ".balign 0x80",
    "sub sp, sp, #{frame_bytes}",
    "stp x0, x1, [sp, #{o_x0}]",
    "mov x0, #\\idx",
    "b hw_trap_common",
    ".endm",
    ".balign 0x800",
    ".global hw_vectors",
    "hw_vectors:",
    "hw_vec 0", "hw_vec 1", "hw_vec 2", "hw_vec 3",
    "hw_vec 4", "hw_vec 5", "hw_vec 6", "hw_vec 7",
    "hw_vec 8", "hw_vec 9", "hw_vec 10", "hw_vec 11",
    "hw_vec 12", "hw_vec 13", "hw_vec 14", "hw_vec 15",
    ".balign 4",
    "hw_trap_common:",
    "stp x2, x3, [sp, #{o_x2}]",
    "stp x4, x5, [sp, #{o_x4}]",
    "stp x6, x7, [sp, #{o_x6}]",
    "stp x8, x9, [sp, #{o_x8}]",
    "stp x10, x11, [sp, #{o_x10}]",
    "stp x12, x13, [sp, #{o_x12}]",
    "stp x14, x15, [sp, #{o_x14}]",
    "stp x16, x17, [sp, #{o_x16}]",
    "stp x18, x19, [sp, #{o_x18}]",
    "stp x20, x21, [sp, #{o_x20}]",
    "stp x22, x23, [sp, #{o_x22}]",
    "stp x24, x25, [sp, #{o_x24}]",
    "stp x26, x27, [sp, #{o_x26}]",
    "stp x28, x29, [sp, #{o_x28}]",
    "str x30, [sp, #{o_x30}]",
    "str x0, [sp, #{o_source}]",
    // The interrupted stack pointer: the one before the `sub` for entries 4 to 7 (current EL on
    // SP_ELx), SP_EL0 for the others (0 to 3, and 8 to 15 from a lower EL).
    "add x1, sp, #{frame_bytes}",
    "sub x2, x0, #4",
    "cmp x2, #4",
    "b.lo 1f",
    "mrs x1, sp_el0",
    "1:",
    "str x1, [sp, #{o_sp}]",
    "mrs x1, elr_el1",
    "str x1, [sp, #{o_elr}]",
    "mrs x1, spsr_el1",
    "str x1, [sp, #{o_spsr}]",
    "mrs x1, esr_el1",
    "str x1, [sp, #{o_esr}]",
    "mrs x1, far_el1",
    "str x1, [sp, #{o_far}]",
    "mov x0, sp",
    "adrp x1, {handler}",
    "ldr x1, [x1, :lo12:{handler}]",
    "blr x1",
    // Not reached: the handler is `-> !`. Park if it ever returns.
    "2: wfi",
    "b 2b",
    frame_bytes = const FRAME_BYTES,
    o_x0 = const offset_of!(Aarch64Frame, x0),
    o_x2 = const offset_of!(Aarch64Frame, x2),
    o_x4 = const offset_of!(Aarch64Frame, x4),
    o_x6 = const offset_of!(Aarch64Frame, x6),
    o_x8 = const offset_of!(Aarch64Frame, x8),
    o_x10 = const offset_of!(Aarch64Frame, x10),
    o_x12 = const offset_of!(Aarch64Frame, x12),
    o_x14 = const offset_of!(Aarch64Frame, x14),
    o_x16 = const offset_of!(Aarch64Frame, x16),
    o_x18 = const offset_of!(Aarch64Frame, x18),
    o_x20 = const offset_of!(Aarch64Frame, x20),
    o_x22 = const offset_of!(Aarch64Frame, x22),
    o_x24 = const offset_of!(Aarch64Frame, x24),
    o_x26 = const offset_of!(Aarch64Frame, x26),
    o_x28 = const offset_of!(Aarch64Frame, x28),
    o_x30 = const offset_of!(Aarch64Frame, x30),
    o_source = const offset_of!(Aarch64Frame, source),
    o_sp = const offset_of!(Aarch64Frame, sp),
    o_elr = const offset_of!(Aarch64Frame, elr),
    o_spsr = const offset_of!(Aarch64Frame, spsr),
    o_esr = const offset_of!(Aarch64Frame, esr),
    o_far = const offset_of!(Aarch64Frame, far),
    handler = sym HANDLER,
);

unsafe extern "C" {
    /// The vector table, defined by the `global_asm!` above (2 KiB aligned).
    fn hw_vectors();
}

/// Installs the trap entry so that an exception reaches `handler` (spec 032 R1).
///
/// Records `handler`, points `VBAR_EL1` at the vector table and synchronises.
///
/// # Safety
///
/// Call it once, on the boot core, at EL1, before any other core runs.
pub unsafe fn install(handler: Handler) {
    HANDLER.store(handler as usize, Ordering::Relaxed);
    let table = hw_vectors as unsafe extern "C" fn() as usize;
    // SAFETY: `VBAR_EL1` is an EL1 system register the kernel owns; `table` is the 2 KiB
    // aligned vector table, so the reserved low bits are 0. The handler address is stored
    // first, so the stub never reads an empty `HANDLER` once `VBAR_EL1` points at the table.
    // `isb` makes the write take effect before the next instruction. The block is not `nomem`,
    // so the compiler cannot move the `HANDLER` store after it.
    unsafe {
        core::arch::asm!("msr vbar_el1, {0}", "isb", in(reg) table, options(nostack));
    }
}

// The test fault (spec 032 §4.6): a load from 0xc000000, which `virt` leaves unmapped between
// the GIC and the PCIe window start (measured in plan step 4: ESR 0x96000010, FAR = the
// address). The label is the faulting instruction's address.
#[cfg(feature = "test-fault")]
core::arch::global_asm!(
    ".section .text.test_fault,\"ax\"",
    ".balign 4",
    ".global hw_test_fault",
    ".global hw_test_fault_insn",
    "hw_test_fault:",
    "movz x0, #0xc00, lsl #16",
    "hw_test_fault_insn:",
    "ldr x0, [x0]",
    // Not reached: the load faults and the handler does not return.
    "ret",
);

#[cfg(feature = "test-fault")]
unsafe extern "C" {
    fn hw_test_fault();
    fn hw_test_fault_insn();
}

/// The address of the faulting instruction of [`test_fault`] (spec 032 §4.6).
#[cfg(feature = "test-fault")]
#[must_use]
pub fn test_fault_address() -> usize {
    hw_test_fault_insn as unsafe extern "C" fn() as usize
}

/// Performs the test fault (spec 032 §4.6): a load from an unmapped address.
#[cfg(feature = "test-fault")]
pub fn test_fault() {
    // SAFETY: `hw_test_fault` is the routine above; it clobbers only `x0`, which the call's
    // clobber list covers, and faults into the installed vector table.
    unsafe {
        core::arch::asm!("bl {f}", f = sym hw_test_fault, clobber_abi("C"));
    }
}
