# spikes/interleavings/

Status: Living (2026-12-21). A host model of the capability table and domain object under concurrent cores, exploring every interleaving of small programs against serialisation structures. Serves [chunk 030](../../docs/chunks/030-adr-0007-interleavings/spec.md) (#93; evidence for [ADR 0007](../../docs/adr/0007-exokernel-interface.md)). Scaffold only; the sections below are filled as the chunk proceeds.

## When this applies

- You want to re-run the interleaving checks behind the research note on capability-table serialisation.

## Contents

- `Cargo.toml`: the package, no dependencies, the lint table, and one declared run (`aarch64-declared`; it only satisfies `cargo xtask spike check`, nothing is booted).
- `rust-toolchain.toml`: the pinned toolchain with the bare-metal targets installed here.
- `Cargo.lock`: committed; no dependencies.
- `src/lib.rs`: the model library, `no_std`, `forbid(unsafe_code)`.
- `src/full.rs`: the ignored entry points of the full runs (`full_two_cores`, `full_three_cores`, `sample_cost`), test-only.
- `src/main.rs`: the `no_main` stub binary; its `unsafe(no_mangle)` attribute sits in a module with the one `allow`.

## How to run

```sh
cd spikes/interleavings
cargo test --lib --release                    # the model's tests and explorer ([lesson spikes-7](../../docs/lessons/spikes.md))
cargo clippy --lib --profile test --locked    # lints the library and its test code (`--tests` would build the no_std bin)
cd ../..
cargo xtask spike check                       # builds the stub binary, runs cargo deny
```

### The full runs

Ignored tests, so `cargo test --lib --release` stays fast. They print a header (commit, cores, program length, the pool, B, N, ring, initial states, the state cap and deadline in force), one report per row and (B, N, ring) combination, each counterexample schedule, a `MATRIX` line per row, Q4 under both fairness readings, and the bounds never reached. A line with `CUT` is a run stopped by the state cap or the deadline: never a verdict.

```sh
cd spikes/interleavings
export INTERLEAVINGS_COMMIT=$(git rev-parse HEAD)   # printed in the header; `unset` if absent
INTERLEAVINGS_ROW=A,quiescent,blocking INTERLEAVINGS_DEADLINE_SECS=600 INTERLEAVINGS_STATE_CAP=3000000 \
  cargo test --lib --release full_two_cores -- --ignored --nocapture      # Q1 to Q7, 2 cores
INTERLEAVINGS_ROW=B2,quiescent,blocking cargo test --lib --release full_three_cores -- --ignored --nocapture  # Q1, Q2, Q4
INTERLEAVINGS_ROW=B2,quiescent,blocking cargo test --lib --release sample_cost -- --ignored --nocapture       # cost estimate only
```

| Variable | Meaning | Default |
|---|---|---|
| `INTERLEAVINGS_ROW` | one row, `structure,reclamation,lockmode` (`A`/`B1`/`B2`/`B3`, `immediate`/`quiescent`, `blocking`/`try`; A has no `try`), or `all` | all 14 |
| `INTERLEAVINGS_DEADLINE_SECS` | wall clock for the row's survey, and again for its Q4 part | 600 |
| `INTERLEAVINGS_STATE_CAP` | most states in one program set's visited set (at most the spec's 20 million) | what half of 4 GiB holds |
| `INTERLEAVINGS_LEN` | most calls in a program (spec: 3; the reduction of spec §4.4 lowers it) | 3 |
| `INTERLEAVINGS_PARAMS` | one `B,N,ring` combination such as `1,1,2` (the reduction's first step) | all 8 (three cores: B only) |
| `INTERLEAVINGS_COMMIT` | commit hash to print | `unset` |
| `INTERLEAVINGS_CORES` | `sample_cost` only: 2 or 3 | 2 |

Run one row at a time under a watchdog; a full row at program length 3 takes hours (see the chunk's log for the sampled estimates). The three-core run uses the pool without the notify side (Q1, Q2 and Q4 do not depend on it); Q4 on two cores uses a stream of at most two derives from one core.

No Kani harness is kept: a symbolic-schedule check of Q1, Q2, Q5, Q6, Q7 did not finish, even for a 4-step Q6 harness on a broken variant, within 10 minutes (`cargo kani --lib`; the bin target does not build under Kani). R1 does not rest on it.

## What it showed

Not yet run.

## Not modelled

To be listed with the model.
