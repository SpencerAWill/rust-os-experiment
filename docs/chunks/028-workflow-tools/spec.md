# 028: Workflow tools: chunk status, close-out, pr-body and a quiet CI wait

- **Status:** Draft (2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #161, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 900 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

Chunk 027 showed four steps of the loop that cost tokens or invite hand-made mistakes: waiting for CI, reconstructing the stage on `resume`, the close-out edits, and the pull request body. This chunk adds three `cargo xtask` commands (`chunk status`, `close-out`, `pr-body`), a structured review line in the log (`log review`), and a documented quiet CI wait, and moves the chunk skill's stages 5 to 7 and `resume` onto them. At the end each command runs against the finished chunk 027 and `resume`'s stage decision is a lookup.

## 2. Goals and non-goals

Goals:

- `resume` decides the stage from one command's output instead of four or five (closes G15 of the `light-tier` trial).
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

4.1 **`log review <agent> <b>/<s>/<n> ["<text>"] [--chunk <NNN>]`** appends one `done` entry whose text is `review <agent> <b>/<s>/<n>` and, if given, `: <text>`. `<agent>` is one of the nine reviewer or replay agent names (`review-code`, `review-security`, `review-docs`, `review-spec`, `review-conditional`, `review-sources`, `trial-replay`); `<b>/<s>/<n>` are three decimal counts (blockers, should-fix, nits). The rest follows `log <tag>` (limits, lock, symlink refusal, `--chunk`). It does not touch `## Metrics`.

4.2 **`chunk status [--chunk <NNN>]`** is read-only and offline (no `gh`, no network). It finds the chunk as `log` does and prints, one `key: value` per line: `chunk`, `branch`, `issue`, `spec` (the status word and date), `tier`, `plan` (status, steps ticked of total, first unticked), `commits` (count since the plan commit, or since `main` with no plan), `reviews` (the `review` lines of the log, one per line), `log` (status word), `uncommitted` (porcelain paths, each tagged with the plan step whose file list names it, or `stray`), `origin` (whether the branch is pushed, by `git ls-remote --heads origin <branch>`) and `stage:` (the inferred stage, with the rule that picked it). If a pull request may exist it prints the exact single `gh pr list --head <branch> --state all ...` command to run next; the command does not run it. Stage rules, in order: log status `Historical` and spec `Implemented` → `7 (merge)`; spec `Draft` → `1/2`; `Accepted` and no plan → `3`; unticked steps → `4`; all ticked and no `review` line → `5`; a `review` line and spec not `Implemented` → `6/7`.

4.3 **`close-out <NNN> --pr <n>`** sets, in the chunk folder, the spec status to `Implemented (PR #<n>, <date>)`, the plan status to `Historical: executed in PR #<n> (<date>); the spec and the code are authoritative`, and the log status to `Historical: PR #<n> (<date>)` (UTC date). It then reports without failing: unticked done-when items without a note; whether `CHANGELOG.md` has a line beginning `- <NNN> (#<issue>)`; the plan's Deviations section if empty; and each trial file whose `**Recorded:**` commit is in `git rev-list main..HEAD` and whose line lacks a `from pull/<n>/head` ref. It changes only the three status lines and refuses a symlinked file or folder ([xtask-18](../../lessons/xtask.md)). It does not add the `from` ref (trial files are under `.claude/skills`).

4.4 **`pr-body <NNN>`** prints Markdown to standard output: the `Chunk`, `Kind`, `Spec` and `Plan` lines from the spec header and folder; a `Reviews` list, one line per `review` entry (agent, counts, text); and a `Lessons` list, one line per `Lesson-outcome:` trailer in `git log main..HEAD` bodies, in the format of [docs/lessons/README.md](../../lessons/README.md#format). It prints `Walkthrough` and `Follow-ups` as a placeholder comment for the author. Text read from commits and the log is data: control and bidi characters are printed escaped ([xtask-10](../../lessons/xtask.md)), and no `@` mention or closing keyword is produced from it.

4.5 **Quiet CI wait.** No code. Stage 7 step 5 and `docs/workflow.md` say: run `gh pr checks <n> --required --watch` as a background command, alone and in plain form; on its notification read the exit status and the last 15 lines of its output file; then `gh pr view <n> --json headRefOid -q .headRefOid` for the SHA. (§8 R7 records that this was run.)

4.6 **Skill and workflow edits.** `SKILL.md` `resume` steps 1 to 4 start from `chunk status`; stage 5 step 7 logs each result with `log review`; stage 7 steps 2, 3 and 5 use `pr-body`, `close-out` and the background wait; `docs/workflow.md`, `xtask/README.md` and `docs/chunks/_template/log.md` describe them; the `resume` skill trial replays with G15 closed. These files are under `.claude/skills`, which a sandboxed agent cannot write: see §10.

## 5. Requirements

- **028-R1** `log review` MUST append exactly one `done` entry of the form in 4.1 and MUST reject an unknown agent, a malformed count triple and anything `log <tag>` rejects, writing nothing.
- **028-R2** `chunk status` MUST NOT write any file or run `gh`, and MUST print every key of 4.2.
- **028-R3** `chunk status` MUST infer the stage by the rules of 4.2, and MUST tell stage 5 from stage 6 by the presence of a `review` line.
- **028-R4** `close-out` MUST change only the three status lines, MUST refuse a symlink, and MUST be idempotent for the same `--pr`.
- **028-R5** `close-out` MUST report each unmet check of 4.3 and MUST exit non-zero if it could not set a status line.
- **028-R6** `pr-body` MUST derive Reviews only from `review` log entries and Lessons only from `Lesson-outcome:` trailers, and MUST escape control and bidi characters.
- **028-R7** The quiet CI wait of 4.5 MUST be run once against a real pull request and its output size and exit status recorded in `log.md`.
- **028-R8** Each command MUST have unit tests that fail for the reason they name, including a CRLF log and a symlinked folder, and a `README` row in `xtask/README.md`.
- **028-R9** Each command MUST be run against the finished chunk 027 (`--chunk 027` for the log commands; `close-out` on a scratch copy) and the result recorded in `log.md`.
- **028-R10** After the skill edits, `resume` MUST NOT read the stage from a text search of the log, and the `resume` trial MUST replay with G15 closed.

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
| R10 | review of the diff and the replay of the `resume` trial |

## 9. Done when

- [ ] The four commands exist with tests and `xtask/README.md` rows.
- [ ] Stages 5 to 7, `resume`, the workflow and the log template use them.
- [ ] The CI wait recipe is in stage 7 and was run once.
- [ ] Each command was run against chunk 027.
- [ ] `resume` trial replays with G15 closed.
- [ ] `cargo xtask ci` passes.

## 10. Open questions

- **Skill files.** `.claude/skills/**` and `.claude/settings.json` are not writable by a sandboxed agent. Who applies §4.6's skill edits and the allow rules: the maintainer by hand from a patch the builder writes under the chunk folder, or a one-time relaxation?
- **Old logs.** Should `chunk status` count a legacy free-text review line, or only `review` lines (chunks before 028 are all merged)? Recommended: only `review` lines.
- **Scope.** Is one L chunk right for four commands plus the skill moves, or should the skill moves be a second chunk? Recommended: one.
