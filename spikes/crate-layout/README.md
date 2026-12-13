# spikes/crate-layout/

Status: Living (2026-12-13). A scratch workspace with the shape of the candidate crate layouts, used to measure how Cargo, `cargo test`, clippy and lint inheritance behave on it. Serves [chunk 017](../../docs/chunks/017-crate-workspace-layout/spec.md) (spec §4.3, #8). The scaffold is here; the measurements are added by later steps of the plan and logged in the chunk's `log.md`.

## When this applies

- You want to re-run a measurement behind the crate-layout research note.
- You want a small workspace to try a Cargo setting on (`default-members`, `--target`, resolver 3, workspace lints) before applying it to the real one.

## Contents

- `Cargo.toml`: the root package `crate-layout` (a `no_main` binary), the `[workspace]` of the members below with `default-members`, `[workspace.lints]` (ADR 0006 rule 2 as a trial), and one declared run (it only satisfies `cargo xtask spike check`; nothing is booted).
- `rust-toolchain.toml`: the pinned toolchain with the bare-metal targets installed here.
- `Cargo.lock`: committed; path dependencies only.
- `src/main.rs`: the `no_main` binary; its one `unsafe` attribute sits in a module with the one `allow`.
- `iface/`: the shared interface types; `no_std`, `forbid(unsafe_code)`.
- `logic/`: safe core logic; `no_std`, `forbid(unsafe_code)`; the `interpose` feature stands for an interposition setting.
- `hw/`: `no_std`, `deny(unsafe_code)` with one named `allow` module (`mmio`).
- `loader/`: the slot for the x86_64 UEFI fallback loader; a `no_std` library here (the prebuilt `x86_64-unknown-uefi` library is not installed).
- `host/`: a `std` crate that depends on the three libraries, as a host test crate would.

## How to run

```sh
cargo xtask spike check                          # builds the binary for both triples, runs cargo deny
cd spikes/crate-layout
cargo test --lib                                 # the libraries' tests (default-members)
cargo clippy --lib --profile test                # lint them; --tests would also build the no_std bin
cargo test -p host                               # the host crate
```

`cargo xtask ci` does not run the libraries' tests ([lesson spikes-7](../../docs/lessons/spikes.md)). The ADR 0005 triples that `spike check` does not build are built by commands recorded in the chunk's `log.md`.

## Not measured yet

The five items of the spec (`cargo test --workspace` with a `no_main` member, one binary per target, lint negative cases and their scope, feature unification, library tests and lint) are added in later steps.
