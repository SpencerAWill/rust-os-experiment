# spikes/interleavings/

Status: Living (2026-12-21). A host model of the capability table and domain object under concurrent cores, exploring every interleaving of small programs against serialisation structures. Serves [chunk 030](../../docs/chunks/030-adr-0007-interleavings/spec.md) (#93; evidence for [ADR 0007](../../docs/adr/0007-exokernel-interface.md)). Scaffold only; the sections below are filled as the chunk proceeds.

## When this applies

- You want to re-run the interleaving checks behind the research note on capability-table serialisation.

## Contents

- `Cargo.toml`: the package, no dependencies, the lint table, and one declared run (`aarch64-declared`; it only satisfies `cargo xtask spike check`, nothing is booted).
- `rust-toolchain.toml`: the pinned toolchain with the bare-metal targets installed here.
- `Cargo.lock`: committed; no dependencies.
- `src/lib.rs`: the model library, `no_std`, `forbid(unsafe_code)`.
- `src/main.rs`: the `no_main` stub binary; its `unsafe(no_mangle)` attribute sits in a module with the one `allow`.

## How to run

```sh
cd spikes/interleavings
cargo test --lib --release                    # the model's tests and explorer ([lesson spikes-7](../../docs/lessons/spikes.md))
cargo clippy --lib --profile test --locked    # lints the library and its test code (`--tests` would build the no_std bin)
cd ../..
cargo xtask spike check                       # builds the stub binary, runs cargo deny
```

No Kani harness is kept: a symbolic-schedule check of Q1, Q2, Q5, Q6, Q7 did not finish, even for a 4-step Q6 harness on a broken variant, within 10 minutes (`cargo kani --lib`; the bin target does not build under Kani). R1 does not rest on it.

## What it showed

Not yet run.

## Not modelled

To be listed with the model.
