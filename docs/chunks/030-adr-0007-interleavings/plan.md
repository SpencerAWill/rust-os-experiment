# 030 plan: Do ADR 0007's destroy, revoke, derive and notify rules hold under interleavings?

- **Status:** Historical: executed in PR #185 (2026-12-22); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The spike is a `no_std` model library with `Copy` fixed-size state (so a visited set and, later, Kani can use it) and a `std` explorer under `#[cfg(test)]`. The library is built up in layers, each with tests that fail first: model and invariants, atomic steps for structure A and the scheduler, then B1 to B3 and the reclamation variants, the notify protocol and guest steps, progress, and last the broken variants. Writing the broken variants last is deliberate: each is a switch in code already tested, and its test is "the explorer rejects it with a schedule". The long runs are their own main-session steps, announced first and capped (see step 9). The note is written after the runs, one part per researcher step, citing the log. Names inside the spike are the builder's, except the file names below and `Variant`, `Structure` and `Reclaim` as the three switches of §4.3 and §4.5.

*Main session's calls:* the stub binary and the toolchain file are copied in shape from `spikes/crate-layout/` (spec R4); note files are `docs/research/interleavings/README.md` and parts `a-model.md`, `b-results.md`, `c-choice.md`; ADR 0012 is `docs/adr/0012-capability-table-serialisation.md`. Kani (installed on this machine, 0.68.0) is used only as a cross-check of the safety properties in step 8, never as the evidence R1 asks for.

## 2. Steps

### Step 1: scaffold the spike (R4, R10)

- [x] **Who:** builder
- **Files:** `spikes/interleavings/{Cargo.toml,Cargo.lock,rust-toolchain.toml,README.md,src/lib.rs,src/main.rs}`, `spikes/README.md` (one Contents line)
- **Test first:** `cargo xtask check-docs` fails while `spikes/README.md` lists the spike and its directory has no README; `cargo xtask spike check` fails before `Cargo.toml` has a run.
- **Change:** a package `interleavings` (edition 2024, `license = "MIT OR Apache-2.0"`, `publish = false`, no dependencies, the lint table of the capability-model spike) with one declared run (`aarch64-declared`, as crate-layout's, never booted); `src/lib.rs` is `#![no_std]`, `#![forbid(unsafe_code)]`, with `#[cfg(test)] extern crate std;`; `src/main.rs` is crate-layout's stub (`no_std`, `no_main`, one `allow(unsafe_code)` module with the `#[unsafe(no_mangle)]` entry and the panic handler). The README has the template's sections as headers with the question and how to run (`cargo test --lib --release`, spikes-7).
- **Verify:** `cargo xtask spike check` exits 0 for the new spike; `cargo xtask check-docs` prints `0 problems`; `grep -rn unsafe spikes/interleavings/src` finds it only in `src/main.rs`.
- **Commit:** `feat(spikes): scaffold the interleavings spike (#93)`

### Step 2: the table, the tree, the domain object and the invariants (R1, R2)

- [x] **Who:** builder
- **Files:** `spikes/interleavings/src/model.rs`, `src/invariants.rs`, `src/lib.rs`
- **Test first:** one test per row of §4.1 (specs-3), each building a state by hand and asserting the invariant function reports it: Q1 (a slot naming a freed object), Q2 (a slot added after the mark), Q5 (a mapping record that outlives its slot), Q6 (two parents, a cycle, a stale generation); and one test per ADR 0007 rule the sequential operations implement (derive refused below a marked slot, delete re-attaches, delete of an original fails *use destroy*), written to fail against stub operations that return `Ok`.
- **Change:** `State` (`Copy`, fixed arrays: the slots of two domains with parent, first child, next sibling, generation, rights, mark; the domain objects with *being destroyed*, `freed`, recorded copy slot; the mapping and queue-binding records; the notify word, ring indices, unpublished bits and last-record position), the sequential operations (derive, delete, revoke unit, destroy units, map, unmap, set event queue) and the invariant functions of Q1, Q2, Q5, Q6. The initial states of §4.2 as constructors. No scheduler yet.
- **Verify:** `cd spikes/interleavings && cargo test --lib` passes; before the change the new tests fail for the stated reason (record in the log).
- **Commit:** `feat(spikes): model the capability table and domain object (#93)`

### Step 3: atomic steps, structure A and the explorer (R1, R3)

- [x] **Who:** builder
- **Files:** `src/steps.rs`, `src/program.rs`, `src/explore.rs` (the explorer is `#[cfg(test)]`)
- **Test first:** the explorer on a program set with one core finds the sequential result (the schedule count is 1 per program); on two cores a deliberately racy toy (two derives into one slot) reaches both orders, so the test fails if the explorer visits one.
- **Change:** the call set of §4.4 split into atomic steps; the program generator (at most 3 items, a stepped item being a re-issue loop, §4.2); structure A (one lock, so a call is one step); the DFS with a visited set, a schedule counter, the memory and time bounds (the state cap of §4.4 reduced to what 4 GiB holds at `size_of::<State>()`, and a wall-clock deadline), and an abort that prints and fails the run when a bound is hit; Q7's check (no enabled step in an unfinished state); a report of each bound the generator never reached (spikes-8).
- **Verify:** `cargo test --lib --release` passes; the report prints the schedule count for A on two cores and the bounds reached.
- **Commit:** `feat(spikes): add the schedule explorer and structure A (#93)`

### Step 4: structures B1, B2, B3 and the reclamation variants (R3)

- [x] **Who:** builder
- **Files:** `src/steps.rs`, `src/locks.rs`
- **Test first:** for each of B1, B2, B3, a hand-written two-core schedule from the note's I.6 table that the structure must reject (B1: a derive's ancestor walk crossing tables while a revoke marks) fails to be rejected against a structure that takes no lock, before the lock is written.
- **Change:** `Structure::{A, B1, B2, B3}` and `Reclaim::{Immediate, Quiescent}`; blocking and try-lock modes; per-core quiescent counters (§4.2: any step outside a call, and a finished core counts); a count of lock acquisitions per call, reported with the verdicts.
- **Verify:** `cargo test --lib --release` passes; the report lists, per structure and reclamation variant, each of Q1, Q2, Q5, Q6, Q7 as held or with a counterexample schedule.
- **Commit:** `feat(spikes): add the lock structures and reclamation points (#93)`

### Step 5: the guest actor and the notify protocol (R1)

- [x] **Who:** builder
- **Files:** `src/notify.rs`, `src/steps.rs`
- **Test first:** a toy where the guest swaps the word between the core's OR and its record write loses a bit in a model with no *unpublished* path; the test asserts Q3 reports it.
- **Change:** notify, the ring, the gate on the consumer index, the unpublished bits, the publish points and *N* attempts, as the numbered steps of G.3 item 3 and C1 to C5 and G1 to G3 (interfaces-1: the step list is the spike's own comment header, one line per step); the guest steps of §4.2; Q3's checks.
- **Verify:** `cargo test --lib --release` passes with Q3's verdict for two cores and *N*, ring and *B* of §4.4.
- **Commit:** `feat(spikes): model the notify word, the ring and guest steps (#93)`

### Step 6: progress by cycle search (R1)

- [x] **Who:** builder
- **Files:** `src/progress.rs`
- **Test first:** a hand-built three-state graph with a cycle in which the revoker takes steps without finishing is reported; the same without the cycle is not.
- **Change:** a search for cycles in the visited-state graph under weak fairness for Q4's two clauses and Q3's delivery; the derive stream of *K* = ⌈*D*/*B*⌉ + 2 (§4.2); the count of revoke steps that delete a descendant, checked against ⌈*D*/*B*⌉.
- **Verify:** `cargo test --lib --release` passes; Q4's verdict is reported per structure in blocking and try-lock modes.
- **Commit:** `feat(spikes): check revoke progress by cycle search (#93)`

### Step 7: the broken variants (R2)

- [x] **Who:** builder
- **Files:** `src/variants.rs`, `src/steps.rs`
- **Test first:** one test per variant of §4.5 (nine, as §4.5 lists them: mark outside the serialisation, free before the quiescent point, unbind not serialised, notify gate removed, unbounded OR, swept derive, unfair try-lock revoke, delete re-attaching to a deleted parent, opposite lock order), asserting the explorer rejects it and prints a schedule, which fails while the switch does nothing.
- **Change:** `Variant` as a switch read by the steps; each one's rejection prints `rejected` and its schedule (as capability-model's tests do, run with `--nocapture`).
- **Verify:** `cargo test --lib --release -- --nocapture` passes and prints one `rejected` per variant; a test fails when a variant is accepted (flip one switch to a no-op and see it fail; log it).
- **Commit:** `feat(spikes): add a broken variant per property (#93)`

### Step 8: Kani cross-check of the safety properties (not a requirement)

- [x] **Who:** builder
- **Files:** `src/kani.rs` (`#[cfg(kani)]`), the README
- **Test first:** a harness for Q6 on a broken-variant state fails under `cargo kani`.
- **Change:** harnesses that choose each core's next step with `kani::any()` for a bounded number of steps and assert Q1, Q2, Q5, Q6, Q7 for structure A and B2; independent of the explorer's visited set. If Kani cannot finish at the bounds within its memory cap, log what was reached and drop the harness; no spec change, since R1 does not rest on it. Kani runs capped (a memory bound and a watchdog) and is announced first.
- **Verify:** `cd spikes/interleavings && cargo kani` result and time logged, or the log line saying it was dropped and why.
- **Commit:** `feat(spikes): cross-check the safety properties with Kani (#93)`

### Step 9: the full runs, logged (R1, R3, R8)

- [x] **Who:** main session
- **Files:** `log.md`
- **Test first:** none; the failing state is a verdict missing from the log. Tell the maintainer before the three-core runs and cap them (`ulimit` where it works, the explorer's memory and time bounds otherwise, started with a watchdog; the user's long-jobs rule).
- **Change:** run `cargo test --lib --release -- --nocapture` for two cores (full property set) and for three cores (Q1, Q2, Q4); log, as `done` lines with `--attach` for the output, the commit each ran on, the schedule and state counts, the verdict matrix of structure × reclamation × property, every counterexample schedule, every bound that was cut or never reached (specs-4, specs-10, specs-11).
- **Verify:** `cargo xtask log show --tag done --tail 10` shows each verdict row; a re-run on the same commit gives the same counts.
- **Commit:** `docs: log the interleaving runs (#93)`

### Step 10: the spike README (R9)

- [x] **Who:** main session
- **Files:** `spikes/interleavings/README.md`
- **Test first:** `cargo xtask check-docs` stays green; the check that can fail is the bullet-by-bullet comparison (R9): list the spike's "implements" bullets and its Not modelled list next to the note's, and fix any bullet in both.
- **Change:** what it showed (from step 9, citing the log by date and commit), the Not modelled list from spec §2 and §4.2, how to run, and whether the spike is kept (kept: to re-run it, as capability-model).
- **Verify:** `cargo xtask check-docs` prints `0 problems`; the two lists agree line by line (spikes-8).
- **Commit:** `docs(spikes): describe what the interleavings spike showed (#93)`

### Step 11: the note, part a: model and bounds (R5, R8)

- [x] **Who:** researcher
- **Files:** `docs/research/interleavings/README.md`, `a-model.md`
- **Test first:** the evidence that settles it: every statement of an ADR 0007 rule or the note's parts C, E, G, I is quoted or pointed to by section; the memory-model sections are read in `reference/text/` (`intel-sdm`, `arm-arm`, `riscv-isa-manual`); Nevill and Blackham are read from the publisher before they are cited (docs-3).
- **Change:** the properties, the model, the bounds with what they do not cover, the weak-memory claims marked *unverified here* with the rule each rests on, and the state of structure C (left out, why).
- **Verify:** `review-sources` finds each claim cited or run; a grep of the note for `plan`, `step` and `decision` finds no citation of the chunk's own documents (docs-3).
- **Commit:** `docs(research): describe the interleaving model and its bounds (#93)`

### Step 12: the note, parts b and c: results and the choice (R5, R6, R8)

- [x] **Who:** researcher
- **Files:** `docs/research/interleavings/b-results.md`, `c-choice.md`
- **Test first:** each result row names its log entry (date, commit) and every counterexample its schedule; the evidence that would settle the choice is the verdict matrix of step 9.
- **Change:** per property and structure, the verdict; the choice by spec §4.6's rule and what it costs in lock acquisitions per call; against S1 to S4; the rules ADR 0007 must change, each by item (interfaces-2, interfaces-3, interfaces-5).
- **Verify:** `review-sources` finds each claim; `grep -c` of verdict rows in `b-results.md` equals the structure × reclamation × property cells of step 9's matrix.
- **Commit:** `docs(research): record the interleaving results and the structure choice (#93)`

### Step 13: ADR 0012 and the index entries (R6, R7, R10)

- [x] **Who:** main session
- **Files:** `docs/adr/0012-capability-table-serialisation.md`, `docs/adr/0007-exokernel-interface.md` (an annotation, and the #93 follow-up entry), `docs/adr/README.md`, `docs/research/README.md`, `spikes/README.md` (already, step 1)
- **Test first:** `cargo xtask check-docs` and `typos` over the chunk folder (docs-4) before the commit.
- **Change:** ADR 0012 with the structure, the reclamation point and, for each counterexample, the amended item's text and the statement that it replaces that item (R7); the annotation in ADR 0007; accepted with the spec (status line, docs-8: grep the note's README and part statuses for "Draft").
- **Verify:** `cargo xtask check-docs` prints `0 problems`; `grep -rn "Draft" docs/research/interleavings docs/adr/0012-capability-table-serialisation.md` finds nothing.
- **Commit:** `docs(adr): decide the capability table serialisation and reclamation (#93)`

## 3. Final verification

`cargo xtask ci`, then the spec's §9 checklist. The last item (updating #182's text) is outward-facing beyond the chunk's pull request: the main session tells the maintainer the structure and the sentence for #182, and does not edit that issue itself.

## 4. Lessons

- **docs-3**: followed (steps 9, 11, 12).
- **interfaces-1**: followed (step 5's numbered steps; the note marks ordering unverified).
- **interfaces-2**: followed (Q1, Q5; step 12 lists every place a reference lives).
- **interfaces-3**: followed (the *being destroyed* mark against every add, Q2).
- **interfaces-5**: followed (step 12 checks the table the note relies on).
- **specs-1**: followed (R4's grep names its path, step 1).
- **specs-2**: followed (step 9 is its own step).
- **specs-3**: followed (steps 2 and 7: one test per row).
- **specs-10**: followed (step 9 runs the real model, not a fixture).
- **specs-11**: followed (step 9).
- **spikes-7**: followed (the README lists `cargo test --lib --release` and the clippy command).
- **spikes-8**: followed (steps 3 and 10).

## 5. Deviations

- **Step 5, toy wording.** The loss in Q3's toy comes from a guest store between the core's load and its compare-and-swap (the OR modelled as load plus CAS), not from a swap between the OR and the record write, which is harmless. `GuestSwap` and `Consume` cover the swap.
- **Step 5, left for later steps.** The unbind interaction (Q5's delivery race), wait and a hostile consumer-index store are not modelled yet; `Pool::full` has no notify calls yet; the full-ring drop path has no reach test; B is not exercised by Q3's run because no program revokes. Step 7 (unbind not serialised) and step 9 must add what they need, and the note's bounds table (R8) must say what was not reached.
- **Step 4, reclamation.** Q1 and Q2 cannot tell Immediate from Quiescent while every access is under a lock; only the step 7 variants separate them. A result of "Immediate held" is not evidence for immediate reclamation.
- **Step 6, fairness reading.** Spec §4.2 says "weak fairness (every core with an enabled step eventually takes one)". Two readings give different Q4 verdicts: `Eventually` (a core enabled anywhere in a cycle steps in it, the spec's words) and textbook `Weak` (a core enabled in every state of the cycle steps in it). Blocking B1, B2 and B3 hold clause 2 under `Eventually` and fail it under `Weak` (the revoker is starved while blocked; the lock is free only between the stream's calls). Both are reported with the reading named. Step 9 and the note report both; the structure choice (spec §4.6) must say which reading it rests on, and a blocking lock that needs a fair (queue) lock to pass is recorded as such.
- **Step 6, bounds.** The endless derive stream is checked with one stream core, from base-like initial states, B in {1,2}; no 3-core run yet (step 9).
- **Step 7, test first.** The switches and tests were written together, so the tests were not seen failing before the code; instead `Opts::with_variant` was made a no-op (all nine failed as "accepted") and the GateRemoved switch alone was made a no-op (its test failed), then both restored.
- **Step 7, model additions.** Q1 needed an access outside the locks: `Call::Peek(slot)`, `State::touch`, `Domain.stale` (not in `Pool::full`). Q5 needed a delivery that writes after the unbind: a notify remembers the bound frame and writes at C2/C2B, setting `Notify.late_write` if the binding is gone; unbinders now wait for the per-queue lock in every lock mode. These widen the model beyond step 2 to 5; the note's model section (a-model.md) must list them.
- **Step 7, where rejected.** Several variants are shown rejected on one structure only (Q5 on A and B2, Q3 variants on A, Q7 on B1, TryRevoke on B2). That shows the check can fail, not that the property fails for the other structures; the verdict matrix of step 9 is what R3 rests on.
- **Step 11, run early.** Part a was written while step 8 ran (it depends only on the committed model); it also adds the `docs/research/README.md` index line, so `check-docs` stays green. Step 13 keeps the rest of R10.
- **Step 11, findings against the spec's wording** (the researcher's report; each is in a.3 to a.5): Nevill's title is corrected in spec §11; Q7's "wait on a stop" form is unreachable (no contexts or stops modelled); Q5's delivery race is exercised only by hand-built sets (`Pool::full` has no notify or consume calls; Q3 has its own pool on the `base` state); a B-structure step takes all its locks at once and a derive's check, ancestor walk included, is one atomic step, so only check-to-add races exist and B1's unlocked walk cannot be torn; the gate's modulo and the `u8` generation never wrap in a bounded run; the Q4 derive stream is at most 4 derives. Part b must give each run's parameters, and step 9 should consider adding notify and consume to the pool for the 2-core run.
- **Step 8, dropped.** Kani did not finish the smallest Q6 harness (4 steps, structure B2, `ReattachDeleted`) within the 10-minute cap (two attempts, killed at the wall clock; memory growth at most about 2 GiB), so no harness is kept; the README says so. No spec change (R1 does not rest on it). The memory cap was a system-wide `vm_stat` proxy plus wall clock, since the sandbox hides per-process RSS.
- **Step 8b (added), full-run entry points.** Step 9 had no way to run: a builder added `src/full.rs` (ignored tests `full_two_cores`, `full_three_cores`, `sample_cost`), `Pool::run` (18 calls with notify, consume and guest steps), env variables for row, length, parameters, deadline and state cap, and a README section. Its measured costs are in the log; see the spec §4.4 amendment for what they mean for the bounds.
- **Review, three-core Q4.** Step 9 expected a three-core Q4 verdict; the run was cut at its 3 million state cap in every row and under both fairness readings, so it has none. The maintainer approved recording it: spec R1 and §4.4 are amended (e3cf186, 2026-12-22), and ADR 0012 states the fair-lock requirement as an obligation for #182, not a result, because A's Weak Q4 pass holds only by the model's construction (A's call is one atomic step).
- **Review, Q3 ledger.** The Q3 "no lost notify" check kept a cumulative `seen` set that hid the loss of a repeated badge; c26fd84 clears a badge's bit when it is sent again, with a hand-built test. The two-core matrix was re-run on `01ecee1` plus that fix (5a9cf7c): all 42 verdict lines are unchanged. The three-core run (8a64eb1) was not repeated; Q3 is not in its property set.
