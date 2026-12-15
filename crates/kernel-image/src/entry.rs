//! The image's entry point: the symbol the linker takes as the entry, and the first Rust call.

// On riscv64 the stub sets the stack, clears `.bss`, and jumps to `rust_entry`; `a0` (hart id)
// and `a1` (device-tree address) pass through untouched.
#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(
    r#"
    .section .text._start, "ax"
    .globl _start
_start:
    la sp, __stack_top
    la t0, __bss_start
    la t1, __bss_end
1:
    bgeu t0, t1, 2f
    sd zero, 0(t0)
    addi t0, t0, 8
    j 1b
2:
    tail rust_entry
"#
);

// On aarch64 the stub is entered by QEMU's `-kernel` loader at EL1 (observed: the stub parks
// otherwise, and the banner printed) with the MMU presumed off (not read back). `x0` was
// measured as 0 for a bare ELF under `-M virt` in M0.4 (`docs/chunks/004-spike-runner/log.md`,
// `-cpu max`); this image does not read it back. The device tree is expected at `0x4000_0000`
// (unverified). Nothing dereferences `x0`; whoever first uses it must observe it first. The stub
// parks, printing nothing, unless `CurrentEL` is EL1; passes `x0` on as the second argument;
// computes the hart as `MPIDR_EL1.Aff0` (enough for `-smp 1`; not a core identifier on
// multi-cluster machines); sets the stack, clears `.bss`, and jumps to `rust_entry(hart, dtb)`.
//
// It does not set up: the exception vectors (`VBAR_EL1`), the MMU and caches, FP and SIMD access
// (`CPACR_EL1`; the softfloat target emits none, checked on the built ELF), secondary cores, or
// the PSTATE interrupt masks beyond what QEMU hands over.
#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(
    r#"
    .section .text._start, "ax"
    .globl _start
_start:
    mrs x9, CurrentEL
    lsr x9, x9, #2
    cmp x9, #1
    b.ne 3f
    mov x1, x0
    mrs x0, mpidr_el1
    and x0, x0, #0xff
    adrp x9, __stack_top
    add x9, x9, :lo12:__stack_top
    mov sp, x9
    adrp x2, __bss_start
    add x2, x2, :lo12:__bss_start
    adrp x3, __bss_end
    add x3, x3, :lo12:__bss_end
1:
    cmp x2, x3
    b.hs 2f
    str xzr, [x2], #8
    b 1b
2:
    b rust_entry
3:
    wfe
    b 3b
"#
);

#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
unsafe extern "C" {
    /// The first byte of the image, from the link script; only its address is used.
    safe static __image_start: u8;
}

#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
/// The run-time address of the image's first byte (pc-relative, so where the code actually runs).
pub(crate) fn image_start() -> usize {
    (&raw const __image_start).addr()
}

/// The first Rust function, reached from `_start` with the stack set and `.bss` cleared.
///
/// On aarch64 `dtb` is `x0` on entry: measured as 0 for a bare ELF under `-M virt` in M0.4, not
/// read back by this image, and never dereferenced (see the comment on the aarch64 stub in `entry`).
// SAFETY: `rust_entry` is the only symbol with this name in the image, so the unmangled name
// cannot collide with another definition; it is called only from the assembly above.
#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
#[unsafe(no_mangle)]
extern "C" fn rust_entry(hartid: usize, dtb: usize) -> ! {
    crate::boot::kmain(hartid, dtb)
}

/// The symbol the linker takes as the entry on the architectures without a boot path yet.
// SAFETY: `_start` is the only symbol with this name in the image, so the unmangled name cannot
// collide with another definition.
#[cfg(not(any(target_arch = "aarch64", target_arch = "riscv64")))]
#[unsafe(no_mangle)]
pub(crate) extern "C" fn _start() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// The architecture name the boot banner prints.
#[cfg(target_arch = "riscv64")]
pub(crate) const ARCH: &str = "riscv64";

/// The architecture name the boot banner prints.
#[cfg(target_arch = "aarch64")]
pub(crate) const ARCH: &str = "aarch64";

/// The console of the QEMU `virt` machine, for the boot path and the panic handler.
#[cfg(target_arch = "riscv64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `virt` machine (spec 020 §4.3), where
    // the NS16550A is at the address `Uart::new` requires and nothing else uses it.
    unsafe { hw::riscv64::Uart::new() }
}

/// Waits for interrupts forever; where the boot path and the panic handler end.
#[cfg(target_arch = "riscv64")]
pub(crate) fn park() -> ! {
    loop {
        hw::riscv64::wait_for_interrupt();
    }
}

/// The console of the QEMU `virt` machine, for the boot path and the panic handler.
#[cfg(target_arch = "aarch64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `virt` machine (spec 021 §4.2), where
    // the PL011 is at the address `Uart::new` requires and nothing else uses it.
    unsafe { hw::aarch64::Uart::new() }
}

/// Waits for interrupts forever; where the boot path and the panic handler end.
#[cfg(target_arch = "aarch64")]
pub(crate) fn park() -> ! {
    loop {
        hw::aarch64::wait_for_interrupt();
    }
}
