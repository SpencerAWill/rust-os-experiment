# crates/abi/

Status: Living (2026-12-14). The types and constants shared between the kernel and its users; empty until the first interface lands.

## When this applies

- You add a type or constant that crosses the kernel and user boundary.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; no dependencies.
- `src/`: `lib.rs`, with `#![no_std]` and `#![forbid(unsafe_code)]`, so a later `allow` is a compile error.

The crate depends on nothing and every other core crate may depend on it ([ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1; layering in [`crates/README.md`](../README.md)).
