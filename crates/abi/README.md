# crates/abi/

Status: Living (2026-12-23). The types and constants shared between the kernel and its users: the capability reference and the status words (chunk 031); no interface version, probe or operation number yet.

## When this applies

- You add a type or constant that crosses the kernel and user boundary.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; no dependencies.
- `src/`: `lib.rs`, with `#![no_std]` and `#![forbid(unsafe_code)]`, so a later `allow` is a compile error.
- `src/cap.rs`: `CapRef`, a `u64` with the slot index in bits 0 to 31 and the generation in bits 32 to 63; `CapRef::SELF` is `u64::MAX`.
- `src/error.rs`: `OK` (0) and `Error`, the refusal words (1, 2 and 4 to 11; 3 is free), with `TryFrom<u64>`.

The crate depends on nothing and every other core crate may depend on it ([ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1; layering in [`crates/README.md`](../README.md)).
