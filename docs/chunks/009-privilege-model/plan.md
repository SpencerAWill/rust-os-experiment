# 009 plan: Where do the exokernel and the microkernels run?

- **Status:** Historical: executed in PR #73 (2026-12-06); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The spike comes before the note, so the note can cite measured runs. The two spike steps copy [`spikes/entry-state/`](../../../spikes/entry-state/README.md)'s layout (entry code, linker scripts, UART, panic handler) into `spikes/privilege-model/`; the builder writes the new code and no code is taken from other projects. `researcher` steps then build one note, `docs/research/privilege-model/`, one section per step. The main session writes the spike README, ADR 0004 and the indexes.

**Spike design (choices the spec leaves to the builder, fixed here).** One package, two binaries are not allowed by the runner, so one binary per architecture. aarch64 chooses the option at run time from `CurrentEL` at entry: entry at EL1 is option A (core at EL1, guest at EL0), entry at EL2 (`-M virt,virtualization=on`) is option B (core at EL2, guest at EL1 with stage 2). riscv64 chooses by cargo feature `hext`: without it the core is in S-mode with a U-mode guest (A); with it (and `-cpu rv64,h=true`, run feature `hext`) the core is in HS-mode and the guest in VS-mode behind G-stage tables (B). Each run prints `CHECK <n> <name>: PASS`, `FAIL (<why>)` or `NOT RUN (<why>)` for the four checks of spec §4.3, then `SPIKE DONE` only if no check failed. A check that cannot run is `NOT RUN` with the reason, and is a finding.

**For every `researcher` step:**

- **Test first:** the evidence column of spec §4.2 for that part is what would settle its questions.
- **Verify:** `cargo xtask check-docs` and `typos docs` pass; the step's headings exist (`grep -n '^##' docs/research/privilege-model/*.md`); the main session reads the diff, and every factual claim has a citation or is marked unverified or reasoning; for each "measured here", the main session finds the command's output in `log.md`.
- **Notes for the brief:** the note cites no plan step or chunk decision (lesson docs-3), and uses plain words first: each section starts with two or three sentences a reader new to operating systems can follow, then the detail. A log line naming a cause says how it is known (specs-5). A claim that every part has a feature is an architectural argument unless a product source is cited (docs-6).

The note's headings are fixed here: `## 1. In plain words` (what the core and guests are, the two options, with an analogy), `## 2. x86_64`, `## 3. aarch64`, `## 4. riscv64` (each with `### Option A`, `### Option B`, `### What QEMU shows`), `## 5. What QEMU on the M4 Pro runs`, `## 6. Prior work`, `## 7. Fit against the goals` (with `### 7.1 Scenarios`, `### 7.2 Items assigned to this note`, `### 7.3 Decision criteria applied`).

## 2. Steps

### Step 1: reference text for the Arm and AMD manuals (R1)

- [x] **Who:** main session
- **Files:** none tracked (`reference/text/` is gitignored)
- **Test first:** `ls reference/text/arm-arm.txt reference/text/amd-apm.txt` fails.
- **Change:** run `cargo xtask refs` (see [reference/README](../../../reference/README.md)) for those two, outside the sandbox with a memory bound if it needs one (the Arm manual PDF is 129 MB); tell the maintainer first if it needs a `!` command.
- **Verify:** both files exist and `rg -n 'HCR_EL2' reference/text/arm-arm.txt | head -3` and `rg -n 'Nested Page Tables' reference/text/amd-apm.txt | head -3` print lines. If extraction cannot be done, log it and mark those sources' claims unverified (R1).
- **Commit:** none; logged only.

### Step 2: spike, aarch64 (R5, R8)

- [x] **Who:** builder
- **Files:** `spikes/privilege-model/{Cargo.toml,Cargo.lock,build.rs,link-aarch64.ld,src/main.rs,src/aarch64.rs}`
- **Test first:** with only the skeleton (entry code, UART, the mode line) `cargo xtask spike run privilege-model --arch aarch64` prints the mode and no `CHECK` lines and no `SPIKE DONE`: the run fails on the marker for that reason. Then add the checks one at a time.
- **Change:** runs `aarch64-a-tcg` (`-M virt -cpu max -accel tcg`), `aarch64-b-tcg` (`-M virt,virtualization=on -cpu max -accel tcg`), `aarch64-b-hvf` (`-M virt,virtualization=on -cpu host -accel hvf`), as in the Approach. Option B sets up stage-2 tables, an EL2 vector table, `HCR_EL2`, a guest at EL1, and arms the physical timer; A uses stage-1 tables and a vector table at EL1 and the guest at EL0. The module comments state what is not set up (lesson spikes-2: FP/SIMD access at EL2, secondary cores, the interrupt controller beyond what the timer needs). Spike code may use `unsafe` ([ADR 0002](../../adr/0002-unsafe-policy-undecided.md)).
- **Verify:** `cargo xtask spike check` passes. `cargo xtask spike run privilege-model --arch aarch64` prints each run's checks. The main session re-runs it, and puts each run's command and full output in `log.md` (including a refused HVF run: that is a finding). If the code is past about 250 lines for aarch64, the cut order in spec §4.3 applies.
- **Commit:** `feat(spikes): privilege-model spike on aarch64 (#3)`

### Step 3: spike, riscv64 (R5, R8)

- [x] **Who:** builder
- **Files:** `spikes/privilege-model/{link-riscv64.ld,src/riscv64.rs}`, `Cargo.toml` (feature `hext`, riscv64 runs), `build.rs`, `src/main.rs`
- **Test first:** as step 2, for riscv64: the skeleton prints the mode, no checks, no marker.
- **Change:** runs `riscv64-a-opensbi` (`-M virt -bios default`) and `riscv64-b-opensbi` (`-M virt -cpu rv64,h=true -bios default`, feature `hext`). B sets `hstatus`, `hgatp` G-stage tables and `hedeleg`/`hideleg`, enters the guest with `sret`; the timer through SBI TIME or Sstc as the QEMU CPU allows. Learn what QEMU supports from the realised machine, not the accepted flags (lesson spikes-3: `-cpu help`, the devicetree dump `-M virt,dumpdtb=` is not in the runner's allowlist, so use a hand-started QEMU bounded as lesson spikes-1 says, and log it). Module comments state what is not set up (`sstatus.FS`, secondary harts).
- **Verify:** as step 2 for riscv64; `cargo xtask spike check` passes for all runs.
- **Commit:** `feat(spikes): privilege-model spike on riscv64 (#3)`

### Step 4: note, plain words and x86_64 (R1, R2, R4)

- [x] **Who:** researcher
- **Files:** `docs/research/privilege-model/` (new: title, status line, §1, §2)
- **Change:** as headings above. x86_64 has no spike: its claims cite the Intel SDM and AMD APM sections and the measured TCG facts already in [goals-and-hardware](../../research/goals-and-hardware/3a-labels-and-x86-64.md) §3.2 and the M0.1 log; SVM guests under TCG stay unverified unless a read-only query settles it.
- **Commit:** `docs(research): privilege model, plain words and x86_64 (#3)`

### Step 5: note, aarch64 and riscv64 (R1, R2, R4)

- [x] **Who:** researcher
- **Files:** the note (§3, §4)
- **Change:** each option, with what a guest kernel can do without the core and what it must ask for, what the core must save, the firmware calls it can intercept (*authority at boot*), whether second-stage translation, virtualization-delivered interrupts and exits exist. Spike results are cited as "measured here" with their `log.md` entries.
- **Commit:** `docs(research): privilege model, aarch64 and riscv64 (#3)`

### Step 6: note, QEMU on the M4 Pro and prior work (R1, R6)

- [x] **Who:** researcher
- **Files:** the note (§5, §6)
- **Change:** §5 is a table of architecture, option, accelerator, outcome, from the spike log and [dev-environment](../../research/dev-environment.md). §6: how Xen, seL4, Dune, Arrakis, IX, Nova or similar placed their core and what it cost, from goals-and-hardware §2 and primary sources.
- **Commit:** `docs(research): privilege model, QEMU and prior work (#3)`

### Step 7: note, fit against the goals (R3, R4)

- [x] **Who:** researcher
- **Files:** the note (§7); `docs/research/open-questions.md` is edited in step 10, not here
- **Change:** each option against S1 to S4 and role 2 (helps, hinders, rules out, neutral, with the reason); each item of [open-questions.md](../../research/open-questions.md) and [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md) assigned to #3, answered or deferred with a named chunk; the decision criteria of spec §4.4 applied, ending with a recommendation labelled as reasoning.
- **Commit:** `docs(research): privilege model, fit against the goals (#3)`

### Step 8: main session reads the note and spike (R1, R6)

- [x] **Who:** main session
- **Change:** read the whole note; check each "measured here" against `log.md`; run `typos docs`. Fix or send back. **Then stop and ask the maintainer** if the recommendation needs virtualization features required (spec §4.5), before step 10.
- **Verify:** `cargo xtask check-docs`, `typos docs spikes`.
- **Commit:** only fixes, `docs(research): <what> (#3)`

### Step 9: spike README (R9)

- [x] **Who:** main session
- **Files:** `spikes/privilege-model/README.md`, `spikes/README.md` (Contents)
- **Test first:** `cargo xtask check-docs` fails while the spike has no README.
- **Change:** question, how to run, what each run showed (commands in `log.md`), what it does not set up, the note it serves. The spike is kept.
- **Commit:** `docs(spikes): privilege-model spike README (#3)`

### Step 10: ADR 0004 and the indexes (R7)

- [x] **Who:** main session
- **Files:** `docs/adr/0004-privilege-model.md`, `docs/adr/README.md`, `docs/research/open-questions.md`, `docs/research/architecture-landscape.md` (Corrections pointer), `docs/roadmap.md` only if a goal changes
- **Change:** the ADR (context, decision, consequences, what is given up, effect on S1 to S4, a plain-words summary first), `Accepted`. Then `grep -rn 'issues/3\|#3' docs .claude` for statements that said #3 was open (lesson docs-1) and update them; a row of every table that names the scope is re-applied (docs-5).
- **Verify:** `cargo xtask check-docs`; the grep finds no stale line.
- **Commit:** `docs(adr): ADR 0004 the privilege model (#3)`

## 3. Final verification

`typos docs spikes` (lesson docs-4), then `cargo xtask ci --quick`, then `cargo xtask ci`. Every item of the spec's Done-when list is ticked; each requirement R1 to R9 has its evidence (spec §8). Log commits by full hash (docs-4).

## 4. Lessons

- **docs-1:** followed (step 10 grep). **docs-3:** followed (brief; step 8). **docs-4:** followed (final verification). **docs-5:** followed (step 10). **docs-6:** followed (brief).
- **specs-2:** followed: spec §4.3's "logged" evidence has steps 2, 3 and 8 for it. **specs-4:** followed: each logged run names its commit and the QEMU version. **specs-5, specs-6, specs-7:** followed.
- **spikes-1:** followed (step 3, hand-started QEMU). **spikes-2:** followed (steps 2, 3). **spikes-3:** followed (step 3).

## 5. Deviations

- Step 2: the aarch64 runs pin `gic-version=3`; the four checks were added in one pass after the failing skeleton.
- Step 3: run `riscv64-a-opensbi` uses `-cpu rv64,h=false`, not the plan's default CPU: QEMU 11.1.3's default `rv64` has the H extension, so the core entered in HS-mode (see log.md).
- Review fixes: the spike gained run `aarch64-a-hvf` (six runs, not five) and the `el2` feature, so check 1 can fail for the option a run is named for; the spike is 521 non-comment lines against the spec's "about 500"; `_typos.toml` gained `sie` and `TGE` (follow-up #72).
