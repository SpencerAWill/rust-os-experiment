# spikes/testing/

Status: In progress (2026-12-06). Which of the `unsafe` policy's checks run on this Mac, and how a QEMU guest ends the machine with a pass or a fail, on aarch64 and riscv64. Serves [chunk 013](../../docs/chunks/013-test-strategy-unsafe-policy/spec.md) (spec §4.3, R4, R8) and [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5).

## When this applies

- You want to re-run the host checks (tests, clippy, Miri, Kani) behind the test strategy note.
- You want the QEMU exit runs (added in step 2 of the chunk; not present yet).

## Contents

- `Cargo.toml`: the package, a clippy lint table (`undocumented_unsafe_blocks` denied) and one placeholder run, `aarch64-stub`, which step 2 replaces with the exit runs.
- `Cargo.lock`: committed; no dependencies.
- `src/lib.rs`: `no_std` library; denies `clippy::undocumented_unsafe_blocks` crate-wide.
- `src/ring.rs`: safe logic (a byte ring and a hex formatter), `#![forbid(unsafe_code)]`, with unit tests.
- `src/mmio.rs`: the one module with `unsafe` (a volatile byte register), each block with a `// SAFETY:` comment, with a unit test.
- `src/main.rs`: a stub `bin` (the runner needs exactly one); step 2 replaces it. It prints nothing and does not set up a stack, entry code or FP/SIMD, so the placeholder run is not meant to be booted.

## How to run

```sh
cd spikes/testing
cargo test --lib                 # host unit tests
cargo clippy --lib --locked      # the lint gate
cargo +nightly-2026-11-12 miri test --lib   # needs the miri component; see below
cargo xtask spike check          # from the repository root: builds and runs cargo deny
```

## What it showed

Not yet written: the commands and their output are in the [chunk log](../../docs/chunks/013-test-strategy-unsafe-policy/log.md). Miri and Kani could not be installed in the agent sandbox (see the log); both are unverified until run outside it.
