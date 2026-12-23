# crates/kernel/

Status: Living (2026-12-23). The architecture-independent kernel logic, in safe code: panic report and boot banner formatting, a bounded poll, and the capability table over memory ranges.

## When this applies

- You add kernel logic that needs no hardware access.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; depends on `abi`.
- `src/`: `lib.rs`, with `#![no_std]` and `#![forbid(unsafe_code)]`.
- `src/report.rs`: `panic_report` and `banner`, formatting over `core::fmt::Write`.
- `src/poll.rs`: `poll_until`, a poll bounded by a call count.
- `src/cap/`: the capability table (chunk 031): `mod.rs` (`Kind`, `Rights`), `table.rs` (`Table`: `new`, `derive`, `delete`, `inspect`, and the boot-only `insert_root`), `demo.rs` (`boot_demo`, the `cap:` lines printed at boot), and test-only `model.rs` (a reference model compared over every state reachable in a bounded number of operations, with eight broken variants it must reject) and `kani.rs` (a bounded Kani harness, `cfg(kani)`). One flat table, no lock, `&mut self`.

`hw` and `kernel-image` may depend on this crate and no other crate may (`wrappers` in `deny.toml`). See [ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1 and [`crates/README.md`](../README.md).
