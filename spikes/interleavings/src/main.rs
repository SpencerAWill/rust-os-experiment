//! The spike's `no_main` bare-metal binary. It exists to be built for the bare-metal triple, not
//! booted: the run declared in `Cargo.toml` only satisfies `cargo xtask spike check`.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

/// The entry symbol. The `unsafe(no_mangle)` attribute is why this module is the one `allow`.
#[allow(unsafe_code)]
mod entry {
    #[unsafe(no_mangle)]
    pub extern "C" fn _start() -> ! {
        loop {}
    }
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    loop {}
}
