//! The first safe Rust function of the image.

/// Prints the boot banner, then panics on purpose (`boot-panic`) or parks. Never returns.
///
/// `dtb` is passed on, not read.
///
/// # Panics
///
/// With the `boot-panic` feature, always, on purpose.
#[cfg(target_arch = "riscv64")]
pub(crate) fn kmain(hartid: usize, _dtb: usize) -> ! {
    let mut uart = crate::entry::uart();
    // A failed write (the UART never became ready) is ignored: there is nowhere else to report.
    let _ = kernel::report::banner("riscv64", hartid, crate::entry::image_start(), &mut uart);
    #[cfg(feature = "boot-panic")]
    panic!("deliberate");
    #[cfg(not(feature = "boot-panic"))]
    loop {
        hw::riscv64::wait_for_interrupt();
    }
}
