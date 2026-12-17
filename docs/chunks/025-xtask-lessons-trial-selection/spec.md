# 025: xtask lessons and trial selection

- **Status:** Implemented (PR #153, 2026-12-17)
- **Kind:** build · **Milestone:** M3 (exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #136
- **Estimated size:** about 300 changed lines of Rust, excluding tests, and about 60 of Markdown

## 1. Summary

Two steps of the chunk loop have one right answer and are done by a model today: which lessons apply to a set of paths (a `lessons-researcher` dispatch) and which skill trials to replay for a diff (prose in stage 5). This chunk adds `cargo xtask lessons <paths...>` and `cargo xtask trials [<paths...>]`, points the skill and stages at them, and removes the `lessons-researcher` agent. At the end both commands run on the last three chunks' paths and the skill never dispatches the agent.

## 2. Goals and non-goals

Goals:

- `lessons` prints the lessons whose file's `applies_to` matches any given path, using the glob matcher and lesson parser `check-docs` already has.
- `trials` prints the trials to replay for a set of changed paths, by the rule stage 5 step 2 states.
- The chunk skill and its stages call the commands, and the main session picks the IDs that bear on the chunk from the printed candidates, and nothing refers to `lessons-researcher` afterwards.

Non-goals:

- The chunk number and resume folder lookups ([#51](https://github.com/SpencerAWill/rust-os-experiment/issues/51)).
- Changing the lesson or trial file format, or `applies_to` and `**Reads:**` semantics.
- Judging which matched lessons bear on a chunk's topic: the command lists every lesson of a matching file and the reader skips the rest. (Maintainer's decision, 2026-12-15; the agent's topic filter is the part that goes.)
- Replaying trials: `trials` selects them; `trial-replay` still replays.

## 4. Reference-level design

### 4.1 `cargo xtask lessons <paths...>`

- Finds the repository root itself ([xtask-1](../../lessons/xtask.md)), reads each `docs/lessons/*.md` except `README.md`, and takes its `applies_to` globs.
- An argument is a repository-relative path or a glob in the `check-docs` subset (`*`, `?`, `**`). A file matches when any argument matches any of its globs, as a literal path (so a new, untracked file matches) or, for an argument with a glob character, when any tracked file it expands to does (`git ls-files`) or its own text matches the lesson glob (`docs/chunks/**` against `docs/**`). My call: both readings, because specs list new files and globs.
- Output, in file-name order: a line with the lesson file's path, then one line per lesson in it, `<id>: <summary>`, where the summary is the lesson text after its ID, cut at its first `*Why:*` or at 160 characters, whichever comes first (*main session's call*; no sentence splitting, since lesson text holds `.` in code spans and file names). With no match, the single line `no lessons apply`. Exit 0 on any run that read the lessons; a malformed lesson file or no argument is an error naming the file or the usage.
- Argument text is data: an argument is never run, and a malformed one (empty, absolute, containing `..`, containing a `.` segment, starting with `!` or `-`, or containing `[`, `]`, `{`, `}` or `**` inside a segment) is an error before anything is read.

### 4.2 `cargo xtask trials [<paths...>]`

- Selects every `.claude/skills/<skill>/trials/<name>.md` such that a path is under `.claude/skills/<skill>/` or matches one of the trial's `**Reads:**` globs. Paths are the arguments, with the argument rules of 4.1 (one shared parser; *main session's call*); with none, the output of `git diff --no-renames --name-only -z main...HEAD` (my call: the range stage 5 and the chore lane use, so the default is the case in use), whose paths are literal file names, neither checked as arguments nor expanded (amended in stage 5, round 2: a legal name such as `notes[1].md` must not fail the run).
- Output: one trial path per line, sorted; when its `**Recorded:**` line has a `from <ref>` the line is `<path>\tfetch <ref>`, since stage 5 step 2 says to `git fetch origin <ref>` before the replay. A `from` ref that fails the `check-docs` safe-ref rule fails the whole run with a message naming the trial and prints no list, so no unchecked text reaches a later `git fetch` ([xtask-10](../../lessons/xtask.md), [tooling-8](../../lessons/tooling.md); *main session's call*). With no trial, `no trials to replay`.
- A change that only adds or edits a trial selects its skill's trials through the first condition, as stage 5 says.

### 4.3 Documents

- **Who selects IDs (maintainer's decision, 2026-12-15).** `lessons` prints candidates. The main session reads the summaries and logs, in stage 1's `lessons:` line and the plan's Lessons section, only the IDs that bear on the chunk or chore; those IDs go to the grill's `spec-reader`, the builders and the reviewers. Stages 1 and 3 and chore step 3 say so (replacing the topics input of the dispatch), and `docs/chunks/_template/plan.md` §4 keeps its followed or deviated marks for the selected IDs only.
- `.claude/skills/chunk/SKILL.md` (chore step 3, and the chore `resume` paragraph, which passes its paths to `trials` explicitly because it diffs against `origin/main`), stages 1 and 3, and stage 5 steps 2 and 5 call `lessons` and `trials` in place of the dispatch and the prose rule. The agent file `.claude/agents/lessons-researcher.md` is deleted, its row leaves the roles table and its mentions leave `docs/workflow.md`, `docs/lessons/README.md` and `docs/chunks/_template/plan.md`.
- `xtask/README.md` documents both commands. Historical chunk logs keep their `lessons-researcher` mentions.

## 5. Requirements

- **025-R1** `lessons` MUST print every lesson of each lesson file whose `applies_to` matches an argument, and no lesson of another file.
- **025-R2** `lessons` MUST match an argument that is a glob as 4.1 says and an untracked literal path as a path.
- **025-R3** `lessons` MUST print `no lessons apply` and exit 0 when nothing matches, and MUST fail with a message when given no argument, a malformed argument, or a malformed lesson file.
- **025-R4** `trials` MUST select a trial when a path is under its skill's directory or matches a `**Reads:**` glob, and MUST NOT select any other.
- **025-R5** `trials` with no argument MUST use `git diff --no-renames --name-only -z main...HEAD` from the repository root, taking its paths as literal names (4.2), and MUST fail with a message if git fails.
- **025-R6** `trials` MUST print `fetch <ref>` for a trial with a `from` ref, and MUST fail without printing a list when a selected trial's ref is not a safe ref.
- **025-R7** On the paths of chunks 021, 022 and 023 (the `lessons:` lines in their logs), `lessons` MUST print every lesson ID that exists today among those the agent returned for the chunk whose file's `applies_to` matches a path on that line. IDs the agent picked by topic alone (chunk 021's spikes-1, -2, -3 and -10, whose files match no path of its line) are the known loss of dropping the topic filter, and `log.md` lists them.
- **025-R8** The skill, stages, README files and workflow document MUST NOT dispatch or name `lessons-researcher`; historical records (`docs/chunks/**`, `docs/research/**` and `CHANGELOG.md`) keep their mentions; the agent file MUST NOT exist.
- **025-R9** `cargo xtask check-docs` and `cargo xtask ci` MUST pass.

## 6. Cross-cutting concerns

- **`unsafe`:** none.
- **Privilege and trust boundaries:** a host tool reading tracked files and one `git` call; arguments, lesson text and trial headers are data, escaped when printed and never passed to a shell. Git is run with the local-environment names cleared ([xtask-11](../../lessons/xtask.md)).
- **Architecture portability:** n/a, because it runs on the host only.
- **Concurrency and memory ordering:** n/a, because it is a single-threaded command.
- **Interfaces and ABI:** the output formats of 4.1 and 4.2 are read by the skill's prose only; no consumer parses them, so they are not frozen.
- **Goals and scenarios (ADR 0003):** no effect: the change is to workflow tooling and touches no kernel design.
- **Hardware and specification assumptions:** none.
- **Testing level:** host unit tests, with fixture trees in `$TMPDIR` for the git-reading paths ([xtask-6](../../lessons/xtask.md), [xtask-11](../../lessons/xtask.md)), then the commands run on real paths.
- **Performance:** n/a; the point is removing a model call per chunk and chore. The pull request states the chunk 023 `lessons-researcher` token row (`[tokens."lessons-researcher"…]` in its log) as the saved cost, and nothing more.
- **Documentation:** 4.3.
- **Policy changes:** edits under `.claude/` are a stop-and-ask in a chunk; issue #136 is its scheduling and names them. No CI-enforced policy, ADR or `.claude/settings.json` rule changes.

## 7. Alternatives considered

- **Matched file names only.** Smaller output, but every chunk then opens whole files; rejected for the token cost.
- **A `--topic` filter.** A keyword match drops lessons silently and is a weak stand-in for the agent's judgment; rejected.
- **One command for both.** The inputs and outputs differ (lessons from `applies_to`, trials from skill directories and `**Reads:**`); two commands keep each small. The issue leaves the second name open; `trials` is the shortest name that says what it prints.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 025-R1, R2, R3 | unit tests: a path matching one lesson file, several, none; a glob argument; an untracked literal; each malformed argument; a malformed lesson file; each test checked against one mutation ([xtask-6](../../lessons/xtask.md)) |
| 025-R4, R6 | unit tests over a fixture tree: a changed skill file, a `**Reads:**` match, a non-match, a trial-only edit, a trial with and without `from`, an unsafe ref |
| 025-R5 | a fixture repository in `$TMPDIR` with a `main` and a branch; and a run with `GIT_DIR` set that must leave the outer repository untouched |
| 025-R7 | run `lessons` on the paths each `lessons:` line of chunks 021, 022 and 023 names, and compare with the IDs it lists, noted in `log.md` with the commit it ran on |
| 025-R8 | `grep -rn lessons-researcher` over `.claude`, `xtask`, `CONTRIBUTING.md`, `AGENTS.md` and `docs` minus `docs/chunks` and `docs/research` prints nothing, run after the last file is staged ([specs-8](../../lessons/specs.md)); the file does not exist |
| 025-R9 | `cargo xtask ci`; the replay of the `chunk` skill's trials at stage 5 |

## 9. Done when

- [x] Both commands exist, are tested first, and are documented in `xtask/README.md` (select tests, mutation-checked; README rows).
- [x] The R7 comparison is in `log.md` (chunks 021, 022, 023; the 021 loss of spikes-1, -2, -3 and -10 is known).
- [x] The skill and stages use the commands, and `lessons-researcher` is gone from everything but historical records (the R8 grep prints nothing).
- [x] The `chunk` skill's trials replay with no new gap, or gaps recorded (new gaps are open, with follow-up issues listed in the pull request).
- [ ] `cargo xtask ci` passes (passed locally at 8ecf545; the required checks run on the pull request).

## 10. Open questions

None.

## 11. Prior art and sources

None.
