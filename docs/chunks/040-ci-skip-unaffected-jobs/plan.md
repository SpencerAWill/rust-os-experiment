# 040 plan: ci: skip jobs a change cannot affect

- **Status:** Historical: executed in PR #238 (2026-12-25); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Pure rule first, then the command, then the workflow, so each step can be tested before the next depends on it. The Markdown reads move out of `test` before the gate lands, so no commit has `test` skippable while it still reads docs. Fixtures live in `xtask/fixtures/` as non-Markdown files (`log-template.txt`, `summary-template.txt`), copied from the real templates when made. The `check-docs` rules go in a new `xtask/src/check_docs/templates.rs`, called from `check_docs::run`; each reports problems the way its neighbours do (read `check_docs.rs` for the convention). If `check-docs` demands a README for `xtask/fixtures/`, add one line to the list it keeps.

## 2. Steps

### Step 1: the docs-only rule (R1, R4)

- [x] **Who:** builder
- **Files:** `xtask/src/changed.rs` (new, `mod changed;` in `main.rs`)
- **Test first:** `is_docs_only(paths: &[&str]) -> bool` with `todo!()`; tests of spec §8 R1: every member, every boundary non-member (`docs/adr/x.md`, `docs/x.png`, `crates/README.md`, `.claude/settings.json`, `.claude/hooks/x.sh`, `Cargo.toml`, `xtask/src/x.rs`, `docs.md`), empty list, one code file among docs, `.MD`; and the R4 test that iterates the three `const` lists (`ALLOWED_PREFIXES`, `EXCLUDED_PREFIX`, `ROOT_FILES`) and asserts a member and a boundary non-member for each entry. Expect failures from `todo!()`; mutate one prefix after to see the R4 test fail.
- **Change:** implement with `check_docs::is_markdown`; whole-directory prefix match (`docs/` includes the slash).
- **Verify:** `cargo xtask test -- changed` passes.
- **Commit:** `feat(xtask): add the docs-only path rule (#203)`

### Step 2: `cargo xtask changed` (R2, R3)

- [x] **Who:** builder
- **Files:** `xtask/src/changed.rs`, `xtask/src/main.rs` (variant `Changed(changed::Args)`, parse `--base <rev>` as `check-commits` parses its flags, dispatch)
- **Test first:** git tests in `$TMPDIR` repositories (xtask-11 env clearing, xtask-12, `metrics::git_command`) for each case in spec §8 R1/R2 (modified doc, deleted `.rs`, deleted doc, `git mv a.rs docs/a.md`, `git mv docs/a.md a.rs`, mixed, `notes[1] x.md`); R3 tests: unknown base, `-x`, empty, control character, neither `origin/main` nor `main`, each asserting no `docs-only` on stdout. Parse tests in `main.rs`. All fail before the change.
- **Change:** `run(args)` prints `docs-only` or `full`; changes list from `git diff --no-renames --name-only -z <base>...HEAD`, split on NUL, UTF-8 checked; empty list prints `full`; default base as `check_commits` chooses it (reuse its function if it has one, else share it).
- **Verify:** `cargo xtask test -- changed` passes; `cargo xtask changed --base HEAD` prints `full`; on this branch `cargo xtask changed --base origin/main` prints `full`.
- **Commit:** `feat(xtask): add the changed command (#203)`

### Step 3: take the Markdown reads out of `test` (R8)

- [x] **Who:** builder
- **Files:** `xtask/fixtures/log-template.txt`, `xtask/fixtures/summary-template.txt` (new, copies), `xtask/src/log.rs` (`template()` reads the fixture; delete `show_reads_every_real_log`), `xtask/src/check_docs/summary.rs` (`include_str!` of the fixture)
- **Test first:** none new; this removes reads. Before the change, `grep -rn 'docs/chunks' xtask/src` shows the three reads; after, none outside strings.
- **Change:** as above. Keep the `show` assertion for the logs for step 4.
- **Verify:** `cargo xtask test` passes; a copy of the tree with the docs-only files deleted passes `cargo xtask test` and `cargo xtask test --release --include-ignored` (done in step 7 for the final tree).
- **Commit:** `test(xtask): read fixtures instead of docs in tests (#203)`

### Step 4: the `check-docs` rules (R9)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/templates.rs` (new), `xtask/src/check_docs.rs` (call it from `run`), `xtask/src/log.rs` (visibility only if needed)
- **Test first:** unit tests per spec §4.4.1 and §8 R9: a template without a metrics key; one whose integer key is not an integer; one with no `- **Status:**` line; one with no tokens block; a log with a dated entry but empty `show`; a template summary without its `mermaid` fence; each fails by name. Then CRLF copies of each (xtask-2). Mutation check (xtask-6): change the real template locally, see `check-docs` name the failed operation, restore.
- **Change:** the three rules on the real files; reports per file and per operation.
- **Verify:** `cargo xtask check-docs` prints `0 problems` on the real tree; `cargo xtask test -- check_docs` passes.
- **Commit:** `feat(xtask): check the log and summary templates in check-docs (#203)`

### Step 5: the workflow (R5, R6, R7)

- [x] **Who:** main session (configuration)
- **Files:** `.github/workflows/ci.yml`
- **Test first:** `cargo xtask check-workflows` fails once `changes` exists in `ci.yml` and not in `ci-pass`'s `needs` (add the job first, run it, see the aggregate rule fail, then add to `needs`).
- **Change:** spec §4.3 exactly: `changes` job, pinned checkout hash as the other jobs use, `env: BASE`, `if:` and `needs: changes` on the six jobs, `changes` in `ci-pass` `needs`.
- **Verify:** `cargo xtask check-workflows` passes; `cargo xtask ci --quick` passes.
- **Commit:** `ci: skip jobs a docs-only change cannot affect (#203)`

### Step 6: documentation (R10)

- [x] **Who:** main session
- **Files:** `docs/workflow.md` (condition 2), `CONTRIBUTING.md` (CI tiers, `check-docs` line), `xtask/README.md` (`changed` row, `check-docs` row)
- **Test first:** `cargo xtask check-docs` before and after; the README row for the new command is required by docs-9.
- **Change:** spec §4.5.
- **Verify:** `cargo xtask check-docs` prints `0 problems`; `cargo xtask typos` clean.
- **Commit:** `docs: describe the docs-only CI skip (#203)`

### Step 7: tree-without-docs run and measurements (R8, performance)

- [x] **Who:** main session
- **Files:** none (log lines)
- **Change:** copy the tree to `$TMPDIR` (no `target/`, no `.git` dependence beyond what tests need; copy `.git` too), delete every file `cargo xtask changed`'s set defines, run `cargo xtask test` and `cargo xtask test --release --include-ignored` there under a memory-capped wrapper per the long-jobs rule (tell the user first); log the result and the mutation checks of step 4.
- **Verify:** both runs pass.
- **Commit:** none (log only).

## 3. Final verification

`cargo xtask ci`, then the Done-when checklist of the spec. The `changes` job's run time and a docs-only pull request's wall time are recorded after the merge by the follow-up chore.

## 4. Lessons

- ci-3: followed (`BASE` through `env:`).
- xtask-1, xtask-11: followed (`metrics::repository_root`, `metrics::git_command`).
- xtask-2: followed (CRLF copies in step 4).
- xtask-6: followed (R4 iterates its lists; mutation checks in step 4).
- xtask-12: followed (git tests in `$TMPDIR`).
- xtask-17: followed (`-z` output, a `notes[1] x.md` test).
- xtask-22, xtask-23: followed by not adding a YAML scanner.
- docs-9: followed (README rows in step 6).
- specs-1, specs-6, specs-11: followed; no live run is planned, so specs-11 has nothing to plan.

## 5. Deviations

- Step 2: the builder wrote its tests with the code, not first; a mutation (`...` to `..`) was shown to fail the merge-base test. `xtask/src/check_commits.rs` was also changed (`default_base` shared with `changed`).
- Step 4: the "no tokens block" test removes the toml fence under Metrics, since `replace_tokens` adds a table when none exists; a missing template file is skipped, not reported. `metrics::metrics_block` and `summary::check_text` became `pub(crate)`/`pub(super)`.
- Step 2: the git call also has `--end-of-options` and a trailing `--` (hardening R2 does not list). Review round 1 added to `ci.yml` a guard that forces `docs_only=false` when the diff touches `xtask/` or `.github/`, and made the checkout, `rustup` and cache steps of `changes` run only on `pull_request`; both were amended into the spec (§4.3, §6, R5) in 7fff193 and the commit after it.
