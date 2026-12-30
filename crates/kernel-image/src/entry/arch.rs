//! The architecture glue: the name, console, park, user-mode entry and trap installation of each architecture.

/// The architecture name the boot banner prints.
#[cfg(target_arch = "riscv64")]
pub(crate) const ARCH: &str = "riscv64";

/// The architecture name the boot banner prints.
#[cfg(target_arch = "x86_64")]
pub(crate) const ARCH: &str = "x86_64";

/// The architecture name the boot banner prints.
#[cfg(target_arch = "aarch64")]
pub(crate) const ARCH: &str = "aarch64";

/// The console of the QEMU `virt` machine, for the boot path and the panic handler.
#[cfg(target_arch = "riscv64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `virt` machine (spec 020 §4.3), where
    // the NS16550A is where `Uart::new` requires and nothing else uses it; the stub's early
    // tables map it at its direct-map address, before any Rust runs.
    unsafe { hw::riscv64::Uart::new() }
}

/// Waits for interrupts forever; where the boot path and the panic handler end.
#[cfg(target_arch = "riscv64")]
pub(crate) fn park() -> ! {
    loop {
        hw::riscv64::wait_for_interrupt();
    }
}

/// Runs the H-extension probe (spec 044 section 4.2) and returns what it read. Without the H
/// extension the first instruction traps and this does not return; the trap report is the result.
#[cfg(target_arch = "riscv64")]
pub(crate) fn hext_probe() -> kernel::hext::HextProbe {
    // SAFETY: called once from `kmain` after `install_traps`, on the boot hart, in S-mode (the
    // mode the stub's hand-off gives); the probe's contract is the only thing it requires.
    unsafe { hw::riscv64::hext_probe() }
}

/// The console of the QEMU `virt` machine, for the boot path and the panic handler.
#[cfg(target_arch = "aarch64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `virt` machine (spec 021 §4.2), where
    // the PL011 is at physical 0x0900_0000 and nothing else uses it; the stub's early tables map
    // it as Device memory at the kernel address `Uart::new` requires, before any Rust runs.
    unsafe { hw::aarch64::Uart::new() }
}

/// Waits for interrupts forever; where the boot path and the panic handler end.
#[cfg(target_arch = "aarch64")]
pub(crate) fn park() -> ! {
    loop {
        hw::aarch64::wait_for_interrupt();
    }
}

/// The console of the QEMU `q35` machine (COM1), for the boot path and the panic handler.
#[cfg(target_arch = "x86_64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `q35` machine in ring 0 (spec 022
    // section 4.2), where a 16550 answers at COM1 and nothing else uses its ports.
    unsafe { hw::x86_64::Uart::new() }
}

/// Halts the core forever; where the boot path and the panic handler end.
#[cfg(target_arch = "x86_64")]
pub(crate) fn park() -> ! {
    loop {
        hw::x86_64::wait_for_interrupt();
    }
}

/// Enters `hw`'s own user-mode test program on its own stack; never returns.
pub(crate) fn enter_user() -> ! {
    // SAFETY: called once from `kmain` after `install_traps`, at the privilege level the
    // stub's hand-off gives (S-mode on riscv64, EL1 on aarch64). On riscv64 the entry and the
    // stack top passed are the ones `hw` exports for its own test program and its own 4 KiB
    // stack (read here, not taken from the caller), as high-half addresses that the early tables
    // do not open to U-mode, so the program faults on its first fetch. On aarch64 and x86_64 `enter_user` takes no
    // arguments and runs after `kmain` mapped `USER_CODE_ENTRY` and `USER_STACK` (ring 0 from
    // Limine's entry state on x86_64).
    unsafe {
        #[cfg(target_arch = "riscv64")]
        hw::riscv64::enter_user(
            hw::riscv64::test_user_entry(),
            hw::riscv64::test_user_stack_top(),
        );
        #[cfg(target_arch = "aarch64")]
        hw::aarch64::enter_user();
        #[cfg(target_arch = "x86_64")]
        hw::x86_64::enter_user();
    }
}

/// Installs this architecture's trap entry, with the image's handler.
pub(crate) fn install_traps() {
    // SAFETY: called once, from `kmain` as its first statement, on the boot core: `rust_entry`
    // is the only caller of `kmain`, no other core or hart is started by this image, and no
    // trap can have been taken before (the stubs are not installed until this returns). The
    // image runs in the privilege level `install` requires (ring 0, EL1, S-mode): on aarch64 the
    // entry stub's `CurrentEL` check, on riscv64 S-mode from OpenSBI's hand-off, on x86_64 ring 0
    // from Limine's entry state.
    unsafe {
        #[cfg(target_arch = "riscv64")]
        hw::riscv64::install(crate::trap::handle);
        #[cfg(target_arch = "aarch64")]
        hw::aarch64::install(crate::trap::handle);
        #[cfg(target_arch = "x86_64")]
        hw::x86_64::install(crate::trap::handle);
    }
}
