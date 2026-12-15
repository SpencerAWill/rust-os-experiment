# crates/kernel-image/

Status: Living (2026-12-14). The bootable kernel image: the entry point and the panic handler, linking the other crates.

## When this applies

- You change the entry code, the panic handler or what the image links.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; depends on `abi`, `kernel` and `hw`.
- `src/`: `main.rs` has `#![cfg_attr(target_os = "none", no_std, no_main)]` (the host build is an empty `fn main() {}`; `entry` and `panic` exist only under `target_os = "none"`) and the three `deny` attributes, unconditional (`unsafe_code`, `unsafe_op_in_unsafe_fn`, `clippy::missing_safety_doc`). The allowed module is `entry`, `#[allow(unsafe_code)]`, which holds the `_start` symbol. `panic` is safe and holds the panic handler. Both are stubs for now.

It is `no_main` only on bare metal, so the host `test` and `clippy` runs still exclude it, and it is built per triple. Every `unsafe` block needs a `SAFETY` comment ([ADR 0006](../../docs/adr/0006-test-strategy-and-unsafe-policy.md)). The approved list of modules is in `xtask/src/check_unsafe.rs`. See [ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1 and [`crates/README.md`](../README.md).
