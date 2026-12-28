# spikes/capability-model/

Status: Living (2026-12-07). A host-tested model of the exokernel interface's bookkeeping (capability derivation, revocation in bounded restartable steps, kernel objects made only from supplied memory, fault routing), and a bare-metal scenario that runs it under QEMU on aarch64 and riscv64. Serves [chunk 014](../../docs/chunks/014-exokernel-interface/spec.md) (spec §4.5, R7, R8) and [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6); the semantics are in [the note](../../docs/research/exokernel-interface/README.md) (C.8, D.6, E.3, E.4, E.8).

## When this applies

- You want to re-run the host checks behind the note's claims about derivation, revocation, memory and fault routing.
- You want to see the model boot and pass its scenario on both architectures.

## Contents

- `Cargo.toml`: the package, no dependencies, the lint table, the features (`psci` names the aarch64 exit, `finisher` the riscv64 exit) and the two runs.
- `Cargo.lock`: committed.
- `src/lib.rs`: `no_std`, `#![forbid(unsafe_code)]`.
- `src/cap.rs`: the capability table and derivation tree (derive, delete).
- `src/revoke.rs`: `revoke_step`, and the exhaustive and seeded checks of P1, P2, P3 and P6 with a broken variant of each.
- `src/memory.rs`: supplied memory (P4) and its broken variant.
- `src/domain.rs`: domains and fault routing (P5) and its two broken variants (skips the nearest handler; `create` skips the depth check).
- `src/main.rs`: the scenario and the checks; `deny(unsafe_code)` at the root, no `unsafe`.
- `src/guest.rs`: serial output, `halt` and `entry_rust`; `#[allow(unsafe_code)]`, each block with a `SAFETY` comment ([ADR 0006](../../docs/adr/0006-test-strategy-and-unsafe-policy.md) rule 2).
- `src/aarch64.rs`, `src/riscv64.rs`: entry code and exit (PSCI `SYSTEM_OFF` over `hvc`; the `virt` test finisher write); same `unsafe` rule. Each file's header says what it does not set up.
- `build.rs`: passes the linker script for the target to the linker.
- `link-aarch64.ld`: links at `0x4020_0000`; one load segment, a 16 KiB stack inside it.
- `link-riscv64-nobios.ld`: links at `0x8000_0000`, the start of RAM under `-bios none`; same layout.

## How to run

```sh
cd spikes/capability-model
cargo test --lib -- --nocapture   # each broken variant prints "rejected"
cargo clippy --lib --locked
cargo clippy --lib --profile test --locked   # also lints the test code (`--tests` would build the no_std bin)
cd ../..
cargo xtask spike check           # builds both targets, runs cargo deny
cargo xtask spike run capability-model   # the two QEMU runs
```

## What it showed

QEMU 11.1.3 on an Apple M4 Pro, TCG only, 2026-12-07, on `dd1e518` (the last commit that changed the spike's behaviour). Output is in the [chunk log](../../docs/chunks/014-exokernel-interface/log.toml).

| Run | QEMU arguments | Result |
|---|---|---|
| host tests | `cargo test --lib` | 19 tests pass: properties P1 to P6, each with a broken variant that the check rejects |
| `aarch64-scenario` | `-M virt -cpu max -accel tcg` | 16 checks `ok`, `result: all checks passed`, `SPIKE DONE`; runner `ok` |
| `riscv64-scenario` | `-M virt -cpu rv64,h=false -bios none -accel tcg` | the same lines; runner `ok` |

The scenario creates two domains from an 8-unit memory supply (a third fails for lack of memory), derives a four-capability tree, revokes the root's three descendants one per step (two `More`, then `Done`), and routes a fault (child to its accepting parent; the parent, with no handler, is destroyed and its memory returns). With one check edited to be wrong, the run printed `check ... FAIL`, no `SPIKE DONE`, and the runner reported `FAIL` on both architectures; that run was made at step 5, before `dd1e518` (the chunk log's entry "test first"), and the check edit was reverted.

What this adds over the host tests: the library builds for both targets with no allocator, runs with no panic on these inputs, and the same results appear on both architectures. It adds no semantics.

## Not modelled

- Cores and concurrency: one core or hart; no locks, no races between a revoke and another call.
- Objects are not bound to their supplier: `fault` with the wrong `Memory` loses the units (the `.min(self.total)` clamp hides it).
- Real page tables: memory is a count of units, not addresses; the MMU is off in both runs.
- Timing: "bounded" means a count of steps, not a cycle count; nothing is measured.
- Retype, and create domain as a capability operation (from a memory-range capability into a slot), are not modelled, so the refusal of them below a marked capability is not either (derive only); there are no time grants and no accounting of a call's work.
- Carved amounts (memory ranges and time grants as capability payloads, note C.8) are not modelled.
- `Domains` does not own capability tables, so `fault` does not delete a destroyed domain's capabilities.
- Children are found by scanning the fixed table, so a delete is bounded by the table length, not by a fixed bound, which note C.3 leaves to M3.
- `CapRef` has no generation, so a stale reference can name a newer capability after its slot is reused.
- Exception vectors, the exit's status (PSCI carries none; the runner reads the marker), and any guest input from outside the scenario.
