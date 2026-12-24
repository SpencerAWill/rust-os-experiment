# crates/hw/

Status: Living (2026-12-15). Hardware access: one module per architecture, and a safe module for host tests.

## When this applies

- You add architecture-specific code, or code that needs `unsafe`.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; depends on `abi` and `kernel`.
- `src/`: `lib.rs` has `#![no_std]` and the three `deny` attributes (`unsafe_code`, `unsafe_op_in_unsafe_fn`, `clippy::missing_safety_doc`). The allowed modules, each `#[allow(unsafe_code)]` and gated on `target_os = "none"` and its architecture, are `x86_64`, `aarch64` and `riscv64`. `host` is safe and exists only off `target_os = "none"`, for tests. `riscv64` holds the write side of the QEMU `virt` NS16550A UART at `0x1000_0000` (`Uart`, whose constructor is `unsafe` and whose `write_byte` gives up after a bounded number of polls) and `wait_for_interrupt`. `aarch64` holds the same shape for the QEMU `virt` PL011 at `0x0900_0000` (`Uart`, polling `UARTFR` bit 5 before a volatile write to `UARTDR`) and `wait_for_interrupt`. `x86_64` holds the write side of the 16550 at COM1 (I/O port `0x3F8`, `Uart`, polling `LSR` bit 5 before an `out`, with no baud or line-control setup: valid on QEMU, not on real hardware) and `wait_for_interrupt` (`hlt`). Each module also has the trap entry (chunk 032): `install(handler)` sets `stvec` (riscv64), `VBAR_EL1` with a 16-entry table (aarch64), or the GDT, TSS and a 32-gate IDT with a separate double-fault stack (x86_64), and an assembly stub saves the registers into the `kernel::trap` frame and calls the handler; the feature `test-fault` adds `test_fault` and `test_fault_address`, an assembly load from an unmapped address. `x86_64` also has the paging primitives of chunk 033: `load_cr3` (unsafe; the new tables must map the running code, stack, trap tables and arena), `invlpg`, and `ArenaTables`, a `kernel::mem::paging::TableMemory` over the `.arena` region that turns a table's physical address into its image address (refusing anything unaligned or outside the arena). The address arithmetic is a private `const fn`, not host-tested because the module builds only for `target_os = "none"`; the `--paging` boot run is its test. On aarch64 and riscv64 the trap stub's handler returns a `kernel::trap::Resume` (chunk 036): on 1 the stub restores the frame and returns to user mode (`eret`, `sret`), on anything else it parks. The feature `test-entry` adds `enter_user(pc, sp)` and the user-mode test program that the `--entry` run executes.

Every `unsafe` block needs a `SAFETY` comment ([ADR 0006](../../docs/adr/0006-test-strategy-and-unsafe-policy.md)). The approved list of modules is in `xtask/src/check_unsafe.rs`; `cargo xtask check-unsafe` fails on any other `unsafe_code` attribute. Only `kernel-image` may depend on this crate. See [ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1 and [`crates/README.md`](../README.md).
