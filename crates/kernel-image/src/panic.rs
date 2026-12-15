//! The panic handler. A stub that the first boot chunk replaces.

/// Halts by looping: there is nothing to report to yet.
#[panic_handler]
fn panic(_info: &core::panic::PanicInfo<'_>) -> ! {
    loop {
        core::hint::spin_loop();
    }
}
