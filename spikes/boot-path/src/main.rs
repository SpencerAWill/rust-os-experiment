//! Spike: the boot-path points ADR 0004 assigns to chunk #4, on QEMU (chunk 012, spec §4.3).
//! The per-architecture module owns the entry code and the checks; this file holds the serial
//! output and the marker.

#![no_std]
#![no_main]

#[cfg(target_arch = "aarch64")]
mod aarch64;

/// Writes one byte to the first PL011 of QEMU's `virt` (needs no setup under QEMU).
fn put_byte(byte: u8) {
    // SAFETY: the address is the PL011 data register of `virt`; nothing else uses the device.
    unsafe { core::ptr::write_volatile(0x0900_0000 as *mut u32, u32::from(byte)) }
}

fn put_str(s: &str) {
    s.bytes().for_each(put_byte);
}

/// Prints `0x` and 16 hex digits.
fn put_hex(value: u64) {
    put_str("0x");
    for shift in (0..16).rev() {
        let nibble = ((value >> (shift * 4)) & 0xf) as u8;
        put_byte(if nibble < 10 { b'0' + nibble } else { b'a' + nibble - 10 });
    }
}

fn halt() -> ! {
    loop {
        // SAFETY: `wfi` has no memory effect and is valid at every exception level.
        unsafe { core::arch::asm!("wfi", options(nomem, nostack)) }
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    put_str("PANIC\n");
    halt()
}
