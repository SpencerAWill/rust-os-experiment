//! Stub binary so `cargo xtask spike check` can build this spike (chunk 014 step 4). Step 5
//! replaces it with the bare-metal scenario that runs the library and prints the marker.

#![no_std]
#![no_main]
#![forbid(unsafe_code)]

use capability_model as _;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    loop {}
}
