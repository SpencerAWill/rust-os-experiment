# 023: headless boot tests for all three architectures in CI

- **Status:** Implemented (PR #134, 2026-12-15)
- **Kind:** build · **Milestone:** M2 (one binary that boots under QEMU on three architectures and prints over serial) · **Depends on:** chunks 020, 021 and 022 (`cargo xtask run` on riscv64, aarch64 and x86_64, merged) · **Decides:** no ADR
- **Issue:** #115, the chunk issue (the pull request closes it)
- **Estimated size:** about 120 changed lines, excluding tests, lockfiles and generated files

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

`cargo xtask run --arch <arch>` and `run --arch <arch> --panic` already boot the image headless under QEMU and exit non-zero unless the banner (or the panic line) appears within the deadline. This chunk runs both from CI, one job per architecture on every pull request, so a change that stops a kernel booting is caught by the pull request that makes it. It adds the QEMU and firmware install on the runner, `fetch-limine` in the x86_64 job, and the evidence that a broken image turns each job red.

## 2. Goals and non-goals

Goals:

- A pull request runs `run --arch X` and `run --arch X --panic` for X in riscv64, aarch64 and x86_64, each architecture its own job, each job failing when the image does not boot or print the expected line.
- The run time of each job is measured and written in `log.md`; if the three jobs make a pull request's checks much slower, the slowest moves to a nightly run, with the reason written down (§4.4).
- A deliberately broken image is shown to fail each job (§4.5).

Non-goals:

- A new xtask command. CI calls `run`; the local command is the same (decision, maintainer, 2026-12-15).
- A pass or failure exit from the guest (`isa-debug-exit`, semihosting, PSCI): the marker stays the verdict ([note 3-qemu-boot-tests §3.2](../../research/testing-and-unsafe/3-qemu-boot-tests.md)).
- Hardware acceleration (KVM, HVF): TCG only, as `run` does.
- A permanent failure-path test (§7).

## 4. Reference-level design

### 4.1 Jobs

`.github/workflows/ci.yml` gains one job `boot` with a matrix over `arch: [riscv64, aarch64, x86_64]`, so a pull request shows three jobs (`boot (riscv64)` and so on). Each runs on `ubuntu-latest` with `timeout-minutes` set, and its steps are: checkout (pinned, no persisted credentials, as the other jobs), `rustup show`, `Swatinem/rust-cache` (pinned as the others), the QEMU install (§4.2), for x86_64 only `cargo xtask fetch-limine` (§4.3), `cargo xtask run --arch <arch>`, `cargo xtask run --arch <arch> --panic`, and on failure a step that prints the tail of `target/run/<arch>.log`. The job's token stays read-only. (My call: a matrix rather than three copies; the steps differ only by `fetch-limine`.)

### 4.2 QEMU and firmware on the runner

The job installs QEMU with `apt-get` (no third-party action) on `ubuntu-latest`, like the other jobs, and prints `qemu-system-<arch> --version` so the log records which QEMU ran. `run` finds the EDK2 and OpenSBI files through `qemu-system-<arch> -L help` ([`find_firmware`](../../../xtask/src/doctor.rs)); on a runner those files may sit under other names or directories than Homebrew's. If the apt packages leave them where `-L help` does not look, or under other names, a workflow step links them into a searched directory, with no Rust change *(main session's call: `run`'s firmware lookup and `doctor` stay as they are, since nothing but CI needs Linux paths; `find_firmware`'s `brew` hint is left as it is)*. If the apt QEMU (10.2.1 on Ubuntu 26.04 per note §3.8, against 11.1.3 measured so far) or its firmware does not boot an image here, the chunk records that and stops to ask before switching tool (as chunk 022 did for EDK2).

### 4.3 Limine in CI

`run --arch x86_64` never uses the network and needs `target/limine/BOOTX64.EFI`. The x86_64 job runs `cargo xtask fetch-limine`, which downloads the pinned release over HTTPS and checks its SHA-256 against the pin in `xtask/src/limine.rs`. No other job and no other command of `ci` calls it.

### 4.4 Timing and the nightly fallback

The log records, for each job, its wall time and the install's share of it, from the pull request's last run before review fixes and again from its final run (specs-4). The jobs run in parallel with the others, so a pull request's checks take as long as the slowest job. "Much slower" means the slowest boot job takes more than 1.5 times as long as the slowest other job (`test`, `macos` or another, as measured). If so, this is an amendment, grilled and approved like the spec: the slowest boot job moves to a scheduled workflow (`schedule`, read-only token), leaves `requiredChecks`, and R1 and R8 are amended for it. Otherwise all three stay on every pull request. *(Main session's call on the threshold and on the amendment; the issue leaves both open.)*

`run`'s 20 s deadline (`DEADLINE` in `xtask/src/image.rs`) applies on the runner. If x86_64 under TCG needs longer there with a healthy boot (the log shows EDK2 and Limine still running), the chunk raises the constant for every architecture to a measured value and records it, since it only bounds a failing run *(main session's call)*; a boot that stops, panics or prints nothing is §4.2's stop-and-ask.

### 4.5 The failure proof

Two throwaway commits on this chunk's pull request, each followed by its revert. The first breaks the banner text `run` waits for in `crates/kernel/src/report.rs`, so every architecture's first `run` step is red. The second breaks only the `panic!` text in `crates/kernel-image/src/boot.rs`, so the banner step is green and the `--panic` step is red. Push each, and record the run URLs where `boot (riscv64)`, `boot (aarch64)` and `boot (x86_64)` are red. The commit is then reverted in the same branch, and the final run is green. (Decision, maintainer, 2026-12-15.)

### 4.6 Required checks

The three job names are added to `requiredChecks` in `infra/github/index.ts`, which says to keep it in sync with `ci.yml`. The rollout (`pulumi up`) is the maintainer's, after merge, as stage 7 reminds.

## 5. Requirements

- **023-R1** CI MUST run `cargo xtask run --arch <arch>` and `cargo xtask run --arch <arch> --panic` for each of riscv64, aarch64 and x86_64 on every pull request, as separate jobs.
- **023-R2** A boot job MUST fail when the image does not print the expected line within `run`'s deadline, and MUST fail when `--panic` does not print the panic line.
- **023-R3** The workflow MUST pass `cargo xtask check-workflows`: actions pinned to commit hashes, a read-only token, persisted credentials off, no `pull_request_target`.
- **023-R4** Only the x86_64 job MAY call `fetch-limine`; `run`, `build`, `test` and `ci` MUST NOT.
- **023-R5** Each job MUST have `timeout-minutes`, so a hung QEMU or install cannot hold a runner for the default six hours.
- **023-R6** `log.md` MUST record each job's measured wall time and the decision of §4.4 with its reason.
- **023-R7** The failure proof of §4.5 MUST show all three jobs red on a broken banner, and all three red at the `--panic` step on a broken panic text, with run URLs in `log.md`, and the merged branch MUST not contain the breaking change.
- **023-R8** The three job names MUST be in `requiredChecks` of `infra/github/index.ts`.

## 6. Cross-cutting concerns

- **`unsafe`:** none; no Rust product code changes except, if §4.4 requires it, the value of `DEADLINE`.
- **Privilege and trust boundaries:** the job runs repository code with a read-only token on a pull request from a branch of this repository; the one download is pinned by SHA-256. A fork's pull request runs the same jobs without secrets (none are used).
- **Architecture portability:** the matrix covers all three; the per-architecture difference is `fetch-limine` on x86_64 and the firmware package.
- **Concurrency and memory ordering:** n/a, because no guest or host concurrency changes.
- **Interfaces and ABI:** the job names are an interface to the ruleset (§4.6); renaming one needs `infra/github/index.ts` in the same change.
- **Goals and scenarios (ADR 0003):** no effect: CI tests the boot path ADRs 0005 and 0010 already chose.
- **Hardware and specification assumptions:** QEMU as `apt` installs it on `ubuntu-latest`, and its EDK2 and OpenSBI files; both verified by the job's own run, not assumed (§4.2).
- **Testing level:** QEMU, TCG, on a hosted Linux runner.
- **Performance:** the job times of §4.4, from CI.
- **Documentation:** `xtask/README.md` and `CONTRIBUTING.md` say CI boots the three architectures; ADR 0006 decision 14 gets an annotation that the boot jobs exist; `CHANGELOG`.
- **Policy changes:** a new CI check and a change to the repository ruleset's required checks; this spec's approval is the stop-and-ask AGENTS.md requires.

## 7. Alternatives considered

- **A `boot-test` xtask command running every boot:** rejected, because it duplicates `run` (maintainer, 2026-12-15).
- **A permanent failure-path test, such as an `--expect-fail` mode:** rejected; it needs a build feature and CI time beyond what the issue asks (maintainer, 2026-12-15).
- **x86_64 on pull requests and the others nightly:** rejected in the issue: the aarch64 and riscv64 paths would break unnoticed for a day.
- **Building QEMU in the job or caching a build:** rejected for now; apt is the shortest path, and §4.2 stops to ask if it fails.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 023-R1, R2 | The pull request's checks list three `boot` jobs, each green; §4.5's two sets of red runs |
| 023-R3 | `cargo xtask check-workflows` in `cargo xtask ci` |
| 023-R4 | `grep -n fetch-limine .github/workflows/ci.yml` (output in `log.md`) shows one step, conditioned on x86_64; the existing guard test `no_other_command_reaches_fetch_limine` covers the commands. No new xtask test: a name-based guard cost five review rounds in chunk 022 (xtask-8), and the workflow is one file *(main session's call)* |
| 023-R5 | `grep -n timeout-minutes` in the same way, and `review-code` |
| 023-R6 | `log.md` entries with the run URLs |
| 023-R7 | §4.5's run URLs; `git diff main...HEAD` shows no break |
| 023-R8 | `infra/github/index.ts` diff; review |

## 9. Done when

- [x] CI runs the three boot tests on a pull request and they are green on the final commit. (Run 49654815554 on b74fa2f, all 15 checks green; later commits change only `docs/` and the pull request's checks are watched before merge.)
- [x] §4.5's two sets of broken-image runs are red on all three, recorded in `log.md`.
- [x] Per-job times and the §4.4 decision are in `log.md`.
- [x] `requiredChecks` lists the three jobs (`infra/github/index.ts`); the `pulumi up` reminder is in the pull request description.
- [x] `cargo xtask ci` passes. (Exit 0 on b74fa2f; the commits after it change only `docs/`.)

## 10. Open questions

None. Whether the apt QEMU and its firmware boot all three images is answered by the first CI run (§4.2), and a failure there is a stop-and-ask.

## 11. Prior art and sources

- [Note 3-qemu-boot-tests §3.8](../../research/testing-and-unsafe/3-qemu-boot-tests.md): CI runs no QEMU today; the runner has QEMU 10.2.1 after install; times unverified.
- [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) decision 14 and 15.
