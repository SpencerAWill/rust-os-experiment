# 052: Run xtask's tool commands from the root and match CI

- **Status:** Implemented (PR #349, 2026-12-30)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #329
- **Estimated size:** about 150 changed lines, excluding tests

## 1. Summary

Five recommendations of the [`xtask` audit](../../research/xtask-audit/g-recommendations.md) (X1, X2, X4, X28, X38), accepted by the maintainer. Today some commands act on the current directory, local builds allow warnings that CI denies, and no test keeps `ci` and `ci.yml` in step. Afterwards a local `cargo xtask` run checks the same tree with the same warning rules as CI.

## 2. Goals and non-goals

Goals: all five items of #329 done.

Non-goals: the audit's other recommendations; any change to `.github/workflows/`; a test filter for `test` (#164); running ignored doctests under `--include-ignored`.

## 3. Guide-level explanation

- From any directory in the repository, `cargo xtask fmt`, `clippy`, `doc`, `test`, `typos` and `check-unsafe` check the whole repository.
- A compiler warning now fails `cargo xtask test` and `test --release` locally. The first build under each set of flags compiles anew; switching back then reuses it (the cold reader's check on an empty crate, cargo 1.100.0, not on this workspace).
- `cargo xtask test --release` runs the doctests in release too.
- Adding a `cargo xtask` step to `ci.yml` without adding it to `ci` (or the reverse) fails a test.

## 4. Reference-level design

### 4.1 Repository root (X2)

`fmt`, `clippy` (host and per triple), `doc` and `test` (nextest and doctests) MUST start `cargo` in `metrics::repository_root()`; `typos` MUST start there; `check-unsafe` MUST load the workspace from there. Outside a git repository each fails with that helper's error.

### 4.2 Warning flags (X28, part 1)

Every `cargo` run of `fmt`, `clippy`, `doc` and `test` MUST set `RUSTFLAGS` to `-D warnings` and remove `CARGO_ENCODED_RUSTFLAGS`, which would take precedence. A `RUSTFLAGS` from the caller's shell is replaced, not appended to (my call: CI's value exactly). `doc` keeps `RUSTDOCFLAGS` and also removes `CARGO_ENCODED_RUSTDOCFLAGS`, for the same reason *(main session's call)*. `build`, `run` and `spike` keep their cleaned environment; `coverage` and `mutants` are unchanged.

### 4.3 `ci` and the workflows (X28, part 2)

A test MUST read `ci.yml` and `commits.yml` and check:

1. The commands of `ci.yml`'s `cargo xtask` steps, parsed with `parse`, are the same set as `ci_steps(false)` without `check-commits`. The `macos` job is left out of that set, so that a step deleted from its Linux job is noticed although `macos` repeats it; its commands MUST be among `ci_steps` *(main session's call)*. The only other commands allowed are `run` and `fetch-limine` (the boot job, which `ci` does not do) and `changed` (the job filter). The exempt commands are parsed too, with `$ARCH` and `$BASE` replaced by sample values, so a mistyped flag fails *(main session's call)*.
2. `commits.yml` runs `check-commits`.
3. `ci.yml`'s workflow-level `RUSTFLAGS` equals the value of §4.2.

Any line of `ci.yml` that names `cargo xtask` in a form the test does not recognise MUST fail it (comments excepted). Order and repetition within that set are not compared. A step that calls `cargo` without `xtask` is not seen.

### 4.4 Small fixes

- **X1:** `metrics::scrub_git_env` MUST also remove `GIT_INTERNAL_SUPER_PREFIX`, which git 2.39 (the `mutants` image) lists as local and the host's git does not.
- **X4:** `spike check`'s `cargo deny` call MUST pass `--locked`.
- **X38:** `test --release` MUST pass `--release` to the doctest run. `workspace_has_library` and `has_library_target` are deleted; a workspace with no library target then fails `test`.

## 5. Requirements

- **052-R1** The commands of §4.1 MUST act on the repository root from any directory in the repository.
- **052-R2** The cargo runs of §4.2 MUST set `-D warnings` and remove `CARGO_ENCODED_RUSTFLAGS`.
- **052-R3** The test of §4.3 MUST fail when a `cargo xtask` command is in only one of `ci_steps` and `ci.yml`, when the flags differ, or on an unrecognised form.
- **052-R4** `scrub_git_env` MUST remove `GIT_INTERNAL_SUPER_PREFIX`.
- **052-R5** `spike check` MUST NOT rewrite a stale spike `Cargo.lock`; it fails.
- **052-R6** `test --release` MUST run doctests in release, and the library-detection code MUST be gone.

## 6. Cross-cutting concerns

- **`unsafe`:** none; `xtask` forbids it.
- **Privilege and trust boundaries:** `ci.yml` is read by a test as text; nothing is executed from it.
- **Architecture portability:** the per-triple clippy runs get the same flags on all three, as in CI.
- **Concurrency and memory ordering:** n/a, no concurrent code.
- **Interfaces and ABI:** n/a, developer tool with no consumers.
- **Goals and scenarios (ADR 0003):** no effect; host tooling only.
- **Hardware and specification assumptions:** n/a.
- **Testing level:** host unit tests; a live `mutants` run by the maintainer (needs Docker, which the agent sandbox cannot reach).
- **Performance:** not measured. Doctests compile twice in CI; each flag set is built once and takes its own disk space.
- **Documentation:** `xtask/README.md` (command rows); `CONTRIBUTING.md` if it states any changed behaviour.
- **Policy changes:** local `test`, `test --release` and `fmt`/`clippy`/`doc` runs now deny compiler warnings; the required `test` check also runs doctests in release (X38); a `cargo xtask` step in `ci.yml` must be in `ci` (new test). `CONTRIBUTING.md` "What CI enforces" MAY be edited to say so.

Recorded fact: at `7d9674e`, `RUSTFLAGS="-D warnings" cargo test --doc --release --workspace --all-features --exclude kernel-image` exits 0 with 0 doctests in `abi`, `hw` and `kernel`.

## 7. Alternatives considered

- **Flags only under `cargo xtask ci`:** a lone `cargo xtask test` would not match CI. Rejected by the maintainer (2026-12-30).
- **Flags in `.cargo/config.toml`:** also denies warnings for every plain `cargo build` and editor check.
- **Make `ci.yml` call `cargo xtask ci`:** one list, but loses parallel jobs and the per-job docs-only skip.
- **Parse the workflow as YAML:** a new dependency for a few `run:` lines.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 052-R1 | Unit test on the directory of each tool invocation and of `check-unsafe`'s load; by hand, `typos` from `docs/` catches a misspelling planted in the root `README.md` |
| 052-R2 | Unit test on the environment of each invocation |
| 052-R3 | The §4.3 test on the real files, plus one fixture per failure case |
| 052-R4 | Unit test naming the variable (fails first on the host); the maintainer runs `cargo xtask mutants --file xtask/src/cmd.rs` at the review pause and the baseline passes, on a commit recorded in `log.toml`; it is run again if a later fix touches `cmd.rs` or `metrics.rs` |
| 052-R5 | Unit test on the `deny` arguments |
| 052-R6 | Unit test on the doctest arguments; search for the two deleted names finds nothing under `xtask/` |

## 9. Done when

- [ ] 052-R1 to R6 verified as above. *Pending:* the live `mutants` run for R4 on the final code (maintainer); the recorded run is on f7f376c, before later changes to `cmd.rs`. R1 to R3, R5 and R6 verified (`review-spec`).
- [x] `cargo xtask ci` passes (exit 0 on 2fed4f8; later commits touch only documents).
- [x] `xtask/README.md` matches the behaviour (`review-docs`, both rounds).

## 10. Open questions

None.

## 11. Prior art and sources

The audit's findings A3, A7, A8, A12, A13, A17, A19, B5 and D18, in [`docs/research/xtask-audit/`](../../research/xtask-audit/README.md).
