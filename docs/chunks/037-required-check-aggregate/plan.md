# 037 plan: One required check that aggregates ci.yml

- **Status:** Historical: executed in PR #223 (2026-12-24); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Four steps, ordered so each one's check can pass when it lands: the job first (the rule would fail on a `ci.yml` without it), then the rule that reads it, then the Pulumi change and docs, then the live checks, which need `ci-pass` on a pushed pull request. `ci.yml` runs only on a pull request to `main` or a push to `main`, so step 4 opens the chunk's own pull request as a draft (stage 7 later fills in and updates it; no other pull request or branch is made).

The rule lives in a new function `aggregate_findings(file: &str, text: &str) -> Vec<Finding>` in `xtask/src/check_workflows.rs`, called from `run_in` for each file, and returns nothing unless the file name is `AGGREGATE_FILE`. It reuses `strip_comment`, `indent` and `unquote`. A job id is a depth-2 key under `jobs:` (as `scan_workflow` reads it); `ci-pass`'s keys are the lines at depth 4 inside its block.

## 2. Steps

### Step 1: the `ci-pass` job (R1, R2, R6)

- [x] **Who:** main session (configuration).
- **Files:** `.github/workflows/ci.yml`.
- **Test first:** none is possible on the job's behaviour before it has run on GitHub; step 4 is its test. The check that fails before: `grep -c '^  ci-pass:' .github/workflows/ci.yml` prints 0.
- **Change:** append the job of §4.1 at the end of `jobs:` with the `needs` list of the eleven other jobs (`boot` once), after a one-line comment saying why `if: always()` is there.
- **Verify:** `cargo xtask check-workflows` prints `ok`; the grep prints 1; `git diff main...HEAD -- .github` shows only that addition (R6).
- **Commit:** `ci: add the ci-pass aggregate job (#202)`

### Step 2: the `needs` rule (R3)

- [x] **Who:** builder, with xtask-1, xtask-2, xtask-6, specs-3, docs-9.
- **Files:** `xtask/src/check_workflows.rs`, `xtask/README.md` (the `check-workflows` row, in the same commit: docs-9).
- **Test first:** in the existing `tests` module add the tests below and a stub `aggregate_findings` returning `Vec::new()`, so each test fails by assertion, not by compile error. One test per row of §4.2 (specs-3): (1) no `ci-pass` job; (2) no `if: always()`; (3) a job missing from `needs`, and `needs` absent (that finding plus the unreadable-`needs` one); (4) a `needs` name that is no job; (5) `name:` on `ci-pass`. Also: the passing shape reports nothing; `needs` as flow list, block list and scalar each pass (xtask-6: the scalar and block fixtures are where a naive split on commas finds nothing); a multi-line flow list reports an unreadable `needs`; `if: "always()"`, `if: ${{ always() }}` and a step-level `- if: always()` with no job-level one each report case 2 (a naive `contains("always()")` passes them, which is the mutation to try); a CRLF copy of the passing shape reports nothing (xtask-2); a file named other than `ci.yml` with no `ci-pass` reports nothing; a job id with a trailing comment or quotes is read. The existing `run_finds_the_workflows_from_the_test_directory` stays as the test against the real `ci.yml` (xtask-1: no change to how `run` finds the root).
- **Change:** implement the function per §4.2, call it from `run_in` for each file with the same `shown` name used for findings, extend the module's doc comment with rule 6 (the numbering of its list continues) and the README row.
- **Verify:** `cargo xtask test` passes; `cargo xtask check-workflows` prints `ok`. The builder reports the mutation runs: replacing the job-level check with a whole-file `contains("always()")` makes the three case-2 tests fail. `cargo xtask clippy` is clean.
- **Commit:** `feat(xtask): check-workflows requires ci-pass to need every ci.yml job (#202)`

### Step 3: required checks and docs (R4, R5)

- [x] **Who:** main session (configuration and documentation).
- **Files:** `infra/github/index.ts`, `infra/github/README.md`, `docs/maintainers.md`, `CONTRIBUTING.md`.
- **Test first:** the §8 grep for R5 prints the stale lines now: `grep -rnE 'boot \(riscv64\)|each architecture one required check|every `ci.yml` job|the job names in' CONTRIBUTING.md docs/maintainers.md infra/github/README.md xtask/README.md`.
- **Change:** `requiredChecks = ["ci-pass", "commits"]` with its comment rewritten (§4.3); the four edits of §4.4 (the "Required checks" note; the ruleset sentence; the **Workflows** and **Boot** bullets of "What CI enforces" and one bullet for the two required checks, with the rule-case list kept to one line and a link to `check_workflows.rs`). No `pulumi up`.
- **Verify:** the grep prints nothing; `cargo xtask check-docs` passes; `cd infra/github && npx tsc --noEmit` passes if its dependencies are installed (if not, say so in the log). The maintainer's `pulumi preview` from the branch is requested at the review pause, not here.
- **Commit:** `ci: require ci-pass and commits instead of each ci.yml job (#202)`

### Step 4: the live checks (R2)

- [x] **Who:** main session (git and `gh` work; no product code).
- **Files:** temporary only; each temporary commit is reverted before the step ends.
- **Test first:** this is the test of R2. Expected before: no `ci-pass` result on GitHub.
- **Change:** push the branch and open the chunk's pull request as a draft (`gh pr create --draft`, title `ci: one required check that aggregates ci.yml (#202)`, the template body with a short placeholder; stage 7 completes it). Wait for the checks on the head (`gh pr checks <n> --watch` as a background command), record `ci-pass` green on it. Then (a) commit a `fmt` job step `run: exit 1` (`test: make fmt fail to see ci-pass red (#202)`), push, wait: `ci-pass` MUST be red while `fmt` is red; record the run URL and head. Revert it with a commit `test: revert the failing fmt step (#202)` (`revert` is not an allowed type). (b) push any trivial commit (the revert of (a) is one), and while its jobs are running cancel the run: `gh run cancel <id>`; record `ci-pass`'s end state (`failure` or `cancelled`) and that it is not successful. Push a new commit if needed to get a fresh run, since a cancelled run is not re-run in place. End on a head whose `ci-pass` is green.
- **Verify:** `gh pr checks <n>` on the final head shows `ci-pass` and every other check green; `log.md` has one `done` line per case with the run URL, head SHA and the end state seen (specs-4). Any difference from §4.1's expectation is a spec amendment, not a plan edit.
- **Commit:** the temporary commits and their reverts as above; the log in `docs: log the ci-pass live checks (#202)`.

## 3. Final verification

`cargo xtask ci`, then the checklist of §9: items 1 and 2 from step 4's log lines, item 3 from step 2, item 4 and the docs from step 3, item 5 (post-merge) left to the maintainer as §8 says.

## 4. Lessons

- xtask-1: followed (`run_in` and `repository_root` unchanged; the real-tree test stays).
- xtask-2: followed (a CRLF fixture test in step 2; `str::lines` strips a trailing `\r`, and the test proves the rule relies on nothing else).
- xtask-6: followed (fixtures where a naive `contains` or comma split disagrees with the intended parse; the mutation is run in step 2).
- specs-1: followed (the R5 grep names its files and strings in §8).
- specs-3: followed (one test per case of §4.2).
- specs-6: followed in the grill (the cold read checked the spec's statements against the files).
- specs-11: followed (the live checks are their own step, 4).
- docs-9: followed (the `check-workflows` README row is in step 2's commit).

## 5. Deviations

None. Review added tests for both depth guards of the reader and made a `needs` block list read at one indent only; both stay inside spec §4.2.
