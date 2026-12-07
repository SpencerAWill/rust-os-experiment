//! aarch64 entry and exit by PSCI `SYSTEM_OFF` (feature `psci`) over `hvc`, the conduit QEMU's
//! `virt` uses when the guest starts at EL1 (chunk 013 measured this; this run does not read
//! `CurrentEL` or the PSCI version again, because the scenario does not depend on them: a wrong
//! conduit shows as no exit, and the runner's deadline reports it).
//!
//! Not set up: secondary cores (one core assumed); MMU and caches (off); exception vectors
//! (`VBAR_EL1` is not written, any exception hangs); `.bss` is not zeroed (QEMU's loader
//! zero-fills it); floating point beyond `CPACR_EL1.FPEN`, which is set before the first Rust
//! function; EL2 (entered at EL1).

use core::arch::{asm, global_asm};

const PSCI_SYSTEM_OFF: u64 = 0x8400_0008;

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    mov  x1, #(3 << 20)      // CPACR_EL1.FPEN: the compiler may emit FP/SIMD anywhere
    msr  cpacr_el1, x1
    isb
    ldr  x1, =__stack_top
    mov  sp, x1
    bl   entry_rust
1:  wfi
    b    1b
"#
);

/// Calls PSCI `SYSTEM_OFF`. On `virt` it does not return.
pub fn exit() {
    // SAFETY: an `hvc` PSCI call, valid at EL1 on `virt`; it clobbers only x0 to x3 (SMCCC).
    unsafe {
        asm!("hvc #0", inout("x0") PSCI_SYSTEM_OFF => _, inout("x1") 0u64 => _,
             inout("x2") 0u64 => _, inout("x3") 0u64 => _, options(nostack));
    }
}
