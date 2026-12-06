# 011: Token usage by role per chunk

- **Status:** Draft (2026-12-06)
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

Logged in [log.md](log.md); the facts the design rests on, from 45 local session logs:

- A main session is `<project dir>/<session>.jsonl`; its subagents are `<session>/subagents/agent-<hash>.jsonl`, each with an `agent-<hash>.meta.json` holding `agentType` and `model`.
- An `assistant` line holds `message.id`, `message.model` and `message.usage` with `input_tokens`, `output_tokens`, `cache_read_input_tokens` and `cache_creation_input_tokens`.
- A message is written once per content block (255 lines for 110 ids in one session), so lines are deduped by `message.id`.
- Every line carries `gitBranch`; a session can span branches (29 of 45 do), subagent lines carry the parent's. A chunk's tokens are the lines whose branch is its own.
- A `cost-state` line gives `modelUsage` per model for the session. It includes calls not written as `assistant` lines, so it is an upper bound: of 12 sessions without subagents, 9 match the deduped sums exactly on output and cache-read tokens and 3 are higher.

## 4. Reference-level design

### 4.1 Command line

`cargo xtask tokens <NNN> [--logs <dir>]`. `<NNN>` is a chunk folder number (digits only). The chunk's issue is read from the `**Issue:**` line of its `spec.md`; its branch is the one whose name starts `chunk/<issue>-`. `--logs` names the project log directory; the default is `$HOME/.claude/projects/` plus the repository root with each `/` replaced by `-` (the repository root from `git rev-parse --show-toplevel`, xtask-1). Any other argument is an error.

### 4.2 Reading

1. List `<dir>/*.jsonl` (main sessions). For each, `<dir>/<stem>/subagents/agent-*.jsonl` are its subagents; each subagent's role is the `agentType` of its `.meta.json`; the main session's role is `main`.
2. Read every line as JSON. Keep `assistant` lines whose `gitBranch` starts `chunk/<issue>-`. Skip every other line type and every unknown key.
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

Counts are `u64`. The block keeps the key `tokens` at the top level of the `## Metrics` block.

### 4.4 `metrics` columns

`cargo xtask metrics` adds two columns, `tok-main` and `tok-agents`: for the role `main`, and for all other roles, the sum of `input + output + cache_create` over models. Cache reads are stored but left out of the columns, since they dominate the sum and are the cheap kind *(main session's call)*. A chunk with no `[tokens]` table prints `-`; an unreadable one prints `-` with a note, as for the review columns (010 §4.2).

### 4.5 Close-out

Stage 7's close-out commit step gains: run `cargo xtask tokens <NNN>` and put its output in the `## Metrics` block. The log template's comment names the `[tokens]` table. A chunk whose tokens could not be read leaves the table out (absent means not recorded). The stage file is under `.claude/skills/`, which the sandbox does not let a shell write to, so that edit is made with the editing tools, or by the maintainer if refused.

## 5. Requirements

- **011-R1** `tokens` MUST sum `input_tokens`, `output_tokens`, `cache_read_input_tokens` and `cache_creation_input_tokens` per role and model over `assistant` lines whose `gitBranch` starts `chunk/<issue>-`, counting each `message.id` once.
- **011-R2** The role of a subagent line MUST be the `agentType` of its `.meta.json`; of a main-session line, `main`.
- **011-R3** The command MUST fail, naming file and line, on the malformed input of §4.2, and MUST print no fragment; it MUST ignore unknown keys and line types.
- **011-R4** With no matching line it MUST fail.
- **011-R5** The command MUST be read-only and MUST NOT use the network; it MUST read only `*.jsonl` and `*.meta.json` under the log directory, `spec.md` of the chunk and the git root.
- **011-R6** The output MUST be a TOML table parseable by the `## Metrics` reader, and `metrics` MUST show `tok-main` and `tok-agents` from it, `-` where it is absent or unreadable, never `0`.
- **011-R7** For one past session the totals MUST equal an independent sum of its deduped lines, and per model MUST NOT exceed that session's `cost-state.modelUsage` (an upper bound, §3).
- **011-R8** The stage 7 close-out step and the log template MUST name the command and the table.
- **011-R9** `xtask/README.md` MUST list the command; no existing check changes.

## 6. Cross-cutting concerns

- **`unsafe`:** none (`xtask` forbids it).
- **Privilege and trust boundaries:** reads the maintainer's own logs under `$HOME`; their text (prompts, tool output) is never printed or stored: only numbers, role names and model names, which are checked to be plain strings before printing as TOML keys. A role or model name is data from a file, quoted as a TOML key, never an argument or a path.
- **Architecture portability:** n/a, a host tool.
- **Concurrency and memory ordering:** n/a. A session still open is read as it is; its totals can grow *(noted in the output footer: run it after the last session ends)*.
- **Interfaces and ABI:** the log format is Claude Code's, undocumented and unstable (hence R3); the fragment's keys are this repository's.
- **Goals and scenarios (ADR 0003):** no effect: a process tool.
- **Hardware and specification assumptions:** the format of §3 as of the client version recorded in the log (the `version` field), which the measurement section of `log.md` names.
- **Testing level:** host unit tests over synthetic JSONL strings (no real log is committed), one test per row of §8 (specs-3), each also run on a CRLF copy of `spec.md` and the logs (xtask-2) and checked against a mutation, run singly under nextest (xtask-6); the `git rev-parse` call clears the git environment variables (xtask-11); one run on a real past session, by hand, for R7, logged with the commit it ran on (specs-4).
- **Performance:** the 45 logs total about 200 MB; a streaming read per file. A chunk's run is seconds.
- **Documentation:** `xtask/README.md`, the log template comment, stage 7, `CHANGELOG.md`.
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
| 011-R3, R4 | unit tests: bad JSON, missing id, missing count, negative count, conflicting duplicate, no meta, no match |
| 011-R5 | argument parser tests; review that nothing writes or fetches |
| 011-R6 | unit test: the fragment parses in `parse_log`; table row with and without `[tokens]` |
| 011-R7 | a run on one past session of this machine, compared with a separate script's sum and `cost-state`, result in `log.md` |
| 011-R8, R9 | `cargo xtask check-docs`, `cargo xtask ci` |

## 9. Done when

- [ ] The measurement is in `log.md` (done, 2026-12-06).
- [ ] `cargo xtask tokens` exists with tests, and its R7 run is logged.
- [ ] `cargo xtask metrics` shows the two columns.
- [ ] Stage 7 and the log template name the command.
- [ ] This chunk's own `## Metrics` block holds its `[tokens]` table.
- [ ] `cargo xtask ci` passes.

## 10. Open questions

None yet; the grill decides the tolerance of R7, the column definition of §4.4 and the exact error cases of §4.2.

## 11. Prior art and sources

Chunk 010 (`metrics`), the `[tokens]` idea in the token-efficiency chore #20/#21, and the measurement in [log.md](log.md).
