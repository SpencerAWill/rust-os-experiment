# 047 plan: boot a release-profile image and decide on overflow checks

- **Status:** Historical: executed in PR #285 (2026-12-29); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

A `release: bool` is threaded from `parse_flags` through `Command::Build`/`Command::Run` to `build_elf` and `build_args`. The profile setting and its test come next, then CI, documentation and a local run of every release boot. CI evidence (R5) exists only once the pull request is open, so it is checked at close-out, not as a step here.

## 2. Steps

### Step 1: the `--release` flag (R1, R2, R8)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`, `xtask/src/main.rs`
- **Test first:** in `image.rs` tests: (a) `build` and `run` accept `--release` in any position, with a mode flag, with `--repeat` and with `--no-h --hext`, and reject it twice with a message naming `--release`; (b) `build_args` holds `--release` before `--` exactly once when set and not at all otherwise; (c) `build_env` drops `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS` and `CARGO_PROFILE_DEV_OPT_LEVEL` from the parent. They fail to compile or fail on `unknown flag`.
- **Change:** `parse_flags` returns `(Arch, Mode, Option<u32>, bool)`; `Command::Build` and `Command::Run` gain `release: bool`; `build(arch, release)`, `run(arch, mode, repeat, release)`, `build_elf(arch, mode, release)` and `build_args(root, arch, mode, hash, release)` carry it. `build_env` also filters keys starting with `CARGO_PROFILE_` (not in `spike/compile.rs`). The usage string in `main.rs` and the doc comments at the head of `image.rs` and on `parse_flags`, `build` and `run` list `--release`.
- **Verify:** `cargo xtask ci --quick` passes; `cargo xtask build --arch riscv64 --release` prints a path containing `/release/`, and without the flag one containing `/debug/`.
- **Commit:** `feat(xtask): build and run a release-profile image with --release (#264)`

### Step 2: overflow checks in release (R3, R4, R7 comment)

- [x] **Who:** builder
- **Files:** `Cargo.toml`, `crates/kernel/src/lib.rs` (tests), `xtask/src/image.rs` or `main.rs` (manifest test)
- **Test first:** in `kernel`, a `#[should_panic(expected = "attempt to add with overflow")]` test adding 1 to `black_box(u8::MAX)`; `cargo xtask test --release --include-ignored` fails on it before the manifest change. In `xtask`, a test that parses the root `Cargo.toml` with the `toml` crate and asserts `profile.release.overflow-checks == true` and no `profile.dev.overflow-checks`; it fails before the change.
- **Change:** add `[profile.release]` with `overflow-checks = true` and the comment of spec §4.2 (reason, revisit trigger).
- **Verify:** `cargo xtask test` and `cargo xtask test --release --include-ignored` both pass.
- **Commit:** `build: keep overflow checks on in release (#264)`

### Step 3: release boots in CI (R5, R6)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`
- **Test first:** `grep -c -- '--release' .github/workflows/ci.yml` prints 1 (the existing `test` step) before the change.
- **Change:** after the dev boot steps and before the `if: failure()` step, five steps mirroring them with `--release` added (normal, `--panic`, `--fault`, `--entry` with `if: matrix.arch != 'x86_64'`, `--paging` with `if: matrix.arch == 'x86_64'`), each removing the log first. The job comment says both profiles boot.
- **Verify:** the grep prints 6; `cargo xtask check-workflows` passes; `git diff` shows no job name or `needs` change.
- **Commit:** `ci: boot the release image in every boot scenario (#264)`

### Step 4: documentation (R7)

- [x] **Who:** main session
- **Files:** `book/src/running.md`, `xtask/README.md` (the `build` and `run` rows), `crates/kernel-image/README.md`, `CONTRIBUTING.md` ("Boot" bullet)
- **Test first:** `grep -c -- '--release' book/src/running.md crates/kernel-image/README.md` prints 0 for both.
- **Change:** the flag in each list; the overflow-check decision in `running.md`; the "Boot" bullet lists the scenarios booted and both profiles. `CHANGELOG.md` is written at close-out.
- **Verify:** a grep for `--paging\|--repeat` over `book/src/`, `xtask/`, `crates/kernel-image/README.md` shows each flag list also names `--release`; `cargo xtask check-docs` and `cargo xtask book` pass.
- **Commit:** `docs: describe --release and the overflow-check setting (#264)`

### Step 5: every release boot, locally (R2, R5)

- [x] **Who:** main session
- **Files:** `docs/chunks/047-release-image-overflow-checks/log.toml`
- **Test first:** n/a, this is evidence.
- **Change:** run `cargo xtask run --arch <a> --release` for normal, `--panic`, `--fault` on all three, `--entry` on aarch64 and riscv64, `--paging` on x86_64; log one `done` line with the commit hash and the results (specs-4).
- **Verify:** all 14 boots exit 0.
- **Commit:** `docs: record the local release boots (#264)`

## 3. Final verification

`cargo xtask ci` passes. At close-out, before the merge go-ahead: the pull request's `boot` logs show every release boot passing on the three architectures, each leg under 5 minutes, and the commit hash is logged (spec §8, R5); `CHANGELOG.md` has the 047 line.

## 4. Lessons

- ci-1: followed (the boot job's cache key is already per architecture).
- ci-2: followed (no new download step; the job's timeout is checked against the measured time).
- docs-9: followed. docs-10: followed (step 4).
- specs-4: followed (step 5).
- specs-11: deviated for R5's CI run only: it needs the open pull request, so it is in Final verification, not a step, to keep `resume` from reading stage 4 as unfinished.
- xtask-6: followed. xtask-14: followed (the ELF path still comes from cargo's message). xtask-15: followed (the flag is not per architecture).

## 5. Deviations

- Step 5: the boots it lists, and the boot job runs, number 12, not the 14 its Verify line says. All 12 passed. `--entry` on x86_64, `--hext` and `--no-h --hext`, which the boot job does not run, were also booted in release and passed.
- Step 2: committed as `feat:`, not the `build:` the step names, which `check-commits` rejects.
- Review: the spec's §4.1 and §4.2 wording is narrower in the code and book. A cargo config file can still override the profile (only `CARGO_PROFILE_*` variables are dropped), and the cost of a check is at least a branch (more for multiplication), not "a compare and branch".
