# 013 plan: How is kernel code tested and debugged, and what is the `unsafe` policy?

- **Status:** Historical: executed in PR #86 (2026-12-06); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Spike first, so the note cites runs that exist: step 1 is the host check, step 2 the QEMU exit runs, both by a `builder` in `spikes/testing/`. Steps 3 to 7 are `researcher` sections of one note, `docs/research/testing-and-unsafe/`, one commit each; the first of them creates the file with the provenance header [dev-environment](../../research/dev-environment.md) uses, and later ones append. Steps 8 and 9 are the main session's: the ADR with its index and cross-references, then the policy text in AGENTS.md and CONTRIBUTING.md. The runner stays as it is (R8); `spikes/testing/` follows [`spikes/entry-state/`](../../../spikes/entry-state/README.md) and uses the runs format in [spikes/README](../../../spikes/README.md#runs). Every "measured here" cites a `log.md` entry written in the same commit as the run, with the commit hash it ran on (lessons specs-4, docs-3, docs-4).

## 2. Steps

### Step 1: Spike, host check (R4, R8)

- [x] **Who:** builder
- **Files:** `spikes/testing/Cargo.toml`, `Cargo.lock`, `src/lib.rs` (`no_std`, safe logic plus one `unsafe` module with `SAFETY` comments), `src/main.rs` (stub `bin`, replaced in step 2), `README.md` (question, how to run, status "in progress"), the `spikes/README.md` contents list.
- **Test first:** a unit test of the safe logic that fails against a `todo!()` body; `cargo clippy` with `clippy::undocumented_unsafe_blocks` denied fails on a block without a comment, then passes with it.
- **Change:** the lib and its tests; try `cargo +nightly miri test` (pinned nightly, install outside the sandbox with `!` if needed) and `cargo kani` (lesson spikes-3: read what is installed, not what flags are accepted). Log each command with its output and the commit hash, and each that cannot run, with the reason. Cut order per spec §4.3.
- **Verify:** `cd spikes/testing && cargo test --lib` passes; `cargo xtask spike check` passes. Expected: exit 0.
- **Commit:** `feat(spikes): host check for the unsafe policy (#5)`

### Step 2: Spike, QEMU exit runs (R4, R8)

- [x] **Who:** builder
- **Files:** `spikes/testing/src/main.rs`, entry assembly and linker scripts per architecture (start from `spikes/boot-path/`; lesson spikes-2: the README says what the entry code does not set up), `Cargo.toml` runs, `README.md`.
- **Test first:** a run whose success marker is never printed fails with the runner's `FAIL`; this is also the failure run (spec §4.3 check 2).
- **Change:** runs `aarch64-psci-ok`, `aarch64-psci-fail`, `riscv64-finisher-ok`, `riscv64-finisher-fail` (`-bios none`), `riscv64-srst-ok`, `riscv64-srst-fail` (`-bios default`), each naming its option by a Cargo feature, `-accel tcg` and `-cpu` set explicitly (lesson spikes-4; riscv64 `-cpu rv64,h=false`). A run states the realised state it reads (lesson spikes-3). Bound any hand-started QEMU with a watchdog (lesson spikes-1); prefer the runner.
- **Verify:** `cargo xtask spike run testing` prints `ok` for each success run and `FAIL` for each failure run, as designed; a log entry holds the output. `cargo xtask spike check` passes.
- **Commit:** `feat(spikes): QEMU pass and fail exits (#5)`

### Step 3: Note, `unsafe` practice (R1, R3)

- [x] **Who:** researcher
- **Files:** `docs/research/testing-and-unsafe/` (new, status line, provenance header, part "`unsafe` practice"), `docs/research/README.md` index line.
- **Test first:** the spec §4.2 row's sub-questions are the gaps; each answer cites a source or a logged command, or says unverified.
- **Change:** comparable Rust kernels' practice (Theseus, Asterinas OSTD, Redox, one more if needed), rustc and clippy lints, what a kernel must do in `unsafe`; the lint shape question (`deny` plus `allow`, or per-crate `forbid`) with the rustc documentation, and a lint run logged.
- **Verify:** every factual sentence has a citation or log entry; `cargo xtask check-docs`.
- **Commit:** `docs(research): unsafe practice in Rust kernels (#5)`

### Step 4: Note, host tests (R1, R2, R3)

- [x] **Who:** researcher
- **Files:** `docs/research/testing-and-unsafe/`
- **Test first:** as step 3.
- **Change:** which logic runs on the host, `no_std` crates under a `std` harness, what `cargo xtask test` already runs, Miri and Kani and their limits, citing step 1's log entries.
- **Verify:** as step 3.
- **Commit:** `docs(research): host tests and verification tools (#5)`

### Step 5: Note, QEMU boot tests (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/testing-and-unsafe/`
- **Test first:** as step 3.
- **Change:** per-architecture machine and exit mechanism, serial capture, timeout, TCG against HVF, whether CI can run all three per pull request, how each ADR 0005 boot path (including Limine on x86_64) is booted headless, citing step 2's log entries; the aarch64 failure-code finding; QEMU's exit status as unverified with the named chunk.
- **Verify:** as step 3.
- **Commit:** `docs(research): QEMU boot tests per architecture (#5)`

### Step 6: Note, debugging, repeatable and concurrent runs (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/testing-and-unsafe/`
- **Test first:** as step 3.
- **Change:** serial, gdbstub, unwinding, x86_64 triple-fault behaviour; record and replay and plugins (from QEMU documents, unverified, with the runner's refused flags named); how races and failure paths are tested; what needs real hardware.
- **Verify:** as step 3.
- **Commit:** `docs(research): debugging and repeatable runs (#5)`

### Step 7: Note, assigned items and fit (R2, R3)

- [x] **Who:** researcher
- **Files:** `docs/research/testing-and-unsafe/`
- **Test first:** each §4.4 item, with the assignments-table rows naming #5, listed with no answer yet.
- **Change:** answer or defer each, with a reason and a named chunk; assess against S1 to S4, role 2 and the trusted roles; the cost of changing later.
- **Verify:** every §4.4 item has an answer or a deferral; as step 3.
- **Commit:** `docs(research): items assigned to the test strategy and fit (#5)`

### Step 8: ADR 0006 and indexes (R6)

- [x] **Who:** main session
- **Files:** `docs/adr/0006-test-strategy-and-unsafe-policy.md` (new, `Accepted`), `docs/adr/0002-unsafe-policy-undecided.md` (status `Superseded by ADR 0006`), `docs/adr/README.md`, the "ADR 0002 stands" lines of ADRs 0003 to 0005 (annotated), `docs/research/open-questions.md` row 3 and the assignments-table rows naming #5, `docs/research/goals-and-hardware/5-measuring-and-verifying.md` §5 pointer.
- **Test first:** `git grep -n "ADR 0002\|undecided"` lists every place to change (lesson docs-5).
- **Change:** the ADR per spec §4.6; the exact lint shape; which checks CI enforces now and which a later chunk adds; the QEMU decisions of §4.1; and the chunks that verify the unverified claims.
- **Verify:** `cargo xtask check-docs`; the grep shows no stale "undecided".
- **Commit:** `docs: decide the test strategy and unsafe policy (#5)`

### Step 9: Policy text (R7)

- [x] **Who:** main session
- **Files:** `AGENTS.md` (still under 80 lines), `CONTRIBUTING.md`, `spikes/README.md`, `docs/research/realities-checklist.md`.
- **Test first:** `git grep -n "ADR 0002\|undecided\|do not write kernel code"` outside `docs/chunks/` and the superseded ADR lists the lines (lesson docs-1: one copy, link the rest).
- **Change:** replace each with a link to ADR 0006; spikes stay exempt, repointed.
- **Verify:** the grep is empty apart from history; `cargo xtask check-docs`.
- **Commit:** `docs: point the unsafe policy at ADR 0006 (#5)`

## 3. Final verification

`cargo xtask ci`; `typos` over the chunk folder first (lesson docs-4); `git diff --stat origin/main...HEAD` shows nothing under `xtask/`; the spec's Done-when checklist.

## 4. Lessons

- **docs-1:** followed (step 9, one copy of the policy, links elsewhere).
- **docs-3:** followed (steps 1 to 7, each "measured here" points at a log entry).
- **docs-4:** followed (`typos` before the full CI; log entries cite full hashes).
- **docs-5:** followed (steps 8 and 9 start from a `git grep`).
- **spikes-1:** followed (step 2, watchdog on any hand-started QEMU; the runner otherwise).
- **spikes-2:** followed (step 2, the README lists what the entry code does not set up).
- **spikes-3:** followed (steps 1 and 2, state read from the realised machine and the installed tools).
- **spikes-4:** followed (step 2, options by Cargo feature, `-cpu` and `-accel` explicit).
- **specs-4:** followed (evidence entries name the commit and rerun after code changes).
- **specs-6:** followed (done in the grill; a later contradiction is an amendment).
- **specs-7:** followed (a review fix that goes past the spec gets a Deviation or amendment in the same commit).

## 5. Deviations

Found in stage 5 (lesson specs-7); the spec text is not amended, these are recorded here.

- **QEMU exit status measured.** Spec §4.3 check 2 says QEMU's own exit status is not measured. Step 6 measured it by hand outside the runner (log "step 6 QEMU exit status by hand"); the note §3.9 and ADR rule 10 use it, and the spike README now says so. The runner still cannot observe it.
- **ADR 0001 edited, ADR 0006 gained a "Not decided here" paragraph on kernel dependencies.** Plan step 8 listed ADRs 0003 to 0005 only. The edit is a supersession note; it was raised with the maintainer (log, step 9).
- **Spike `unsafe` layout.** Spec §4.3 and R7 have the spike follow the rules as a trial. The first version kept the bin's asm and finisher write outside any named module and set no `unsafe_code` lint; review found this (spec, code, security, sources reviewers). The spike now has `deny(unsafe_code)` at both roots and `allow` on the named modules (fix commit).
- **`.claude/agents/review-security.md` cites ADR 0002 for licences** (a pre-existing slip, outside the spec's file list). Not changed by this chunk if the sandbox blocks the edit: see the pull request.
- **Spike size.** The spike is 456 lines of Rust at 8144ce3 (439 before fix round 2 added the `compile_error!` guards) against the spec's estimate of about 300 (an estimate, not a limit): the fix round added `guest.rs`, a second register type and the state checks, to follow the lint shape and make the `-ok` runs check something.
- **Sources review, workspace lint.** The ADR's reason for not setting `unsafe_code` in `[workspace.lints]` was wrong (case (i) shows only that a `[lints]` table cannot override); corrected in ADR rule 2 and note §1.4, the choice between workspace `deny` and per-crate attributes left to rule 15's chunk.
