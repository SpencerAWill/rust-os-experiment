//! riscv64 entry: save `a0` and `a1`, set the stack, call Rust.
//!
//! The template assumes a single hart (no `-smp`). Without firmware (`nobios`), every hart
//! enters `_start` with `a0` = its hart id, on one stack; under OpenSBI only the boot hart
//! enters, and its id need not be 0.
//!
//! The target has F/D. `sstatus.FS` is not guaranteed on at entry (not measured); set it before
//! FP use.

use core::arch::global_asm;

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    mv   s0, a0              // keep the entry a0 and a1 before anything uses them
    mv   s1, a1
    la   sp, __stack_top
    mv   a0, s0
    mv   a1, s1
    call entry_rust
1:  wfi
    j    1b

    // Returns 1 if `mhartid` can be read (M-mode), 0 if reading it traps to the
    // supervisor vector installed first (S-mode). `stvec` is saved and restored.
    .global probe_m_mode
probe_m_mode:
    la   t0, .Lprobe_trap
    csrrw t2, stvec, t0      // t2 = the old stvec; the trap handler leaves t2 alone
    li   a0, 1
    .option push
    .option norvc
    csrr t1, mhartid         // 4 bytes: the trap handler skips it
    .option pop
    csrw stvec, t2           // restored on both paths
    ret
    .balign 4
.Lprobe_trap:
    li   a0, 0
    csrr t0, sepc
    addi t0, t0, 4
    csrw sepc, t0
    sret
"#
);

unsafe extern "C" {
    /// Defined in the assembly above.
    fn probe_m_mode() -> u64;
}

/// Called from `_start` with the entry values of `a0` and `a1`.
#[unsafe(no_mangle)]
extern "C" fn entry_rust(a0: u64, a1: u64) -> ! {
    // SAFETY: `probe_m_mode` swaps `stvec` for its own trap vector and puts the old value
    // back before returning; the CSR is writable in M and S mode. It reads `mhartid`,
    // which either succeeds or traps to that vector, which resumes after it.
    let m_mode = unsafe { probe_m_mode() } == 1;
    crate::put_str("arch=riscv64 mode=");
    crate::put_str(if m_mode { "M" } else { "S" });
    crate::put_str(" a0=");
    crate::put_hex(a0);
    crate::put_str(" a1=");
    crate::put_hex(a1);
    crate::put_str("\n");
    crate::finish()
}
