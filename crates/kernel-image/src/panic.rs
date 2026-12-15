//! The panic handler: reports over the UART on riscv64, then parks. It does not allocate.

/// Writes the report to the UART, ignoring write errors, then parks.
#[cfg(target_arch = "riscv64")]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    let mut uart = crate::entry::uart();
    let location = info.location().map(|l| (l.file(), l.line(), l.column()));
    let _ = kernel::report::panic_report(&mut uart, location, &info.message());
    loop {
        hw::riscv64::wait_for_interrupt();
    }
}

/// There is no console on these architectures yet: spin.
#[cfg(not(target_arch = "riscv64"))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
