# crates/kernel/

Status: Living (2026-12-15). The architecture-independent kernel logic, in safe code: panic report and boot banner formatting, and a bounded poll.

## When this applies

- You add kernel logic that needs no hardware access.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; depends on `abi`.
- `src/`: `lib.rs`, with `#![no_std]` and `#![forbid(unsafe_code)]`.
- `src/report.rs`: `panic_report` and `banner`, formatting over `core::fmt::Write`.
- `src/poll.rs`: `poll_until`, a poll bounded by a call count.

`hw` and `kernel-image` may depend on this crate and no other crate may (`wrappers` in `deny.toml`). See [ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1 and [`crates/README.md`](../README.md).
