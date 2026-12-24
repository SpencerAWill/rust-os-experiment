# crates/kernel-image/

Status: Living (2026-12-15). The bootable kernel image: the entry point, the boot sequence and the panic handler, linking the other crates. It builds and boots on riscv64 and aarch64 under QEMU `virt` and on x86_64 under QEMU `q35` through Limine, printing a banner and the capability table's boot demo (the `cap:` lines) on the serial port (and a deliberate panic with `--panic`).

## When this applies

- You change the entry code, the panic handler or what the image links.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; depends on `abi`, `kernel` and `hw`.
- `link/riscv64.ld`: the link script: one loadable segment at `0x8020_0000` (VMA = LMA, MMU off), `_start` first, a 16 KiB stack and the symbols the entry stub uses; `xtask` passes it to the linker, and a change to it rebuilds the image.
- `link/aarch64.ld`: the same shape for aarch64: one loadable segment at `0x4020_0000` (VMA = LMA, MMU presumed off), `_start` first, a 16 KiB stack and the same five symbols.
- `link/x86_64.ld`: the higher-half link for Limine: three `PT_LOAD` segments (R+X, R, RW) from `0xffff_ffff_8020_0000`, each on a 4 KiB boundary, `ET_EXEC`, `.limine_requests` kept in the RW segment, a 16 KiB stack.
- `Cargo.toml` also has the feature `boot-panic`: the image panics on purpose after its banner (`cargo xtask run --arch riscv64 --panic`), and `boot-fault`: it loads from an unmapped address after the capability demo and the trap handler prints the fault report (`cargo xtask run --arch riscv64 --fault`; wins over `boot-panic`), and `boot-paging` (x86_64; chunk 033: builds page tables and switches to them; the feature exists, nothing uses it yet). Every image has the `.arena` section (1 MiB, `NOLOAD`, a `static` in `entry`; the allocator's memory, unused so far), and the x86_64 link script defines `__text_start`/`__text_end`, `__rodata_start`/`__rodata_end` and `__data_start` (to `__image_end`) for the tables. The x86_64 image also carries the Limine Executable Address request, read by `entry::executable_address` (nothing calls it yet).
- `src/`: `main.rs` has `#![cfg_attr(target_os = "none", no_std, no_main)]` (the host build is an empty `fn main() {}`; `entry` and `panic` exist only under `target_os = "none"`) and the three `deny` attributes, unconditional (`unsafe_code`, `unsafe_op_in_unsafe_fn`, `clippy::missing_safety_doc`). The allowed module is `entry`, `#[allow(unsafe_code)]`, which holds the `_start` symbol (an assembly stub that sets the stack, clears `.bss` and jumps to `rust_entry`; the aarch64 stub also parks unless at EL1, the x86_64 stub is entered by Limine, and each header lists what it does not set up), the Limine base-revision tag (x86_64; Limine writes its third word, which `kmain` reads back), `rust_entry` and the one call per architecture that makes the UART handle. `boot` is safe: `kmain` installs the trap vectors, prints the banner and parks, or panics with `boot-panic`, or faults with `boot-fault`. `trap` is safe: the handler (the `kernel::trap` report over the UART, guarded against nesting) and one `extern "C"` wrapper per frame type. `panic` is safe and holds the panic handler (the report over the UART). A new architecture must supply `ARCH`, `console()`, `park()` and its `_start` stub, or the image does not compile. The formatting is in `kernel::report`, so the host tests it.

It is `no_main` only on bare metal, so the host `test` and `clippy` runs still exclude it, and it is built per triple. Every `unsafe` block needs a `SAFETY` comment ([ADR 0006](../../docs/adr/0006-test-strategy-and-unsafe-policy.md)). The approved list of modules is in `xtask/src/check_unsafe.rs`. See [ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1 and [`crates/README.md`](../README.md).
