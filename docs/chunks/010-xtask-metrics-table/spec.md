# 010: cargo xtask metrics

- **Status:** Implemented (PR #79, 2026-12-06)
- **Kind:** build · **Milestone:** M1 (research and architecture decisions) · **Depends on:** #34 (merged: the `## Metrics` block) · **Decides:** no ADR
- **Issue:** #40
- **Estimated size:** about 450 changed lines, excluding tests

## 1. Summary

`cargo xtask metrics` prints one row per chunk: the review counts from the chunk's `## Metrics` block in `log.md`, and wall-clock time per stage from the timestamps of the chunk's commits. Per-chunk blocks only help when compared across chunks, and no stage time is recorded anywhere today.

## 2. Goals and non-goals

Goals:

- One command, one table, one row per `docs/chunks/<NNN>-*` folder, in number order.
- Stage times from commit timestamps; the plan pause and the go-ahead wait reported apart from the stages.
- A value that cannot be read prints `-`; it is never guessed ([log template](../_template/log.toml): "absent means not recorded").

Non-goals: token usage (#41); active (non-idle) time; writing or fixing any `log.md`; changing the commit conventions of the stages (no trailer, decided in brainstorm).

## 4. Reference-level design

### 4.1 Command line

`cargo xtask metrics [--fetch]`. `--fetch` fetches `origin main` and each merged chunk's `pull/<n>/head` ref that is not yet local (needs the network; the plain command is offline). Any other argument is an error. The output goes to stdout, so it can be piped.

### 4.2 Review counts (from `log.md`)

For each chunk folder, read `log.md`, take the fenced `toml` block under `## Metrics` and parse it. Columns: review rounds (sum of `[rounds]`), findings `blocker`, `should_fix`, `nit` (sum over the seven review kinds of the log template and any extra `[findings.*]`), `lesson_covered.count`, `simplify.lines`. A folder with no block, an unparsable block or a missing key prints `-` for those columns, and a note under the table names the chunk and the reason. `backfilled = true` marks the row with `*` (counts reconstructed from the PR text, not recorded live).

### 4.3 Stage times (from commits)

The commit list of a chunk is, in order of preference: (a) `refs/pull/<n>/head` of the pull request named by the log's `Historical: PR #<n>` status line, first-parent from that head back to its merge base with `origin/main` (a PR merged with a merge commit, only chunk 000 (PR #1) today, has its head already on `origin/main`, so the range is empty; then the commits reachable from the head and not from `origin/main`, first-parent only, are used); (b) for a chunk whose log status is `Living` (an open chunk), `origin/main..HEAD`; (c) none, and the stage columns print `-`. A commit's time is its committer date.

Stage ends are found by subject, with named patterns in code (`START` to `CLOSE` in `xtask/src/metrics.rs`), each a glob over the subject with its ` (#<issue>)` suffix removed and one `*` where real subjects carry more (the start, lessons and close-out subjects end in the chunk number):

| Stage | Starts at | Ends at |
|---|---|---|
| spec (brainstorm, grill) | `docs: start chunk*` | `docs: accept the * spec` |
| plan | spec's end | `docs: add the * plan` |
| work | plan's end | the commit just before `refactor: simplify` |
| review | work's end | the commit just before `docs: record the lessons of chunk *` |
| compound | review's end | `docs: record the lessons of chunk *` |
| close-out | compound's end | `docs: close out chunk *` |

Subjects are compared after removing every trailing ` (#<n>)` suffix. If a pattern matches several commits, the last one counts. If no `refactor: simplify` commit exists (research chunks, or a simplify pass that changed nothing), work and review are `-`. A further column, **work+review**, runs from the plan commit to the commit just before `docs: record the lessons of chunk`; it needs no simplify commit, so every chunk with a plan and a lessons commit has it, and for a build chunk it equals work plus review.

A stage's duration is its end time minus its start time. A stage whose start or end cannot be found prints `-`; it never borrows another commit. Two waits get their own columns: **plan pause**, from the plan commit to the first step commit; **go-ahead**, from the close-out commit to the merge (the squash commit on `main` whose subject ends ` (#<n>)`, found by the PR number). The plan pause is an "of which" part of work (work starts at the plan commit), not extra time. The spec-approval wait is inside spec and the pause before review is inside review; neither can be separated, and the footer says so *(main session's call)*. The merge is found on `origin/main`, first-parent: the commit whose subject ends ` (#<n>)`, or is `Merge pull request #<n> from ...` (chunk 000 predates squash merges). The close-out subject `docs: close out chunk <NNN>` is not defined in `stages/7-close-out.md`; this chunk matches it as practised (chunks 007 to 009) and changes no process file, so a chunk that deviates prints `-` *(main session's call)*.

Durations print as `1h05m`, `12m`, `3d02h`, or `-`.

### 4.4 Output

A plain-text table, columns separated by two spaces, left-aligned chunk id then right-aligned numbers, then the notes. No colours. The chunk id is the folder number and slug; the roadmap name (`M1.7`) is not used because the folder is the identifier.

## 5. Requirements

- **010-R1** `metrics` MUST print one row per `docs/chunks/<NNN>-*` folder, ordered by number.
- **010-R2** The review columns MUST come from the chunk's `## Metrics` TOML block; an absent block or key MUST print `-`, not `0`.
- **010-R3** A backfilled block MUST be marked in its row.
- **010-R2a** For a kind with `rounds.<kind> = 0`, a missing `[findings.<kind>]` counts as 0 findings (*main session's call*). For any other kind (rounds above 0 or not recorded) a missing table makes the findings columns `-`, and a note names the kind.
- **010-R4** Stage durations MUST be computed from commit committer dates and the subject table of §4.3; an unmatched stage MUST print `-` and MUST NOT be estimated.
- **010-R4a** The `work+review` column MUST be computed without the simplify commit.
- **010-R5** The plan pause and the go-ahead wait MUST be reported in their own columns, and the footer MUST say the spec-approval wait is inside the spec stage.
- **010-R6** Without `--fetch`, `metrics` MUST NOT use the network; with it, it MUST fetch only `main` and `pull/<n>/head` refs from `origin`.
- **010-R7** The command MUST be read-only: it MUST NOT write to the repository, its refs apart from the fetched `pull/<n>/head` refs and `refs/remotes/origin/main` (`--fetch` only), or any file other than the objects git fetches and the caches it derives from them (a commit-graph, when the user's git config asks for one).
- **010-R8** `metrics` MUST exit non-zero only for a usage error or when it cannot run git or read `docs/chunks/`; unreadable per-chunk data is a note, not a failure.
- **010-R9** `xtask/README.md` MUST list the command; no existing check changes.

## 6. Cross-cutting concerns

- **`unsafe`:** none (`xtask` forbids it).
- **Privilege and trust boundaries:** finds the repository root with `git rev-parse --show-toplevel`, not the current directory (xtask-1); reads `log.md` files and git history of this repository; log text and commit subjects are data, parsed, never executed. `--fetch` passes only a number it parsed as digits to git, never a string from a log, as an argument after `--`.
- **Architecture portability:** n/a, a host tool.
- **Concurrency and memory ordering:** n/a.
- **Interfaces and ABI:** the table is for people; its columns are not a stable format.
- **Goals and scenarios (ADR 0003):** no effect: a process tool, no design of the OS.
- **Hardware and specification assumptions:** git on the PATH (a git with `--exclude-first-parent-only` for a chunk merged with a merge commit; 2.38 is the version the code's note names, unverified); `origin` points at this repository.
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
| 010-R4, R4a, R5 | unit test over a fixture repository with one commit per stage subject; one with a missing stage; one with no simplify commit (research shape), where work and review are `-` and work+review is present |
| 010-R6, R7 | test that the argument parser rejects other flags; fetch ref names built only from digits; review that no command writes |
| 010-R8 | unit test: an unreadable block gives a note and exit 0 |
| 010-R9 | `cargo xtask check-docs` and `cargo xtask ci` |
| All | `cargo xtask metrics` run on this repository lists chunks 000 to 010 |

## 9. Done when

- [x] `cargo xtask metrics` prints a row for each chunk folder (000 to 010) (run on def6305: rows 000 to 010)
- [x] `cargo xtask metrics --fetch` fetches a missing PR head ref and fills in that chunk's stage times (run for real: chunks 006 to 009 filled; fixture test for the fetch)
- [x] documented in `xtask/README.md` and `CHANGELOG.md`
- [x] `cargo xtask ci` passes (exit 0 on def6305; CI on the PR pending)

## 10. Open questions

None.

## 11. Prior art and sources

None; this is repository tooling.
