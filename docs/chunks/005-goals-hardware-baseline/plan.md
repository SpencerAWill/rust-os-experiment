# M1.7 plan: What is the exokernel for, and what 2026 hardware does it assume?

- **Status:** Historical: executed in PR #42 (2026-12-04); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

`researcher` steps build one note, `docs/research/goals-and-hardware/`, one at a time. Hardware comes before the decisions that use it; experiments, the ADR and the other documents come last. The note's headings are fixed here: `## 1. Goals and trust` (with `### 1.1 Reference scenarios`), `## 2. Prior work`, `## 3. Hardware` (`### 3.1 How features are labelled and checked`, `### 3.2 x86_64`, `### 3.3 aarch64`, `### 3.4 riscv64`, `### 3.5 Minimum CPU, testing and first boards`), `## 4. Decisions expensive to reverse` (one `###` per entry, then `### Where the scenarios conflict`), `## 5. Measuring and verifying`, `## 6. Room to experiment`, `## Corrections`. Step 1 creates the title, status and provenance lines; each later step adds only its own heading.

**For every `researcher` step:**

- **Test first:** the evidence column of spec §4.2 for that part is what would settle its questions.
- **Verify:** `cargo xtask check-docs` and `typos docs` pass; the step's headings exist (`grep -n '^##' docs/research/goals-and-hardware/*.md`); the main session reads the diff, and every factual claim has a citation or is marked unverified; for each "measured here", the main session finds the command's output in `log.md`.
- **Seed claims:** the researcher edits no seed note. Its report lists each seed-note claim it confirmed or found wrong, with the source, and the main session logs the list for step 12.
- **Notes for the brief:** the note cites no plan step or chunk decision (it cites the spec's decisions only through its own text, as "decided for this project", with the ADR added in step 11). A log line naming a cause says how it is known.

## 2. Steps

### Step 1: goals and trust (R1, R2)

- [x] **Who:** researcher
- **Files:** the note (new: title, status, provenance, §1)
- **Change:** goal roles, scenarios S1 to S4, M4 demonstration, exclusions (spec §4.1), what each role asks of a design, and per architecture what runs below the core and what is therefore trusted, stated as roles.
- **Verify:** also every item of spec §4.1's goals, scenarios, demonstration and exclusions is present.
- **Commit:** `docs(research): goals and trust (M1.7)`

### Step 2: prior work (R1, R3)

- [x] **Who:** researcher
- **Files:** the note (§2)
- **Change:** one entry per system with primary source, what to borrow, what has aged and which expensive entry it informs; reasons for any system added or dropped.
- **Verify:** also each of the ten starting systems has an entry or a stated reason for dropping it.
- **Commit:** `docs(research): prior work (M1.7)`

### Steps 3, 4, 5: hardware on x86_64, aarch64, riscv64 (R1, R4)

One dispatch and one commit each.

- [x] **Step 3, who:** researcher. §3.1 and §3.2 (x86_64)
- [x] **Step 4, who:** researcher. §3.3 (aarch64)
- [x] **Step 5, who:** researcher. §3.4 (riscv64)
- **Files:** the note; `reference/manifest.toml` only if a cited specification must be added
- **Change:** features that affect an expensive entry or the minimum CPU (CPU, IOMMU, interrupt controller, timers; virtualization assessed per M1.1 option), each with its label, the two-vendor outside-server test with named products and sources, how QEMU support was checked, what it does for the design and what requiring it excludes. What QEMU does not show for the architecture. A proposed required and optional list.
- **QEMU checks:** read-only, with QMP over stdio (`-S -display none -qmp stdio`, so no port is bound) or `-cpu help` / `-machine help`; each command, `--version` and its output go in `log.md`. A query the sandbox blocks is given to the maintainer as a `!` command.
- **Verify:** also each required feature shows all of: label, two named vendors with sources, and a QEMU check marked measured or documentation-only (then "provisional" and the chunk that should run it). One QEMU query per architecture is re-run by the main session.
- **Commit:** `docs(research): <architecture> hardware (M1.7)`

### Step 6: minimum CPU, testing and first boards (R4)

- [x] **Who:** researcher
- **Files:** the note (§3.5)
- **Change:** the proposed minimum per architecture in one table; features the shared design may depend on, with the alternative where an architecture lacks one; what is testable on the M4 Pro and in the existing CI; candidate first boards as of the note's date.
- **Verify:** also every required row traces to §3.2 to §3.4.
- **Commit:** `docs(research): minimum CPU and testing (M1.7)`

### Step 7: expensive decisions, first group (R5)

- [x] **Who:** researcher
- **Files:** the note (§4)
- **Change:** multicore structure; DMA and the IOMMU; revocation; calls, events and interrupt delivery; leakage and interference; alike cores and memory, and newer protection features. Each: options, what is costly to add later, who decides, and each option's effect on S1 to S4 with the reason.
- **Verify:** also all six entries have all four parts, and S1 to S4 appear for every option.
- **Commit:** `docs(research): expensive decisions, first group (M1.7)`

### Step 8: expensive decisions, second group (R5)

- [x] **Who:** researcher
- **Files:** the note (§4)
- **Change:** the same for: accounting of kernel memory and CPU time; device sharing; authority at boot; failure and restart. Add any further entry the research found.
- **Verify:** as step 7, for these entries.
- **Commit:** `docs(research): expensive decisions, second group (M1.7)`

### Step 9: interposition and scenario conflicts (R5, R10)

- [x] **Who:** researcher
- **Files:** the note (§4)
- **Change:** the interposition entry as spec §4.2 defines it, per architecture, ending in numbered questions for M1.4; then `### Where the scenarios conflict` across all entries.
- **Verify:** also each of the five nondeterminism sources is answered on all three architectures, with fault injection, the permission firewall and per-guest cost.
- **Commit:** `docs(research): interposition and scenario conflicts (M1.7)`

### Step 10: measuring and verifying (R9)

- [x] **Who:** researcher
- **Files:** the note (§5)
- **Change:** short entries on tracing and repeatable runs for comparing designs, and on what leaves verification possible, without setting M1.3's policy.
- **Commit:** `docs(research): measuring and verifying (M1.7)`

### Step 11: the conversation, experiments and ADR 0003 (R6, R7, R11's rule)

Three parts, in order.

- [x] **11a, who:** main session, **waits for the maintainer** (spec §4.4). Present experiment ideas, the proposed minimum CPU and the trusted components. Record the maintainer's choices in `log.md`. **Verify:** the log entry exists. **Commit:** `docs: record the experiments and minimum CPU discussion (M1.7)`
- [x] **11b, who:** researcher. §6: about five experiments, each with the idea, prior work found (and what was searched), needs from the core, a cheap test and the result that would count against it, labelled speculative. **Verify:** five fields each; 11a's commit precedes this one. **Commit:** `docs(research): candidate experiments (M1.7)`
- [x] **11c, who:** main session. `docs/adr/0003-goals-and-minimum-hardware.md` (Status, Context, Decision, Consequences; `Accepted (<date>)`) with everything in spec §4.3, and its row in `docs/adr/README.md`. **Test first:** `cargo xtask check-docs` fails on the new file until the README lists it (if it passes without the row, say so in the log). **Verify:** check each item of §4.3 against the file; it decides none of spec §2's non-goals. **Commit:** `docs(adr): goals and minimum hardware (M1.7)`

### Step 12: open questions and other documents (R8, R10)

- [x] **Who:** main session
- **Files:** `docs/research/open-questions.md`, the seed notes with checked claims, `docs/research/README.md`, `docs/roadmap.md`
- **Change:** spec §4.5, using the logged seed-claim lists; M1.4's row takes the interposition questions.
- **Verify:** a table in `log.md` pairs every §4 entry and every other open question in the note with its row in `open-questions.md`, none unpaired; each logged seed claim is replaced or listed under Corrections; `cargo xtask check-docs` passes.
- **Commit:** `docs: assign open questions and correct the seed notes (M1.7)`

### Step 13: the later-design check (R11)

- [x] **Who:** main session
- **Files:** `docs/chunks/_template/spec.md`, `CONTRIBUTING.md`
- **Test first:** `grep -n 'ADR 0003' docs/chunks/_template/spec.md CONTRIBUTING.md` finds nothing in either file.
- **Change:** spec §4.6. The spec conformance item applies to specs that have the §6 line; for research chunks it covers their ADR too.
- **Verify:** the grep finds both; check `.claude/agents/review-spec.md` still points at the CONTRIBUTING item and needs no copy.
- **Commit:** `docs: check later designs against ADR 0003 (M1.7)`

### Step 14: the walkthrough (R12)

- [x] **Who:** main session
- **Files:** `docs/workflow.md`, `.claude/skills/chunk/stages/7-close-out.md`, `.github/PULL_REQUEST_TEMPLATE.md`
- **Test first:** `grep -il walkthrough` on the three files lists none.
- **Change:** spec §4.7. The format lives in the template's `## Walkthrough` section; `workflow.md` states the rule once; stage 7 says when to write, update and point to it. Chores open their pull request from the same template, so `SKILL.md` is unchanged. If the skill file cannot be written, give the maintainer the exact change.
- **Verify:** the grep lists all three; the three waits are unchanged (`git diff` of `SKILL.md` and `AGENTS.md` is empty); a fresh read-only agent follows stage 7 for a pull request with Rust changes and one without, and reports what it had to guess (tooling-7).
- **Commit:** `docs: add the merge-stop walkthrough (M1.7)`

## 3. Final verification

`typos`, then `cargo xtask ci`, and spec §9. Then stage 5: no simplify pass; `review-spec`, `review-docs`, `review-sources`.

## 4. Lessons

- docs-1: followed. The walkthrough rule has one copy in `workflow.md`; grep its key phrase before committing step 14.
- docs-2: followed. New sections go in the spec and pull request templates (steps 13, 14).
- docs-3: followed. In the `researcher` notes above.
- docs-4: followed. Final verification.
- specs-1: followed. The "finds nothing" checks in steps 13 and 14 name their files.
- specs-2: followed. Logged evidence has its own steps (11a, 12) or is part of a step's verify.
- specs-4: followed. QEMU entries name the QEMU version and the commit they ran at.
- specs-5: followed. In the `researcher` notes above.
- specs-6: followed. A spec sentence found wrong during the work is amended.
- tooling-7: followed. Step 14.
- tooling-8: followed. No new step reads issue or pull request text.
- tooling-15: followed. QEMU flags are written literally.
- tooling-16: followed. `gh` and `git push` run alone in plain form.

## 5. Deviations

- The note's entry in `docs/research/README.md` was added in step 1, not step 12: `check-docs`, part of every step's verify, fails without it.
- Step 6 also edits §3.2 and §3.3: writing §3.5 found three gaps in their lists (aarch64 execute-never, the x86_64 device-interrupt path, aarch64 virtual address width), which the minimum CPU needs. They are closed in step 6's fix round, not carried as open.
- The note has no `## Corrections` heading, although §1 fixes one: errors in the note were corrected in place before merge, and Corrections is for claims already merged ([docs/research/README.md](../../research/README.md)) (review-spec, nit).
- §3.1 and ADR 0003 also make provisional the devices and timers QEMU provides that no code of ours has programmed, wider than spec §4.2 (stage 5 triage); CPU features or modes QEMU reports, and properties the architecture manual makes mandatory for them, count as measured.
- Step 14: stage 7 links to `workflow.md` for when to write and update the walkthrough instead of stating it, so the rule has one copy (review-docs, docs-1).
