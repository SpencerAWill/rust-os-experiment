//! The first safe Rust function of the image.

/// Prints the boot banner, then panics on purpose (`boot-panic`) or parks. Never returns.
///
/// `dtb` is passed on, not read. On aarch64 it is `x0` on entry: measured as 0 for a bare ELF under
/// `-M virt` in M0.4, not read back by this image, and never dereferenced (see the comment on the
/// aarch64 stub in `entry`).
///
/// # Panics
///
/// With the `boot-panic` feature, always, on purpose.
pub(crate) fn kmain(hartid: usize, _dtb: usize) -> ! {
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
    #[cfg(feature = "boot-panic")]
    panic!("accidental");
    #[cfg(not(feature = "boot-panic"))]
    crate::entry::park()
}
