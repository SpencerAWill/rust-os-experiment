# spikes/interleavings/

Status: Living (2026-12-21). A host model of the capability table and domain object under concurrent cores, exploring every interleaving of small programs against serialisation structures. Serves #93 (evidence for [ADR 0007](../../docs/adr/0007-exokernel-interface.md) and [ADR 0012](../../docs/adr/0012-capability-table-serialisation.md)).

## When this applies

- You want to re-run the interleaving checks behind the research note on capability-table serialisation.

## Contents

- `Cargo.toml`: the package, no dependencies, the lint table, and one declared run (`aarch64-declared`; it only satisfies `cargo xtask spike check`, nothing is booted).
- `rust-toolchain.toml`: the pinned toolchain with the bare-metal targets installed here.
- `Cargo.lock`: committed; no dependencies.
- `src/lib.rs`: the model library's root, `no_std`, `forbid(unsafe_code)`; it declares the modules below, the test-only ones under `cfg(test)`.
- `src/model.rs`: the capability table, derivation tree and domain object, the four initial states and the sequential operations (derive, delete, revoke, destroy, map, unmap, set event queue).
- `src/invariants.rs`: the checks on a single state: Q1, Q2, Q5 and Q6.
- `src/program.rs`: the calls, the programs, the call pools.
- `src/locks.rs`: the lock identities and the locks each call needs under B1, B2 and B3.
- `src/steps.rs`: the atomic steps of a call under each structure, the lock modes, the reclamation points and the per-queue lock wait.
- `src/notify.rs`: the notify protocol, the guest actor and Q3's ledger.
- `src/variants.rs`: the nine broken variants, and the tests that check each is rejected on the property it breaks.
- `src/explore.rs`: the schedule explorer (a depth-first enumeration with a visited set), test-only.
- `src/progress.rs`: the state graph and the cycle search for Q4 and held-bit delivery under the two fairness readings, and the derive streams of Q4 (`derive_stream`, `endless_stream`), test-only.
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
| `INTERLEAVINGS_STATE_CAP` | most states in one program set's visited set (at most 20 million) | what half of 4 GiB holds |
| `INTERLEAVINGS_LEN` | most calls in a program (3 is the model's limit; the runs of the note used 2) | 3 |
| `INTERLEAVINGS_PARAMS` | one `B,N,ring` combination such as `1,1,2` (the reduction's first step) | all 8 (three cores: B only) |
| `INTERLEAVINGS_COMMIT` | commit hash to print | `unset` |
| `INTERLEAVINGS_CORES` | `sample_cost` only: 2 or 3 | 2 |

Run one row at a time under a watchdog; a full row at program length 3 takes hours (about 7 to 10 hours per combination and row on two cores, from a stride sample recorded in the chunk's work log, output not attached). The three-core run uses the pool without the notify side (Q1, Q2 and Q4 do not depend on it); Q4 on two cores uses a stream of at most two derives from one core.

No Kani harness is kept: a symbolic-schedule check of Q1, Q2, Q5, Q6, Q7 did not finish, even for a 4-step Q6 harness on a broken variant, within 10 minutes (`cargo kani --lib`; the bin target does not build under Kani). R1 does not rest on it.

## What it showed

Within the bounds below, from the runs whose output is attached to the chunk ([`run-two-cores.txt`](../../docs/chunks/030-adr-0007-interleavings/attachments/run-two-cores.txt), all 14 rows on `01ecee1` plus the Q3 fix later committed as `c26fd84`; [`run-three-cores.txt`](../../docs/chunks/030-adr-0007-interleavings/attachments/run-three-cores.txt) at `8a64eb1`, before both and not repeated). "Held" means no counterexample within the bounds, not a proof.

| | A | B1 | B2 | B3 |
|---|---|---|---|---|
| Q1 to Q3, Q5 to Q7, two cores | held | Q6 fails (derive under a parent being deleted) | held | Q7 fails with blocking locks (a modelling gap, last row of the list below) |
| Q4, Weak (textbook weak fairness, the name the property's sentence uses) | held (by the model's construction: A has no waiting) | fails | fails | fails |
| Q4, Eventually (strong fairness, the sentence's gloss; *held* is not exhaustive: fairness is judged once per component), stream of up to 2 derives | held | held with blocking locks (a stream of up to 4 derives once showed a clause 1 failure, `6e52a36`) | held with blocking locks | held with blocking locks |
| Q4, try-lock revoke | n/a | fails | fails | fails |
| Q1, Q2, three cores | held | held (Q6 fails again, incidentally) | held | held |

- Reclamation (immediate or quiescent) changed no verdict; the model separates them only through an access outside the locks (`Call::Peek`).
- Q4 on three cores was cut at the state cap in every row: **no verdict**. Program length 3 was not run.
- The first two-core run of A showed a Q5 counterexample that was a model bug (a revoke in A did not wait for a delivery's queue lock); fixed in `4fa14c3`, rerun. The Q3 ledger was later changed to forget a badge when it is sent again (`c26fd84`) and the two-core matrix rerun: no cell changed.
- No run reached a derive refused at the depth limit, a derive refused for a closed window, or a derive of a domain capability (the attachments' "bounds never reached" line; note b.5).
- Kani was tried for the safety properties and dropped; there is no independent cross-check of the explorer.
- The note `docs/research/interleavings/` has the bounds, the results and the choice.

## Not modelled

Each bullet is one fact; the list is compared line by line with `a.4` of the note.

- Weak memory: every step is sequentially consistent (a.6).
- Multicore structure C, a kernel per core with messages (a.7).
- TLB shootdown, address-space tags, and the freeing of page-table pages.
- Devices, the IOMMU, interrupt bindings and masking, and the pending flag, the mask and the upcall (G.3 items 4, C3 to C5 and G1, G2): the notify model has no flag and no mask.
- Contexts, their stops, and the wait and resume calls: the destroy's "stop the contexts, and run no later unit until every stop has taken effect" (E.5) is absent, so the destroy has no step that waits.
- Alarms: a destroyed domain's alarm entries follow the object's reclamation point (ADR 0007 item 11) without a check.
- Time grants, carved amounts, accounting, and the retype and create-domain calls beyond their add to a table: the only carve-like refusal is a memory range's *has children*. The destroy deletes a domain's memory ranges as plain slots, not "revoke it and then delete it" (E.5).
- Bind interrupt, set timer and set handler as adds; the adds modelled are derive (into the own table, and the other domain's through the window), map and set event queue.
- The batch structure and the validation of what a guest passes (F.6).
- Real addresses, page tables and the three architectures: nothing here is architecture-specific.
- Performance: "bounded" is a count of steps, and locks per call is a count, not a time.
- Kernel code: the spike is never built on.
- A fixed bound on a delete's work (C.3 leaves it open for M3): the model's delete re-attaches all children in one step.
- More than one event queue, several contexts per domain, sequence numbers and wait; the queue and the notify model have one queue (the child's) and one guest.
- A hostile guest's arbitrary stores to the consumer index (G.3 item 3 argues it misleads only itself); the guest's stores are the consumer index stored by the guest's own protocol steps, a store of bits into the word, and a swap of the word.
- Publish points other than a delivery (an upcall, a resume, the guest's core calls): the held bits are published at the start of the next notify, the only publish point present.
- A lock acquisition that is not atomic with the step it belongs to: a step takes all its locks at once, so a deadlock arises only between steps, and a torn read inside a step (a derive's ancestor walk read with no lock while another core writes) cannot happen; only the gap between a derive's check and its add is modelled.
- A fair or unfair lock as a mechanism: fairness is a reading of the cycle search (a.3), not a lock's behaviour.
- Index wrap-around: the ring's indices start at zero and a bounded run does not reach 2^32, so the modulo-2^32 comparison of the gate runs but never wraps.
- Generation wrap-around: the generation is a `u8`, and a bounded run raises a slot's generation only a few times.
- A fixed global lock order in B3: the model takes B3's locks in the order a call's steps need them, so two revokes can deadlock on lock order (Q7) where B3 with a fixed global order, which is what B3 as intended has, would not; the verdict is for the model, not for B3 with an enforced order.
