//! The panic handler: reports over the UART on riscv64 and aarch64, then parks. It does not allocate.

/// Writes the report to the UART, ignoring write errors, then parks.
#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    let mut console = crate::entry::console();
    let location = info.location().map(|l| (l.file(), l.line(), l.column()));
    let _ = kernel::report::panic_report(&mut console, location, &info.message());
    crate::entry::park()
}

/// There is no console on these architectures yet: spin.
#[cfg(not(any(target_arch = "aarch64", target_arch = "riscv64")))]
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
