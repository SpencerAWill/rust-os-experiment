# 017 plan: Crate and workspace layout

- **Status:** Historical: executed in PR #110 (2026-12-13); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

A research chunk with a spike. Order puts paths and measurements before the text that cites them: the rename first (it moves two files the note links to), then the spike and its measurements (Part E and Part D cite them), then one `researcher` step per part of the note in `docs/research/crate-layout/` (`README.md` index, `a-practice.md`, `e-workspace.md`, `b-units.md` with Part F inside it as `f-guests.md`, `c-seam.md`, `d-confinement.md`, `g-fit-and-m2.md`), then ADR 0010 and the edits to existing documents by the main session. Choices the spec leaves to the plan *(main session's calls)*: the renamed files are `docs/research/interposition-seed.md` (from `shim-layer.md`; "layer" is the word its own corrections retire) and `docs/adr/0009-interposition-placement-and-first-feature.md`; the spike root package is a `no_main` binary for `aarch64-unknown-none` and `riscv64gc-unknown-none-elf` with one declared run, as spec §4.3 says. Target installs the sandbox cannot do (`rustup target add`, network) are asked of the maintainer with `!`, never worked around. Evidence for "measured here" lives in `log.md` with the command, the output and the full commit hash it ran on (docs-3, specs-4).

## 2. Steps

### Step 1: apply the rename (R12)

- [x] **Who:** main session
- **Files:** `git mv` of `docs/research/shim-layer.md` and `docs/adr/0009-shim-placement-and-first-feature.md` to the names in §1; every file `git grep -il shim` lists outside `docs/chunks/`, `docs/research/sources/` and `docs/research/interposition/f-name.md` (README.md, `docs/roadmap.md`, `docs/adr/README.md`, ADRs 0003, 0004, 0006, 0007, 0009, `docs/research/**`, `infra/github/index.ts`); one annotation line in ADR 0009; `docs/research/open-questions.md` row 5 wording.
- **Test first:** `git grep -i -w 'shim' -- . ':!docs/chunks' ':!docs/research/sources' ':!docs/research/interposition/f-name.md'` prints the 44-odd lines of the spec's §4.5 now; the check fails until it prints only lines that name the old word on purpose.
- **Change:** term changes only, chosen per sentence ("interposition", "interposition point", "interposition features", "interposition settings"); compatibility adapters keep their names; links to the two moved files updated; the M5 title in the roadmap and the milestone description in `infra/github/index.ts` edited (rolled out by `pulumi up`, the maintainer's). Read every changed line of an accepted ADR (`git diff -U0 -- docs/adr`) for a changed decision.
- **Verify:** the grep above, its output kept in `log.md` with the commit (specs-1: the paths it covers are named); `cargo xtask check-docs`; `cargo xtask typos`.
- **Commit:** `docs: rename shim to interposition across the documents (#8)`

### Step 2: the spike's scaffold (R3)

- [x] **Who:** builder
- **Files:** `spikes/crate-layout/` (root `Cargo.toml` with `[package]`, `[workspace]` and one `[[package.metadata.spike.run]]`; `rust-toolchain.toml`; `Cargo.lock`; `README.md` from `spikes/entry-state/README.md`'s shape; member crates `iface` (`no_std`, `forbid(unsafe_code)`), `logic` (`no_std`, `forbid`), `hw` (`no_std`, `deny` with one named `allow` module), `loader` (a `x86_64-unknown-uefi`-shaped slot), `host` (host build of the libraries); the root bin), and the `spikes/README.md` Contents line.
- **Test first:** `cargo xtask spike check` fails before the scaffold exists only if the directory is empty, so the failing check is each measurement of step 3 (they have no crate to run on); the builder writes the scaffold to the point where `cargo xtask spike check` passes and `cargo test --lib` in the spike directory runs the libraries' tests (spikes-7), then stops.
- **Change:** as spec §4.3. No `xtask` change. If `spike check` cannot be satisfied this way, stop and report.
- **Verify:** `cargo xtask spike check` exits 0; `cargo test --lib` and `cargo clippy --lib --profile test` in `spikes/crate-layout/` pass; `cargo xtask check-docs`.
- **Commit:** `feat(spikes): scaffold the crate-layout spike (#8)`

### Step 3: the spike's measurements, items 1, 2, 4 and 5 (R2, R3)

- [x] **Who:** builder
- **Files:** `spikes/crate-layout/` (test-only variants), `log.md` (the commands, outputs and the full commit hash each ran on)
- **Test first:** each item is a command with an expected outcome written in the log before it runs: item 1 `cargo test --workspace` and nextest with the `no_main` binary a member (expected E0152, then the flag or `default-members` setting that avoids it); item 2 one binary per ADR 0005 triple with `--target` and with a crate-local `.cargo/config.toml`, each next to `--workspace`; item 4 an interposition-style feature on for one binary, then the host build of the same library under resolver 3; item 5 as spikes-7.
- **Change:** run them; record each result, including the ones that contradict the plan. Missing targets or toolchain components are listed and the maintainer runs `! rustup target add <triple>`; an item that cannot run is logged as unverified.
- **Verify:** every item has its command, output and commit in `log.md`; `spike check` still passes.
- **Commit:** `docs(spikes): measure workspace behaviour for the crate layout (#8)`

### Step 4: the spike's lint negative cases, item 3 (R3)

- [x] **Who:** builder
- **Files:** `spikes/crate-layout/` (scratch copies, not committed), `log.md`
- **Test first:** per spikes-5, one negative case for each lint the policy denies (`unsafe_code`, `unsafe_op_in_unsafe_fn`, `missing_safety_doc`, `undocumented_unsafe_blocks`), run on a scratch copy and expected to fail with the error text logged, then the scope check for each (private items, a `bin` crate's modules).
- **Change:** run; log. Add the `README.md` section "What it showed" with pointers to log entries.
- **Verify:** each negative case's error text is in `log.md`; the committed spike still passes `cargo xtask spike check`.
- **Commit:** `docs(spikes): trial the unsafe lint shape on the layout (#8)`

### Step 5: index and Part A, practice (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/crate-layout/README.md` (status line, provenance, table from part to file, conventions as `docs/research/boot-path/README.md`), `a-practice.md`
- **Test first:** no cited answer exists for how Asterinas, Tock, Theseus, Redox, Hubris and the `bootloader` crate divide into crates; the check is one row per project with a tag, paths and manifest facts.
- **Change:** structure only, no code copied (ADR 0001); each project at a named tag from its public repository; the Asterinas paper only as [testing-and-unsafe §1.2](../../research/testing-and-unsafe/1-unsafe-practice.md) already cites it; web searches logged with terms (docs-3).
- **Verify:** every factual sentence has a citation, a log entry or a *reasoning* label; `typos docs/chunks/017-crate-workspace-layout docs/research/crate-layout` is clean (docs-4).
- **Commit:** `docs(research): how comparable kernels divide into crates (#8)`

### Step 6: Part E, workspace mechanics (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/crate-layout/e-workspace.md`
- **Test first:** `per-package-target`, resolver 3 and feature unification, profiles and `default-members` have no cited answer at Rust 1.100.0; the check is a row for each with the Cargo reference section and, where measured, the step 3 log entry.
- **Change:** one workspace or several; target selection without `per-package-target`; where the target list is declared (and the difference between `rust-toolchain.toml`'s list and ADR 0005 decision 6's, spec §4.1); what `cargo xtask test`, `clippy`, `doc` and `deny` do with a `no_main` member; `rust-analyzer` with several targets.
- **Verify:** as step 5.
- **Commit:** `docs(research): workspace mechanics for several targets (#8)`

### Step 7: Parts B and F, units and guests (R1, R4)

- [x] **Who:** researcher
- **Files:** `docs/research/crate-layout/b-units.md`, `f-guests.md`
- **Test first:** no per-crate table exists; the check is a table with a row per crate and columns name, target, owns, dependencies, `unsafe`, lint shape (R4), covering the units of spec §2's first goal and the fallback loader's slot.
- **Change:** from Part A, ADRs 0004 to 0009 and their notes; guests' target triple, one crate per guest or not, what they share through the interface crate only; the dependency direction (a guest never depends on the core's internals); candidate layouts of spec §7 compared by §4.4's criteria.
- **Verify:** as step 5; a cited ADR decision is re-read, not recalled (specs-6).
- **Commit:** `docs(research): the crates, and how guests are built (#8)`

### Step 8: Parts C and D, seam and confinement (R5, R7)

- [x] **Who:** researcher
- **Files:** `docs/research/crate-layout/c-seam.md`, `d-confinement.md`
- **Test first:** the seam has no per-architecture statement of what a host test can reach; the check is a row per architecture, and a list of the mechanisms and manual sections relied on or the sentence that none is (R7, docs-7).
- **Change:** traits, a crate per architecture, or `cfg` in one crate, measured against step 3 and step 4; which crates are `forbid` and which `deny` plus named `allow`; how a later `allow` shows in review.
- **Verify:** as step 5.
- **Commit:** `docs(research): the seam between logic and hardware, and confinement (#8)`

### Step 9: Part G, fit and what M2 creates (R4, R6, R9, R10)

- [x] **Who:** researcher
- **Files:** `docs/research/crate-layout/g-fit-and-m2.md`
- **Test first:** no table says how each ADR 0006 check (host tests, lint shape, Miri, QEMU boot tests) runs on the layout and which need an `xtask` change; the check is that table, the S1 to S4 and role 2 effects, the rules for adding a crate, and the list M2's first chunk creates.
- **Change:** as spec §4.2 G and §4.4; external dependencies stated only as the layout's assumption and where one would land (R10).
- **Verify:** as step 5; `git grep -n -i 'external crate' docs/research/crate-layout` shows only that statement.
- **Commit:** `docs(research): fit against the goals, and what M2 creates (#8)`

### Step 10: ADR 0010 and the edits to existing documents (R8, R9, R11)

- [x] **Who:** main session
- **Files:** `docs/adr/0010-crate-and-workspace-layout.md`, `docs/adr/README.md`, the one-line annotations in ADRs 0005, 0006, 0007 and 0009 (the set `git grep -n '#8' -- docs/adr` lists), `docs/research/open-questions.md` row 6, `docs/roadmap.md`, `spikes/README.md` if step 2 did not complete it
- **Test first:** `git grep -n '#8' -- docs/adr` lists the four ADRs and none yet points to ADR 0010; the check fails until each does.
- **Change:** the ADR per R8 and R9 (decision, consequences, alternatives rejected, cost of changing later, open items with named places, the interface crate's name, the M2 list), Accepted with the spec's approval; annotations are one line each.
- **Verify:** `cargo xtask check-docs`; `typos` on the touched paths; `git diff main...HEAD -- docs/adr` read line by line for a changed decision.
- **Commit:** `docs(adr): decide the crate and workspace layout (ADR 0010) (#8)`

### Step 11: evidence at the final commit (R2, R12)

- [x] **Who:** main session
- **Files:** `log.md`
- **Test first:** the `git grep -i -w 'shim'` of step 1, re-run after steps 5 to 10, may now print lines the new documents added; the check is that it prints none outside the kept paths.
- **Change:** log the grep's output and the commit it ran on (specs-1, specs-2, specs-4); log the `grep -c 'measured here'` of the note against the log entries it cites (docs-3).
- **Verify:** both outputs are in `log.md` with the full hash.
- **Commit:** `docs: record the layout chunk's closing evidence (#8)`

## 3. Final verification

`cargo xtask ci`, then the spec's §9 checklist: the note covers Parts A to G with every claim cited; the spike's five measurements are in `log.md`; ADR 0010 Accepted; row 6, the roadmap, the index and R11's annotations updated; the rename applied; the follow-up issue for external dependencies is opened at close-out; reviews recorded.

## 4. Lessons

- **docs-1, docs-5:** followed; the rename step greps every copy of the term over tracked files (`git grep`).
- **docs-3, docs-4:** followed; each "measured here" cites its log entry, `typos` runs over the chunk and note folders before the full run.
- **specs-1, specs-2, specs-4:** followed; step 11 is the logged evidence step, and each grep names its paths and commit.
- **specs-6, specs-7:** followed; step 7 re-reads each cited ADR decision, and a review fix that changes a rule the spec states adds a deviation here.
- **spikes-5, spikes-7:** followed; step 4 holds the negative cases, steps 2 and 3 run the spike's library tests and lint.

## 5. Deviations

- **Step 5 (2026-12-13):** `docs/research/README.md` also got a Contents bullet for the new folder (`check-docs` requires it); the plan's file list omitted it. `a-practice.md` is about 26 KB, slightly over the README's split guide; not split.
- **Step 6 (2026-12-13):** the researcher ran new measurements on scratch copies (xtask's exact commands on the spike, `test = false`, `RUSTFLAGS`, installed targets); their entries are in `log.md`. `e-workspace.md` is about 27 KB, over the README's split guide; not split.
- **Step 7 (2026-12-13):** the spec is not amended; three wording points are recorded here and in `log.md`. §4.1 credits "features compile to nothing" to ADRs 0007 and 0009, but it is interposition G.1's reasoning (no such text in those ADRs, by grep); §6 says "S2's two kernels" where the two kernels are S1's (ADR 0003); `exokernel-interface/a-names.md` gives the shared crate's name to M3, ADR 0007 to #8 (ADR 0010 settles it).
- **Step 8 (2026-12-13):** the spike's `hw` has no assembly and no `cfg(target_arch)`, so steps 3 and 4 did not measure the seam; the researcher ran a scratch workspace instead ("RESULT step 8 seam", "RESULT step 8 `allow` spellings" in `log.md`).
- **Step 3 (2026-12-13):** the variants ran on scratch copies under `$TMPDIR`, so no test-only variant is committed. Item 1 contradicted step 2's scaffold: its `default-members` includes the `no_main` bin, so a bare `cargo test` fails with E0152 (only `--lib` passes); the log entry names the settings that avoid it. The committed scaffold is left as measured; part E reports it.
- **Stage 5 (2026-12-13):** ADR 0010 decision 5 extends ADR 0006 decision 1's "kernel crate" rule to guest crates (`guest-rt` gets `deny` plus a named `allow`); it is a rule of ADR 0010, not a change to ADR 0006, and the ADR says ADR 0006 does not state it. Spec §4.3 says the spike's binary builds "for those two triples"; `cargo xtask spike check` builds one variant per declared run and the spike declares one (aarch64), so the riscv64 and x86_64 builds are logged commands only. The spec is not amended for either.
