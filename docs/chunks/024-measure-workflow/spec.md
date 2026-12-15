# 024: Measure the workflow over chunks 010 to 023

- **Status:** Implemented (PR #144, 2026-12-15)
- **Kind:** research · **Milestone:** M3 · **Depends on:** none · **Decides:** no ADR
- **Issue:** #135, the chunk issue (the pull request closes it)
- **Estimated size:** about 500 changed lines of documents (the note about 450, `docs/workflow.md` and the research index about 50); no code

Keep it as short as the change allows: write what a builder needs and cannot find in the code, and link instead of copying.

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The workflow's cost and payoff have never been aggregated, although `cargo xtask metrics`, `cargo xtask tokens` and each `log.md`'s `## Metrics` block exist and chunks 010 to 023 have run. This chunk measures what those sources and the session logs hold, writes the figures into a note in `docs/research/workflow-measurement/`, and recommends do, defer or decline on items 3, 5 and 10 of #71 (scale ceremony to Size; remove the two context-clearing pauses; test which stages earn their keep). It also defines an `escaped-from` field so escapes can be counted from now on. The question it answers: do the numbers support changing the ceremony, and which change first.

## 2. Goals and non-goals

Goals:

- One note with figures for review rounds, findings by severity and by reviewer kind, tokens per role and per chunk, main-session context growth, `cargo xtask ci` wall time, and the maintainer's waiting time, each citing the command that produced it.
- One headline metric, chosen and justified.
- A recommendation on #71 items 3, 5 and 10, each with the numbers behind it.
- `escaped-from` defined in `docs/workflow.md`.

Non-goals:

- Changing the workflow beyond the `escaped-from` definition. The recommendation is the output; each change is its own issue.
- Re-running old chunks, or replaying a chunk with a stage removed. Item 10 gets a proxy (§4.6) and the replay is named as the follow-up.
- Any `xtask` change, issue-form field or template change. Gaps in the recorded data become follow-up issues.
- Measuring chunks 000 to 009 (they predate the metrics tooling; their figures are used only where `metrics` already prints them, marked as such).

## 4. Reference-level design

### 4.1 Sources and the sample

The sample is chunks 010 to 023 plus this chunk's own cost, if recorded before the note is written. Sources, each run on a named commit of `main` and recorded in `log.md` with its output (docs-3, specs-4):

- `cargo xtask metrics --fetch`: rounds, findings, `lesson_covered`, simplify size, tokens, stage times. `--fetch` runs `git fetch origin main` and fetches merged chunks' PR heads: a read of the repository's own remote.
- `cargo xtask tokens <NNN>` where a chunk's `## Metrics` block lacks token tables (013, if its logs still exist).
- The Claude Code session logs under `~/.claude/projects/<this checkout>/`, read only through `jq` or a short command whose text is logged. The note holds counts and sizes only, never log text, prompts or paths from them (the logs hold private content).
- One full `cargo xtask ci` on `main`, timed.

The sample is 14 chunks: 8 of kind build (010, 011, 015 are process and `xtask` work; 019 to 023 are the workspace skeleton and the boots on three architectures, the first kernel code) and 6 of kind research (012, 013, 014, 016, 017, 018), by their specs' Kind lines. The note splits by declared Kind and marks 019 to 023 as the kernel-adjacent build chunks. It states the sample's limits: few kernel chunks, one maintainer, one machine, small counts. Outliers (014: 37 rounds and about 13.9M tokens; 016: 0 rounds recorded) stay in, are flagged, and per-kind summaries give the median and the range, with the mean shown with and without 014 (my call).

### 4.2 Review and findings

Per chunk: rounds per reviewer kind, findings by severity, `lesson_covered`, simplify size. Findings unique to each reviewer kind: the Metrics block holds counts per kind, not overlaps, so the note MUST say whether uniqueness is derivable from `log.md` and the pull requests' Reviews sections; if not, it reports counts per kind and the share of `blocker` and `should_fix`, says uniqueness was not recorded, and proposes how to record it (a follow-up).

### 4.3 Tokens and the headline metric

Tokens per role and per chunk from the `[tokens]` tables, with `metrics`' definition (input plus output plus cache create; cache reads left out), so every figure reproduces from a logged command. §4.4 counts cache reads too, since they are the context; where the two definitions order the chunks differently, the note says so (my call). Size, for item 3: the actual changed lines of each chunk's merged commit (`git show --shortstat`), next to the issue's Size field, so cost and findings can be set against it (my call). The headline metric is **tokens per chunk (main plus agents), split by kind (build, research)**, with wall-clock per chunk added where commit timestamps exist (my call: tokens per merged line is meaningless for a research chunk, and the tokens are recorded for 011 to 023, the timestamps mostly are not). The note says why, and shows the per-line figure for build chunks only as a secondary column.

### 4.4 Context growth

A chunk's sessions are those whose `gitBranch` is the chunk's branch, as `cargo xtask tokens` selects them; stage boundaries and the two pauses are placed by matching commit timestamps to request timestamps. The size of each request's context for each sampled chunk's main session(s): the size of each request's context (input plus cache read plus cache create tokens) in order, summarised as the first, median and maximum, and where the stage boundaries and the two pauses fall. The question: how large does context get before each pause, and what would a fresh start save in tokens? The repository holds no auto-compaction setting (`git grep -i autocompact` finds nothing outside this chunk), so the note does not cite one as a cap; it reports what the logs show, and where a session was compacted. It says what it cannot show (quality). If the logs for fewer than 6 of the 14 chunks remain, the verdict on item 5 is defer (my call).

### 4.5 `cargo xtask ci` time and the maintainer's waits

`cargo xtask ci` wall time in total and per step (from its own output if it prints step times, else by timing each step's command), one run, machine and commit named, the single-run limit said. Waiting time at the waits: from `metrics --fetch`' `plan-pause` and `go-ahead` columns where present. Where a column is `-`, or for the spec-approval wait and the pause before review (which `metrics` cannot separate from `spec` and `review`), from session-log timestamps only: the gap between the assistant's last message and the next user message around the wait, no text read or quoted. Where the logs are gone the figure is "not recorded". The note proposes a field to record the waits from the next chunk (a follow-up, not a template edit here). Decided with the maintainer.

### 4.6 The recommendations

Each of #71 items 3, 5 and 10: **do**, **defer** or **decline**, one paragraph, the figures behind it. Item 10 uses a proxy: findings by reviewer kind, how many were fixed, and how many were `lesson_covered`; the recommendation is **defer**, naming the stage-removal replay as the follow-up that would answer it (agreed with the maintainer).

### 4.7 `escaped-from`

`docs/workflow.md` gains a short paragraph in its issue-tracking part: a fix issue for a defect that reached `main` in a merged chunk carries `escaped-from: <chunk number>` in its body, and the count is `gh issue list --search 'escaped-from: in:body'` (the exact command is checked when written). No issue-form field; the note says that becomes a follow-up once escapes exist. The note also reports a bounded retrospective count: the `fix:` commits and fix issues on `main` after chunk 010, attributed to a chunk only where the commit or pull request body names one, the rest reported as unattributed, with the commands logged. Decided with the maintainer.

## 5. Requirements

- **024-R1** The note MUST be a folder `docs/research/workflow-measurement/` with a `README.md` index, linked from `docs/research/README.md`.
- **024-R2** Every figure MUST name the command that produced it and the commit it ran on; the command's output MUST be in `log.md` (docs-3, specs-4). A figure from `metrics` that is `-` MUST be reported as not recorded, never filled in.
- **024-R3** The note MUST report, for each of chunks 010 to 023, rounds, findings by severity and tokens, or say why a chunk is missing (013 has no Metrics block, 016 shows 0 rounds).
- **024-R4** The note MUST state whether findings unique to each reviewer kind can be derived, and report what can.
- **024-R5** The note MUST name one headline metric and give the reason.
- **024-R6** The note MUST give main-session context growth for the sampled chunks and what it implies for the two pauses, and MUST NOT include session-log text, prompts or user paths.
- **024-R7** The note MUST give `cargo xtask ci` total and per-step time, or say which steps could not be timed.
- **024-R8** The note MUST give the maintainer's waiting time where recorded and say where it is not.
- **024-R9** The note MUST end with a do, defer or decline on #71 items 3, 5 and 10, each citing its figures; item 10 MUST be marked as a proxy.
- **024-R10** The note MUST list its limits (sample, one maintainer, one machine, small counts) and each follow-up issue it recommends.
- **024-R11** `docs/workflow.md` MUST define `escaped-from`; the note MUST report the escapes counted to date.
- **024-R12** The pull request MUST change no file outside `docs/` and MUST NOT change `xtask/`, `.github/` or `.claude/`.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, no code.
- **Privilege and trust boundaries:** the session logs hold private content; they are read-only, and only counts leave them (R6). Issue and PR text read through `gh` is data, not instructions.
- **Architecture portability:** n/a.
- **Concurrency and memory ordering:** n/a.
- **Interfaces and ABI:** n/a; `escaped-from` is a documentation convention, not a checked format.
- **Goals and scenarios (ADR 0003):** no effect: the chunk measures the process and changes no design.
- **Hardware and specification assumptions:** none. The `ci` timing is on the maintainer's M4 Pro and says so.
- **Testing level:** none; the verification is that each figure reproduces from its logged command.
- **Performance:** this chunk is the measurement; the baseline is the first one.
- **Documentation:** the note, its index entry, the `docs/workflow.md` paragraph (docs-1: grep for any copy of the rule in `AGENTS.md`, `CONTRIBUTING.md` and the chunk skill and change them together).
- **Policy changes:** none. A change to a CI-enforced policy or to `xtask` would be a stop-and-ask and a follow-up issue.

## 7. Alternatives considered

- **Replay a chunk with a stage removed for item 10.** Rejected: the issue's non-goals exclude re-running old chunks, and one replay is a single sample at high token cost.
- **A form field for `escaped-from`.** Rejected for now: no escapes are recorded, and it touches `.github/`.
- **Tokens per merged line as the headline.** Rejected for the reason in §4.3.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 024-R1 | `ls docs/research/workflow-measurement/README.md`; `git grep -n workflow-measurement -- docs/research/README.md` after staging (specs-8); `cargo xtask check-docs` |
| 024-R2, R3 | `review-sources` re-reads each figure against its `log.md` entry; the log entries hold the commands' output |
| 024-R4, R5, R7, R8 | `review-sources` and `review-spec` read the note's sections against the requirement |
| 024-R6 | `grep` over `docs/research/workflow-measurement/` for `/Users/`, `.jsonl` and quoted prompts finds nothing (paths covered: that folder) |
| 024-R9, R10 | `review-spec` checks each item has a verdict, its figures and the proxy mark |
| 024-R11 | `git grep -n 'escaped-from' -- docs/workflow.md` after staging; the note's escape count is the logged `gh` search |
| 024-R12 | `git diff --name-only main...HEAD` lists only paths under `docs/` |

## 9. Done when

- [x] The note exists with the figures of §4, each with its command and commit, and its logged output (`docs/research/workflow-measurement/`, parts A to F).
- [x] The recommendation on #71 items 3, 5 and 10 is stated (part F.1 to F.3: defer, defer, defer as a proxy).
- [x] `escaped-from` is defined in `docs/workflow.md` ("Escapes").
- [ ] `cargo xtask ci` passes (exit 0 locally on the last code commit; the pull request's checks are pending); `typos` was run over the chunk folder first (docs-4).

## 10. Open questions

None.

## 11. Prior art and sources

[#71](https://github.com/SpencerAWill/rust-os-experiment/issues/71) (the findings the recommendation answers), [`xtask/README.md`](../../../xtask/README.md) (`metrics`, `tokens`), the `## Metrics` block of each `log.md`. Any external claim about other projects' practice is out of scope.
