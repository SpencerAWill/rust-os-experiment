//! The spike's `no_main` bare-metal binary. It exists to be built for the bare-metal triples, not
//! booted: the run declared in `Cargo.toml` only satisfies `cargo xtask spike check`.

#![no_std]
#![no_main]

use core::panic::PanicInfo;

/// The entry symbol. The `unsafe(no_mangle)` attribute and the `unsafe` call to
/// `hw::mmio::read_reg_or` are why this module is the one `allow`.
#[allow(unsafe_code)]
mod entry {
    #[unsafe(no_mangle)]
    pub extern "C" fn _start() -> ! {
        let sum = logic::add_saturating(iface::VERSION, 1);
        // SAFETY: the address is zero, which `read_reg_or` never dereferences.
        let _ = unsafe { hw::mmio::read_reg_or(0, sum) };
        loop {}
    }
}

#[panic_handler]
fn panic(_: &PanicInfo<'_>) -> ! {
    loop {}
}
