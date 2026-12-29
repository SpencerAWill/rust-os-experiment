//! The bootable kernel image: the entry point and the panic handler, linking the core crates.
//!
//! On a bare-metal target (`target_os = "none"`) it is a `no_std`, `no_main` image; on the host it
//! is an empty program, so that `cargo check --workspace` and rust-analyzer work.
#![cfg_attr(target_os = "none", no_std, no_main)]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::missing_safety_doc)]

// The core crates are linked into the image; nothing here calls them yet.
use abi as _;
use hw as _;
use kernel as _;

/// What this image does after the common boot, read from `BOOT_SCENARIO` when it is built; an
/// unknown name is a compile error (spec 045).
#[cfg(target_os = "none")]
const SCENARIO: kernel::boot_scenario::BootScenario =
    kernel::boot_scenario::BootScenario::parse(option_env!("BOOT_SCENARIO"));

#[cfg(target_os = "none")]
mod boot;
#[cfg(target_os = "none")]
#[allow(unsafe_code)]
mod entry;
#[cfg(target_os = "none")]
mod panic;
#[cfg(target_os = "none")]
mod trap;

/// The host build has nothing to run: the image is only built for the bare-metal triples.
#[cfg(not(target_os = "none"))]
fn main() {}
