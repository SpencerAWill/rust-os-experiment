# spikes/crate-layout/

Status: Living (2026-12-13). A scratch workspace with the shape of the candidate crate layouts, used to measure how Cargo, `cargo test`, clippy and lint inheritance behave on it. Serves [chunk 017](../../docs/chunks/017-crate-workspace-layout/spec.md) (spec §4.3, #8). The scaffold is here and the measurements are done; their results are only in the chunk's `log.md` (the `RESULT item 1` to `RESULT item 5` and `RESULT step 6` to `RESULT step 9` entries), cited by the note and ADR 0010.

## When this applies

- You want to re-run a measurement behind the crate-layout research note.
- You want a small workspace to try a Cargo setting on (`default-members`, `--target`, resolver 3, workspace lints) before applying it to the real one.

## Contents

- `Cargo.toml`: the root package `crate-layout` (a `no_main` binary), the `[workspace]` of the members below with `default-members`, `[workspace.lints]` (ADR 0006 rule 2 as a trial), and one declared run (it only satisfies `cargo xtask spike check`; nothing is booted).
- `rust-toolchain.toml`: the pinned toolchain with the bare-metal targets installed here.
- `Cargo.lock`: committed; path dependencies only.
- `src/main.rs`: the `no_main` binary; its `unsafe` attribute and its `unsafe` call to `hw::mmio::read_reg_or` sit in a module with the one `allow`.
- `iface/`: the shared interface types; `no_std`, `forbid(unsafe_code)`.
- `logic/`: safe core logic; `no_std`, `forbid(unsafe_code)`; the `interpose` feature stands for an interposition setting.
- `hw/`: package `hw-spike` (renamed so the root `deny.toml` ban on the kernel crate `hw` does not hit it; the dependency keeps the name `hw`), `no_std`, `deny(unsafe_code)` with one named `allow` module (`mmio`).
- `loader/`: the slot for the x86_64 UEFI fallback loader; a `no_std` library stand-in here; a `no_main` UEFI binary was built on a scratch copy (log "RESULT item 2").
- `host/`: a `std` crate that depends on `iface` and `logic`, as a host test crate would.

## How to run

```sh
cargo xtask spike check                          # builds the binary for the aarch64 run's triple only, runs cargo deny
cd spikes/crate-layout
cargo test --lib                                 # the libraries' tests (default-members)
cargo clippy --lib --profile test                # lint them; --tests would also build the no_std bin
cargo test -p host                               # the host crate
```

A bare `cargo test` at the spike root fails with E0152 (duplicate lang item `panic_impl`), because the default members include the `no_main` binary; `--lib` (or `--exclude crate-layout`) avoids it (log "surprise item 1").

`cargo xtask ci` does not run the libraries' tests ([lesson spikes-7](../../docs/lessons/spikes.md)). The ADR 0005 triples that `spike check` does not build are built by commands recorded in the chunk's `log.md`.

## What it showed

Each line points to an entry in the chunk's [log.toml](../../docs/chunks/017-crate-workspace-layout/log.toml) (all dated 2026-12-13); the commands and output are there, not here.

- Item 1, a `no_main` member in the workspace: entries "RESULT item 1" and "surprise item 1".
- Item 2, one binary per target, `--target` and crate-local config: "RESULT item 2" and "surprise item 2".
- Item 3, lint shape and its scope: "step 4 expectations", "RESULT `unsafe_code`", "RESULT `#[allow(unsafe_code)]` added later", "RESULT `unsafe_op_in_unsafe_fn`", "RESULT `missing_safety_doc`", "RESULT `undocumented_unsafe_blocks`", "RESULT inheritance".
- Item 4, feature unification: "RESULT item 4", "surprise item 4", "dead-end item 4".
- Item 5, library tests and lint: "RESULT item 5".
