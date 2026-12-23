# 031 plan: capability table, memory ranges

- **Status:** Accepted (2026-12-23). Plan statuses: `Draft (date)`, `Accepted (date)`, `Historical: executed in PR #n (date); the spec and the code are authoritative`. Set `Historical` in the chunk's own pull request, in the close-out commit pushed as soon as the PR is open (see docs/README.md).
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.md](log.md).

## 1. Approach

Host-testable logic first, then the boot path. `abi` (the reference and error words) comes first because `kernel` uses it; the table is built in three code steps (lookup and insert, derive, delete), each with its refusal tests written first; the reference model and the Kani harness come after, since both need the invariant function `Table::check` and all three operations. The boot demo and the `xtask` marker follow, and the boot evidence on three architectures is a main-session step because it is a measurement, not code.

Choices the spec leaves to the builder:
- All slot reads and writes go through one private accessor, `Table::slot(&self, i)` and `slot_mut`. Under `cfg(test)` it increments a `Cell<u32>` counter: that is the R9 test's counter, and `derive` over a source with most children is the worst case measured.
- Fault variants (R11) are a test-only `Fault` enum held in a `Cell` on `Table` under `cfg(test)`, checked at the branch each variant disables (`if !self.fault_is(Fault::SkipChildrenCheck) { ... }`). Production code carries no fault field.
- A test-only constructor `Table::with_generation(slots, g)` builds a table whose empty slots start at generation `g`, for the retirement tests (R3).
- The model is `std` test code in `crates/kernel/src/cap/model.rs` under `#[cfg(test)]`; Kani's harness is in `crates/kernel/src/cap/kani.rs` under `#[cfg(kani)]`.
- The bounds-check function is `fn index(&self, raw: u32) -> Result<usize, Error>`; `lookup` and the destination checks of `derive` and `insert_root` all call it (security review, spec §4.5).

## 2. Steps

### Step 1: annotate ADR 0012 (§4.9)

- [x] **Who:** main session
- **Files:** `docs/adr/0012-capability-table-serialisation.md`
- **Test first:** `git diff main...HEAD -- docs/adr/0012-capability-table-serialisation.md` is empty now; the check that the annotation is complete is a grep for `#182` in the ADR: before the change it prints the four places the spec names (summary, Decision 2, Decision 5, Consequences).
- **Change:** one dated annotation, in the form ADR 0007's annotations take, saying that the lock, its starvation-freedom test and the obligations of Decision 5 pass to the chunk that adds the lock and a second core; that the flat table of #182 has no lock, so structure A applies unchanged; and the derive-scan obligation of spec §4.7 (cap children per range or table size, or a structure that is not a linear scan). No decision text changes. The four places that name #182 each get a pointer to the annotation, not a rewrite.
- **Verify:** `cargo xtask check-docs` prints `0 problems`; `git diff` shows additions only, plus the four pointers.
- **Commit:** `docs: annotate ADR 0012 for the capability table chunk (#182)`

### Step 2: the reference and the error words in `abi` (R1, R12, R14)

- [x] **Who:** builder
- **Files:** `crates/abi/src/lib.rs`, `crates/abi/src/cap.rs`, `crates/abi/src/error.rs` (new)
- **Test first:** host tests in `crates/abi`: `CapRef::new(0, 0)` is `None`; `new(i, g)` round-trips `index()`, `generation()`, `raw()`/`from_raw()` for edge values (0, 1, `u32::MAX`); `CapRef::from_raw(u64::MAX)` has index and generation `u32::MAX` and `CapRef::SELF` equals it; `Error::try_from(0)` and `try_from(3)` and an unassigned number fail; every assigned `Error` round-trips through `u64`. They fail first because the items do not exist (compile failure is the expected red).
- **Change:** `CapRef(u64)`, `Error` as `#[repr(u64)]` numbered as spec §4.3 (1, 2, then 4 to 11, `Retry` last; 3 left free), `pub const OK: u64 = 0`, `TryFrom<u64> for Error`, `Display` and `core::error::Error`. No interface version, probe or operation number.
- **Verify:** `cargo test -p abi` passes; `cargo xtask check-unsafe` clean.
- **Commit:** `feat(abi): add the capability reference and error words (#182)`

### Step 3: `Rights`, `Slot`, `Table::new`, the lookup, `insert_root`, `inspect` (R2, R7, R8, R16)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/lib.rs` (adds `pub mod cap;`), `crates/kernel/src/cap/mod.rs` (new), `crates/kernel/src/cap/table.rs` (new)
- **Test first:** one test per row of spec §4.5 (word 0, `u64::MAX`, generation 0 with a valid index, index past the table, empty slot, retired slot, old generation) each expecting the §4.3 error; `insert_root` tests, one per refusal of §4.6 (zero length, wrapping range, bad rights bits, slot past the table, overlap with another root, full slot, retired slot); `inspect` of a root; `Table::new` with `u32::MAX` slots refuses `InvalidArgument` (the test uses a zero-sized check via a length-only helper, not a real slice, since a slice of that size cannot exist; the plan's builder may make the limit a `const` and test the function that compares against it); `size_of::<Slot>() * 8 <= 1024`.
- **Change:** `Rights` (five bits, `ALL`, `EMPTY`, subset test), `Slot`, `Table::new`, the private `index`, `lookup`, `slot`/`slot_mut` accessors (with the `cfg(test)` counter), `insert_root` as `pub(crate)`, `inspect` returning `Info`. `Slot` opaque and `Copy`.
- **Verify:** `cargo test -p kernel cap::` passes; `cargo clippy -p kernel --all-targets -- -D warnings` clean.
- **Commit:** `feat(kernel): add the capability table with lookup, root insertion and inspect (#182)`

### Step 4: `derive` (R4, R5, R8, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/cap/table.rs`
- **Test first:** one test per refusal in the order of spec §4.6 (bad and stale source; `MissingRight`; `InvalidArgument` for zero length, wrap, bad rights, destination past the table; `RightsExceedSource`; `OutsideSource` for outside the source and for overlap with a child; `SlotOccupied` for full and retired; `TooDeep` at `MAX_DEPTH`), each also asserting that nothing changed on refusal (a snapshot of `inspect` for the source and `carved`); a success test (child, depth, `carved`, first-child link); empty rights allowed; a test that derive with the most possible children touches at most children plus a constant slots, using the step 3 counter. A refusal-order test: a call that breaks two rules reports the earlier one.
- **Change:** `derive` and `MAX_DEPTH = 8`. The destination goes through `index`.
- **Verify:** `cargo test -p kernel cap::` passes.
- **Commit:** `feat(kernel): add derive to the capability table (#182)`

### Step 5: `delete` (R3, R6, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/cap/table.rs`
- **Test first:** `HasChildren` with a child present; delete a childless child then derive the same range again succeeds (range returned) and `carved` is lowered; delete the first, middle and last child of a list and check the siblings still link (via `Table::check` once step 6 exists; here via `inspect` of the survivors); the old reference is `StaleReference` after delete; a slot built at generation `u32::MAX` with `with_generation` retires on delete and a later derive into it is `SlotOccupied`; delete does a fixed number of accesses (counter equal for a table of 4 and of 64 slots).
- **Change:** `delete` with the doubly linked unlink, generation raise or retirement.
- **Verify:** `cargo test -p kernel cap::` passes.
- **Commit:** `feat(kernel): add delete to the capability table (#182)`

### Step 6: `Table::check`, the reference model and the fault variants (R10, R11)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/cap/table.rs` (`check`, `Fault`, `cfg(test)` hooks), `crates/kernel/src/cap/model.rs` (new)
- **Test first:** the comparison test is written against the model before the fault hooks exist; then, for each of the eight variants of spec §4.10 (delete skips children check; derive skips overlap; derive skips rights subset; delete does not raise generation; lookup ignores generation; delete does not lower `carved`; derive ignores the derive right; derive skips inside-the-source), a test sets the variant and asserts the comparison fails, printing `rejected <variant>`. A variant a comparison does not reject is a failing test, so the check cannot pass vacuously. The search starts from `Table::new(4 slots)` plus `insert_root` of the 4-unit root, and asserts the first level has a successful derive and a successful delete (so it is not searching an empty table).
- **Change:** `Table::check` under `cfg(any(test, kani))` (the R10 invariants); the model; the breadth-first search with state dedup (`Hash`, `Eq` on `Slot` under `cfg(test)`); the depth *n* as a `const`. Start at 6; if the run takes more than 60 seconds or 2 GiB, lower it and say so in the log. The builder reports the number of states per depth and the run time.
- **Verify:** `cargo xtask test` passes; the output lists eight `rejected` lines; the time and state counts are in the builder's report (the main session logs them).
- **Commit:** `test(kernel): check the capability table against a reference model (#182)`

### Step 7: Kani harness (goal)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/cap/kani.rs` (new), `crates/kernel/src/cap/mod.rs`, the workspace lint table (`[workspace.lints.rust] unexpected_cfgs` `check-cfg` gains `cfg(kani)`; the builder finds the table in `Cargo.toml`)
- **Test first:** run `cargo kani -p kernel` on a harness that omits `insert_root` and see the `cover!` fail (unsatisfiable), which proves the cover works; then add the root.
- **Change:** a `#[kani::proof]` over a 3-slot table: `Table::new`, `insert_root` of a symbolic root (constrained to a valid range), up to 3 symbolic derive or delete operations, `Table::check` after each; `kani::cover!` that a derive and a delete each succeed. If Kani cannot run the harness (time, unwinding, memory), the builder stops, keeps the harness out of the commit, and reports the reason; the main session logs it. Memory cap: run it under a 4 GiB bound with a watchdog (memory note on long jobs), and tell the maintainer before starting.
- **Verify:** `cargo kani -p kernel` reports success and the covers satisfied (output kept in a scratchpad file, summary logged); `cargo xtask ci --quick` still passes (the new cfg is accepted).
- **Commit:** `test(kernel): add a bounded Kani harness for the capability table (#182)`

### Step 8: the boot demo (R13, R16)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/cap/demo.rs` (new), `crates/kernel/src/cap/mod.rs`, `crates/kernel-image/src/main.rs` or `boot.rs` (the call in `kmain`)
- **Test first:** a host test that runs `boot_demo` into a `String` and expects every line `cap: <op> -> <result>` as listed in the test and a last line `cap: all checks passed`; a second test with a `cfg(test)` hook that flips one expected value and expects `cap: FAIL <step>` and no pass line.
- **Change:** `boot_demo(out: &mut dyn core::fmt::Write) -> core::fmt::Result` over 8 stack slots; `kmain` calls it after the banner, and before the deliberate panic when `boot-panic` is set. No `unsafe` added to `kernel-image`.
- **Verify:** `cargo test -p kernel demo` passes; `cargo xtask check-unsafe` clean; `cargo xtask build --arch x86_64` (and the other two) succeed.
- **Commit:** `feat(kernel): run a capability table demo at boot (#182)`

### Step 9: the `xtask` boot marker (R13)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`, `xtask/src/qemu.rs` (only if the wait needs a second condition), their tests
- **Test first:** unit tests for the marker logic: a log with both the banner line and `cap: all checks passed` passes; a log with only the banner line fails; a log with `cap: FAIL` ends the wait as a failure; the `--panic` marker (`: deliberate`) is unchanged and does not need the `cap:` line. They fail first against the current single-marker code.
- **Change:** `run` waits for `cap: all checks passed`, then requires the banner line in the same (truncated-per-run) log; `cap: FAIL` may end the wait early as a failure.
- **Verify:** `cargo test -p xtask` passes; `cargo xtask check-docs` clean.
- **Commit:** `feat(xtask): require the capability demo's pass line in the boot check (#182)`

### Step 10: boot evidence on three architectures (R13)

- [x] **Who:** main session
- **Files:** `docs/chunks/031-capability-table-memory-ranges/log.md` (through `cargo xtask log`)
- **Test first:** n/a, a measurement: the run before the change is the evidence that it can fail (step 9's unit tests); here the deliberate failure run is the second half.
- **Change:** run `cargo xtask run --arch x86_64`, `--arch aarch64` and `--arch riscv64`, log the exit status and the `cap:` lines with the commit hash (specs-4). Then change one expected value in `boot_demo` in a throwaway working-tree edit (not committed), run the three again, log that each exits non-zero (specs-11), and restore the file; `git diff` must be empty afterwards.
- **Verify:** three zero exits, three non-zero exits, the tree clean afterwards.
- **Commit:** `docs: record the boot evidence for the capability table (#182)`

### Step 11: the seL4 comparison (R15)

- [x] **Who:** main session
- **Files:** log only
- **Test first:** n/a. The evidence is the seL4 Reference Manual's error tables for Untyped Retype and CNode Delete, Revoke and Copy, fetched from the publisher (the manual is not in `reference/text/`); each refusal is listed as kept, dropped, or not applicable, with the section cited (reference/README.md "Citing a specification"). Unverifiable parts are written as unverified.
- **Change:** one log entry per operation compared; a follow-up issue for any dropped refusal that matters, opened only for this chunk's follow-ups.
- **Verify:** the log shows entries for all four operations; `cargo xtask check-docs` clean.
- **Commit:** `docs: record the seL4 error table comparison (#182)`

### Step 12: READMEs and the full check (docs-9, R14)

- [x] **Who:** main session
- **Files:** `crates/abi/README.md`, `crates/kernel/README.md`, `xtask/README.md` (the `run` row), the spec's Done-when ticks
- **Test first:** `cargo xtask check-docs` before the change shows no failure; the check that fails is review: the `run` row of `xtask/README.md` names a single marker, which is no longer true.
- **Change:** document `abi`'s contents, `kernel::cap`, and the new `run` marker; tick the spec's Done-when items that are done.
- **Verify:** `typos` over the chunk folder (docs-4), then `cargo xtask ci`, output in a scratchpad file, its exit status read; every Done-when item has its evidence.
- **Commit:** `docs: document the capability table and the boot check (#182)`

## 3. Final verification

`cargo xtask ci`, then each Done-when item of the spec against its evidence: the host tests per refusal (steps 3 to 5), the model and its eight rejected variants (6), the three boots and the three failing boots (10), `abi`'s contents (2), Kani's result or reason (7), the seL4 comparison (11), the ADR annotation (1). After this the plan pauses for the review.

## 4. Lessons

- interfaces-1: followed. The bound on derive's work is stated with its value (the child count), and the accessor counter measures it.
- interfaces-2: followed. References are never kept beyond a call; the retirement and table-reuse rules are in the spec.
- interfaces-3: followed. No state wakes or adds to an object here; no lock, no waiting.
- interfaces-4: followed. Bit positions of `CapRef` are in the spec and tested in step 2.
- interfaces-5: followed. R15 compares the seL4 table (step 11).
- interfaces-6: followed. `u64` words with `TryFrom` in step 2; no `#[repr(C)]` layout is shared with a guest yet.
- interfaces-7: deviated: no lock is added here (decided by the maintainer; the annotation of step 1 passes the rule to the lock chunk).
- specs-1, specs-3: followed. One test per refusal row; the plan's verify lines can fail.
- specs-6, specs-10: followed. Step 10 runs commands and records their output; the spec's own claims are re-checked in step 12.
- specs-11: followed. The deliberate-failure runs of step 10.
- docs-4, docs-9: followed. `typos` before the full check; the `run` row updated in step 12.

## 5. Deviations

- Step 3: the builder did not write the tests first; a mutation check replaced the red run (log decision).
- Step 4: `derive` also stops a child walk after the slot count (returns `OutsideSource`) as a guard against a corrupted list; not in the spec, kept.
- Step 6: `Table::check` is `cfg(test)` only for now; step 7 widens it to `cfg(any(test, kani))` once `cfg(kani)` is in the lint table. The `rejected` lines show with `--nocapture`, not in nextest output.
- Step 7: the 4 GiB memory watchdog could not run (`ps` blocked in the sandbox); only the 10 minute wall-clock bound held. Kani finished in 85 s. The workspace lint table had no `unexpected_cfgs` entry, so one was added.
- Step 9 left a doc link to a `cfg(test)` function that broke `cargo doc`; fixed in a separate `fix:` commit before step 12.
- Stage 5 amendment (2026-12-23, maintainer approved): `derive` takes an `offset` into the source's range and `Info.base` is `Option<u64>`, `Some` only with the address right (R17). Steps 4 to 6 above describe the absolute-base form; the code, model, Kani harness and demo use offsets, and R17 has its tests in `table.rs` (no plan step).
- Stage 5: the model test runs to depth 5 in `cargo xtask test` (22 s in debug on the M4 Pro) and to depth 6 under `cargo xtask test --release --include-ignored` (5 s), which CI's second test step runs; depth 6 in debug took 56 s, near the 60 s threshold of step 6.
- Stage 5: `CapRef::new` returns `None` for the word `u64::MAX` (self) as well as for generation 0 (spec §4.2 now says so). It was written with its test, with no red run.
- Stage 5, not fixed: the boot-job comment in `.github/workflows/ci.yml` says "the banner" only (a `.github` edit would need another security review; nit).
