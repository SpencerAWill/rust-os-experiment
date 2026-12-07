//! aarch64 entry and exit by PSCI `SYSTEM_OFF` (feature `psci`) over `hvc`, the conduit QEMU's
//! `virt` uses when the guest starts at EL1 (the run reads `PSCI_VERSION` and `CurrentEL`
//! before it relies on it). PSCI `SYSTEM_OFF` carries no status: the pass and fail exits are the
//! same call, so a fail run is told apart only by the marker it withholds.
//!
//! Not set up: secondary cores (one core assumed); MMU and caches (off); no exception vectors
//! (`VBAR_EL1` is not written, any exception hangs); `.bss` is not zeroed (QEMU's loader
//! zero-fills it); `CPACR_EL1.FPEN` is set before the first Rust function, nothing else for FP;
//! no EL2 setup (entered at EL1; `describe` returns true only for `CurrentEL` 1 and a PSCI
//! version that is not negative as a 32-bit value; the version's number is not compared).

use crate::guest::{put_hex, put_str};
use core::arch::{asm, global_asm};

const PSCI_VERSION: u64 = 0x8400_0000;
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

fn psci(function: u64) -> u64 {
    let ret: u64;
    // SAFETY: an `hvc` PSCI call, valid at EL1 on `virt`; it clobbers only x0 to x3 (SMCCC).
    unsafe {
        asm!("hvc #0", inout("x0") function => ret, inout("x1") 0u64 => _,
             inout("x2") 0u64 => _, inout("x3") 0u64 => _, options(nostack));
    }
    ret
}

/// Prints the state read and returns whether it is the expected one.
pub fn describe(_arg0: u64) -> bool {
    let el: u64;
    // SAFETY: reading `CurrentEL` has no side effect.
    unsafe { asm!("mrs {}, CurrentEL", out(reg) el, options(nomem, nostack)) };
    put_str("arch=aarch64 mech=psci-system-off CurrentEL=");
    put_hex(el >> 2);
    put_str(" psci_version=");
    let version = psci(PSCI_VERSION);
    put_hex(version);
    put_str("\n");
    // A negative 32-bit value is a PSCI error code (NOT_SUPPORTED is -1).
    el >> 2 == 1 && (version as u32 as i32) >= 0
}

/// Calls PSCI `SYSTEM_OFF`; `ok` makes no difference (PSCI has no status). On `virt` it does not
/// return; if it does, the return value is printed and the caller reports it.
pub fn exit(_ok: bool) {
    let ret = psci(PSCI_SYSTEM_OFF);
    put_str("psci returned ");
    put_hex(ret);
    put_str("\n");
}
