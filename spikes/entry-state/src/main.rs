//! Spike: what state does QEMU's `-kernel` leave a bare ELF in at its entry point?
//!
//! The per-architecture entry code (in `aarch64.rs` or `riscv64.rs`) saves the
//! entry registers, sets up a stack and calls `report`, which prints them over the
//! machine's first UART and then waits forever.

#![no_std]
#![no_main]

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "riscv64")]
mod riscv64;

/// Writes one byte to the machine's first UART: the PL011 data register (32-bit
/// store) on aarch64, the NS16550A transmit holding register (8-bit store) on riscv64.
fn put_byte(byte: u8) {
    #[cfg(target_arch = "aarch64")]
    // SAFETY: 0x0900_0000 is the PL011 of QEMU's `virt` machine; a write to its data
    // register is a plain MMIO store, and nothing else in the image uses the device.
    unsafe {
        core::ptr::write_volatile(0x0900_0000 as *mut u32, u32::from(byte));
    }
    #[cfg(target_arch = "riscv64")]
    // SAFETY: 0x1000_0000 is the NS16550A of QEMU's `virt` machine; a write to its
    // transmit register is a plain MMIO store, and nothing else uses the device.
    unsafe {
        core::ptr::write_volatile(0x1000_0000 as *mut u8, byte);
    }
}

/// Prints a string byte by byte, with no newline translation.
fn put_str(s: &str) {
    for byte in s.bytes() {
        put_byte(byte);
    }
}

/// Prints `0x` and 16 hex digits.
fn put_hex(value: u64) {
    put_str("0x");
    for shift in (0..16).rev() {
        let nibble = ((value >> (shift * 4)) & 0xf) as u8;
        put_byte(if nibble < 10 {
            b'0' + nibble
        } else {
            b'a' + nibble - 10
        });
    }
}

/// Ends every run: the marker on its own line, then wait forever.
fn finish() -> ! {
    put_str("SPIKE DONE\n");
    loop {
        #[cfg(target_arch = "aarch64")]
        // SAFETY: `wfi` has no memory effect and is valid at every exception level.
        unsafe {
            core::arch::asm!("wfi", options(nomem, nostack));
        }
        #[cfg(target_arch = "riscv64")]
        // SAFETY: `wfi` has no memory effect and is valid in M and S mode.
        unsafe {
            core::arch::asm!("wfi", options(nomem, nostack));
        }
    }
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    put_str("PANIC\n");
    loop {}
}
