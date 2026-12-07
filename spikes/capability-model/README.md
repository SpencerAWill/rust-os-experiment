# spikes/capability-model/

Status: Living (2026-12-07). In progress: step 5 adds the bare-metal runs. A host-tested model of the exokernel interface's bookkeeping: capability derivation, revocation in bounded restartable steps, kernel objects made only from supplied memory, and fault routing. Serves [chunk 014](../../docs/chunks/014-exokernel-interface/spec.md) (spec §4.5, R7) and [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6); the semantics are in [the note](../../docs/research/exokernel-interface.md) (C.8, D.6, E.3, E.4, E.8).

## When this applies

- You want to re-run the host checks behind the note's claims about derivation, revocation, memory and fault routing.
- Step 5 of the chunk adds the bare-metal binary; until then `src/main.rs` is a stub.

## Contents

- `Cargo.toml`: the package, no dependencies, the lint table, and one stub run so `cargo xtask spike check` accepts the spike.
- `Cargo.lock`: committed.
- `src/lib.rs`: `no_std`, `#![forbid(unsafe_code)]`.
- `src/cap.rs`: the capability table and derivation tree (derive, delete).
- `src/revoke.rs`: `revoke_step`, and the exhaustive and seeded checks of P1, P2, P3 and P6 with a broken variant of each.
- `src/memory.rs`: supplied memory (P4) and its broken variant.
- `src/domain.rs`: domains and fault routing (P5) and its broken variant.
- `src/main.rs`: a stub binary.

## How to run

```sh
cd spikes/capability-model
cargo test --lib -- --nocapture   # each broken variant prints "rejected"
cargo clippy --lib --locked
cargo xtask spike check           # from the repository root
```
