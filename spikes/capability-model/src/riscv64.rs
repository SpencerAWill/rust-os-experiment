//! riscv64 entry and exit, run with `-bios none` (the hart enters in M-mode): the exit writes
//! the `virt` test finisher at 0x10_0000 (feature `finisher`).
//!
//! Not set up: one hart (`-smp` is not given; under `-bios none` every hart would enter on this
//! one stack); `mstatus.FS` is turned on before Rust runs, nothing else for FP; no trap vector
//! (`mtvec` is not written, a trap hangs); no MMU (`satp` is 0); `.bss` is not zeroed (QEMU's
//! loader zero-fills it); the H extension is off in the run. No machine state is read: the
//! scenario needs none.

use core::arch::global_asm;

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    la   sp, __stack_top
    li   t0, 0x6000          // mstatus.FS: the compiler may use FP
    csrs mstatus, t0
    call entry_rust
1:  wfi
    j    1b
"#
);

/// Writes the test finisher's pass code. QEMU stops the machine a moment after the write, not at
/// the instruction, so the guest may print a few bytes of `EXIT RETURNED` first.
pub fn exit() {
    // SAFETY: 0x10_0000 is the test finisher of `virt`, a 32-bit register.
    unsafe { core::ptr::write_volatile(0x10_0000 as *mut u32, 0x5555) };
}
