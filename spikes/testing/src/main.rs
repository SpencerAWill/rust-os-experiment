//! Stub binary; step 2 of the chunk replaces it with the QEMU exit runs.

#![no_std]
#![no_main]

#[panic_handler]
fn panic(_info: &core::panic::PanicInfo) -> ! {
    loop {}
}
