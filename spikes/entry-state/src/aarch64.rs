//! aarch64 entry: save `x0`, set the stack, call Rust.
//!
//! The template assumes a single core (no `-smp`). FP/SIMD is left disabled (`CPACR_EL1.FPEN`),
//! so code that uses it must enable it first.

use core::arch::{asm, global_asm};

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    mov x19, x0              // keep the entry x0 before anything uses it
    ldr x1, =__stack_top
    mov sp, x1
    mov x0, x19
    bl  entry_rust
1:  wfi
    b   1b
"#
);

/// Reads `CurrentEL` (bits 3:2 hold the level).
fn current_el() -> u64 {
    let value: u64;
    // SAFETY: `CurrentEL` is readable at EL1 and above, which is all QEMU can enter at.
    unsafe {
        asm!("mrs {}, CurrentEL", out(reg) value, options(nomem, nostack, preserves_flags));
    }
    value >> 2
}

/// Called from `_start` with the entry value of `x0`.
#[unsafe(no_mangle)]
extern "C" fn entry_rust(x0: u64) -> ! {
    crate::put_str("arch=aarch64 CurrentEL=");
    // The level is 0 to 3: one decimal digit.
    crate::put_byte(b'0' + (current_el() & 3) as u8);
    crate::put_str(" x0=");
    crate::put_hex(x0);
    crate::put_str("\n");
    crate::finish()
}
