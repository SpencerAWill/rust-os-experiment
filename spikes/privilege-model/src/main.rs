//! Spike: where do a core and its guests run? Options A and B of chunk 009, on QEMU.
//!
//! The per-architecture module owns the entry code, the guest and the four checks of the
//! chunk's spec (the mode at entry, a guest calling the core, a fault on memory the core did
//! not map for the guest, a timer preempting a guest that loops). This file holds the serial
//! output and the verdict, shared by the architectures.

#![no_std]
#![no_main]

use core::sync::atomic::{AtomicBool, Ordering};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "riscv64")]
mod riscv64;

static FAILED: AtomicBool = AtomicBool::new(false);

/// Writes one byte to the serial port of QEMU's `virt`: the first PL011 on aarch64 (32-bit store
/// to its data register), the NS16550 on riscv64 (byte store to its transmit register; QEMU needs
/// no setup).
fn put_byte(byte: u8) {
    // SAFETY: the addresses are the UARTs of QEMU's `virt`; a write to the data register is a
    // plain MMIO store, and nothing else in the image uses the device.
    unsafe {
        #[cfg(target_arch = "aarch64")]
        core::ptr::write_volatile(0x0900_0000 as *mut u32, u32::from(byte));
        #[cfg(target_arch = "riscv64")]
        core::ptr::write_volatile(0x1000_0000 as *mut u8, byte);
    }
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

/// How a check ended.
enum Outcome<'a> {
    Pass,
    Fail(&'a str),
    NotRun(&'a str),
}

/// Prints `CHECK <n> <name>: PASS`, `FAIL (<why>)` or `NOT RUN (<why>)`.
fn check(n: u8, name: &str, outcome: Outcome) {
    put_str("CHECK ");
    put_byte(b'0' + n);
    put_str(" ");
    put_str(name);
    match outcome {
        Outcome::Pass => put_str(": PASS"),
        Outcome::Fail(why) => {
            FAILED.store(true, Ordering::Relaxed);
            put_str(": FAIL (");
            put_str(why);
            put_str(")");
        }
        Outcome::NotRun(why) => {
            put_str(": NOT RUN (");
            put_str(why);
            put_str(")");
        }
    }
    put_str("\n");
}

/// Ends the run: the marker only if no check failed, then wait forever.
fn finish() -> ! {
    put_str(if FAILED.load(Ordering::Relaxed) { "SPIKE FAILED\n" } else { "SPIKE DONE\n" });
    halt()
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
