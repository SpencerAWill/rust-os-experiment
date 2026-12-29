# 035 plan: mdBook project wiki

- **Status:** Historical: executed in PR #220 (2026-12-24); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Prove the renderer first (step 1), then build the tooling test first (steps 2 and 3), then the book, which `check-docs` already guards (steps 4 to 6), then CI, process text and `//!` summaries. The pins are decided in step 1 from the versions installed on this machine, and live in one `pub(crate) const` pair in a new `xtask/src/book.rs`. The `book` command, `ci_steps` entry and doctor check come from that file. Pages are written by the main session from the ADRs and the code, and each claim is checked against them as it is written (specs-6).

`.claude/skills/` and `.claude/hooks/` are write-denied in the sandbox: if step 8 cannot write `7-close-out.md`, report it and give the maintainer the exact diff to apply with `!`; do not route around it.

## 2. Steps

### Step 1: prove the renderer (R1, R6, R10)

- [x] **Who:** main session (the maintainer ran the install at the plan pause: mdbook 0.5.4, mdbook-mermaid-mmdr 0.1.3; those are the pins). Done in this step: build errors and `--version` were measured at install; the builds (a) to (d) are logged (a broken fence exits 0: spec §4.3 amended); (e) the network-blocked build, the fontconfig note and saving the preprocessor output as fixtures for step 2 remain.
- **Files:** none in the repository; a scratch book in the scratchpad; `log.md`.
- **Test first:** n/a (a measurement). The step fails if any of the five runs below does not behave as stated.
- **Change:** in a scratch book, run `mdbook build` five times and log each result with the commit hash and tool versions (specs-4, specs-10): (a) a valid `flowchart`; (b) a flowchart in C4 style; (c) `C4Context` and `C4Container`; (d) a broken fence (must exit non-zero); (e) (a) again with outbound network blocked, to check the spec §6 claim (if the sandbox cannot block it, log how it was observed instead). Log whether `--version` of both tools prints the version, and the install's build errors (fontconfig). Save the HTML of one drawn page, one blank-fence page and one unknown-keyword page in the scratchpad for step 2's fixtures. (d) exited zero: the spec is amended, so this is no longer a stop.
- **Verify:** the five log lines exist (`cargo xtask log show --tag done --tail 8`).
- **Commit:** `docs(chunk): log the renderer check for the book (#208)`

### Step 2: `book` command, pins and the ci step (R1, R2, R10)

- [x] **Who:** builder
- **Files:** `xtask/src/book.rs` (new), `xtask/src/main.rs`, `xtask/README.md`, `xtask/src/book/fixtures/` (the saved HTML, trimmed).
- **Test first:** in `book.rs`, `installed_version(list: &str, crate_name: &str) -> Option<String>` reads a `.crates.toml` text (lines `"mdbook 0.5.4 (registry+https://github.com/rust-lang/crates.io-index)" = ["mdbook"]`) and `version_matches(list, crate_name, pin) -> bool`: `"mdbook 0.5.1 (...)"` matches pin `0.5.1`; `0.5.10` does not match pin `0.5.1`; `0.5.1` does not match pin `0.5.10`; `"mdbook-mermaid-mmdr 0.1.3 (...)"` is not read as `mdbook`; empty output does not match (fails first: the functions are `todo!()`). In `main.rs`: parse test `["book"]` gives `Command::Book`, and `ci_steps(false)` expects `Command::Book` right after `Command::Doc` (two places: the test near line 1026 and its quick counterpart stays unchanged). Also `check_built_page(source, html) -> Vec<String>` (spec §4.3): an HTML with `mermaid-error` gives a problem; a source with two fences and HTML with one block gives a problem; an 8 by 8 SVG gives a problem; an SVG without `<text` gives a problem; the drawn fixture gives none (fails first: `todo!()`). Fixtures are real output of the pinned preprocessor (specs-10).
- **Change:** `Command::Book`: find the root with `metrics::repository_root` (xtask-1), `require_tool` for `mdbook` only (mmdr has no `--version`; `.crates.toml` covers it), read `$CARGO_HOME/.crates.toml` (default `$HOME/.cargo/.crates.toml`) and check both against the pins with `version_matches` (message: the `cargo install --locked --version` line), run `mdbook build book` from the root, then for each `book/src/*.md` except `SUMMARY.md` read its built `target/book/<name>.html` and apply `check_built_page`, print every problem and exit non-zero on any, else print `target/book/index.html`. Pins `0.5.4` and `0.1.3`. `xtask/README.md`: a `book` row and the `src/` list (docs-9).
- **Verify:** `cargo xtask test`; `cargo xtask book` prints the path once `book/` exists (step 4), so here only `cargo xtask clippy`. Expected: green.
- **Commit:** `feat(xtask): add the book command and its ci step (#208)`

### Step 3: `doctor` reports the tools (R10)

- [x] **Who:** builder
- **Files:** `xtask/src/doctor.rs`, `xtask/README.md` (the `doctor` row).
- **Test first:** a doctor test with a fake runner: missing `mdbook` gives a `Fail` line naming the install command; a wrong version gives `Fail`; the pinned version gives `Ok` (fails first: no such check).
- **Change:** a check `book-tools` that reads `.crates.toml` and uses `book::version_matches`; add it to `checks` and to any test that counts or orders the checks.
- **Verify:** `cargo xtask test`. Expected: green.
- **Commit:** `feat(xtask): doctor checks the book tools (#208)`

### Step 4: `check-docs` rules for the book (R3, R4)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/book.rs` (new), `xtask/src/check_docs.rs` (module, call, `REQUIRED_READMES` gains `book`, its array length), `xtask/README.md` (`check-docs` row).
- **Test first:** tests in `book.rs` as for `summary.rs`, one per failure of R3 (351 words; no `mermaid` fence; a fence starting `notadiagram`, and one starting `flowchart` that passes; page missing from `SUMMARY.md`; `SUMMARY.md` entry without a file; missing `book/README.md` through the README check) and a passing page of exactly 350 words (xtask-6: the word count agrees with the page format of spec §4.2; a link in the description counts, the `Governing documents` list does not). A CRLF copy of a passing page also passes (xtask-2).
- **Change:** as spec §4.4, the page format of §4.2.
- **Verify:** `cargo xtask test`, `cargo xtask check-docs` (still 0 problems: no `book/` yet, so no checks fire; the README check fails until step 5, so run it after step 5). Expected: tests green.
- **Commit:** `feat(xtask): check-docs checks the book's pages (#208)`

### Step 5: book skeleton and the system page (R5, R6)

- [x] **Who:** main session
- **Files:** `book/book.toml`, `book/README.md` (what the book is, tool pins, the page format of spec §4.2, the renderer choice and the rejected alternative), `book/src/SUMMARY.md`, `book/src/index.md`; `book/src/` is listed in `docs/README.md`'s table.
- **Test first:** `cargo xtask check-docs` fails on `book/` without a README; `cargo xtask book` fails before `book.toml` exists.
- **Change:** `index.md`: C4 context and container diagrams (form chosen in step 1), the core, guests, the three targets, the workspace crates of ADR 0010. Claims checked against ADRs 0003, 0004, 0007, 0010 and `crates/README.md`.
- **Verify:** `cargo xtask book` exits 0 and `target/book/index.html` exists; `cargo xtask check-docs` 0 problems.
- **Commit:** `docs(book): add the book and the system page (#208)`

### Step 6: boot and memory pages (R5)

- [x] **Who:** main session
- **Files:** `book/src/boot.md`, `book/src/memory.md`, `book/src/SUMMARY.md`.
- **Test first:** `check-docs` fails on a page missing from `SUMMARY.md` (add the page first, the entry after).
- **Change:** boot: firmware to core entry per architecture (ADR 0005, `crates/kernel-image`); memory: frame allocator, page tables, user mappings (chunks 033 and the earlier memory chunk, found with `git log`; ADRs 0006, 0007).
- **Verify:** `cargo xtask book`; `cargo xtask check-docs`.
- **Commit:** `docs(book): add the boot and memory pages (#208)`

### Step 7: privilege and exokernel-interface pages (R5)

- [x] **Who:** main session
- **Files:** `book/src/privilege.md`, `book/src/exokernel-interface.md`, `book/src/SUMMARY.md`.
- **Test first:** as step 6.
- **Change:** privilege: where the core and guests run per architecture (ADR 0004); interface: capability table, system-call entry, error words (ADRs 0007, 0009, 0012, `crates/abi`, `kernel::cap`).
- **Verify:** `cargo xtask book`; `cargo xtask check-docs`.
- **Commit:** `docs(book): add the privilege and exokernel interface pages (#208)`

### Step 8: the `book` CI job (R2)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`.
- **Test first:** `cargo xtask check-workflows` before the edit passes; after, it must still pass (the pins, permissions and `persist-credentials: false` rules are the checks that can fail).
- **Change:** a `book` job as spec §4.5: same actions and hashes as `doc`, `cargo install --locked --version <pin>` for both tools with `CARGO_NET_RETRY` and a `timeout-minutes` on the step (ci-2), `libfontconfig1-dev` only if step 1 showed it is needed, `cargo xtask book`. No change to `infra/github/index.ts`.
- **Verify:** `cargo xtask check-workflows`; the job's result is read from the pull request.
- **Commit:** `ci: add the book job (#208)`

### Step 9: process text and history notices (R7, R8)

- [x] **Who:** main session (all but `7-close-out.md`: the sandbox denies writes under `.claude/skills/`; the maintainer applies that edit, see the log)
- **Files:** `docs/workflow.md` (the rule, once), `.claude/skills/chunk/stages/7-close-out.md` step 2, `.github/PULL_REQUEST_TEMPLATE.md` (Walkthrough), `docs/chunks/README.md`, `docs/research/README.md`, `docs/README.md` (a `book/` row and the notice), root `README.md` (link).
- **Test first:** `cargo xtask check-docs` before and after; the root README link and each notice are grepped after staging (specs-8).
- **Change:** as spec §4.6. The stage 7 edit changes a skill, so its trial is replayed at stage 5 (`cargo xtask trials`).
- **Verify:** `cargo xtask check-docs` 0 problems; `grep -rn "book/" README.md docs/README.md docs/workflow.md .github/PULL_REQUEST_TEMPLATE.md .claude/skills/chunk/stages/7-close-out.md`.
- **Commit:** `docs: add the book to the workflow and mark old folders as history (#208)`

### Step 10: `//!` summaries (R9)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/mod.rs`, `crates/kernel/src/cap/mod.rs`, `crates/kernel/src/trap.rs`, `crates/abi/src/lib.rs`, `crates/hw/src/lib.rs`.
- **Test first:** `grep -c "book" <each file>` is 0 before the change.
- **Change:** at most five lines each: role, invariant, the book page by name in text (no doc link). Comments only; no code.
- **Verify:** `cargo xtask doc` and `cargo xtask check-unsafe` pass; the grep is now 1 or more in each file.
- **Commit:** `docs(crates): summarise each subsystem module and name its book page (#208)`

### Step 11: evidence for R1 (R1)

- [x] **Who:** main session
- **Files:** `log.md`.
- **Test first:** n/a (evidence).
- **Change:** on the final tree, run `cargo xtask book` once with an unclosed-bracket (blank) fence added to one page and once with a `notadiagram` fence (the second is stopped by `cargo xtask check-docs`, the first by `cargo xtask book`); log both non-zero exits and their messages, revert the page (`git checkout`), and run `cargo xtask book` again to log the exit 0 (specs-10, specs-11, specs-4: with the commit hash).
- **Verify:** three log lines; `git status` clean of `book/`.
- **Commit:** `docs(chunk): log the broken-diagram run (#208)`

### Step 12: page shape and 800-word cap in `check-docs` (R3, R11)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/book.rs`, `xtask/README.md` (the `check-docs` row), `book/README.md` (the page format, once).
- **Test first:** tests for R11: a page missing `## Terms` fails; headings out of order fail; `Governing documents` not last fails; a page with the six headings in order passes; exactly 800 words pass and 801 fail (xtask-6). They fail first (350 cap, no heading rule).
- **Change:** `MAX_WORDS = 800`; the heading rule of spec §4.2 and §4.4 (`## What this is`, `## The idea`, `## How it works`, `## Terms`, `## Where it is in the code`, `## Governing documents`, in that order, each once, after the title and status line); the message names the missing or misplaced heading. `book/README.md` states the shape once. The existing pages fail the new rule until steps 14 to 16, so this step's commit leaves `check-docs` red on the pages: land it with step 13's theme and run `check-docs` only after step 16.
- **Verify:** `cargo xtask test` green.
- **Commit:** `feat(xtask): check-docs checks the book page shape (#208)`

### Step 13: theme stylesheet (R11)

- [x] **Who:** main session
- **Files:** `book/theme/book.css` (new), `book/book.toml` (`additional-css`), `book/README.md` (one line).
- **Test first:** `cargo xtask book` before: no stylesheet in `target/book/`; after: present and referenced from each page.
- **Change:** CSS only, via `additional-css`, not a replaced theme file (overriding a whole theme file stops it receiving upstream fixes): content width, line height, headings, tables, code, and the diagram block scaled to the column. Judged on the built pages (look at them).
- **Verify:** `cargo xtask book` exits 0.
- **Commit:** `docs(book): add a theme stylesheet (#208)`

### Steps 14 to 16: rewrite the pages (R5, R6, R11)

Style, from reading other Rust books (structure only; nothing copied): define a term where it first appears, with its reason; walk a stage at a time (the compiler guide's overview does this); end with a map from each stage to the code (its "References" idea); an explicit big-picture paragraph before the layout (its source-layout page). Avoid placeholder links, and avoid dated status notes inside the text (the status line carries the date).

- [x] **Step 14, who: main session.** `index.md` (title, what the system is, the idea of exokernel and guests, the C4 context and container pair redrawn with the real actors and the system-call path, a walk of one guest request, terms, crates and where they are), `SUMMARY.md` if needed. Commit `docs(book): rewrite the system page (#208)`.
- [x] **Step 15, who: main session.** `boot.md`, `privilege.md`: what happens from firmware to `kmain` per architecture as a numbered walk, a diagram with labelled edges and the privilege levels side by side, terms (EL1, S-mode, ring 0, hart, Limine). Commit `docs(book): rewrite the boot and privilege pages (#208)`.
- [x] **Step 16, who: main session.** `memory.md`, `exokernel-interface.md`: the frame allocator and page tables as a story (what is asked, what is checked, what is refused), the capability table and the system-call path as a sequence diagram, terms (frame, CR3, capability, error word). Commit `docs(book): rewrite the memory and interface pages (#208)`.
- **Test first (each):** `cargo xtask check-docs` fails on the old page (heading rule), passes on the new one.
- **Verify (each):** `cargo xtask check-docs` and `cargo xtask book` exit 0; claims checked against the ADRs and the code as written (specs-6); the built page is looked at.

### Step 17: look at the built book (R11)

- [x] **Who:** main session
- **Files:** `log.md`.
- **Change:** render the built pages to images where the sandbox allows, or read the HTML and SVG sizes if not, and log what was seen and what was fixed. If the pages cannot be viewed here, say so and ask the maintainer to open `target/book/index.html`.
- **Commit:** `docs(chunk): log the book look check (#208)`

### Step 18: relax the page rules to the amended spec (R3, R11)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/book.rs`, `xtask/README.md` (the `check-docs` row), `book/README.md` only if it disagrees (it was written to the amended rules by the book's author: check it states the 1000-word cap, the optional headings and the diagram policy once).
- **Test first:** `MAX_WORDS` 1000 (exactly 1000 pass, 1001 fail); a page without a `mermaid` fence passes; a page without `## Terms` and without `## Where it is in the code` passes; a page with them in the wrong order fails; a page missing `## What this is`, `## The idea`, `## How it works` or `## Governing documents` fails and names it; `stateDiagram-v2` is no longer a known keyword. They fail first.
- **Change:** as spec §4.2 and §4.4.
- **Verify:** `cargo xtask test`; `cargo xtask check-docs` 0 problems on the eight pages.
- **Commit:** `feat(xtask): check-docs allows optional headings and a 1000-word cap (#208)`

## 3. Final verification

`cargo xtask ci`, and the spec's Done-when list with the evidence in §8. The R2 job result is read from the pull request once CI has run.

## 4. Lessons

- ci-2: followed (step 8: step timeout and `CARGO_NET_RETRY`).
- docs-2: followed (the page format is in `book/README.md` only; the PR template and stage 7 link to it).
- docs-9: followed (steps 2, 3, 4 update the `xtask/README.md` rows).
- specs-6: followed (pages are checked against ADRs and code as written; step 1 measures the renderer).
- specs-10: followed (steps 1 and 11 capture real output).
- specs-11: followed (steps 1 and 11 are their own steps).
- tooling-18: followed (the maintainer runs the install with `!`).
- tooling-20: followed (step 9 edits stage 7 step 2, which names the page update).
- xtask-1: followed (step 2 finds the root with `repository_root`).
- xtask-2: followed (step 4's CRLF test).
- xtask-6: followed (steps 2 and 4: the prefix case and the 350-word boundary).

## 5. Deviations

- Step 2 and 3: `cargo install --list` exits 101 in the sandbox (it opens `.crates.toml` for writing), so the version source became `.crates.toml` read directly (spec §4.3 and R10 amended, approved by the maintainer). Steps 2 and 3 were built first with `cargo install --list` and fixed in one `fix:` commit.
- Step 5: the first real C4 build failed `check_built_page` (C4 SVGs have `width="100%"` and a `viewbox`, not numeric sizes); fixed test first with a fixture of the real output (a `fix(xtask)` commit).
- Step 14 to 16: the edge-label and subgraph diagrams they built were replaced when the author's rewrite adopted the no-edge-labels, no-subgraphs policy (spec §4.2, amended).
- Pages: the maintainer found the first pages poor, and an independent author agent rewrote the book as eight pages (commit `0a34037`). The first five-page rewrite is inside the wrongly grouped commit `55c1ca2`, which was not rewritten.
- Page cap: 800 words became 1000 words, and the optional headings and the optional diagram came in with step 18 (spec §4.2, amended and approved).
- Step 5 fixture: `error.html` was hand-made and unlike real output; review-code found it, and it is now wrapped as the preprocessor does.
- Links: relative links to files outside `book/src/` break in the built book, so the pages use absolute GitHub blob URLs (`book/README.md`, "Links"). `check-docs` does not check them.
