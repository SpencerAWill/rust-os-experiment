# 039 plan: Nightly drift check and long-running checks

- **Status:** Accepted (2026-12-24). Plan statuses: `Draft (date)`, `Accepted (date)`, `Historical: executed in PR #n (date); the spec and the code are authoritative`.
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.md](log.md).

## 1. Approach

Code first (`--repeat`, the allowlist entry), then the workflow, then the live runs that need the workflow on a pushed branch, then the documents, then the removal of the temporary `push` trigger. The workflow's setup steps copy `ci.yml`'s `boot` job. Choices left to implementation: the Kani version (the newest that installs on the runner and is not older than 0.68.0); the commit hashes of any action `ci.yml` does not already pin (`actions/upload-artifact`), read from the action's own release with `gh api`, never from memory; the `fetch-depth` for `check-commits` if the default range fails on a `main` checkout.

## 2. Steps

### Step 1: `run --repeat N` (R5, R6)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs` (`parse_flags`, a `repeat` function; split `run` into build-once and boot-once so the build is not repeated), `xtask/src/main.rs` (the `Command::Run` variant, the usage string, parse tests), `xtask/README.md` (the `run` row), and a grep of `book/src/` and `crates/kernel-image/README.md` for the sibling flags (`--paging`, `--entry`), editing each that lists them ([docs-9, docs-10](../../lessons/docs.md)).
- **Test first:** parse tests: `--repeat 20` accepted; `0`, `101`, `x`, a missing value and `--repeat` twice rejected; `--repeat` with each of `--panic`, `--fault`, `--paging`, `--entry` rejected. A test of a pure function `repeat_boots(n, boot: impl FnMut(u32) -> Result<(), String>, keep_log: ...)`: with a closure that fails on boots 2 and 5 of 6, all six run, the result lists 4 passed, the summary line is `repeat riscv64: 4/6 boots passed`, and the failed boots' logs are copied to `<arch>-fail-2.log` and `-5.log` (a temp directory), and stale `<arch>-fail-*.log` are removed first. Run before the change: they fail to compile (nothing exists), which is the expected red.
- **Change:** as spec §4.2. The per-boot judgment is the existing `verdict` path for Normal mode, unchanged ([xtask-14, xtask-15](../../lessons/xtask.md)). The pass count line is printed last, also when boots failed; the exit status is nonzero then.
- **Verify:** `cargo xtask test` passes; `cargo xtask run --arch riscv64 --repeat 3` locally prints `repeat riscv64: 3/3 boots passed` last (output in `log.md`, with the commit).
- **Commit:** `feat(xtask): run --repeat N boots the image N times (#201)`

### Step 2: the allowlist entry (R2)

- [x] **Who:** builder
- **Files:** `xtask/src/check_workflows.rs` (`WRITE_ALLOWLIST`, its tests).
- **Test first:** `scan_workflow("nightly.yml", <text>, WRITE_ALLOWLIST)` with a job `report` granting `issues: write` has no finding, while the same text with the grant on a job `drift`, and the grant `contents: write` on `report`, each have one. Fails before the entry exists.
- **Change:** add `("nightly.yml", "report", "issues")` with a comment: opens, updates and closes the nightly's tracking issue.
- **Verify:** `cargo xtask test`; `cargo xtask check-workflows` still passes.
- **Commit:** `ci(xtask): allow the nightly's report job to write issues (#201)`

### Step 3: `nightly.yml` (R1, R3, R4, R7, R8, R9, R10)

- [x] **Who:** builder
- **Files:** `.github/workflows/nightly.yml` (new). `ci.yml` is not edited.
- **Test first:** `test -f .github/workflows/nightly.yml` fails; then `cargo xtask check-workflows` must pass with the file and `git diff main...HEAD -- .github/workflows/ci.yml` must print nothing.
- **Change:** spec §4.1: jobs `gate`, `drift`, `boot-repeat` (matrix; `Swatinem/rust-cache` with `key: ${{ matrix.arch }}`, [ci-1](../../lessons/ci.md)), `kani`, `report`; the temporary `push` trigger on the two branches, with a comment saying the last commit removes it; `timeout-minutes` on every job and on the apt and install steps ([ci-2](../../lessons/ci.md)); the run id, SHA and ref name only through `env:` ([ci-3](../../lessons/ci.md)); artifact upload of `target/run/` with `retention-days: 14`, `if: always()`; the per-architecture summary line appended to `$GITHUB_STEP_SUMMARY`. Comments say why, as `ci.yml`'s do.
- **Verify:** `cargo xtask check-workflows` and `cargo xtask ci --quick` pass; `git diff main...HEAD -- .github/workflows/ci.yml` prints nothing.
- **Commit:** `ci: add the nightly workflow (#201)`

### Step 4: live runs (R3, R4, R7, R8, R9)

- [x] **Who:** main session
- **Files:** `log.md` (run URLs and what each showed); fixes found go back to the builder as their own `fix:` commits to `nightly.yml`.
- **Test first:** n/a, because this step is the evidence. Expected first result: the push of the chunk branch starts the run and it may fail (Kani install, `check-commits` range, action hashes); each failure is fixed and pushed again.
- **Change:** (1) `git push origin chunk/201-nightly-drift-check`, alone in its call; read the run with `gh run list` and `gh run view` (plain form): all jobs ran (R3, R4 non-scheduled case), the summary lists `passed/20` for each architecture (R7), the artifacts exist with 14 days of retention (R9). (2) Create `scratch/201-forced-failure` from the chunk branch, break the expected banner of `boot-repeat`, push it (the maintainer approved this branch and the test issue in the grill): the run fails and opens "Nightly run failing on scratch/201-forced-failure". Push a commit that restores the banner: the run is green and closes the issue (R8). Delete the branch on origin afterwards (`git push origin --delete scratch/201-forced-failure`, alone in its call). Each step's evidence goes in `log.md` with the run URL and the commit it ran on ([specs-4](../../lessons/specs.md)).
- **Verify:** the four observations above, each with a URL in `log.md`; `gh issue list --state open --search "Nightly run failing"` shows none open at the end.
- **Commit:** `docs: log the nightly's live runs (#201)` (the log only, plus any fix commits)

### Step 5: documents (R11, R12)

- [x] **Who:** main session
- **Files:** `CONTRIBUTING.md` ("What CI enforces": the "CI tiers" section of spec §4.3, with a table of every `ci.yml` job and its tier); `docs/maintainers.md` (the nightly: what runs, not required, the per-ref tracking issue, the 60-day re-enable, the first scheduled runs to watch for the skip case and $0 billing); `CHANGELOG.md` if it lists CI changes.
- **Test first:** a loop over the job ids of `ci.yml` (`grep -E '^  [a-z-]+:$' .github/workflows/ci.yml`) and a grep of each in the tier table: fails for every id before the section exists ([specs-1](../../lessons/specs.md): both name their file).
- **Change:** write the section and the maintainers text; link, do not copy.
- **Verify:** the grep loop prints no missing id; `cargo xtask check-docs` and `cargo xtask typos` pass.
- **Commit:** `docs: describe the CI tiers and the nightly (#201)`

### Step 6: remove the temporary trigger (R13)

- [x] **Who:** main session
- **Files:** `.github/workflows/nightly.yml`.
- **Test first:** `grep -n 'push' .github/workflows/nightly.yml` prints the trigger lines (red); after the change it prints nothing, so the file has no other use of the word either (rephrase a comment if needed) ([specs-8](../../lessons/specs.md): run after staging, on this file by name).
- **Change:** delete the `push` trigger and its comment. No push of this commit is needed to be watched: the live runs were step 4.
- **Verify:** the grep prints nothing; `cargo xtask check-workflows` passes.
- **Commit:** `ci: remove the nightly's temporary push trigger (#201)`

### Step 7: second forced failure, the boot alone (R8, R14, R15)

- [x] **Who:** main session
- **Files:** `.github/workflows/nightly.yml` (the `push` trigger again, on the chunk branch and `scratch/201-forced-failure` only; removed in step 8); `log.md`.
- **Test first:** n/a, because this step is the evidence. Expected: the run fails on `boot-repeat` while `drift` is green.
- **Change:** (1) Add the temporary `push` trigger back and push the chunk branch; the run is green, `drift` included (R14's no-false-failure). (2) Recreate `scratch/201-forced-failure` from it, break the boot for one architecture in the workflow only, so the unit tests still pass (for example delete the OVMF link step on x86_64, so every x86_64 boot fails), push: `boot-repeat` fails, `drift` passes, and "Nightly run failing on scratch/201-forced-failure" is opened by the workflow's app (R15). (3) Push a second failing commit: the run fails and the workflow adds a comment to the same issue, opening no duplicate (R15). (4) Push the restore: green, and the issue closes. (5) Delete the branch on origin. Evidence for each, with run URLs and commits, in `log.md` ([specs-4](../../lessons/specs.md)).
- **Verify:** the three observations; `gh issue list --state open --search "Nightly run failing"` shows none open at the end.
- **Commit:** `ci: add the nightly's temporary push trigger again (#201)` before the first push, then `docs: log the second forced-failure run (#201)` (log plus any fix commits)

### Step 8: remove the temporary trigger again (R13)

- [x] **Who:** main session
- **Files:** `.github/workflows/nightly.yml`.
- **Test first:** `grep -n 'push' .github/workflows/nightly.yml` prints the trigger lines (red); after the change it prints nothing ([specs-8](../../lessons/specs.md): run after staging, on this file by name).
- **Change:** delete the `push` trigger and its comment.
- **Verify:** the grep prints nothing; `cargo xtask check-workflows` passes.
- **Commit:** `ci: remove the nightly's temporary push trigger again (#201)`

## 3. Final verification

`cargo xtask ci`; then the spec's §9 list, each item with its evidence: the live runs in `log.md`, the grep of step 8, the tier grep of step 5. The after-merge items (skip case, billing) go on the chunk issue's close-out comment as open, not a gate.

## 4. Lessons

- ci-1: followed (matrix cache key).
- ci-2: followed (timeouts and retries on the Kani and apt installs, though the nightly is not a required check).
- ci-3: followed (values through `env:`).
- xtask-14, xtask-15: followed (the boot judgment and architecture table are reused, not copied).
- specs-1: followed (greps name their files).
- specs-4: followed (live-run evidence names the commit).
- specs-8: followed (step 6 greps after staging).
- specs-11: followed (the live runs are step 4).
- docs-9, docs-10: followed (step 1 edits the README rows and greps the siblings).

## 5. Deviations

- Step 1: the builder wrote the code before its tests, so the red run was not seen (log, 2026-12-24). The tests were checked afterwards and pass.
- Review round 1 (2026-12-25) found that `boot-repeat` could not fail (the `| tee` without `pipefail`) and that the first forced-failure run had also failed `drift`, which hid it. Fix commit `5f0a54e` adds `shell: bash`, a `check-workflows` rule and the other findings; the spec is amended (R14, R15, §4.1, §4.3, §8, §9), and steps 7 and 8 below are added: a second live run that breaks only the boot, and the second removal of the temporary trigger.
