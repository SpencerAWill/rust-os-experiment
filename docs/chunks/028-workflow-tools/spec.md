# 028: Workflow tools: chunk status, close-out, pr-body and a quiet CI wait

- **Status:** Implemented (PR #168, 2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #161, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 900 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

Chunk 027 showed four steps of the loop that cost tokens or invite hand-made mistakes: waiting for CI, reconstructing the stage on `resume`, the close-out edits, and the pull request body. This chunk adds three `cargo xtask` commands (`chunk status`, `close-out`, `pr-body`), a structured review line in the log (`log review`), and a documented quiet CI wait, and moves the chunk skill's stages 5 to 7 and `resume` onto them. At the end each command runs against the finished chunk 027 and `resume`'s stage decision is a lookup.

## 2. Goals and non-goals

Goals:

- `resume` gathers its facts and decides the stage from one command's output instead of four or five. G15 of `light-tier.md` (the log search could not show review results) is already closed by 72d5190; this chunk removes the cause, that the review results are free-text `done` lines, and records the remaining gap as a new one (G16, §4.6).
- Close-out's mechanical edits (three status lines, done-when and changelog checks, the trial `from` refs to add) are one command.
- The pull request's Reviews and Lessons sections are drafted from the log and the commit trailers, so they cannot drift from them.
- A CI wait that prints each check state once instead of a table every 10 seconds.

Non-goals:

- A command that edits files under `.claude/skills` (the sandbox forbids it), or that writes the Walkthrough or any review text.
- A command that merges, pushes or calls `gh` (`gh` is sandbox-excluded only when run alone, so a sandboxed xtask command cannot call it; [tooling-16](../../lessons/tooling.md)).
- A `cargo xtask` wrapper for the CI wait, and any change to `excludedCommands`: a wrapper would run repository code outside the sandbox ([tooling-17](../../lessons/tooling.md)).
- Recording review counts in `## Metrics` automatically from `log review` (stage 5 step 7 keeps doing that by hand; a later chunk can join them).

## 3. Guide-level explanation

```sh
cargo xtask chunk status            # stage, and the facts it rests on
cargo xtask log review review-code 0/2/3 "two should-fix fixed in 4e1c9a2"
cargo xtask close-out 028 --pr 170  # set statuses, report what still needs a hand
cargo xtask pr-body 028             # draft the Chunk, Reviews and Lessons parts
```

For the CI wait, stage 7 step 5 runs `gh pr checks <n> --required --watch` as a background command (alone, plain form: `gh pr *` is already excluded), is notified when it exits, and reads the exit status and the last lines of its output, not the repeats.

## 4. Reference-level design

4.1 **`log review <agent> <b>/<s>/<n> ["<text>"] [--chunk <NNN>]`** appends one `done` entry whose text is `review <agent> <b>/<s>/<n>` and, if given, `: <text>`. `<agent>` is one of the seven reviewer or replay agent names (`review-code`, `review-security`, `review-docs`, `review-spec`, `review-conditional`, `review-sources`, `trial-replay`; the file names of `.claude/agents/`); the perspective of a `review-conditional` run goes in `<text>`; `<b>/<s>/<n>` are three decimal counts (blockers, should-fix, nits). The rest follows `log <tag>` (limits, lock, symlink refusal, `--chunk`). It does not touch `## Metrics`.

4.2 **`chunk status [--chunk <NNN>]`** is read-only and offline (no `gh`, no network). It finds the chunk as `log` does and prints, one `key: value` per line: `chunk`, `branch`, `issue`, `spec` (the status word and date), `tier`, `plan` (status, steps ticked of total, first unticked), `commits` (count since the plan commit, or since `main` with no plan), `reviews` (the `review` lines of the log, one per line), `log` (status word), `uncommitted` (porcelain paths, each tagged with the plan step whose file list names it, or `stray`), `origin` (whether the branch is pushed, by `git ls-remote --heads origin <branch>`) and `stage:` (the inferred stage, with the rule that picked it). If the branch name matches `^chunk/[0-9]+-[a-z0-9-]+$` it prints the exact single `gh pr list --head <branch> --state all ...` command to run next, else `stage: unknown` ([xtask-10](../../lessons/xtask.md)); it does not run it. `chunk status` replaces the fact-gathering of `resume` steps 1, 3 and 4; the claim, fork and merged-head checks of step 2 stay in the skill (tooling-19). Stage rules, in order: spec `Implemented` and log `Historical` → `7: close-out done; run the gh command to tell waiting from merged`; spec `Implemented` and log not `Historical` → `7: close-out unfinished`; spec `Draft` → `1/2`; `Accepted` and no plan → `3`; unticked steps → `4`; all ticked and no `review` line → `5`; a `review` line and spec `Accepted` → `6, or 7 before the close-out commit` (the `gh` command tells which); anything else → `unknown: <the facts>`. Only `review` lines count: a legacy free-text review line is not counted (every earlier chunk is merged).

4.3 **`close-out <NNN> --pr <n>`** sets, in the chunk folder, the spec status to `Implemented (PR #<n>, <date>)`, the plan status to `Historical: executed in PR #<n> (<date>); the spec and the code are authoritative`, and the log status to `Historical: PR #<n> (<date>)` (UTC date). It then reports without failing: unticked done-when items without a note; whether `CHANGELOG.md` has a line beginning `- <NNN> (#<issue>)`; the plan's Deviations section if empty; and each trial file whose `**Recorded:**` commit is in `git rev-list main..HEAD` and whose line lacks a `from pull/<n>/head` ref. A status line that already holds this `--pr` keeps its date, so a second run on another day changes nothing. It changes only the three status lines and refuses a symlinked file or folder ([xtask-18](../../lessons/xtask.md)). It does not add the `from` ref (trial files are under `.claude/skills`).

4.4 **`pr-body <NNN>`** prints Markdown to standard output: the `Chunk`, `Kind`, `Spec` and `Plan` lines from the spec header and folder; a `Reviews` list, a flat one line per `review` entry (agent, counts, text; the author sorts them under the template's rows and writes `n/a` for the rest); and a `Lessons` list, one line per `Lesson-outcome:` trailer in `git log main..HEAD` bodies, keeping only the lesson ID or file and the outcome word (`added`, `edited`, `recurred`), as `resume` does ([stage 6](../../../.claude/skills/chunk/stages/6-compound.md), [tooling-8](../../lessons/tooling.md)); a trailer that does not parse is listed by its commit hash with `unparsed`. It prints `Walkthrough` and `Follow-ups` as a placeholder comment for the author. Text read from commits and the log is data: control and bidi characters are printed escaped ([xtask-10](../../lessons/xtask.md)), and no `@` mention or closing keyword is produced from it.

4.5 **Quiet CI wait.** No code. Stage 7 step 5 and `docs/workflow.md` say: run `gh pr checks <n> --required --watch` as a background command, alone and in plain form; on its notification read the exit status and the last 15 lines of its output file; then `gh pr view <n> --json headRefOid -q .headRefOid` for the SHA. (§8 R7 records that this was run.)

4.6 **Skill and workflow edits.** `SKILL.md` `resume` steps 1 to 4 start from `chunk status`; stage 5 step 7 logs each result with `log review`; stage 7 steps 2, 3 and 5 use `pr-body`, `close-out` and the background wait; `docs/workflow.md`, `xtask/README.md` and `docs/chunks/_template/log.md` describe them; a new gap G16 (`resume` gathered the stage from several commands and a text search) is recorded in `light-tier.md` Scenario C and closed by this chunk, and `light-tier.md` and `chore-lane-m02.md` are replayed for their `resume` scenarios. These files are under `.claude/skills` or are `.claude/settings.json`, which a sandboxed agent cannot write, so they are delivered as `skill-edits.patch` for the maintainer to apply (§10); the `settings.json` part adds `Bash(cargo xtask chunk *)`, `Bash(cargo xtask close-out *)` and `Bash(cargo xtask pr-body *)` and nothing else.

## 5. Requirements

- **028-R1** `log review` MUST append exactly one `done` entry of the form in 4.1 and MUST reject an unknown agent, a malformed count triple and anything `log <tag>` rejects, writing nothing.
- **028-R2** `chunk status` MUST NOT write any file or run `gh`, and MUST print every key of 4.2.
- **028-R3** `chunk status` MUST infer the stage by the rules of 4.2, and MUST tell stage 5 from stage 6 by the presence of a `review` line.
- **028-R4** `close-out` MUST change only the three status lines, MUST refuse a symlink, and MUST be idempotent for the same `--pr`.
- **028-R5** `close-out` MUST report each unmet check of 4.3 and MUST exit non-zero if it could not set a status line.
- **028-R6** `pr-body` MUST derive Reviews only from `review` log entries and Lessons only from `Lesson-outcome:` trailers, and MUST escape control and bidi characters.
- **028-R7** The quiet CI wait of 4.5 MUST be run once against a real pull request and its output size and exit status recorded in `log.md`.
- **028-R8** Each command MUST have unit tests that fail for the reason they name, including a CRLF log and a symlinked folder, and a `README` row in `xtask/README.md`.
- **028-R9** Each command MUST be run against the finished chunk 027 and the result recorded in `log.md` with the commit it ran on: `chunk status --chunk 027` and `pr-body 027` read it in place (the branch, commit and uncommitted lines describe this branch and are labelled so), while `log review` and `close-out` run on a copy of 027's folder in the scratchpad, since the original is merged history.
- **028-R10** After the skill edits, `resume` MUST NOT read the stage from a text search of the log, and the `light-tier` and `chore-lane-m02` trials MUST replay with G16 closed and no reopened gap.

## 6. Cross-cutting concerns

- **`unsafe`:** none; `xtask` forbids it.
- **Privilege and trust boundaries:** the commands run sandboxed and read the repository, which an agent can write. Log, commit and trailer text is data (escaped, never run). Paths come from git or from the chunk folder, as literals ([xtask-17](../../lessons/xtask.md)). Nothing runs outside the sandbox and `excludedCommands` is unchanged.
- **Architecture portability:** n/a, host tooling only.
- **Concurrency and memory ordering:** `log review` and `close-out` write through `log`'s locked edit; `chunk status` and `pr-body` only read.
- **Interfaces and ABI:** the `review` log line format of 4.1 is the one new interface; older logs have free-text review lines, which `chunk status` does not count (§10).
- **Goals and scenarios (ADR 0003):** no effect: workflow tooling.
- **Hardware and specification assumptions:** `gh pr checks --watch` and `--json` cannot be combined (checked, 2026-12-18: "cannot use `--watch` with `--json` flag"); exit code 8 means checks pending.
- **Testing level:** host unit tests, plus the runs of R7 and R9.
- **Performance:** the CI wait's printed size, against the roughly 10k tokens of chunk 027.
- **Documentation:** `xtask/README.md` rows, `docs/workflow.md`, the skill files, the log template, `CHANGELOG.md`.
- **Policy changes:** a new `settings.json` allow rule for the new commands (maintainer's file); no ADR, no CI-enforced rule changes.

## 7. Alternatives considered

- **A `cargo xtask ci-wait` wrapper in `excludedCommands`.** Rejected: it runs repository code, compiled from a tree the agent writes, outside the sandbox with `gh`'s credentials.
- **Polling with `gh pr checks --json --jq` on a timer.** Rejected for the background watch: `--watch` and `--json` cannot be combined, and the poll needs a wait between calls that the sandbox does not give a foreground command.
- **A `review` tag instead of a `done` line with a prefix.** Rejected: a tag changes `log`'s tag list, `show`, the template and every reader; a prefix keeps `show --tag done` working.
- **`pr-body` writing the pull request through `gh`.** Rejected: `gh` cannot run from a sandboxed command.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | unit tests of `log::review` (accept, each rejection, nothing written) |
| R2 | unit test that status leaves the tree byte-identical; a source check that no `gh` is spawned |
| R3 | unit tests, one per stage rule of 4.2 |
| R4 | unit tests: one line changed per file, a second run is a no-op, a symlinked folder is refused |
| R5 | unit tests of each report and of the failure exit |
| R6 | unit tests with a trailer and a log line holding control and bidi characters |
| R7 | one background `gh pr checks --watch` run, size and exit recorded in `log.md` |
| R8 | `cargo xtask test`; `check-docs` for the README |
| R9 | the runs against chunk 027, in `log.md` with the commit they ran on |
| R10 | review of the diff and the replays of `light-tier` and `chore-lane-m02` |

## 9. Done when

- [x] The four commands exist with tests and `xtask/README.md` rows. (758 tests in `cargo xtask ci`; rows in `xtask/README.md`.)
- [x] Stages 5 to 7, `resume`, the workflow and the log template use them. (`skill-edits*.patch` applied; `docs/workflow.md` Resuming bullet.)
- [ ] The CI wait recipe is in stage 7 and was run once. (Pending: it runs on PR #168 after the go-ahead; its size and exit are logged in the follow-up commit.)
- [x] Each command was run against chunk 027. (Outputs in `attachments/r9-*.txt`, `r9b-prbody028.txt`; `log review` and `close-out` on a scratch copy of 027, `r9c-scratch.txt`.)
- [x] `light-tier` and `chore-lane-m02` replay with G16 closed. (Round 2 replays at 9973892: G1 to G16 closed; new gaps G17 closed by 12c46a8, G20 open with #166.)
- [x] `cargo xtask ci` passes. (Exit 0 on 802399c plus the log commit that followed; docs and log only after it.)

## 10. Open questions

None. Decided with the maintainer (2026-12-18): the edits to `.claude/skills/**`, the `light-tier` trial and `.claude/settings.json` are written by a builder as one patch, `skill-edits.patch` in the chunk folder, and the maintainer applies it with `git apply` at the work stage; the main session then verifies the result, commits it and replays the trials (R10). The chunk stays one L chunk. Only `review` lines count in `chunk status` (§4.2).
