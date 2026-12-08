//! Serial output, `halt` and the Rust entry point: the parts of the guest that are the same on
//! both architectures and hold `unsafe` (allowed on this module only, ADR 0006 rule 2).

use crate::arch;

/// The serial data register on QEMU's `virt`: the first PL011 on aarch64, the NS16550A on
/// riscv64. Neither is set up: QEMU's models accept bytes without it.
#[cfg(target_arch = "aarch64")]
const UART: usize = 0x0900_0000;
#[cfg(target_arch = "riscv64")]
const UART: usize = 0x1000_0000;

fn put_byte(byte: u8) {
    // SAFETY: `UART` is the data register of that device on `virt`, a byte-wide register;
    // nothing else in the guest uses it.
    unsafe { core::ptr::write_volatile(UART as *mut u8, byte) };
}

pub fn put_str(s: &str) {
    s.bytes().for_each(put_byte);
}

pub fn halt() -> ! {
    loop {
        // SAFETY: `wfi` has no memory effect and is valid at every privilege level.
        unsafe { core::arch::asm!("wfi", options(nomem, nostack)) }
    }
}

/// Called by the entry code. Runs the scenario; the marker is printed only if every check
/// passed. The exit call is the same either way (PSCI has no status); the runner decides from
/// the marker.
#[unsafe(no_mangle)]
extern "C" fn entry_rust() -> ! {
    if crate::scenario() {
        put_str("SPIKE DONE\n");
    } else {
        put_str("scenario failed, marker withheld\n");
    }
    arch::exit();
    // The exit call returned: on `virt` neither should.
    put_str("EXIT RETURNED\n");
    halt()
}
