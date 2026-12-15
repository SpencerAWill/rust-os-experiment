//! The image's entry point. A stub that the first boot chunk replaces.

/// The symbol the linker takes as the image's entry; it never returns.
///
/// `#[unsafe(no_mangle)]` is the one thing here the `unsafe_code` lint rejects, which is why this
/// module, and no other, carries `#[allow(unsafe_code)]`.
// SAFETY: `_start` is the only symbol with this name in the image, so the unmangled name cannot
// collide with another definition.
#[unsafe(no_mangle)]
pub(crate) extern "C" fn _start() -> ! {
    loop {
        core::hint::spin_loop();
    }
}
