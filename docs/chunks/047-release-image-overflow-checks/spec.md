# 047: Boot a release-profile image and decide on overflow checks

- **Status:** Implemented (PR #285, 2026-12-29)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (see [roadmap](../../roadmap.md)) · **Depends on:** #127 (done) · **Decides:** no ADR (reversible; recorded in `Cargo.toml` and the book, §4.2)
- **Issue:** #264
- **Estimated size:** about 120 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

`xtask` builds only the dev-profile kernel image, and CI's release step runs host tests, so no optimized kernel is ever booted: a fault that appears only under optimization, likely in the `unsafe` and assembly code, goes unseen. This chunk adds `--release` to `cargo xtask build` and `run`, repeats every boot the `boot` job runs in release on all three architectures, and records that integer overflow checks stay on in both profiles. At the end `cargo xtask run --arch <a> --release` boots an optimized image and CI does it for every scenario.

## 2. Goals and non-goals

Goals:

- An optimized image can be built and booted locally and in CI, in every scenario CI already boots.
- The overflow-check setting of each profile is stated in one place and tested.

Non-goals:

- Changing the optimization level, LTO, codegen units or `debug-assertions` of any profile (release keeps `debug-assertions` off).
- Release boots in the nightly workflow (`--repeat N`) or in `doctor`'s smoke boots; the `--repeat` and `--release` flags combine, but no caller is added.
- Any benchmark or measurement of the cost of the checks. The decision is revisited when one exists (§4.2).
- A boot scenario that proves the booted image has overflow checks on (§6, Testing level).

## 4. Reference-level design

### 4.1 The `--release` flag

`build` and `run` accept `--release` once, in any position. It combines with every mode flag and with `--repeat`; `--release` twice is an error like `--arch` twice. `build_args` (`xtask/src/image.rs`) adds `--release` to the `cargo rustc` arguments before the `--` separator when it is set and not otherwise. The ELF path is read from cargo's `compiler-artifact` message as now (lesson xtask-14), so it is the `release` directory's. The `-C metadata` hash is unchanged: cargo already keeps the profiles apart. `build_env` also drops every `CARGO_PROFILE_*` variable of the caller's environment from the image build, so that a shell setting cannot change the booted image's overflow checks or optimization; the shared list in `spike/compile.rs` is not changed *(main session's call)*. `run` writes its log to `target/run/<arch>.log` for both profiles (my call: CI removes the file before each boot, and a local boot overwrites it as today).

### 4.2 Overflow checks

The workspace `Cargo.toml` gains `[profile.release]` with `overflow-checks = true`, with a comment giving the reason (arithmetic on addresses and sizes in `unsafe`-adjacent code must panic, not wrap; the cost is a compare and branch per checked operation, unmeasured) and the trigger to revisit it (a benchmark that shows a cost). `[profile.dev]` is left at rustc's default, which is on. Code that wants wrapping says so with `wrapping_*`, `overflowing_*` or `Wrapping`. The decision is also stated in `book/src/running.md`. It applies to `xtask` and the host tests (`cargo xtask test --release`) as well, since the profile is workspace-wide.

### 4.3 CI

In the `boot` job of `.github/workflows/ci.yml`, after the existing steps and before the failure-log step, each boot the job runs for the architecture is run again with `--release`, with the same `if:` condition, the same `rm -f "target/run/$ARCH.log"` and the same pass criteria: normal, `--panic`, `--fault`, `--entry` on aarch64 and riscv64, `--paging` on x86_64. No job is added, renamed or removed, `ci-pass`'s `needs` is unchanged, and no new required check appears. `timeout-minutes` stays 15: on `main` the job's three legs took 50 to 63 s (`gh api .../actions/runs/<id>/jobs` on runs 52441756741 and 52435899262, 2026-12-29), so release builds are not expected to come near it. If the PR's run shows a leg over 5 minutes, stop and ask.

The "Boot" bullet under "What CI enforces" in `CONTRIBUTING.md` is updated to list what the job boots, in both profiles (it names only the normal and `--panic` boots today) *(main session's call)*.

A release boot that fails because optimization exposes a fault in this repository's code is fixed in this chunk, test first; a fix that would change an ADR or the design of a module is a stop-and-ask *(main session's call)*.

## 5. Requirements

- **047-R1** `cargo xtask build` and `run` MUST accept `--release` once, and MUST reject it twice.
- **047-R2** `build_args` MUST contain `--release` before `--` when the flag is set and MUST NOT otherwise; the image `run` boots MUST be the one that build produced.
- **047-R3** The workspace MUST set `overflow-checks = true` under `[profile.release]` and MUST NOT set `overflow-checks` under `[profile.dev]`.
- **047-R4** A host test MUST fail if an unchecked `u8` addition that overflows wraps instead of panicking, in both profiles.
- **047-R5** The `boot` job MUST boot, in release, every scenario it boots in dev on that architecture, with the same expected output.
- **047-R6** The CI change MUST NOT add, rename or remove a job or a required check.
- **047-R7** The reason for the overflow-check setting and the trigger to revisit it MUST be written beside the setting. `--release` MUST be described wherever its sibling flags of `build` and `run` are listed (lesson docs-10), including the book, the `build` and `run` rows of `xtask/README.md`, the usage string and doc comments in `xtask`, and the changelog.
- **047-R8** The image build's environment MUST NOT contain any `CARGO_PROFILE_*` variable.

## 6. Cross-cutting concerns

- **`unsafe`:** none added. The release image runs the existing `unsafe` code under optimization, which is the purpose.
- **Privilege and trust boundaries:** n/a, no input is added; `--release` is a local flag.
- **Architecture portability:** all three architectures get the same flag and the same boots; nothing is per-architecture.
- **Concurrency and memory ordering:** n/a, no code changes. Optimization may expose an ordering assumption; §4.3 says what happens then.
- **Interfaces and ABI:** `xtask` gains a flag; nothing else depends on it. The `Cargo.toml` profile is not an interface.
- **Goals and scenarios (ADR 0003):** no effect: the change adds a test configuration and a checked-arithmetic setting.
- **Hardware and specification assumptions:** QEMU as in the existing boot job; no new mechanism is relied on.
- **Testing level:** host unit tests (R1, R2, R4, R8), the boot job (R5). The booted image's own overflow-check state is not observed: it follows from the profile, and R4 checks the same profile on the host. This is stated here rather than hidden.
- **Performance:** not measured (non-goal); CI time is read from the PR's run (R5, §4.3).
- **Documentation:** book `running.md`, `xtask/README.md`, `CHANGELOG.md`, the comment in `Cargo.toml` (docs-9, docs-10).
- **Policy changes:** no rule changes. The description of the `boot` job under "What CI enforces" is brought up to date (§4.3). No ADR changes.

## 7. Alternatives considered

- **Overflow checks off in release, or off in both profiles (the maintainer's first lean):** rejected after the tradeoff was laid out. Off in dev stops host tests and dev boots from catching overflow, to save instructions nobody has measured; off in release makes an optimized kernel wrap silently in address and size arithmetic.
- **Normal boot only in release, or the full set on one architecture:** rejected: the trap, entry and paging code is the likeliest place for an optimization-only fault, and an uneven matrix is harder to read.
- **A `--profile <name>` flag:** rejected: only `release` is needed; a named profile can replace the flag when a second one exists.
- **Per-crate overflow settings:** rejected: every crate is kernel-side or tooling, so a split adds configuration for no gain.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | `xtask` parser tests: `--release` accepted for `build` and `run`, with a mode flag and with `--repeat`; twice is an error |
| R2 | `build_args` tests: present before `--` when set, absent otherwise; a release `build --arch riscv64 --release` run by hand prints a path under `release/` |
| R3 | A test that reads the root `Cargo.toml` and checks both keys |
| R4 | `#[should_panic]` test of `u8::MAX + 1` through `black_box`, run by `cargo xtask test` and `cargo xtask test --release --include-ignored` |
| R5 | The PR's `boot` job logs: each release step passes on the three architectures (commit hash noted in `log.toml`, specs-4) |
| R6 | `cargo xtask check-workflows` passes; `ci-pass`'s `needs` list unchanged in the diff |
| R7 | A grep for a sibling flag (`--paging`, `--repeat`) over `book/src/`, `xtask/`, `crates/kernel-image/README.md` and `CHANGELOG.md`, each hit checked for `--release`; the `Cargo.toml` comment read in review |
| R8 | A `build_env` test: a parent with `CARGO_PROFILE_RELEASE_OVERFLOW_CHECKS=false` yields an environment without it |

## 9. Done when

- [x] `cargo xtask run --arch <a> --release` boots on each architecture locally where QEMU runs. (12 release boots at 9bf530a, `log.toml`.)
- [x] The PR's `boot` job runs and passes every release boot (R5). (Run 52582141164 at 13750c4: legs 1m15s x86_64, 46s aarch64, 1m2s riscv64.)
- [x] The overflow-check decision is recorded (R3, R7). (`Cargo.toml`, `book/src/running.md`.)
- [x] `cargo xtask ci` passes. (At 9bf530a, and again at 8d0da22 after the lesson commit.)

## 10. Open questions

None.

## 11. Prior art and sources

The profile defaults were measured, not read from the manual: with no `[profile]` settings, a program adding 1 to `u8` 255 panics with "attempt to add with overflow" under `cargo run` and prints `0` under `cargo run --release` (2026-12-29, host toolchain of this repository's machine, run in `$TMPDIR`).
