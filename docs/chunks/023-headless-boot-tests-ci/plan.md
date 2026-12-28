# 023 plan: headless boot tests for all three architectures in CI

- **Status:** Historical: executed in PR #134 (2026-12-15); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

Keep it short: a plan records the decisions a builder cannot make alone (files, names, signatures, the tests that prove each step). It does not restate the spec.

## 1. Approach

The work is workflow configuration and evidence, so the main session does it; a `builder` writes only the two throwaway breaking commits. CI runs on a pull request, not on a branch push, so step 2 opens a draft pull request early and every later step is observed on it. Each CI observation is read with `gh` (alone in its call, plain form) and its run URL and times go in `log.md` with the commit they ran on (specs-4). The firmware link step, `DEADLINE` and the §4.4 threshold are decided by what the first run shows; none is guessed in step 1.

## 2. Steps

### Step 1: the `boot` job and the required checks (R1, R3, R4, R5, R8)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`, `infra/github/index.ts`
- **Test first:** none can fail before the change except R8's grep: `grep -c 'boot (' infra/github/index.ts` prints 0 today; `cargo xtask check-workflows` must keep passing after.
- **Change:** a `boot` job with `strategy.fail-fast: false`, `matrix.arch: [riscv64, aarch64, x86_64]`, `runs-on: ubuntu-latest`, `timeout-minutes: 15`, the checkout, `rustup show` and cache steps of the other jobs (same pinned hashes), `sudo apt-get update && sudo apt-get install -y qemu-system-x86 qemu-system-arm qemu-system-misc qemu-efi-aarch64 ovmf` (trimmed to what the arch needs once measured), a step printing `qemu-system-<qemu name> --version`, `cargo xtask fetch-limine` under `if: matrix.arch == 'x86_64'`, `cargo xtask run --arch ${{ matrix.arch }}`, `... --panic`, and `if: failure()` printing `tail -n 40 target/run/${{ matrix.arch }}.log`. The matrix value reaches the shell through `env`, not by interpolation into a command. `requiredChecks` gets `boot (riscv64)`, `boot (aarch64)`, `boot (x86_64)`.
- **Verify:** `cargo xtask check-workflows` exit 0; `grep -n fetch-limine .github/workflows/ci.yml` prints one step; `grep -n timeout-minutes` shows the boot job's; `cargo xtask ci --quick`.
- **Commit:** `ci: boot the image under QEMU on all three architectures (#115)`

### Step 2: draft pull request, first run, firmware (R1, R2)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml` (and Rust only if the log shows a healthy but slow boot, `xtask/src/image.rs` `DEADLINE`, through a `builder`)
- **Test first:** the first CI run is the test; a red job is the expected failure if firmware is not found, and it is read, not guessed.
- **Change:** push; open a draft pull request from the template (assistant noted, `Closes #115`); read each `boot` job's log. Add the firmware-link step the log calls for (§4.2); raise `DEADLINE` only as §4.4 says. Stop and ask if apt's QEMU or firmware cannot boot an image (§4.2). Repeat until all three are green; one commit per fix.
- **Verify:** `gh pr checks` shows `boot (riscv64)`, `boot (aarch64)` and `boot (x86_64)` pass; log entry with the run URL, the QEMU version each printed and the commit.
- **Commit:** `ci: <what the run needed> (#115)`, one per fix

### Step 3: failure proof, banner (R2, R7)

- [x] **Who:** `builder` for the break and the revert; main session for the log
- **Files:** `crates/kernel/src/report.rs` (throwaway)
- **Test first:** this step is the test: the break must turn all three jobs red at the first `run` step.
- **Change:** change the banner text so `run`'s marker no longer appears; commit, push, read the three jobs; then `git revert` it.
- **Verify:** three red `boot` jobs, each failing at `cargo xtask run --arch X`, run URL in `log.md`; after the revert `git diff <step 2's last commit> -- crates/` prints nothing.
- **Commit:** `test: break the banner to show the boot jobs fail (#115)`, then `Revert "test: break the banner ..."` ending ` (#115)`

### Step 4: failure proof, panic text (R2, R7)

- [x] **Who:** `builder` for the break and the revert; main session for the log
- **Files:** `crates/kernel-image/src/boot.rs` (throwaway)
- **Test first:** as step 3, with the banner step green and the `--panic` step red.
- **Change:** change the `panic!` text `run --panic` waits for (`: deliberate`); commit, push, read, revert.
- **Verify:** three jobs red at the `--panic` step only; URL in `log.md`; `git diff <step 2's last commit> -- crates/` prints nothing after the revert.
- **Commit:** `test: break the panic text to show the --panic step fails (#115)`, then its revert

### Step 5: timings and the §4.4 decision (R6)

- [x] **Who:** main session
- **Files:** `log.md`; `.github/workflows/` only if the threshold trips (then stop: an amendment)
- **Test first:** `gh run view <id> --json jobs --jq '.jobs[] | [.name, .startedAt, .completedAt]'` on the green run gives the times; if the check is missing the decision is unwritten.
- **Change:** record each job's wall time, the install's share (from step timestamps), and the ratio of the slowest boot job to the slowest other job; write the decision.
- **Verify:** `log.md` has the entry; if the ratio exceeds 1.5, stop and ask.
- **Commit:** `docs: record the boot job timings (#115)`

### Step 6: documentation (spec §6)

- [x] **Who:** main session
- **Files:** `xtask/README.md` (`run` row: CI runs it per architecture), `CONTRIBUTING.md` ("What CI enforces"), `docs/adr/0006-test-strategy-and-unsafe-policy.md` (annotation on decision 14 and 15's boot-jobs item), `CHANGELOG.md`, `infra/github/README.md` if it lists the checks (docs-1, docs-9)
- **Test first:** `grep -rn 'Nothing in CI starts QEMU' docs CONTRIBUTING.md` finds the stale claim.
- **Change:** update each, once, linking instead of copying.
- **Verify:** `cargo xtask check-docs`; the grep finds no stale claim.
- **Commit:** `docs: say CI boots all three architectures (#115)`

## 3. Final verification

`cargo xtask ci` exit 0; the pull request's `boot` jobs green on the final commit (a re-run after review fixes, with its times in `log.md`); the spec's Done-when checklist, each item with its log entry; the `pulumi up` reminder in the pull request.

## 4. Lessons

- xtask-14, xtask-15, xtask-3, xtask-9: followed (no `run` change planned; if `DEADLINE` moves, they apply to that change).
- xtask-8: followed (`fetch-limine` stays only in its subcommand and the one workflow step).
- xtask-10: followed (CI log tails are printed by the workflow, not placed in a `!` hint).
- xtask-6, specs-9: followed where they apply; no new test or boot step is added.
- specs-4: followed: every log entry names its commit, and timings are re-read after review fixes.
- docs-1, docs-9: followed in step 6.

## 5. Deviations

- Step 1's package `qemu-system-misc` became `qemu-system-riscv`, and step 2 added the OVMF link step, both found by the first CI run (log, 2026-12-15). No spec rule changed.
- Review fixes (stage 5): a step timeout and apt retries on the install step, a per-architecture `rust-cache` key, a `test -f` before the OVMF link, and the stale probe commands and comments removed (log).
