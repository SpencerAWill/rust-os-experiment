# 048: try and adopt zizmor, cargo-llvm-cov, cargo-mutants and a commit-msg hook

- **Status:** Implemented (PR #288, 2026-12-30)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #286
- **Estimated size:** about 700 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

All four tools are added, each where it earns its cost: zizmor as a required gate, cargo-llvm-cov as a local report, cargo-mutants as a manual run in a capped container, and a `commit-msg` hook as a plain script the maintainer installs. The first closes the gap behind lesson ci-3; the others give signals that today are done by hand or not at all. At the end each can be run and shown reporting a deliberately bad input.

## 2. Goals and non-goals

Goals: a recorded decision per tool (this section and §7); each tool run through `cargo xtask`; ci-3 enforced.

Non-goals: coverage or mutation score thresholds; coverage or mutation runs in any workflow; removing or rewriting `check-workflows` rules (#270); the rest of #170; husky or another hook manager; any change to `.claude/settings.json`.

## 3. Guide-level explanation

```sh
cargo xtask zizmor                                   # also part of `cargo xtask ci`
cargo xtask coverage                                 # per-file table, then the files it cannot measure
cargo xtask mutants --file crates/kernel/src/poll.rs # needs Docker running
cargo xtask mutants --diff origin/main               # only mutants in changed lines
cargo xtask install-hooks                            # the maintainer, once per clone
```

## 4. Reference-level design

### 4.1 zizmor

- `cargo xtask zizmor` MUST run zizmor on `.github/workflows` with `--offline` and `--no-config`, default persona, and fail on any finding.
- It MUST require the pinned version (1.31.1), from any install source, and print the install line otherwise.
- It MUST fail on a `zizmor: ignore` comment in a workflow, so a finding cannot be silenced in the file it is in (my call).
- It joins the full `cargo xtask ci`, not `--quick`. `ci.yml` gets a `zizmor` job that always runs (not skipped for docs-only) and is in `ci-pass`'s `needs`. The nightly `drift` job installs the same pinned version, not the latest, because it runs `cargo xtask ci` (my call).

### 4.2 Coverage

- `cargo xtask coverage` MUST run `cargo llvm-cov nextest --workspace` with a per-file summary and then list the workspace `src/` files that are absent from the report, as not measured. Code built only for bare metal (all of `hw` today) is the known case.
- A missing tool prints an install hint. No threshold; the exit status is the tests'.

### 4.3 Mutation testing

- `cargo xtask mutants` MUST take `--file <glob>` or `--diff <base>` and refuse to run with neither (my call: 4,362 mutants).
- It MUST run cargo-mutants (pinned, 27.1.0) only inside a Docker container with: a memory limit of 4 GiB and the same swap limit, a process limit, `-j 1`, no network during the run, and the repository mounted read-only and copied inside. It never falls back to the host.
- A host-side watchdog MUST kill the container by name after a wall-clock limit (default 30 minutes, `--minutes <n>`), and `xtask` MUST remove it on every path it handles. Because `xtask` cannot clean up after Ctrl-C or SIGKILL, the container's own command also runs under the same limit, and the next run first removes leftover containers by label (my call: no signal-handling dependency).
- The image definition is tracked, with the base image pinned by digest. `xtask` builds it (cached); dependencies are fetched in a separate container that has network access and sees only the manifests and lockfile, into a volume. Neither step counts towards the limit (my call).
- Results are copied out of the stopped container into `target/mutants/`, so mutated code has no writable host path; `xtask` refuses a symlink at `target` or `target/mutants` (my call).
- `--diff <base>` mutates the lines changed between the merge base of `<base>` and the working tree (my call).
- Exit status: missed mutants are reported and exit 0; a failing unmutated baseline or a watchdog kill fails; a diff with no mutants succeeds (my call).

### 4.4 commit-msg hook

- A tracked POSIX script, LF by `.gitattributes`, runs `cargo xtask check-commits --message-file <path>`.
- `--message-file` MUST check the first non-blank, non-comment line with the same parser as `--range`, except that it accepts `fixup!`, `squash!`, `amend!` and `Merge ` subjects: the first three are squashed away before a merge and CI skips merge commits. A `Revert "..."` subject is rejected, as CI rejects it, and is reworded at commit time (my call). It fails closed if `xtask` does not build; `git commit --no-verify` skips it.
- `cargo xtask install-hooks` MUST copy only `commit-msg` into the repository's hooks directory, MUST NOT set `core.hooksPath`, and MUST refuse if `core.hooksPath` is set, if the target is a symlink, or if a different hook is already there. A file with its marker line is replaced, hand edits included, and the command says so (my call).
- Agents cannot run the install (`.git/hooks` is denied to them). CI's `check-commits` stays the gate.

## 5. Requirements

- **048-R1** `cargo xtask zizmor` MUST meet §4.1 and fail on a workflow that expands a pull request title inside `run:`.
- **048-R2** The `zizmor` job MUST be required through `ci-pass`, and the nightly MUST still be able to run `cargo xtask ci`.
- **048-R3** Lesson ci-3 MUST name `xtask/src/zizmor.rs` under `*Enforced by:*`.
- **048-R4** `cargo xtask coverage` MUST meet §4.2 and show a deliberately untested function as not covered.
- **048-R5** `cargo xtask mutants` MUST meet §4.3 and report a deliberately untested mutation as missed.
- **048-R6** The hook and `install-hooks` MUST meet §4.4; a non-conventional subject MUST be rejected at commit time.
- **048-R7** The log MUST record, for each `check-workflows` rule, whether zizmor's default persona flags a workflow that breaks it (input to #270).
- **048-R8** `CONTRIBUTING.md`, `xtask/README.md` and `CHANGELOG.md` MUST describe the new tools. `doctor` MUST report a missing or wrong-version zizmor as `FAIL`, and a missing cargo-llvm-cov, Docker or `commit-msg` hook as a warning (my call).

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, because `xtask` forbids it and nothing else changes.
- **Privilege and trust boundaries:** zizmor reads branch-controlled workflows offline with no token. Mutants run broken code, so they get the container of §4.3. A hook in `.git/hooks` cannot be changed by an agent, but it runs `xtask` from the working tree, so the maintainer's own commit runs branch code, as any `cargo xtask` does today.
- **Architecture portability:** host tools only; coverage and mutation testing do not reach bare-metal code.
- **Concurrency and memory ordering:** the watchdog only; no kernel code.
- **Interfaces and ABI:** none.
- **Goals and scenarios (ADR 0003):** no effect; developer tooling only.
- **Hardware and specification assumptions:** Docker Desktop on the Apple Silicon host; the container is Linux on aarch64.
- **Testing level:** host unit tests; the bad-input runs by hand; the CI job on the pull request.
- **Performance:** wall-clock of `coverage` and of one trial mutants run is logged.
- **Documentation:** as in 048-R8.
- **Policy changes:** one new CI-enforced check (zizmor), added to `CONTRIBUTING.md` "What CI enforces" (maintainer's decision, 2026-12-29).

## 7. Alternatives considered

- zizmor report-only: a finding would not block, so ci-3 would stay weak.
- Coverage in CI or nightly: CI time for a signal nobody gates on.
- Deferring mutation testing: lesson xtask-6 asks for it by hand today.
- husky: it sets `core.hooksPath` to `.husky/_` inside the repository, where an agent can write a `pre-push` hook that the sandbox-excluded `git push` would run; it also adds a Node dependency.
- A tracked hooks folder with `core.hooksPath`: the same escape.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | unit tests; a bad workflow in a scratch copy, output logged; `cargo xtask ci` |
| R2 | `check-workflows`; the pull request's `ci-pass`; a manual nightly run on the branch with reporting off, which the main session may dispatch (maintainer's approval, 2026-12-29) |
| R3 | `cargo xtask check-docs` |
| R4 | unit tests of the not-measured list; a temporary untested function, output logged |
| R5 | unit tests of the arguments and container command; the maintainer's `!` run at the review pause, repeated before the merge if a later fix changes `mutants` (my call), output logged |
| R6 | unit tests; a bad subject in a scratch clone, output logged |
| R7 | one scratch workflow per rule, results logged |
| R8 | `review-docs`; `cargo xtask doctor` output |

## 9. Done when

- [x] Each of the four has its decision, reason and evidence recorded (§1, §7; log).
- [ ] Each tool has been shown reporting its bad input, with the output in the log. Pending for `mutants`: shown on 4151996, to be repeated before the merge (§8 R5). zizmor, coverage and the hook were repeated on d90b0c0.
- [x] ci-3 has `*Enforced by:*` (`docs/lessons/ci.md`).
- [x] `cargo xtask ci` passes (local run, exit 0, 1447 tests with the ignored ones).

## 10. Open questions

None.

## 11. Prior art and sources

- zizmor: <https://docs.zizmor.sh/>
- cargo-llvm-cov: <https://github.com/taiki-e/cargo-llvm-cov>
- cargo-mutants: <https://mutants.rs/>
- husky's `index.js` and shim, read on 2026-12-29: <https://github.com/typicode/husky>
