//! Spike: how a QEMU guest ends the machine with a pass or a fail (chunk 013, spec §4.3 check 2).
//! The guest prints one line naming its exit mechanism and the state it read, then either the
//! marker and the exit call, or (feature `fail`) no marker and the failure exit. If the state it
//! read is not the expected one it prints `state mismatch` and withholds the marker. The runner
//! reports `FAIL` for a run that never prints the marker. The per-architecture module owns the
//! entry code and the exit; `guest` owns the serial output and `entry_rust`. This file holds no
//! `unsafe` (`deny(unsafe_code)`; ADR 0006 rule 2).

#![no_std]
#![no_main]
#![deny(unsafe_code)]

#[cfg(all(target_arch = "aarch64", not(feature = "psci")))]
compile_error!("aarch64 needs the feature `psci`");
#[cfg(all(target_arch = "riscv64", feature = "finisher", feature = "srst"))]
compile_error!("riscv64 needs exactly one of the features `finisher` and `srst`, not both");
#[cfg(all(
    target_arch = "riscv64",
    not(feature = "finisher"),
    not(feature = "srst")
))]
compile_error!("riscv64 needs exactly one of the features `finisher` and `srst`");

#[cfg(target_arch = "aarch64")]
#[allow(unsafe_code)]
mod aarch64;
#[allow(unsafe_code)]
mod guest;
#[cfg(target_arch = "riscv64")]
#[allow(unsafe_code)]
mod riscv64;
#[cfg(target_arch = "aarch64")]
use aarch64 as arch;
#[cfg(target_arch = "riscv64")]
use riscv64 as arch;

#[panic_handler]
fn panic(_: &core::panic::PanicInfo<'_>) -> ! {
    guest::put_str("PANIC\n");
    guest::halt()
}
