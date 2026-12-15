//! The panic handler: reports over the UART, then parks. It does not allocate.

/// Writes the report to the UART, ignoring write errors, then parks.
#[panic_handler]
fn panic(info: &core::panic::PanicInfo<'_>) -> ! {
    let mut console = crate::entry::console();
    let location = info.location().map(|l| (l.file(), l.line(), l.column()));
    let _ = kernel::report::panic_report(&mut console, location, &info.message());
    crate::entry::park()
}
