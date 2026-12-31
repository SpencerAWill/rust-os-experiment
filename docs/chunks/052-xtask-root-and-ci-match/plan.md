# 052 plan: Run xtask's tool commands from the root and match CI

- **Status:** Historical: executed in PR #349 (2026-12-30); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Three small fixes first, then one pure function that says how each tool is started, so that directory and environment can be tested without starting it. The workflow comparison is a test-only module.

## 2. Steps

### Step 1: scrub the super-prefix variable (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/metrics.rs`
- **Test first:** a test that the `git_command` environment removes the literal `GIT_INTERNAL_SUPER_PREFIX`; fails with "not removed" (the host's git does not list it, so the existing tests cannot).
- **Change:** add the name to `scrub_git_env`, with a comment that git 2.39 lists it.
- **Verify:** `cargo nextest run -p xtask scrub super_prefix` and the existing `every_variable_git_lists_is_scrubbed` pass.
- **Commit:** `fix(xtask): scrub GIT_INTERNAL_SUPER_PREFIX (#329)`

### Step 2: locked `cargo deny` in `spike check` (R5)

- [x] **Who:** builder
- **Files:** `xtask/src/spike.rs`
- **Test first:** a test of a new `fn deny_args(root: &Path, topic: &str) -> Vec<String>` expecting `--locked`; add the function first without the flag so it fails on the missing flag.
- **Change:** `System::deny` uses it.
- **Verify:** `cargo nextest run -p xtask deny` passes; `cargo xtask spike check` passes and `git status --short` shows no lockfile change.
- **Commit:** `fix(xtask): pass --locked to spike check's cargo deny (#329)`

### Step 3: release doctests, no library detection (R6)

- [x] **Who:** builder
- **Files:** `xtask/src/main.rs`
- **Test first:** `host_doctest_args(true)` contains `--release` and `host_doctest_args(false)` does not; add the parameter first, ignored, so it fails on the assertion.
- **Change:** pass `release` through; delete `workspace_has_library`, `has_library_target` and only the tests of those two, saying which in the report.
- **Verify:** `cargo nextest run -p xtask doctest host_runs`; `cargo xtask test --release` runs `Doc-tests` with `--release` in the echoed line; `grep -rnE 'workspace_has_library|has_library_target' xtask/` finds nothing.
- **Commit:** `fix(xtask): run doctests in release under test --release (#329)`

### Step 4: repository root and CI's flags (R1, R2)

- [x] **Who:** builder
- **Files:** `xtask/src/main.rs`, `xtask/src/cmd.rs`, `xtask/src/check_unsafe.rs`
- **Test first:** (a) in `main.rs`, for each of `Fmt`, `Clippy` (host and each triple), `Test` (both release values), `Doc` and `Typos`, `fn tool_runs(command: &Command, root: &Path) -> Vec<ToolRun>` gives `dir == root`, and every `cargo` run sets `("RUSTFLAGS", CI_RUSTFLAGS)` and removes `CARGO_ENCODED_RUSTFLAGS`; `Doc` also sets `RUSTDOCFLAGS` and removes `CARGO_ENCODED_RUSTDOCFLAGS`. (b) in `check_unsafe.rs`, `fn check_dir() -> Result<PathBuf, String>` equals the repository root (tests run in `xtask/`, so a current-directory version fails). Add stubs that keep today's behaviour first, so both fail on assertions.
- **Change:** `ToolRun { program, args, env, remove, dir }`; `const CI_RUSTFLAGS: &str = "-D warnings"`; `execute` runs `tool_runs`' result through a new `cmd` entry that takes a directory and names to remove, still removing `BOOT_SCENARIO` and echoing the line. `check_unsafe::run` loads `check_dir()`, which is `metrics::repository_root()`.
- **Verify:** `cargo nextest run -p xtask`; then, with a misspelling planted in the root `README.md`, `cargo xtask typos` from `docs/` exits non-zero and names it (revert the plant, `git status --short` clean of it); `cargo xtask check-unsafe` from `docs/` reports 0 problems.
- **Commit:** `fix(xtask): run tool commands from the root with CI's warning flags (#329)`

### Step 5: `ci` matches the workflows (R3)

- [x] **Who:** builder
- **Files:** `xtask/src/ci_sync.rs` (new, `#[cfg(test)] mod` in `main.rs`)
- **Test first:** `fn problems(ci_yml: &str, commits_yml: &str) -> Vec<String>`, one fixture test per row, each failing against a stub that returns nothing: a command only in `ci_steps`; only in `ci.yml`; only in `macos` and not in `ci_steps`; different or absent `RUSTFLAGS`; an unrecognised `cargo xtask` form; a bad flag on an exempt command; `commits.yml` without `check-commits`; a step dropped from a Linux job but still in `macos`. Plus one test that the two real files give no problem.
- **Change:** spec §4.3. A line scanner, no YAML dependency. Recognised forms are a closed set: `run: cargo xtask <words>` (with or without `- `), a `run: |` block line `cargo xtask <words>`, and `result=$(cargo xtask changed --base "$BASE")`; `$ARCH`, `"$ARCH"`, `"$BASE"` are replaced by sample values before `parse`. Comment lines are skipped. Job names are the two-space keys under `jobs:`.
- **Verify:** `cargo nextest run -p xtask ci_sync`; delete the `cargo xtask doc` line from `ci.yml`, see the real-files test fail naming `Doc`, restore it, `git status --short` shows no workflow change.
- **Commit:** `test(xtask): compare ci_steps with the workflows (#329)`

### Step 6: documentation

- [x] **Who:** main session
- **Files:** `xtask/README.md`, `CONTRIBUTING.md`
- **Test first:** `grep -n 'release' xtask/README.md` shows the `test` row says nothing about doctests, flags or the root.
- **Change:** the rows for `fmt`/`clippy`/`doc`, `test`, `typos`, `check-unsafe`, `spike check` and `ci`; in "What CI enforces", one sentence each for denied compiler warnings and for `ci.yml`'s `cargo xtask` steps matching `ci`.
- **Verify:** `cargo xtask check-docs` and `typos` pass; each behaviour of spec §4 is in a row.
- **Commit:** `docs(xtask): describe the root, flag and ci matching behaviour (#329)`

### Step 7: live `mutants` run (R4), at the review pause

- [x] **Who:** the maintainer runs it; the main session records it
- **Files:** `log.toml`
- **Test first:** the audit's failing baseline (finding A19).
- **Change:** none. The pause message asks for `cargo xtask mutants --file xtask/src/cmd.rs` (Docker, outside the sandbox).
- **Verify:** the baseline passes; the result and the commit it ran on are logged. Run again if a later fix touches `cmd.rs` or `metrics.rs`.
- **Commit:** `docs: record the mutants run (#329)`

## 3. Final verification

`cargo xtask ci`, then the spec's §9.

## 4. Lessons

- xtask-1, xtask-6, xtask-11, xtask-22, xtask-23, xtask-28, xtask-32: followed.
- xtask-9: followed (spike and image environments are untouched).
- docs-9, specs-1, specs-3, specs-8, specs-11, specs-13: followed.

## 5. Deviations

- Spec §4.3: the test also fails when `ci.yml` has no job named `macos`, so that renaming that job cannot turn off the rule that leaves it out (review).
- Spec §3 says a compiler warning now fails `cargo xtask test`. Code inside doctests is the exception: `RUSTFLAGS` does not reach it (review). §4.2 and R2 are unaffected.
