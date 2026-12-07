//! Picks the linker script from the target and the `finisher` feature (no firmware: link at
//! the start of RAM).

use std::env;

fn main() {
    let arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let nobios = env::var_os("CARGO_FEATURE_FINISHER").is_some();
    let script = match (arch.as_str(), nobios) {
        ("aarch64", _) => "link-aarch64.ld",
        ("riscv64", false) => "link-riscv64.ld",
        ("riscv64", true) => "link-riscv64-nobios.ld",
        _ => return,
    };
    let dir = env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    println!("cargo:rustc-link-arg-bins=-T{dir}/{script}");
    println!("cargo:rerun-if-changed={script}");
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=CARGO_FEATURE_FINISHER");
}
