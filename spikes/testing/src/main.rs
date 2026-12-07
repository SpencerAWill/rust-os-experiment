//! Spike: how a QEMU guest ends the machine with a pass or a fail (chunk 013, spec §4.3 check 2).
//! The guest prints one line naming its exit mechanism and the state it read, then either the
//! marker and a pass exit, or (feature `fail`) no marker and a fail exit. The runner reports
//! `FAIL` for a run that never prints the marker. The per-architecture module owns the entry
//! code and the exit; this file owns the serial output.

#![no_std]
#![no_main]

use testing::{mmio::ByteReg, ring::hex16};

#[cfg(target_arch = "aarch64")]
mod aarch64;
#[cfg(target_arch = "riscv64")]
mod riscv64;
#[cfg(target_arch = "aarch64")]
use aarch64 as arch;
#[cfg(target_arch = "riscv64")]
use riscv64 as arch;

/// The serial data register on QEMU's `virt`: the first PL011 on aarch64, the NS16550A on
/// riscv64 (neither needs setup under QEMU).
#[cfg(target_arch = "aarch64")]
const UART: usize = 0x0900_0000;
#[cfg(target_arch = "riscv64")]
const UART: usize = 0x1000_0000;

fn put_byte(byte: u8) {
    // SAFETY: `UART` is the data register of that device on `virt`; nothing else uses it.
    unsafe { ByteReg::new(UART as *mut u8) }.write(byte);
}

fn put_str(s: &str) {
    s.bytes().for_each(put_byte);
}

/// Prints `0x` and 16 hex digits.
fn put_hex(value: u64) {
    put_str("0x");
    hex16(value).into_iter().for_each(put_byte);
}

fn halt() -> ! {
    loop {
        // SAFETY: `wfi` has no memory effect and is valid at every privilege level.
        unsafe { core::arch::asm!("wfi", options(nomem, nostack)) }
    }
}

/// Called by the entry code with the first entry argument (riscv64: the hart id).
#[unsafe(no_mangle)]
extern "C" fn entry_rust(arg0: u64) -> ! {
    arch::describe(arg0);
    if cfg!(feature = "fail") {
        put_str("exit: fail run, marker withheld\n");
    } else {
        put_str("SPIKE DONE\n");
    }
    arch::exit(!cfg!(feature = "fail"));
    // Reached only if the exit call returned.
    put_str("EXIT RETURNED\n");
    halt()
}

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    put_str("PANIC\n");
    halt()
}
