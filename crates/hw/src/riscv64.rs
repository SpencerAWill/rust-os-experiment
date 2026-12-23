//! RISC-V 64 hardware access: the NS16550A UART of the QEMU `virt` machine.

use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::trap::Riscv64Frame;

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
pub type Handler = extern "C" fn(&mut Riscv64Frame) -> !;

/// The handler `install` was given, as an address; 0 until then.
static HANDLER: AtomicUsize = AtomicUsize::new(0);

/// Bytes the stub reserves for the frame: its size rounded up to the 16-byte stack alignment.
const FRAME_BYTES: usize = size_of::<Riscv64Frame>().next_multiple_of(16);

// The trap stub (spec 032 R1, §4.4): `stvec` direct mode, so 4-byte aligned. It runs on the
// current stack, saves x1 to x31 and the status registers into a `Riscv64Frame` (offsets from
// `offset_of!`), and calls the installed handler with a pointer to the frame; the handler
// does not return, so there is no restore path.
core::arch::global_asm!(
    ".section .text.trap_entry,\"ax\"",
    ".balign 4",
    ".global hw_trap_entry",
    "hw_trap_entry:",
    "addi sp, sp, -{frame_bytes}",
    "sd x1, {o_ra}(sp)",
    "sd x2, {o_sp}(sp)",
    "sd x3, {o_gp}(sp)",
    "sd x4, {o_tp}(sp)",
    "sd x5, {o_t0}(sp)",
    "sd x6, {o_t1}(sp)",
    "sd x7, {o_t2}(sp)",
    "sd x8, {o_s0}(sp)",
    "sd x9, {o_s1}(sp)",
    "sd x10, {o_a0}(sp)",
    "sd x11, {o_a1}(sp)",
    "sd x12, {o_a2}(sp)",
    "sd x13, {o_a3}(sp)",
    "sd x14, {o_a4}(sp)",
    "sd x15, {o_a5}(sp)",
    "sd x16, {o_a6}(sp)",
    "sd x17, {o_a7}(sp)",
    "sd x18, {o_s2}(sp)",
    "sd x19, {o_s3}(sp)",
    "sd x20, {o_s4}(sp)",
    "sd x21, {o_s5}(sp)",
    "sd x22, {o_s6}(sp)",
    "sd x23, {o_s7}(sp)",
    "sd x24, {o_s8}(sp)",
    "sd x25, {o_s9}(sp)",
    "sd x26, {o_s10}(sp)",
    "sd x27, {o_s11}(sp)",
    "sd x28, {o_t3}(sp)",
    "sd x29, {o_t4}(sp)",
    "sd x30, {o_t5}(sp)",
    "sd x31, {o_t6}(sp)",
    // The interrupted stack pointer is the one before the `addi`.
    "addi t0, sp, {frame_bytes}",
    "sd t0, {o_sp}(sp)",
    "csrr t0, sepc",
    "sd t0, {o_sepc}(sp)",
    "csrr t0, sstatus",
    "sd t0, {o_sstatus}(sp)",
    "csrr t0, scause",
    "sd t0, {o_scause}(sp)",
    "csrr t0, stval",
    "sd t0, {o_stval}(sp)",
    "mv a0, sp",
    "la t0, {handler}",
    "ld t0, 0(t0)",
    "jalr ra, t0, 0",
    // Not reached: the handler is `-> !`. Park if it ever returns.
    "1: wfi",
    "j 1b",
    frame_bytes = const FRAME_BYTES,
    o_ra = const offset_of!(Riscv64Frame, ra),
    o_sp = const offset_of!(Riscv64Frame, sp),
    o_gp = const offset_of!(Riscv64Frame, gp),
    o_tp = const offset_of!(Riscv64Frame, tp),
    o_t0 = const offset_of!(Riscv64Frame, t0),
    o_t1 = const offset_of!(Riscv64Frame, t1),
    o_t2 = const offset_of!(Riscv64Frame, t2),
    o_s0 = const offset_of!(Riscv64Frame, s0),
    o_s1 = const offset_of!(Riscv64Frame, s1),
    o_a0 = const offset_of!(Riscv64Frame, a0),
    o_a1 = const offset_of!(Riscv64Frame, a1),
    o_a2 = const offset_of!(Riscv64Frame, a2),
    o_a3 = const offset_of!(Riscv64Frame, a3),
    o_a4 = const offset_of!(Riscv64Frame, a4),
    o_a5 = const offset_of!(Riscv64Frame, a5),
    o_a6 = const offset_of!(Riscv64Frame, a6),
    o_a7 = const offset_of!(Riscv64Frame, a7),
    o_s2 = const offset_of!(Riscv64Frame, s2),
    o_s3 = const offset_of!(Riscv64Frame, s3),
    o_s4 = const offset_of!(Riscv64Frame, s4),
    o_s5 = const offset_of!(Riscv64Frame, s5),
    o_s6 = const offset_of!(Riscv64Frame, s6),
    o_s7 = const offset_of!(Riscv64Frame, s7),
    o_s8 = const offset_of!(Riscv64Frame, s8),
    o_s9 = const offset_of!(Riscv64Frame, s9),
    o_s10 = const offset_of!(Riscv64Frame, s10),
    o_s11 = const offset_of!(Riscv64Frame, s11),
    o_t3 = const offset_of!(Riscv64Frame, t3),
    o_t4 = const offset_of!(Riscv64Frame, t4),
    o_t5 = const offset_of!(Riscv64Frame, t5),
    o_t6 = const offset_of!(Riscv64Frame, t6),
    o_sepc = const offset_of!(Riscv64Frame, sepc),
    o_sstatus = const offset_of!(Riscv64Frame, sstatus),
    o_scause = const offset_of!(Riscv64Frame, scause),
    o_stval = const offset_of!(Riscv64Frame, stval),
    handler = sym HANDLER,
);

unsafe extern "C" {
    /// The first instruction of the trap stub, defined by the `global_asm!` above.
    fn hw_trap_entry();
}

/// Installs the trap entry so that an exception reaches `handler` (spec 032 R1).
///
/// Records `handler` and points `stvec` at the stub in direct mode.
///
/// # Safety
///
/// Call it once, on the boot core, in S-mode, before any other hart runs.
pub unsafe fn install(handler: Handler) {
    HANDLER.store(handler as usize, Ordering::Relaxed);
    let entry = hw_trap_entry as unsafe extern "C" fn() as usize;
    // SAFETY: `stvec` is a supervisor CSR the kernel owns; `entry` is the 4-byte-aligned
    // stub, so the low two bits are 0 (direct mode). The handler address is stored first,
    // so the stub never reads an empty `HANDLER` once `stvec` points at it. The block is not
    // `nomem`, so the compiler cannot move that store after it.
    unsafe { core::arch::asm!("csrw stvec, {0}", in(reg) entry, options(nostack)) };
}

// The test fault (spec 032 §4.6): a load from 0x8000000, which `virt` leaves unmapped between
// the PLIC and the test device (measured in plan step 4: scause 5, stval = the address).
// `norvc` keeps the faulting instruction a fixed 4 bytes; the label is its address.
#[cfg(feature = "test-fault")]
core::arch::global_asm!(
    ".section .text.test_fault,\"ax\"",
    ".balign 4",
    ".global hw_test_fault",
    ".global hw_test_fault_insn",
    ".option push",
    ".option norvc",
    "hw_test_fault:",
    "li t0, 0x8000000",
    "hw_test_fault_insn:",
    "ld t0, 0(t0)",
    // Not reached: the load faults and the handler does not return.
    "ret",
    ".option pop",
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
    // SAFETY: `hw_test_fault` is the routine above; it clobbers only `t0`, which the call's
    // clobber list names, and faults into the installed trap stub.
    unsafe {
        core::arch::asm!("call {f}", f = sym hw_test_fault, clobber_abi("C"));
    }
}
