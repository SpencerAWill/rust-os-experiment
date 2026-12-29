# 018 plan: Whether kernel crates may depend on external crates

- **Status:** Historical: executed in PR #119 (2026-12-14); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

Keep it short: a plan records the decisions a builder cannot make alone (files, names, signatures, the tests that prove each step). It does not restate the spec.

## 1. Approach

A research chunk: one `researcher` step per part of the note, then the table document, the ADR and the edits to existing documents by the main session. The note lives in `docs/research/external-crates/` as an index plus one file per part (`a-practice.md`, `b-candidates.md`, `c-mechanism.md`, `d-rule.md`, `e-fit.md`). Part B is two steps (the three named crates, then the serial crates); part C runs before part B because its measurements need no candidate. Every measured run happens in a scratch directory under the session's scratchpad, never in the repository, and its command, output, tool versions and the repository commit go to `log.md` as a `RESULT` entry (docs-3, specs-4). Crates are fetched from crates.io only by a pinned version, and their text is read as data. If crates.io is not reachable from the sandbox, the researcher stops after step 2's first command and reports; the main session tells the maintainer, since claims that would need the run become unverified.

## 2. Steps

### Step 1: the note's index and part A, practice (R1)

- [x] **Who:** researcher
- **Files:** `docs/research/external-crates/README.md` (status line, provenance, a table from part label to file), `a-practice.md`; `docs/research/README.md` (list the folder; `check-docs` fails on a research folder without it)
- **Test first:** no section says how Redox, Theseus, Asterinas, Hermit, Tock and Hubris treat external crates; the check is one row per project with a cited manifest or document at a named commit.
- **Change:** per project: none, a short list or open, how a dependency is admitted or pinned, and what its authors report as the cost; design only, no code (ADR 0001).
- **Verify:** every factual sentence has a citation, a log entry or a *reasoning* label; `typos docs/chunks/018-kernel-external-crates docs/research/external-crates` is clean (docs-4); `cargo xtask check-docs` passes.
- **Commit:** `docs(research): how comparable kernels treat external crates (#109)`

### Step 2: part C, what `cargo deny` can enforce (R1, R4)

- [x] **Who:** researcher
- **Files:** `c-mechanism.md`; `log.md` (one `RESULT` entry per run)
- **Test first:** the questions "does an allowlist of crates work on a virtual root with `xtask`-like members", "do `wrappers` and an `allow` list combine", "can dev-dependencies be excluded from it", "can an entry link to a row (`reason`)", "can the host tools be exempted" have no logged answer; the check is a five-row table, each row a `RESULT` entry or marked unverified. First command: `cargo search`-free reachability check of crates.io; stop and report if it fails.
- **Change:** a scratch workspace with a virtual root, a bare-metal-like member, an `xtask`-like member with its own dependencies, and `deny.toml` variants; if one `deny.toml` cannot scope the list, test the two fallbacks of spec R4 (second `deny.toml` per package set, an `xtask` check over `cargo metadata`) and say which keeps ADR 0010's layout; stop and ask if only moving `xtask` out of the workspace works. Also what `forbid` and `deny` lints cover in a dependency, what `--locked` gives, and what a build script or proc-macro in a dependency runs.
- **Verify:** each "measured here" claim names a log entry with command, output and tool versions (`cargo deny --version`, `rustc -V`) and the repository commit; `grep` of the log finds each cited entry (docs-3); typos and `check-docs`.
- **Commit:** `docs(research): what cargo deny can enforce for dependencies (#109)`

### Step 3: part B, the three named crates (R1, R2, R3)

- [x] **Who:** researcher
- **Files:** `b-candidates.md` (a table with one row per crate and a section per crate); `log.md`
- **Test first:** `limine`, `bitflags` and `spin` have no row with the version examined, licence, `unsafe` count, per-architecture support, MSRV, transitive dependencies, build script and proc-macro, maintenance state and a verdict; the check is the row's empty cells.
- **Change:** pin one version of each from crates.io and read its manifest and source; count `unsafe` blocks and functions with a logged command (`grep` with its pattern stated, plus what the pattern misses); `cargo tree` for the transitive set; check each architecture it is used on (per crate, not by analogy, docs-6, docs-7); for `limine`, compare what it replaces against the Limine protocol text (reference id `limine`, fetched with the reference tooling); for `spin`, the riscv64 atomics question of ADR 0008; what writing the equivalent ourselves involves, labelled *reasoning* (R3); a verdict with the reason.
- **Verify:** every cell cites a manifest, a source file at the pinned version or a log entry; licence compared with `deny.toml`'s allowed list by reading the file; typos and `check-docs`.
- **Commit:** `docs(research): limine, bitflags and spin as dependencies (#109)`

### Step 4: part B, the serial crates (R2, R3)

- [x] **Who:** researcher
- **Files:** `b-candidates.md`; `log.md`
- **Test first:** no row for a 16550 UART crate (riscv64 `virt`, x86_64 COM1 by port I/O) or a PL011 crate (aarch64); the check is the same row shape as step 3, plus the web-search terms and results logged for how the candidates were found.
- **Change:** find the candidates by search (logged), choose by the spec's criteria which to examine (at most two per device, with the reason), then examine as step 3; include the writing-it-ourselves cost (a PL011 or 16550 driver is a few register writes; the note prices it, labelled *reasoning*) and which ADR 0006 named module would hold the `unsafe` either way.
- **Verify:** as step 3.
- **Commit:** `docs(research): serial-port crates against writing the driver (#109)`

### Step 5: part D, the rule (R1, R6)

- [x] **Who:** researcher
- **Files:** `d-rule.md`
- **Test first:** spec §4.3's criteria (1) to (5) have not been applied; the check is a candidate-by-criterion table, one row per candidate of steps 3 and 4.
- **Change:** apply the criteria; propose the admission criteria, the columns of `docs/dependencies.md`, the `deny.toml` shape that step 2 measured (and who applies it), how a dependency's `unsafe` is counted against ADR 0006 and role 2's audit, how build scripts, proc-macros and dev-dependencies are treated, pinning (`Cargo.lock`, `--locked`), how a version bump is reviewed, and that no dependency's types appear in `abi`. State what the rule does not do.
- **Verify:** every criterion's verdict names its evidence in parts A to C; typos and `check-docs`.
- **Commit:** `docs(research): the admission rule and its deny.toml shape (#109)`

### Step 6: part E, fit (R1, R7)

- [x] **Who:** researcher
- **Files:** `e-fit.md`
- **Test first:** no section assesses S1 to S4 and role 2 or lists the sentences of ADRs 0001, 0006 and 0010 and the layout note's G.7 row that change; the check is a row per scenario and a row per sentence, the sentence quoted and found by `grep` (specs-6).
- **Change:** the assessment, and what #111 must do (the `deny.toml` bans with the allowlist shape, `--locked`), and the blocker link to record (R9).
- **Verify:** every quoted sentence is found verbatim by `grep -n` in the cited file; typos and `check-docs`.
- **Commit:** `docs(research): fit against the goals and the layout ADRs (#109)`

### Step 7: `docs/dependencies.md`, ADR 0011 and the annotations (R5 to R8)

- [x] **Who:** main session
- **Files:** `docs/README.md` (one row, added here since check-docs requires it), `docs/dependencies.md` (status line, the columns, one row per crate admitted for M2 or "none"), `docs/adr/0011-external-crate-dependencies.md`, `docs/adr/README.md`, one annotation line each in `docs/adr/0001-licence-and-originality.md`, `0006-test-strategy-and-unsafe-policy.md`, `0010-crate-and-workspace-layout.md`
- **Test first:** `cargo xtask check-docs` before the change lists no ADR 0011; after, it passes with the ADR indexed.
- **Change:** the content of spec §4.4; the ADR links into the note and names `docs/dependencies.md` as the table; the annotations point to ADR 0011 and change nothing else; `Accepted` in this pull request.
- **Verify:** `git diff --numstat main...HEAD -- docs/adr/0001-*.md docs/adr/0006-*.md docs/adr/0010-*.md` shows 1 or 2 added lines each and 0 deleted (a blank separator may accompany it, as in chunk 016); `cargo xtask check-docs`; `git add` first, then grep (specs-8).
- **Commit:** `docs(adr): ADR 0011, external crates in core and guest code (#109)`

### Step 8: edits to existing documents (R8)

- [x] **Who:** main session
- **Files:** `docs/research/crate-layout/g-fit-and-m2.md` (the G.7 dependencies row), `docs/research/crate-layout/b-units.md` (B.3's assumption sentence, a pointer), `docs/research/README.md` (the folder's line, if step 1's is short), `docs/README.md` (list `dependencies.md` if its contents table lists top-level files)
- **Test first:** `git grep -n -i "outside the workspace\|external crate" -- '*.md'` shows the rows still open (docs-5: grep the claim across all tracked text files); after, they say what was settled.
- **Change:** as listed; nothing renamed.
- **Verify:** `cargo xtask check-docs`; relative links resolve.
- **Commit:** `docs(research): record what ADR 0011 settled (#109)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist. `git diff --stat main...HEAD -- xtask/ deny.toml Cargo.toml` prints nothing and `git diff --name-only main...HEAD -- '*.rs'` prints nothing (R10). At close-out the pull request records that #111 is blocked by #109 (R9); adding the link on another issue is outward-facing beyond this chunk's branch, so the maintainer is asked first.

## 4. Lessons

- docs-1: followed; the rule lives in ADR 0011 and the table in `docs/dependencies.md`, other documents link.
- docs-3: followed; web searches and every "measured here" claim are logged, cited by entry.
- docs-4: followed; `typos` over the chunk folder and the note before the full CI.
- docs-5: followed; step 8 greps each changed claim across tracked text files.
- docs-6, docs-7: followed; architecture support is checked per crate at its pinned version, and quotes are grepped verbatim.
- docs-8: followed; the ADR is `Accepted` in this pull request; the `wrappers` combination is marked unverified unless step 2 runs it.
- specs-1: followed; each verify names its paths.
- specs-4: followed; every `RESULT` entry names the commit it ran on and the tool versions.
- specs-6, specs-7: followed; a spec sentence found wrong, or a review fix that changes a stated rule, gets an amendment or a Deviation in the same commit.
- specs-8: followed; step 7's grep runs after `git add`.
- interfaces-6: followed in part; the ADR states the gate rule for architecture-specific dependencies and that no dependency's types appear in `abi`; no shared-image layout is decided here.
- spikes-5, xtask-7: not applicable, because no lint-policy spike and no `xtask` check is written; step 2's scratch runs are measurements, not a spike, and are not committed.

## 5. Deviations

- Spec §4.1 attributed the audit constraint to ADR 0003; it is ADR 0010's. Amended in the spec (review round 1).
- The maintainer's D.11 choices (log, 2026-12-14) go beyond spec §2 and §5: allowlist members listed by name with `allow-workspace = false`, exact-version pins, and crates with `unsafe` only as dependencies of `hw`, `kernel-image`, `guest-rt` and `loader`. They are ADR 0011 decisions 4, 6(e) and 8.
- The allowlist is a second `deny.toml`, not an entry in the root one as spec §2 wording suggests; ADR 0011 decision 4 is the authority. The diff is about 1240 lines against the spec's estimate of about 700.
