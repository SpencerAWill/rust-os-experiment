# 048 plan: try and adopt zizmor, cargo-llvm-cov, cargo-mutants and a commit-msg hook

- **Status:** Historical: executed in PR #288 (2026-12-30); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

One `xtask` module per tool, each with its decisions in pure functions that host tests reach and a thin part that runs the tool. A command's `doctor` line comes last (step 7), once all four exist. Every step's bad-input run is logged with its commit (specs-4) and repeated in §3 on the final code.

## 2. Steps

### Step 1: `cargo xtask zizmor` (R1)

- [x] **Who:** builder
- **Files:** `xtask/src/zizmor.rs` (new), `xtask/src/main.rs`
- **Test first:** a workflow text with `# zizmor: ignore[...]` yields a finding; `zizmor 1.31.0` is rejected and `zizmor 1.31.1` accepted; the argument vector is `--offline --no-config --strict-collection <root>/.github/workflows`; `ci_steps(false)` holds `Command::Zizmor` and `ci_steps(true)` does not. All fail: nothing exists.
- **Change:** `Command::Zizmor`, `pub(crate) const ZIZMOR_PIN: &str = "1.31.1"`, install line `cargo install --locked --version 1.31.1 zizmor`, placed after `CheckWorkflows` in `ci_steps`. The ignore scan reads every file under `.github/workflows`.
- **Verify:** `cargo nextest run -p xtask zizmor` passes; `cargo xtask zizmor` exits 0; a scratch copy of the tree with `run: echo "${{ github.event.pull_request.title }}"` added to a workflow exits non-zero naming `template-injection`.
- **Commit:** `feat(xtask): run zizmor on the workflows (#286)`

### Step 2: CI, nightly, the rule and lesson ci-3 (R2, R3)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`, `.github/workflows/nightly.yml`, `CONTRIBUTING.md`, `docs/lessons/ci.md`
- **Test first:** with a `zizmor` job added but left out of `ci-pass`'s `needs`, `cargo xtask check-workflows` fails.
- **Change:** a `zizmor` job with no `needs: changes`, installing `zizmor@1.31.1` with the pinned `taiki-e/install-action` and running `cargo xtask zizmor`; it goes in `ci-pass`'s `needs`. The nightly `drift` job installs the same version before `cargo xtask ci`. `CONTRIBUTING.md`: a zizmor bullet in "What CI enforces", the job in the tier table. ci-3 gets `*Enforced by:* `xtask/src/zizmor.rs``. Check that the pinned install action offers this version (its manifest at the pinned commit); if not, use `cargo install` as `drift` does for mdbook.
- **Verify:** `cargo xtask check-workflows`, `cargo xtask zizmor` and `cargo xtask check-docs` exit 0.
- **Commit:** `ci: require zizmor on the workflows (#286)`

### Step 3: zizmor against each `check-workflows` rule (R7)

- [x] **Who:** main session
- **Files:** `log.toml` only
- **Test first:** none; this is a measurement.
- **Change:** one scratch workflow per rule in `xtask/src/check_workflows.rs`, each run through zizmor with the step 1 arguments. Log one table: rule, flagged or not, audit name. No rule is changed.
- **Verify:** the log entry has a row per numbered rule and names the commit.
- **Commit:** `docs: record what zizmor flags of the workflow rules (#286)`

### Step 4: `cargo xtask coverage` (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/coverage.rs` (new), `xtask/src/main.rs`
- **Test first:** `not_measured(report_json, src_files) -> Vec<PathBuf>` returns the source file absent from a report fixture captured from real `cargo llvm-cov` output (specs-10), and errors on JSON of another shape.
- **Change:** run the tests once (`cargo llvm-cov nextest --workspace --no-report`), then `cargo llvm-cov report --summary-only` for the table and the JSON report for the file list. Source files are every `.rs` under the workspace members' `src/` (from `cargo metadata`), so spikes are out. Missing tool: `cargo install --locked cargo-llvm-cov`.
- **Verify:** `cargo xtask coverage` prints the table and lists `crates/hw` files as not measured; a temporary uncalled `fn` in `crates/kernel/src/poll.rs` raises that file's missed functions by one (output logged, change reverted).
- **Commit:** `feat(xtask): add a coverage report (#286)`

### Step 5: `check-commits --message-file` (R6)

- [x] **Who:** builder
- **Files:** `xtask/src/check_commits.rs`, `xtask/src/main.rs`
- **Test first:** table rows: first non-blank non-`#` line is the subject; CRLF; `fixup!`, `squash!`, `amend!`, `Merge ` accepted; `Revert "x"` and `update stuff` rejected; a comment-only file is rejected; `--message-file` with `--range` or `--title-env` is refused.
- **Change:** `Args::message_file: Option<String>`; a relative path is taken from the current directory.
- **Verify:** `cargo nextest run -p xtask check_commits`; a file holding `update stuff` exits non-zero.
- **Commit:** `feat(xtask): check one commit message file (#286)`

### Step 6: the hook and `install-hooks` (R6)

- [x] **Who:** builder
- **Files:** `xtask/hooks/commit-msg.sh` (new), `xtask/src/hooks.rs` (new), `xtask/src/main.rs`
- **Test first:** in temporary repositories with git's variables cleared (xtask-11): installs an executable `commit-msg` and nothing else; refuses with `core.hooksPath` set, a symlinked target and a foreign hook, leaving each unchanged; replaces a marked one and says so; the installed script, run by a real `git commit` with a stub `cargo` first on `PATH`, gets the message-file path as an absolute path and passes its exit status through.
- **Change:** the script is `#!/bin/sh` with a marker line, `exec cargo xtask check-commits --message-file "$path"`, `$1` made absolute. The hooks directory comes from `git rev-parse --git-common-dir` plus `hooks`, and `core.hooksPath` from `git config --get`. `*.sh` in `.gitattributes` already keeps LF.
- **Verify:** `cargo nextest run -p xtask hooks`; in a scratch clone, `cargo xtask install-hooks` then `git commit --allow-empty -m "update stuff"` is rejected (logged).
- **Commit:** `feat(xtask): add a commit-msg hook and its installer (#286)`

### Step 7: `cargo xtask mutants` (R5)

- [x] **Who:** builder
- **Files:** `xtask/src/mutants.rs` (new), `xtask/mutants/Dockerfile` (new), `xtask/src/main.rs`
- **Test first:** neither `--file` nor `--diff` is refused, as are a value starting with `-` and `--minutes 0`; the run's `docker` arguments hold `--memory 4g`, `--memory-swap 4g`, `--pids-limit`, `--network none`, the repository bind `readonly`, a label, a name, no `--privileged`, no other bind and no `--rm`; the in-container command starts with `timeout`; exit-status mapping for missed mutants (success), failed baseline and timeout (failure), no mutants (success); a symlinked `target` or `target/mutants` is refused.
- **Change:** the steps of spec §4.3 in order: refuse, remove labelled leftovers, build the image from `rust:1.100.0-slim-bookworm@sha256:bb875b0f8ce726053e259034848c471840e96bfe591fd52556178ae9a05e6126` with `cargo-mutants` 27.1.0, `cargo-nextest` and git; fetch dependencies into a volume in a container that sees only manifests and `Cargo.lock`; run; watchdog; `docker cp`; remove the container. The pin test ties the image's tag to `rust-toolchain.toml`. The run does `cargo mutants --test-tool nextest -j 1`. For `--diff`, `xtask` writes the diff of the merge base against the working tree and passes `--in-diff`. Docker missing or not running: say so. No host fallback. Docker is not available to agents: the builder does not run it.
- **Verify:** `cargo nextest run -p xtask mutants`. The real run is the maintainer's (§3).
- **Commit:** `feat(xtask): run mutation testing in a capped container (#286)`

### Step 8: `doctor` (R8)

- [x] **Who:** builder
- **Files:** `xtask/src/doctor.rs`
- **Test first:** zizmor missing or at another version is `FAIL` with the install line; cargo-llvm-cov, Docker and the hook missing are each `Warn`, one state per item (xtask-6).
- **Change:** one `dev-tools` check; the hook is found as step 6 finds it.
- **Verify:** `cargo nextest run -p xtask doctor`; `cargo xtask doctor` output logged.
- **Commit:** `feat(xtask): report the developer tools in doctor (#286)`

### Step 9: documentation (R8)

- [x] **Who:** main session
- **Files:** `xtask/README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`
- **Test first:** `grep -c 'cargo xtask mutants' xtask/README.md CONTRIBUTING.md CHANGELOG.md` prints 0 for each.
- **Change:** a row per command; in `CONTRIBUTING.md`, the setup commands and `mutants` under "Host safety"; a changelog entry. Read `book/src/` for a page on CI or tooling and update it if one covers this.
- **Verify:** the grep finds each; `cargo xtask check-docs` and `typos` exit 0.
- **Commit:** `docs: describe the new developer tools (#286)`

## 3. Final verification

- `cargo xtask ci`.
- On the final code commit, after the simplify pass and review fixes: repeat the bad-input runs of steps 1, 4 and 6 and log them with the commit (specs-4).
- At the review pause the maintainer, with Docker running, runs `! cargo xtask mutants --file crates/kernel/src/poll.rs` (R5). The log records the missed mutants and the time taken. The deliberately bad input is a temporary untested branch, if the run misses nothing. Repeat if a later fix changes `mutants.rs` or the Dockerfile.
- After the push: `gh workflow run nightly.yml --ref chunk/286-try-dev-tools` with reporting off; log the `drift` job's result (R2).
- The spec's §9 checklist.

## 4. Lessons

- ci-1: followed (no new matrix). ci-2, ci-3, ci-5, ci-6: followed (step 2). ci-4: followed (no `tee`).
- docs-1, docs-4, docs-9: followed.
- specs-1, specs-2, specs-4, specs-11, specs-13: followed. specs-3: followed (steps 5 and 7 name a test per case).
- tooling-6: followed (`.sh`). tooling-17: followed (step 7 symlinks; the hook is out of agents' reach). tooling-28: followed (no `ps` or `ulimit` in watchdogs).
- xtask-1, xtask-4, xtask-6, xtask-8, xtask-9, xtask-10, xtask-11, xtask-18: followed.

## 5. Deviations

- Step 1: the zizmor arguments add `--collect=all`. By default zizmor skips files a `.gitignore` matches, so a tracked but ignored workflow would not be audited.
- Step 4: `cargo llvm-cov clean --workspace` runs first, since `--no-report` merges old profile data. The tests run as `cargo xtask test` does (`--all-features`, without `kernel-image`), so its files are listed as not measured. `coverage` left the `dropped_commands_are_unknown` test, now that it is a command.
- Step 6: `xtask/README.md` needed `hooks/` in Contents for `check-docs`; added with step 7's `mutants/`.
- Step 7: `--in-place` conflicts with `-j`, so cargo-mutants copies `/work` again (`--copy-vcs=true`). Added: `--all-features`, `kernel-image` excluded, `NEXTEST_NO_TESTS=pass`, toolchain components and targets and `procps` in the image, a non-root user, dropped capabilities, and removal of links from the results. `--diff` includes untracked `.rs` files; `--file` with `--diff` is refused. A mutant timeout (cargo-mutants exit 3) succeeds with a note, like a missed mutant.
- Step 8: `zizmor.rs` and `hooks.rs` changed too, so `doctor` reuses the pin and the hook lookup. The hook also warns when `core.hooksPath` is set or the hook is foreign, a symlink or not executable.
- Step 9: `xtask/README.md` names commands without the `cargo xtask` prefix, so the step's grep matches `mutants` there.
- Step 5: `--message-file` also takes `--number-optional`.
- Step 6: `install-hooks` also refuses a symlinked hooks directory and writes by temporary file and rename (xtask-18).
- Step 7: the fetch step refuses a symlinked manifest, and a repository path holding a comma, quote or line break is refused.
- Review: a `--file` glob that matches no mutant fails (spec §4.3 allows success with none only for a diff). The bare-metal `hw` modules are excluded and printed as not measured. Results are copied only from a container confirmed stopped, and a results folder that is a link is removed. A run from a linked git worktree is documented as unsupported.
- Review: the two `cfg(kani)` modules are excluded as well. The hook trims trailing space, tab, CR and LF before parsing, which reverses the step 5 note in the log. `docker kill`, `inspect` and `rm` have a 10 s deadline, so a hung daemon leaves a note and a container for the next run to remove; a copied results folder that is a link or a file also fails the run.
