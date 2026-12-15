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

#[cfg(target_arch = "riscv64")]
unsafe extern "C" {
    /// The first byte of the image, from the link script; only its address is used.
    safe static __image_start: u8;
}

#[cfg(target_arch = "riscv64")]
/// The run-time address of the image's first byte (pc-relative, so where the code actually runs).
pub(crate) fn image_start() -> usize {
    (&raw const __image_start).addr()
}

/// The first Rust function, reached from `_start` with the stack set and `.bss` cleared.
// SAFETY: `rust_entry` is the only symbol with this name in the image, so the unmangled name
// cannot collide with another definition; it is called only from the assembly above.
#[cfg(target_arch = "riscv64")]
#[unsafe(no_mangle)]
extern "C" fn rust_entry(hartid: usize, dtb: usize) -> ! {
    crate::boot::kmain(hartid, dtb)
}

/// The symbol the linker takes as the entry on the architectures without a boot path yet.
// SAFETY: `_start` is the only symbol with this name in the image, so the unmangled name cannot
// collide with another definition.
#[cfg(not(target_arch = "riscv64"))]
#[unsafe(no_mangle)]
pub(crate) extern "C" fn _start() -> ! {
    loop {
        core::hint::spin_loop();
    }
}

/// The architecture name the boot banner prints.
#[cfg(target_arch = "riscv64")]
pub(crate) const ARCH: &str = "riscv64";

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
