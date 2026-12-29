# 011: Token usage by role per chunk

- **Status:** Implemented (PR #82, 2026-12-06)
- **Kind:** build · **Milestone:** M1 (research and architecture decisions) · **Depends on:** #34 (merged: the `## Metrics` block), #40 (merged: `cargo xtask metrics`) · **Decides:** no ADR
- **Issue:** #41
- **Estimated size:** about 450 changed lines, excluding tests

## 1. Summary

`cargo xtask tokens <NNN>` reads Claude Code's local session logs, sums the tokens of one chunk by role (the main session and each subagent type) and model, and prints a `[tokens]` TOML fragment. The main session pastes it into the chunk's `## Metrics` block at close-out, and `cargo xtask metrics` shows two token columns from it. Token cost per chunk is the cost side of the loop, and the one measurement so far (#20/#21) was never compared with M0.

## 2. Goals and non-goals

Goals:

- One command, one chunk, tokens by role and model, from the local logs.
- The reader fails loudly on a log shape it does not know (the format is undocumented and may change).
- The totals are stored in `log.md`, so the table works without the logs.

Non-goals: uploading usage anywhere; running in CI (the logs are on the maintainer's machine); cost in money (prices change; tokens are stored); tokens spent on the chunk before its branch exists (the claim runs on `main`) or after it is merged; writing `log.md` (the command prints, as `metrics` is read-only, 010 §2); backfilling chunks 000 to 010 *(main session's call)*.

## 3. Measurement (the issue's first step)

Measured on 45 local session logs; [log.toml](log.toml) holds the measurement entries. Three counts below (the 4 sessions with subagents checked, the 7 `<synthetic>` lines, the 7047 ids) were measured in the same pass but their numbers are not in `log.md`; they are not re-checked here. The facts the design rests on:

- A main session is `<project dir>/<session>.jsonl`; its subagents are `<session>/subagents/agent-<hash>.jsonl`, each with an `agent-<hash>.meta.json` holding `agentType` and `model`.
- An `assistant` line holds `message.id`, `message.model` and `message.usage` with `input_tokens`, `output_tokens`, `cache_read_input_tokens` and `cache_creation_input_tokens`.
- A message is written once per content block (255 lines for 110 ids in one session), so lines are deduped by `message.id`.
- Every line carries `gitBranch`; a session can span branches (29 of 45 do), subagent lines carry the parent's. A chunk's tokens are the lines whose branch is its own.
- A `cost-state` line gives `modelUsage` per model for the session, subagents included. It also counts calls not written as `assistant` lines (side requests, mostly haiku), so the deduped sum of the main session and its subagents is a lower bound of it: of 12 sessions without subagents, 9 match on output and cache-read tokens and in 3 the deduped sum is lower than `cost-state`; in the four sessions with subagents checked, no model's sum exceeds it.
- 7 `assistant` lines have `message.model` `<synthetic>` and all four counts 0 (no API call); they are skipped.
- Message ids are never in two files (7047 ids checked), so deduping over the whole run cannot merge two roles.

## 4. Reference-level design

### 4.1 Command line

`cargo xtask tokens <NNN> [--branch <name>] [--logs <dir>]`. `<NNN>` is a chunk folder number (digits only). The branch of a chunk is the lines whose `gitBranch` starts `chunk/<issue>-`, with `<issue>` the first `#<digits>` on the `**Issue:**` line of its `spec.md` (the line has free text after it in older chunks; `none` or no number is an error). `--branch` replaces that with an exact branch name, for chunks made before branches were named `chunk/<issue>-<slug>` (006). `--logs` names the project log directory; the default is `$HOME/.claude/projects/` plus the main checkout's root with each `/` replaced by `-` (the root is the parent of `git rev-parse --path-format=absolute --git-common-dir`, so a linked worktree finds the same directory; xtask-1). Logs of sessions started in another directory (a worktree's own project directory) are not read; `--logs` can point at one *(main session's call)*. Any other argument is an error.

### 4.2 Reading

1. List `<dir>/*.jsonl` (main sessions). For each, `<dir>/<stem>/subagents/agent-*.jsonl` are its subagents; each subagent's role is the `agentType` of its `.meta.json`; the main session's role is `main`. A symlink is not read (R5's "only these files").
2. Read every line as JSON. Keep `assistant` lines whose `gitBranch` is the chunk's (§4.1) and whose `message.model` is not `<synthetic>`. Skip every other line type and every unknown key.
3. Dedupe by `message.id` over the whole run (a message id is unique to one API response).
4. Sum the four token counts per (role, `message.model`).

A line that is not JSON, an `assistant` line of the chunk without `message.id`, `message.model` or one of the four counts as non-negative integers, a subagent without a readable `agentType`, or a matching line whose message id was already seen with different counts is an error naming the file and line; the command exits non-zero and prints no fragment. No matching line at all is an error too (a wrong chunk or directory must not read as zero tokens).

### 4.3 Output

A TOML fragment on stdout, roles and models sorted:

```toml
[tokens."main"."claude-opus-5-5"]
input = 120
output = 61084
cache_read = 1678694
cache_create = 423592
```

Counts are `u64`. Role and model names MUST match `[A-Za-z0-9._:-]+` (a name that does not is an error, so a TOML key is never escaped); the table `tokens` sits at the top level of the `## Metrics` block. The footer (one line: the totals are a snapshot of the logs when it ran) goes to stderr, so stdout can be pasted as it is.

### 4.4 `metrics` columns

A bare `[tokens]` with no role table counts as absent (`-`); a `tokens` key that is not a table is unreadable (`-` and a note).

`cargo xtask metrics` adds two columns, `tok-main` and `tok-agents`: for the role `main`, and for all other roles, the sum of `input + output + cache_create` over models. Cache reads are stored but left out of the columns, since they dominate the sum and are the cheap kind (decided by the maintainer; they stay in the block). A chunk with no `[tokens]` table prints `-`; an unreadable one prints `-` with a note, as for the review columns (010 §4.2). With a readable table, a role sum with no entries is a real `0` (a chunk with no subagent roles shows `tok-agents` 0). The token sums are `u64`, read apart from the `u32` review counts.

### 4.5 Close-out

Stage 7's close-out commit step gains: run `cargo xtask tokens <NNN>` and put its output in the `## Metrics` block. The log template's comment names the `[tokens]` table. The numbers are a snapshot of the logs at that moment: tokens spent after it (CI fixes, the merge wait) are not counted *(main session's call)*. A chunk whose tokens could not be read leaves the table out (absent means not recorded). `docs/workflow.md` (line describing the `## Metrics` block) says the block also holds token totals. The stage file is under `.claude/skills/`, which the sandbox does not let a shell write to, so that edit is made with the editing tools, or by the maintainer if refused.

## 5. Requirements

- **011-R1** `tokens` MUST sum `input_tokens`, `output_tokens`, `cache_read_input_tokens` and `cache_creation_input_tokens` per role and model over `assistant` lines whose `gitBranch` starts `chunk/<issue>-`, counting each `message.id` once.
- **011-R2** The role of a subagent line MUST be the `agentType` of its `.meta.json`; of a main-session line, `main`.
- **011-R3** The command MUST fail, naming file and line, on the malformed input of §4.2, and MUST print no fragment; it MUST ignore unknown keys and line types.
- **011-R4** With no matching line it MUST fail.
- **011-R5** The command MUST be read-only and MUST NOT use the network; it MUST read only `*.jsonl` and `*.meta.json` under the log directory, `spec.md` of the chunk and the git root.
- **011-R6** The output MUST be a TOML table parseable by the `## Metrics` reader, and `metrics` MUST show `tok-main` and `tok-agents` from it, `-` where the table is absent or unreadable (never `0`), and `0` for a role sum of a readable table that has no such role.
- **011-R6a** Lines with model `<synthetic>` MUST be skipped; a role or model name outside `[A-Za-z0-9._:-]+` MUST be an error.
- **011-R7** For one past chunk the totals MUST equal, exactly, an independent sum (a separate script) of the deduped lines of that chunk's branch, and per model MUST NOT exceed the sum of `cost-state.modelUsage` over the sessions that hold those lines (an upper bound, §3). No tolerance: the two sums read the same lines.
- **011-R8** The stage 7 close-out step and the log template MUST name the command and the table.
- **011-R9** `xtask/README.md` MUST list the command; no existing check changes.

## 6. Cross-cutting concerns

- **`unsafe`:** none (`xtask` forbids it).
- **Privilege and trust boundaries:** reads the maintainer's own logs under `$HOME`; their text (prompts, tool output) is never printed or stored: only numbers, role names and model names, which are checked to be plain strings before printing as TOML keys. A role or model name is data from a file, quoted as a TOML key, never an argument or a path.
- **Architecture portability:** n/a, a host tool.
- **Concurrency and memory ordering:** n/a. A session still open is read as it is; its totals can grow (the stderr footer says so).
- **Interfaces and ABI:** the log format is Claude Code's, undocumented and unstable (hence R3); the fragment's keys are this repository's.
- **Goals and scenarios (ADR 0003):** no effect: a process tool.
- **Hardware and specification assumptions:** the format of §3 as measured on the logs of this machine; the client version was not recorded in `log.md`, so a later format change shows up through R3.
- **Testing level:** host unit tests over synthetic JSONL strings (no real log is committed), one test per row of §8 (specs-3), each also run on a CRLF copy of `spec.md` and the logs (xtask-2) and checked against a mutation, run singly under nextest (xtask-6); the `git rev-parse` call clears the git environment variables (xtask-11); one run on a real past session, by hand, for R7, logged with the commit it ran on (specs-4).
- **Performance:** the 45 logs total about 280 MB; each file is read whole, one at a time, so peak memory is the largest file, not the directory. A chunk's run is seconds (0.56 s release, 2.9 s dev profile, in review; log.md).
- **Documentation:** `xtask/README.md`, the log template comment, stage 7, `docs/workflow.md` (line 115), `CHANGELOG.md`.
- **Policy changes:** none. The `needs-measurement` label on #41 is removed by the maintainer at merge *(main session's call)*.

## 7. Alternatives considered

- **Live columns in `metrics`:** needs the logs on every run, and nothing is kept once logs are cleaned. Rejected by the maintainer.
- **The command writes `log.md`:** `metrics` deliberately never writes documents. Rejected by the maintainer.
- **Identify a chunk by `/rename` title or timestamps:** titles are free text and sessions overlap in time; `gitBranch` is on every line. Rejected.
- **Trust `cost-state` as the total:** it can be higher than the lines and has no role split. Used only as an upper bound.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 011-R1, R2 | unit tests over synthetic JSONL: duplicate lines for one id, two models, a subagent, a line of another branch |
| 011-R3, R4, R6a | unit tests: bad JSON, missing id, missing count, negative count, conflicting duplicate, no meta, no match, bad name, `<synthetic>` line skipped |
| 011-R5 | argument parser tests; review that nothing writes or fetches |
| 011-R6 | unit test: the fragment parses in `parse_log`; table row with and without `[tokens]` |
| 011-R7 | a run on one past chunk of this machine (chunk 010's branch), compared with a separate script's sum and `cost-state`, result and commit in `log.md` |
| 011-R8 (and `docs/workflow.md`), R9 | `cargo xtask check-docs`, `cargo xtask ci` |

## 9. Done when

- [x] The measurement is in `log.md` (done, 2026-12-06).
- [x] `cargo xtask tokens` exists with tests, and its R7 run is logged (449 tests pass; R7 on df52c3e, re-run on a1f3d48).
- [x] `cargo xtask metrics` shows the two columns (run in review; footer line printed).
- [x] Stage 7 and the log template name the command (`check-docs` 0 problems).
- [x] This chunk's own `## Metrics` block holds its `[tokens]` table (close-out commit).
- [ ] `cargo xtask ci` passes: passes locally on b4f58f9 ; the pull request's required checks are pending.

## 10. Open questions

None.

## 11. Prior art and sources

Chunk 010 (`metrics`), the `[tokens]` idea in the token-efficiency chore #20/#21, and the measurement in [log.toml](log.toml).
