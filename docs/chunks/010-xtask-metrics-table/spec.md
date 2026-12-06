# 010: cargo xtask metrics

- **Status:** Draft (2026-12-06)
- **Kind:** build · **Milestone:** M1 (research and architecture decisions) · **Depends on:** #34 (merged: the `## Metrics` block) · **Decides:** no ADR
- **Issue:** #40
- **Estimated size:** about 450 changed lines, excluding tests

## 1. Summary

`cargo xtask metrics` prints one row per chunk: the review counts from the chunk's `## Metrics` block in `log.md`, and wall-clock time per stage from the timestamps of the chunk's commits. Per-chunk blocks only help when compared across chunks, and no stage time is recorded anywhere today. At the end, `cargo xtask metrics` prints a row for every chunk folder, with `-` wherever a value was not recorded.

## 2. Goals and non-goals

Goals:

- One command, one table, one row per `docs/chunks/<NNN>-*` folder, in number order.
- Stage times from commit timestamps; the plan pause and the go-ahead wait reported apart from the stages.
- A value that cannot be read prints `-`; it is never guessed ([log template](../_template/log.md): "absent means not recorded").

Non-goals: token usage (#41); active (non-idle) time; writing or fixing any `log.md`; changing the commit conventions of the stages (no trailer, decided in brainstorm).

## 4. Reference-level design

### 4.1 Command line

`cargo xtask metrics [--fetch]`. `--fetch` runs `git fetch origin` for each merged chunk's `pull/<n>/head` ref that is not yet local (needs the network; the plain command is offline). Any other argument is an error. The output goes to stdout, so it can be piped.

### 4.2 Review counts (from `log.md`)

For each chunk folder, read `log.md`, take the fenced `toml` block under `## Metrics` and parse it. Columns: review rounds (sum of `[rounds]`), findings `blocker`, `should_fix`, `nit` (sum over the kinds in `[findings.*]`), `lesson_covered.count`, `simplify.lines`. A folder with no block, an unparsable block or a missing key prints `-` for those columns, and a note under the table names the chunk and the reason. `backfilled = true` marks the row with `*` (counts reconstructed from the PR text, not recorded live).

### 4.3 Stage times (from commits)

The commit list of a chunk is, in order of preference: (a) `refs/pull/<n>/head` of the pull request named by the log's `Historical: PR #<n>` status line, first-parent from that head back to its merge base with `origin/main`; (b) for the chunk whose `spec.md` this checkout's branch added (an open chunk), `origin/main..HEAD`; (c) none, and the stage columns print `-`. A commit's time is its committer date.

Stage ends are found by subject, with the table in code `STAGES`, each an anchored pattern over the subject with its ` (#<issue>)` suffix removed:

| Stage | Ends at the last commit whose subject matches |
|---|---|
| spec (brainstorm and grill) | `docs: accept the .* spec` |
| plan | `docs: add the .* plan` |
| work | the last commit before the simplify commit that is not a `docs:` log or lessons commit (the last step commit) |
| review | `refactor: simplify` is review's start; review ends at the last `fix:` or `docs: record the lessons` predecessor, i.e. the commit before the lessons commit |
| compound | `docs: record the lessons of chunk` |
| close-out | `docs: close out chunk` |

Each stage's duration is its end time minus the previous stage's end time; the first stage starts at the chunk's claim commit (`docs: start chunk`). The first-listed stage that cannot be found prints `-`, and so does the stage after it (its start is unknown); the later stages are measured from the last found end. Two waits are separate columns, not part of any stage: **plan pause**, from the plan commit to the first step commit; **go-ahead**, from the close-out commit to the merge (the squash commit on `main` whose subject ends ` (#<n>)`, found by the PR number). The spec-approval wait is inside spec and cannot be separated; the output's footer says so.

Durations print as `1h05m`, `12m`, `3d02h`, or `-`.

### 4.4 Output

A plain-text table, columns separated by two spaces, left-aligned chunk id then right-aligned numbers, then the notes. No colours. The chunk id is the folder number and slug; the roadmap name (`M1.7`) is not used because the folder is the identifier.

## 5. Requirements

- **010-R1** `metrics` MUST print one row per `docs/chunks/<NNN>-*` folder, ordered by number.
- **010-R2** The review columns MUST come from the chunk's `## Metrics` TOML block; an absent block or key MUST print `-`, not `0`.
- **010-R3** A backfilled block MUST be marked in its row.
- **010-R4** Stage durations MUST be computed from commit committer dates and the subject table of §4.3; an unmatched stage MUST print `-` and MUST NOT be estimated.
- **010-R5** The plan pause and the go-ahead wait MUST be reported in their own columns, and the footer MUST say the spec-approval wait is inside the spec stage.
- **010-R6** Without `--fetch`, `metrics` MUST NOT use the network; with it, it MUST fetch only `pull/<n>/head` refs from `origin`.
- **010-R7** The command MUST be read-only: it MUST NOT write to the repository, its refs apart from the fetched `pull/<n>/head` refs, or any file.
- **010-R8** `metrics` MUST exit non-zero only for a usage error or when it cannot run git or read `docs/chunks/`; unreadable per-chunk data is a note, not a failure.
- **010-R9** `xtask/README.md` MUST list the command; no existing check changes.

## 6. Cross-cutting concerns

- **`unsafe`:** none (`xtask` forbids it).
- **Privilege and trust boundaries:** finds the repository root with `git rev-parse --show-toplevel`, not the current directory (xtask-1); reads `log.md` files and git history of this repository; log text and commit subjects are data, parsed, never executed. `--fetch` passes only a number it parsed as digits to git, never a string from a log, as an argument after `--`.
- **Architecture portability:** n/a, a host tool.
- **Concurrency and memory ordering:** n/a.
- **Interfaces and ABI:** the table is for people; its columns are not a stable format.
- **Goals and scenarios (ADR 0003):** no effect: a process tool, no design of the OS.
- **Hardware and specification assumptions:** git on the PATH; `origin` points at this repository.
- **Testing level:** host unit tests over string fixtures (each also run on a CRLF copy, xtask-2) for the log parser, the subject table and duration maths, each test checked against a mutation (xtask-6); one test over a fixture git repository built in `$TMPDIR` for the commit walk.
- **Performance:** n/a; it runs `git log` once per chunk.
- **Documentation:** `xtask/README.md` command table; `CHANGELOG.md`.
- **Policy changes:** none.

## 7. Alternatives considered

- **Local history only:** merged chunks would show no stage times, since squash merges drop their stage commits. Rejected by the maintainer.
- **Dates in `log.md`:** day precision only. Rejected.
- **A `Stage:` commit trailer:** sturdier, but changes the process files and only helps later chunks. Rejected by the maintainer; revisit if subject drift breaks the table.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 010-R1, R2, R3 | unit tests over fixture `log.md` strings: full block, no block, missing key, backfilled |
| 010-R4, R5 | unit test over a fixture repository with one commit per stage subject; one with a missing stage |
| 010-R6, R7 | test that the argument parser rejects other flags; fetch ref names built only from digits; review that no command writes |
| 010-R8 | unit test: an unreadable block gives a note and exit 0 |
| 010-R9 | `cargo xtask check-docs` and `cargo xtask ci` |
| All | `cargo xtask metrics` run on this repository lists chunks 000 to 010 |

## 9. Done when

- [ ] `cargo xtask metrics` prints a row for each chunk folder (000 to 010)
- [ ] `cargo xtask metrics --fetch` fetches a missing PR head ref and fills in that chunk's stage times
- [ ] documented in `xtask/README.md` and `CHANGELOG.md`
- [ ] `cargo xtask ci` passes

## 10. Open questions

None.

## 11. Prior art and sources

None; this is repository tooling.
