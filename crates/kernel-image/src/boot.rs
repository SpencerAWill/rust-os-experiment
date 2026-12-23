//! The first safe Rust function of the image.

/// Prints the boot banner and the capability demo's lines, then panics on purpose
/// (`boot-panic`) or parks. Never returns.
///
/// `dtb` is passed on, not read. On aarch64 it is `x0` on entry: measured as 0 for a bare ELF under
/// `-M virt` in M0.4, not read back by this image, and never dereferenced (see the comment on the
/// aarch64 stub in `entry`).
///
/// # Panics
///
/// With the `boot-panic` feature, always, on purpose.
pub(crate) fn kmain(hartid: usize, _dtb: usize) -> ! {
    // First, so that a fault anywhere below is reported (spec 032 R1).
    install_traps();
    let mut console = crate::entry::console();
    #[cfg(target_arch = "x86_64")]
    if !crate::entry::base_revision_supported() {
        // A failed write is ignored: there is nowhere else to report.
        let _ = core::fmt::Write::write_str(&mut console, "unsupported Limine base revision\n");
        crate::entry::park()
    }
    // A failed write (the UART never became ready) is ignored: there is nowhere else to report.
    let _ = kernel::report::banner(
        crate::entry::ARCH,
        hartid,
        crate::entry::image_start(),
        &mut console,
    );
    // The capability table demo; a failed write is ignored for the same reason.
    let _ = kernel::cap::boot_demo(&mut console);
    // `boot-fault` wins over `boot-panic`: the fault is the test (spec 032 §4.6).
    #[cfg(feature = "boot-fault")]
    {
        let address = test_fault_address();
        let _ = core::fmt::Write::write_fmt(
            &mut console,
            format_args!("fault test: trigger at {address:#x}\n"),
        );
        test_fault();
        // The fault does not return; if the routine does, there is nothing left to do.
        crate::entry::park()
    }
    #[cfg(all(feature = "boot-panic", not(feature = "boot-fault")))]
    panic!("deliberate");
    #[cfg(not(any(feature = "boot-panic", feature = "boot-fault")))]
    crate::entry::park()
}

/// Installs this architecture's trap entry, with the image's handler.
fn install_traps() {
    #[cfg(target_arch = "riscv64")]
    hw::riscv64::install(crate::trap::handle);
    #[cfg(target_arch = "aarch64")]
    hw::aarch64::install(crate::trap::handle);
    #[cfg(target_arch = "x86_64")]
    hw::x86_64::install(crate::trap::handle);
}

/// The address of this architecture's faulting instruction.
#[cfg(feature = "boot-fault")]
fn test_fault_address() -> usize {
    #[cfg(target_arch = "riscv64")]
    return hw::riscv64::test_fault_address();
    #[cfg(target_arch = "aarch64")]
    return hw::aarch64::test_fault_address();
    #[cfg(target_arch = "x86_64")]
    return hw::x86_64::test_fault_address();
}

/// Runs this architecture's test fault.
#[cfg(feature = "boot-fault")]
fn test_fault() {
    #[cfg(target_arch = "riscv64")]
    hw::riscv64::test_fault();
    #[cfg(target_arch = "aarch64")]
    hw::aarch64::test_fault();
    #[cfg(target_arch = "x86_64")]
    hw::x86_64::test_fault();
}
