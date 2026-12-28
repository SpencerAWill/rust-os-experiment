# 016 plan: Where the shim sits, and which feature comes first

- **Status:** Historical: executed in PR #108 (2026-12-13); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

A research chunk: one `researcher` step per part of the note, then the ADR and the edits to existing documents by the main session. The note lives in `docs/research/interposition/` as an index plus one file per part (`a-what-crosses.md`, `b-placement.md`, `c-candidates.md`, `e-completeness.md`, `d-first-feature.md`, `f-name.md`, `g-m5-inherits.md`). Part E is written before D because D's criterion 4 needs it. Each part follows the spec's §4.2 table and cites the manuals in `reference/text/` by id, version and section; papers are fetched from the publisher's site, never from a URL in an issue or comment, and each web search is logged with its terms and result (docs-3). A "measured here" claim points to a `log.md` entry with the command, output and commit (docs-3, specs-4). Where a part finds the spec wrong or silent (a placement that contradicts ADR 0004, an addition that is not additive), the researcher stops and reports; it does not decide.

## 2. Steps

### Step 1: the note's index and part A, what crosses (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/interposition/README.md` (status line, a table from part label to file, how to read it), `a-what-crosses.md`
- **Test first:** the question "what enters a domain without a crossing, on each architecture, and which of ADR 0007 J.3's settings withdraw it?" has no cited answer yet; the check is that `grep -c` of the table's per-architecture rows finds three, each with a manual section.
- **Change:** per architecture, the inputs the shim sees at the trap boundary (calls, events, faults) and those it cannot (polled rings, counters, random-number instructions, cross-core ordering, role-B time), each with the withdrawing control and its manual section; which are withdrawn by the J.3 setting. Reuse and re-cite goals-and-hardware §4 *Interposition*; check each quote verbatim in `reference/text/` (docs-7), and label ungated feature claims as architectural arguments (docs-6).
- **Verify:** every factual sentence has a citation, a log entry or a *reasoning* label; `typos docs/chunks/016-shim-placement docs/research/interposition` is clean (docs-4).
- **Commit:** `docs(research): what crosses the trap boundary, per architecture (#7)`

### Step 2: part B, placement (R3)

- [x] **Who:** researcher
- **Files:** `b-placement.md`
- **Test first:** the three placements (inside the core, forwarded domain, below the core) have no comparison on cost per crossing, what each sees and trust; the check is the table's three rows and three columns.
- **Change:** compare them using ADR 0004 decision 5 and the privilege-model note §7.3, ADR 0007 F.8 and L.4 (crossings per forwarded call), NOVA's cost of forwarding, Fluke's recursive virtual machines, and the core's trusted-computing-base. State which the evidence supports; if it is not the inside-the-core hypothesis, stop and report (spec §2).
- **Verify:** as step 1, plus the stated conclusion names its evidence.
- **Commit:** `docs(research): where the shim sits (#7)`

### Step 3: part C, candidate features (R4)

- [x] **Who:** researcher
- **Files:** `c-candidates.md`
- **Test first:** each candidate lacks an entry for what it needs from the interface, what it costs a domain that does not use it, how it is tested and which of S1 to S4 it helps; the check is one row per candidate.
- **Change:** the spec's list, with the five weakest at one line each; re-check the shim-layer note's costs against sources, labelling any that stay unsourced; QEMU's record and replay, tracing and GDB stub as the outside-the-core baseline (R14: what in-core interposition does that the emulator does not), hardware trace assists as later candidates; prior art for each (rr, SMP-ReVirt, Theseus §7.2, the kernel's fault-injection documentation, seccomp, syzkaller), marked "from general knowledge, unverified" until fetched.
- **Verify:** as step 1.
- **Commit:** `docs(research): candidate interposition features and what each needs (#7)`

### Step 4: part E, completeness of the trace (R5)

- [x] **Who:** researcher
- **Files:** `e-completeness.md`
- **Test first:** random numbers, run-time changes of settings and several cores each have no decision or owner; the check is a three-row table with decision, owner, default and what the trace cannot claim.
- **Change:** per spec §4.4's last bullet and goals-and-hardware §4 *Interposition* questions 1, 2 and 6; manuals for CPUID faulting, RNDR and `seed`; any additive item is flagged for the table of step 7.
- **Verify:** as step 1.
- **Commit:** `docs(research): what the trace can and cannot claim (#7)`

### Step 5: part D, the first feature, the trace sink and the rules around it (R4, R9, R12, R13)

- [x] **Who:** researcher
- **Files:** `d-first-feature.md`
- **Test first:** criteria (1) to (5) of spec §4.3 have not been applied to the candidates; the check is a candidate-by-criterion table.
- **Change:** apply the criteria, state the choice and what it does not do; confirm or correct spec §4.4's controls, and give the trace sink's three answers (where a record lives, who owns it, what deletion, revocation and the traced domain's destruction do; interfaces-2, interfaces-5); the composition rule and that settings writes are recorded; the rights split, checking ADR 0007's rights bits (interfaces-5); the trace format's versioning; what the sink exposes to a reader; what an observed run cannot claim about timing.
- **Verify:** as step 1; each addition is additive under F.8's probe, which the section shows by naming what stays unchanged.
- **Commit:** `docs(research): fault injection on a crossing trace as the first feature (#7)`

### Step 6: parts F and G, the name, what M5 inherits and what M3 reserves (R1, R8, R11)

- [x] **Who:** researcher
- **Files:** `f-name.md`, `g-m5-inherits.md`
- **Test first:** no section lists the project's uses of "shim" and "interposition"; the check is `grep -rniI shim docs/ README.md` counted into the note.
- **Change:** the names in the literature and in this repository, the collision with compatibility adapters and the shared forwarding mechanism; then the M5 chunk list the decisions imply, with what each needs, and what M3 reserves: the hook's place in the trap and call path and the settings field's place in the domain, each additive.
- **Verify:** as step 1; the grep count in the note matches a re-run.
- **Commit:** `docs(research): the name and what M5 inherits (#7)`

### Step 7: ADR 0009 and the ADR 0007 annotation (R6, R9, R11 to R13)

- [x] **Who:** main session
- **Files:** `docs/adr/0009-shim-placement-and-first-feature.md`, `docs/adr/README.md`, `docs/adr/0007-exokernel-interface.md` (one line)
- **Test first:** `cargo xtask check-docs` before the change lists no ADR 0009; after, it passes with the ADR in the index.
- **Change:** the content of spec §4.6 (decision, evidence, alternatives, effect on S1 to S4 and role 2, additive-items table with the ADR 0007 section each extends, the composition rule, the rights decision, what M3 reserves, constraints on M3 and M5, what stays open), Status `Accepted`; one annotation line on ADR 0007 pointing to ADR 0009.
- **Verify:** `git diff main...HEAD -- docs/adr/0007-exokernel-interface.md` shows one added line; `cargo xtask check-docs`.
- **Commit:** `docs(adr): ADR 0009, where the shim sits and its first feature (#7)`

### Step 8: edits to existing documents (R7, R8)

- [x] **Who:** main session
- **Files:** `docs/research/open-questions.md` (row 5 and the assignment rows naming #7), `docs/research/shim-layer.md` (corrections, pointer to the note), `docs/research/README.md` (list the note); `docs/roadmap.md` only if M5's goal changes
- **Test first:** `grep -rn "#7" docs/research/open-questions.md` shows rows still open; after, they say what was settled (docs-5: grep the claim across all tracked text files).
- **Change:** as listed; no document is renamed.
- **Verify:** `cargo xtask check-docs`; relative links resolve.
- **Commit:** `docs(research): record what ADR 0009 settled (#7)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist. `git diff --stat main...HEAD -- xtask/` and `git diff --name-only main...HEAD | grep '\.rs$'` print nothing (R10). At close-out, open the follow-up chore issue for the rename if the name changes (R8), and replay no trials unless a skill or `**Reads:**` file is touched.

## 4. Lessons

- docs-1: followed; no rule is copied across entry files.
- docs-3: followed; web searches and "measured here" claims are logged.
- docs-4: followed; `typos` over the chunk folder and the note before the full CI.
- docs-5: followed; step 8 greps each changed claim across tracked text files.
- docs-6, docs-7: followed; manual quotes checked verbatim in `reference/text/`, ungated feature claims labelled.
- interfaces-2, interfaces-5: followed; the trace sink's lifetime answers in step 5, defining tables checked.
- specs-2: followed; every piece of evidence the spec says goes to `log.md` has a step that writes it.
- specs-4: followed; log evidence names its commit.
- specs-6, specs-7: followed; a spec sentence found wrong or a review fix that changes a stated rule gets an amendment or a Deviation in the same commit.

## 5. Deviations

- Step 1 also adds the `interposition/` entry to `docs/research/README.md` (planned for step 8), because `check-docs` fails on a new research folder without it. Step 8 keeps the row updates only.
- Step 5 corrects three hypotheses of spec §4.4 (sink binding, settings operation refuses self, loss reported in the sink); §4.4 was marked as to be confirmed or corrected by the note, so the spec's rules are not rewritten and ADR 0009 states the corrected rules; at review §4.4 gained a pointer to the ADR.
- Stage 5 review: spec §2 and R11 said one hook place; the note and ADR 0009 reserve one hook module with five call sites. Spec wording amended to match (specs-7). Size estimate in the header updated with the actual.
- Stage 5 review: the sink bind rule is stricter than spec §4.4's wording (the controller's own frame range with read and write, the traced domain's slot derived from it; ADR 0009 decision 5). §4.4 was marked to be confirmed or corrected, so the spec is not amended.
- Stage 5 review: ADR 0007 gains one annotation line plus the blank line that separates it from the next heading, so `git diff --numstat` prints `2 0`, not `1 0` (spec §8, R9). The content change is still one line.
- Stage 5 review: the ADR 0007 annotation line names that decision 7's adds and the *being destroyed* calls gain the sink bind, not only a pointer to ADR 0009 (spec §4.5 and R9 say a pointer). Kept, because an M3 builder reading ADR 0007 alone would otherwise miss the add; still one content line.
