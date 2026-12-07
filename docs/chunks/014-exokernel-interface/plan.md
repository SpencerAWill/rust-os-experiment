# 014 plan: What is the exokernel interface?

- **Status:** Accepted (2026-12-06)
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.md](log.md).

## 1. Approach

The note `docs/research/exokernel-interface.md` is written part by part by `researcher` agents, one commit per step. The first step creates the file with a status line and the provenance header of [testing-and-unsafe](../../research/testing-and-unsafe.md), changed to say the transcript is cited as an idea source in part A. Later steps append. The parts that decide what the spike models (C, D, E) come before the spike, so the spike implements their decisions. The spike follows [`spikes/testing/`](../../../spikes/testing/README.md): the same exit mechanisms (PSCI on aarch64; the virt test finisher with `-bios none` on riscv64), linker scripts and `build.rs`, written afresh, not copied. ADR 0007 comes last, written from the finished note.

**Verdicts.** Steps 1, 2 and 7 each end with a verdict on a hypothesis: H3, H1 and H2 in turn. After each of those steps, the main session logs the verdict and applies spec §4.2's stop rule before dispatching the next step. A verdict that rejects a hypothesis does not stop the chunk unless that rule says so.

**Ownership.** Researchers write only the note. Each researcher brief names the spec's part rows and the lesson IDs of §4. Builders write only `spikes/capability-model/`. The main session writes `log.md` entries for runs a builder reports, with the commit hash (lessons specs-4, docs-4), and does the ADR and index steps.

## 2. Steps

### Step 1: Note, names and resources; H3 (R1, R2, R5)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md` (new: status `Draft`, provenance header, parts A and B); `docs/research/README.md` (one index line).
- **Test first:** the sub-questions of the spec's part A and part B rows, and H3's measures, are listed as gaps. Each one gets a cited answer or is marked unverified.
- **Change:**
  - Part A: the glossary, and the mapping from each name in transcript lines 476 to 596 to its replacement (or "dropped", with the reason), each citing its line.
  - Part B: the resources and how they are named, and how cores and time are granted. H3 is weighed against its two alternatives on the measures of §4.2, with a stated verdict.
- **Verify:** every factual sentence has a citation or a log entry, or is labelled reasoning or unverified. `cargo xtask check-docs` passes. Main session: log the H3 verdict and apply the stop rule.
- **Commit:** `docs(research): exokernel interface names, resources and domain shape (#6)`

### Step 2: Note, capabilities and domain structure; H1 (R1, R5)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md`
- **Test first:** as step 1, for parts C and D and H1's measures.
- **Change:**
  - Part C: representation, rights, derivation, authority at boot, caller-supplied kernel memory, CPU-time accounting. It also covers how a capability passes between two domains that are not parent and child, which M4's two guests need to share a frame: granted by a common ancestor, or a transfer operation. *(main session's call, gap found while planning)*
  - Part D: H1 against the flat structure, freely named handlers and Fluke, with the crossing counts (figures cited with machine and date, or counted from the design and labelled so) and a verdict. Under the chosen option: child creation, fault routing and the fallback.
- **Verify:** as step 1. Main session: log the H1 verdict and apply the stop rule.
- **Commit:** `docs(research): capabilities and domain structure (#6)`

### Step 3: Note, revocation (R1)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md`
- **Test first:** as step 1, for part E.
- **Change:**
  - Part E: visible revocation, then forced; bounded, restartable steps; what a domain is told.
  - It states which of "refused" or "swept" applies to a derive made between two revoke steps, which spike P2 and P6 depend on (spec §4.5).
- **Verify:** as step 1. The between-steps choice is stated in one sentence the spike can implement. Main session: log it.
- **Commit:** `docs(research): revocation (#6)`

### Step 4: Spike, library and host tests (R7)

- [x] **Who:** builder
- **Files:**
  - `spikes/capability-model/Cargo.toml` (package `capability-model`, edition 2024, no dependencies, the lint table of `spikes/testing/`);
  - `Cargo.lock`;
  - `src/lib.rs` (`#![no_std]`, `#![forbid(unsafe_code)]`);
  - `src/cap.rs` (table and derivation tree);
  - `src/revoke.rs`;
  - `src/memory.rs` (supplied memory);
  - `src/domain.rs` (fault routing as part D decides);
  - tests in each module;
  - `src/main.rs` as a stub `bin` so `spike check` builds (replaced in step 5);
  - `README.md` (status "in progress");
  - the `spikes/README.md` contents list.
- **Names** (the builder may change these; any change is logged):
  - `CapTable<'a>`, over a caller's `&'a mut [Slot]`;
  - `CapRef`, `Rights`;
  - `derive(&mut self, from, rights) -> Result<CapRef, CapError>`;
  - `delete`;
  - `revoke_step(&mut self, target, budget: u32) -> Result<Progress, CapError>`, where `Progress::{Done, More}` reports the work done;
  - `Memory` (a supplied region with its supplier);
  - `Domains`, and `fault(domain) -> Delivery::{Handler(DomainId), Destroyed}`.

  Errors are enums, and nothing panics on a guest's input.
- **Test first:** one test per property, P1 to P6, each failing against a `todo!()` body (lesson specs-3). Then a broken variant per property as `#[cfg(test)]` code that the same check rejects:
  - P1: a step that ignores its budget;
  - P2: a revoke that skips derives made between steps;
  - P3: a revoke that leaves a grandchild;
  - P4: creation that does not charge memory;
  - P5: routing that skips the nearest handler;
  - P6: a step that never reports `Done`.
- **Change:** the library and the checks.
  - **Exhaustive checks:** every sequence of up to 5 operations (derive, delete, revoke step, restart) over tables of up to 4 slots, with budgets 1 to 3, checked against the reference model of P2.
  - **Seeded generator:** written in the spike (xorshift), 10,000 sequences of length 20; the seed is printed on failure.
  - **Size:** the library stays within about 350 lines (`wc -l` on non-test code, logged). Cuts follow spec §4.5's order, each one logged.
- **Verify:**
  - `cd spikes/capability-model && cargo test --lib`: all pass, and each broken variant's test reports that it was rejected.
  - `cargo clippy --lib --locked`: clean.
  - From the root, `cargo xtask spike check`: passes.
  - Main session: log the outputs and the commit.
- **Commit:** `feat(spikes): capability model library and host checks (#6)`

### Step 5: Spike, QEMU runs and README (R8)

- [x] **Who:** builder
- **Files:**
  - `spikes/capability-model/src/main.rs`;
  - `src/guest.rs` (serial output, exit);
  - `src/aarch64.rs`, `src/riscv64.rs`;
  - `build.rs`, `link-aarch64.ld`, `link-riscv64-nobios.ld`;
  - the `Cargo.toml` features `psci` and `finisher`, and two runs:
    - `aarch64-scenario`: `-M virt -cpu max -accel tcg`;
    - `riscv64-scenario`: `-M virt -cpu rv64,h=false -bios none -accel tcg`;
  - `README.md`.
- **Test first:** with the scenario's check made to fail on a scratch edit, the run prints no `SPIKE DONE` and the runner reports `FAIL`. Logged, then the edit is reverted.
- **Change:**
  - The scenario: create two domains, derive, revoke in steps, route a fault. It prints a result line, then `SPIKE DONE` only if every check passed.
  - `deny(unsafe_code)` at the root of `main.rs`. `#[allow(unsafe_code)]` only on `guest` and the two arch modules, each block with a `SAFETY` comment.
  - Entry code that states what it does not set up (lesson spikes-2).
  - The README says what each run and the host tests showed, and what is not modelled: cores, concurrency, real page tables, timing.
- **Verify:**
  - `cargo xtask spike run capability-model` prints `ok` for both runs.
  - `cargo xtask spike check` passes.
  - Main session: log the output and the commit.
- **Commit:** `feat(spikes): capability model scenario under QEMU (#6)`

### Step 6: Note, calls and the ABI (R1, R3)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md`
- **Test first:** a table with one row per architecture and empty cells for the entry instruction, call-number register, argument and result registers and count, clobbered registers, and error return. Each empty cell is a gap.
- **Change:**
  - Part F: the operations, including map and unmap, with their rights and errors, named but not numbered; batching and its list format; resuming a preempted long call; independence from the entry instruction.
  - Two further sub-questions *(main session's call, gaps found while planning)*:
    - How a guest learns the ABI version and which operations exist. This is costly to add after guests exist.
    - How the core validates what a guest passes: indices, rights, and batched lists read from a guest frame that the guest can change while the core reads it.
  - Each register cell comes from the architecture's own manual and the psABI in `reference/text/`, with quotes checked verbatim there (lessons docs-6, docs-7).
  - Step 4 and step 5 results are cited by log entry where relevant (lesson docs-3).
- **Verify:** every cell has a citation; as step 1.
- **Commit:** `docs(research): calls and the register convention per architecture (#6)`

### Step 7: Note, events, faults and messages; H2 (R1, R5)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md`
- **Test first:** as step 1, for parts G and H and H2's measures.
- **Change:**
  - Part G: delivery by upcall, ring or polling; the event record's fields and sizes; deferring events without masking interrupts; fault delivery and restart.
  - Part H: H2 against a message call in the core and against threads scheduled by the core, on H2's measures, with a verdict and, for each abstraction admitted to the core, why guests cannot provide it.
- **Verify:** as step 1. Main session: log the H2 verdict and apply the stop rule.
- **Commit:** `docs(research): events, faults and messages between domains (#6)`

### Step 8: Note, cores and deferred items (R1, R4)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md`
- **Test first:** as step 1, for parts I and J.
- **Change:**
  - Part I: naming cores and per-core state, keeping *Multicore structure* options A to C open.
  - Part J: device sharing, DMA and the IOMMU, leakage, and interposition questions 1 to 9, each with what is fixed now because it is costly to add later, and the named chunk or milestone that decides the rest.
- **Verify:** as step 1; every part J item names a chunk or milestone.
- **Commit:** `docs(research): cores and deferred interface items (#6)`

### Step 9: Note, fit, end to end and assigned items (R1, R4, R5, R6)

- [x] **Who:** researcher
- **Files:** `docs/research/exokernel-interface.md` (status stays `Draft` until step 10 sets it to Reference).
- **Test first:**
  - The §4.4 items are listed in one table with empty outcome cells.
  - Part L's five steps are listed with no operations named yet.
- **Change:**
  - Part K: each decision against S1 to S4, role 2, roles A to D, and the verification costs.
  - Part L: the five steps, each naming the operations and events it uses. Step 1 includes how a guest gets console output (a device-register grant or a parent's service), which M4's demonstrations need. *(main session's call, gap found while planning)* A step that cannot be expressed is recorded as a finding.
  - The §4.4 table, with a section and an outcome for every item.
  - A summary of the three verdicts.
- **Verify:**
  - Every §4.4 item has an outcome.
  - Every part L step names its operations.
  - As step 1.
- **Commit:** `docs(research): interface fit, end-to-end walk and assigned items (#6)`

### Step 10: ADR 0007 and indexes (R10)

- [x] **Who:** main session
- **Files:**
  - `docs/adr/0007-exokernel-interface.md` (new, `Accepted`, version 0);
  - `docs/adr/README.md`;
  - `docs/research/open-questions.md` (row 4 and the assignments-table rows naming #6);
  - the note's status line;
  - `spikes/README.md`;
  - Corrections in `docs/research/architecture-landscape.md` and `shim-layer.md` if the note found claims wrong there.
- **Test first:** `git grep -n '#6\b\|issues/6)' docs/research/ docs/adr/ docs/roadmap.md` lists every place that points at #6 as open (lesson docs-5).
- **Change:**
  - The ADR per spec §4.6: the decisions with the options given up; the per-architecture table; the operations; the event record and batched list; the glossary link; part J's deferrals; the "rules out" assessment; the text on version-0 changes.
  - The rows found by the grep updated to say what was settled.
- **Verify:**
  - `cargo xtask check-docs` passes.
  - The grep shows no row still marking a settled item as open.
- **Commit:** `docs: decide the exokernel interface (#6)`

## 3. Final verification

- `typos` over the chunk folder and the note (lesson docs-4), then `cargo xtask ci`.
- `git diff --stat origin/main...HEAD -- xtask/` prints nothing (R11; lesson specs-1: the path is named).
- `cargo xtask spike run capability-model` is re-run on the final commit and logged.
- The spec's Done-when checklist.

## 4. Lessons

- **docs-1:** followed (step 10: ADR 0007 holds the decisions; the indexes and rows link to it).
- **docs-2:** followed (no new header field or section is added to chunk documents).
- **docs-3:** followed (every "measured here" in the note cites a `log.md` entry; steps 4 and 5 logged by the main session).
- **docs-4:** followed (`typos` before the full CI; log entries cite full hashes).
- **docs-5:** followed (step 10 starts from a `git grep` of every place naming #6).
- **docs-6:** followed (step 6: a feature claim from an ungated manual section is labelled an architectural argument).
- **docs-7:** followed (step 6: each architecture's convention comes from its own manual, with quotes checked verbatim).
- **specs-1:** followed (final verification names `xtask/` in its "prints nothing" check).
- **specs-3:** followed (step 4: one test per property P1 to P6, and one broken variant each).
- **specs-4:** followed (each run's log entry names its commit; runs are re-run after code changes).
- **specs-6:** followed (in the grill: the claim that the spike runner refuses a spike without runs was checked in `xtask/src/spike/metadata.rs`).
- **specs-7:** followed (a review fix that goes past the spec gets a Deviation in this plan in the same commit).
- **spikes-1:** followed (step 5: runs go through the runner; any hand-started QEMU is bounded by a watchdog).
- **spikes-2:** followed (step 5: the entry code and README say what it does not set up).
- **spikes-3:** followed (step 5 reads only the state the scenario needs; no capability is inferred from accepted flags).
- **spikes-4:** followed (step 5: `-cpu` and `-accel` explicit; the exit mechanism named by a feature). Deviated in part: the broken variants of step 4 are `#[cfg(test)]` code, not features, as spec §4.5 decides, because they are host-test variants and not options compared under QEMU.
- **spikes-5:** not applicable (spec §4.5: the binary's confinement is not a lint-policy trial).
- **spikes-6:** followed if a debugger is needed in step 5 (`-gdb stdio`, no TCP port).

## 5. Deviations

- **Step 4, library size (spec §4.5 cut rule).** `wc -l` of the library's non-test code is 452 against "about 350"; without comment and blank lines it is 344 (measured 2026-12-07, main session). No cut was taken: P4 and P5 are already written and pass, and cutting them would leave the fault-routing and kernel-memory decisions without running evidence, which §4.5 ranks above the size. The overshoot is in doc comments. The cut order's first item, the seeded generator, is test code and does not shrink the library. Tests are about 640 lines against about 400, mostly the harness and reference model.
- **Step 4, what the spike does not show.** Carved amounts (memory ranges and time grants as capability payloads, note C.8) are not modelled, and `Domains` does not own capability tables, so `fault` does not delete a destroyed domain's capabilities. Children are found by scanning the fixed table, so a delete is bounded by the table length, not by a fixed amount of work as note C.3 says. Step 9's pass over the note must either say the spike does not show that bound or correct C.3. The README (step 5) lists these under "not modelled".
- **Finding carried to the note and ADR 0007.** `CapRef` has no generation, so a stale reference can name a newer capability after its slot is reused; part C and ADR 0007 must say how M3's table prevents that.
- **Stage 5, review round 1 (specs-7).** The fixes go past the plan in three places. (1) The spike's library is 467 lines by `wc -l` of non-test code (450 before the fixes; spec §4.5's "about 350", already recorded above): `Domains::create` now enforces the nesting limit (`DomainError::TooDeep`), which the note's operation table promised and the spike did not do, and P5 now checks trees of up to six domains with a broken `create` variant. No cut was taken, for the reason recorded above. (2) The note and ADR 0007 change the decided interface in version 0 details the reviewers found could not be encoded: set event queue packs its record count into the flag word (six argument words), inspect takes a selector word, retype and create domain gain *revoke in progress* and *too deep*, the call and fault records state their program counter on all three architectures, and the event queue's ordering and byte order are part of the interface. No decision of the ADR changed. (3) The note no longer says that numbers outside the SBI's extension IDs can be chosen: the SBI reserves no such range (F.2), so the point is open for a later riscv64 VS-mode guest kind.
- **Stage 5, review rounds 2 and 3 (specs-7).** The fixes change the decided interface in version 0 again, in one decision of the ADR's list (9, events) and the operations table. (1) A new operation, **return from upcall** (2 argument words, a crossing), because a guest on aarch64 or riscv64 cannot restore every register and jump to a saved address at user level without a register to hold the target; the guest copies the upcall save area out while masked first. A flag that reserves a register can remove the crossing later without breaking a guest. (2) The core never does an unbounded read-modify-write on guest-writable memory: it keeps the producer index and sequence number in its own memory, and a notify makes at most *N* attempts at the OR and then holds its bits in the core (an *unpublished* record). (3) **wait** takes a notify capability and a core index like notify, so the sender cannot choose the badge; the pending flag is stored with release and swapped to zero before the ring is read; the batch exclusions are stated with reasons. The spike is unchanged apart from a comment (`e451b1c`); the spike's own limits are unchanged. Round 4 adds: an unpublished record stays outstanding until the consumer index passes it (round 5 replaces the resulting bound of two unread notify records by one), the register block excludes floating-point and vector state, and one error name, *outside source*, for a buffer outside its frame range. Also in round 4: wait with reference 0 requires the core index word 0, and return from upcall leaves through IRET or ERETU on x86_64. Round 5 adds: notify records gated to one outstanding (either kind) with acquire-release on the notify word and the held bits cleared when an unpublished record is written; **derive** on the domain kind; a batch's list-level errors return the value all ones; the event entry state (stack pointer as interrupted, DF and AC cleared); thread pointers in the register block, set through return from upcall; *no grant on that core* on the operations that take a core index; and delete and destroy steps in the cross-core promise. Round 6 adds: an event queue is bound in its frame capability's slot and unbound by a delete, revoke or destroy unit; the notify gate's outstanding test is an interval; memory ranges carry **address**; interrupt control is a capability kind with **derive**; a batch's list-level errors (round 5) widened to every failure of its own arguments, returning the value all ones; the x86_64 event entry clears TF and RF; the condition flags are preserved across a call; and riscv64 needs the A extension (an assumption for the maintainer, ADR 0003 unchanged). Round 7 adds: a record about a domain (a mapping, a queue binding, an interrupt binding) is kept in that domain's own table, so map, unmap, set event queue and bind interrupt name a capability in that domain's table (a parent derives a frame into the child first); a derive that changes the kind (interrupt control, retype, create domain) checks rights against the new kind; *already issued* on a derive from interrupt control and *already bound* on bind interrupt; a new queue resets its indices; held notify bits reach the guest at its next publish point; canonical checks on the FS and GS bases as well as the program counter; badge 0 is refused at notify; a non-zero `SVC` immediate is an unrecognised call; RCX and R11 have fixed values after a call; version 0 gives guests no scalable matrix state; the cross-core promise covers the core's own destruction steps and destroy's page-table and stop promises; *being destroyed* on resume.
