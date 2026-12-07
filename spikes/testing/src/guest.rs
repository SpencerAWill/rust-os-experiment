//! Serial output, `halt` and the Rust entry point: the parts of the guest that are the same on
//! both architectures and hold `unsafe` (allowed in `main.rs`, ADR 0006 rule 2).

use crate::arch;
use testing::{mmio::ByteReg, ring::hex16};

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

pub fn put_str(s: &str) {
    s.bytes().for_each(put_byte);
}

/// Prints `0x` and 16 hex digits.
pub fn put_hex(value: u64) {
    put_str("0x");
    hex16(value).into_iter().for_each(put_byte);
}

pub fn halt() -> ! {
    loop {
        // SAFETY: `wfi` has no memory effect and is valid at every privilege level.
        unsafe { core::arch::asm!("wfi", options(nomem, nostack)) }
    }
}

/// Called by the entry code with the first entry argument (riscv64: the hart id).
#[unsafe(no_mangle)]
extern "C" fn entry_rust(arg0: u64) -> ! {
    if !arch::describe(arg0) {
        put_str("state mismatch, marker withheld\n");
        halt()
    }
    if cfg!(feature = "fail") {
        put_str("exit: fail run, marker withheld\n");
    } else {
        put_str("SPIKE DONE\n");
    }
    arch::exit(!cfg!(feature = "fail"));
    // The exit call returned: on `virt` none of the three should.
    put_str("EXIT RETURNED\n");
    halt()
}
