# Workflow measurement: A. Sample and method

Status: Draft (2026-12-15). A part of [the workflow measurement note](README.md).

Which chunks are measured, from which sources and by which commands, what the sources fail to record, and how the outliers and the sample's limits are treated. Log entries are in [the chunk 024 log](../../chunks/024-measure-workflow/log.md), cited as (log, "<entry's first words>"); all are dated 2026-12-15.

## A.1 The sample

Fourteen chunks, 010 to 023: 8 of Kind `build` and 6 of Kind `research`, by each spec's `**Kind:**` line (log, "RESULT step 1 size and kind"). Chunks 019 to 023 are marked *kernel-adjacent*: they created the workspace skeleton and booted the first kernel code on riscv64, aarch64 and x86_64, then ran those boots in CI; 010, 011 and 015 are process and `xtask` work. Chunk 024 (this one) is not in the sample: its own figures were not recorded when the evidence was taken (its `metrics` row shows 0 rounds and `-` tokens; log, "RESULT step 1 addendum").

| Chunk | Issue | Kind | Kernel-adjacent | Size (issue field, today) | Pull request |
|---|---|---|---|---|---|
| 010 | #40 | build | no | M | #79 |
| 011 | #41 | build | no | M | #82 |
| 012 | #4 | research | no | M | #84 |
| 013 | #5 | research | no | M | #86 |
| 014 | #6 | research | no | M | #92 |
| 015 | #91 | build | no | M | #105 |
| 016 | #7 | research | no | M | #108 |
| 017 | #8 | research | no | M | #110 |
| 018 | #109 | research | no | M | #119 |
| 019 | #111 | build | yes | M | #126 |
| 020 | #112 | build | yes | M | #128 |
| 021 | #113 | build | yes | M | #130 |
| 022 | #114 | build | yes | L | #133 |
| 023 | #115 | build | yes | M | #134 |

Source: log, "RESULT step 1 size and kind", at commit `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7`: Kind from each spec, the pull request from each `log.md` Status line (016's names none; its merge commit was found by `git log main --oneline --grep='#7)'`, pull request #108), Size from `gh project item-list 8 ...`. The Size column is the Project field's value **today**, not necessarily its value when the chunk was scheduled; 13 of 14 issues read M. The merged commits and their changed lines are in Part C.

## A.2 Sources and commands

| Source | Command | Commit (HEAD when run) | Log entry |
|---|---|---|---|
| Rounds, findings by severity, `lesson_covered`, simplify size, tokens (main and agents) | `cargo xtask metrics --fetch` (every fetch failed in the sandbox, so the table is the offline result) | `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7` | "RESULT step 1 metrics" |
| Stage times and the `plan-pause` and `go-ahead` columns | `cargo xtask metrics`, offline, after the maintainer fetched `refs/pull/*/head` outside the sandbox; rounds, findings and tokens unchanged | `9d4bb3424f59822f55dae14ab96107060df0bd3b` | "RESULT step 1 addendum" |
| 013's tokens (its block has no `## Metrics` heading, so `metrics` prints `-`) | `cargo xtask tokens 013` | `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7` | "RESULT step 1 tokens 013" |
| 013's rounds and findings | read from its Metrics block (`sed -n 136,195p` on its `log.md`) | `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7` | "RESULT step 1 013's Metrics block" |
| Rounds and findings per reviewer kind, per-Kind summaries | `git show <HEAD>:docs/chunks/<NNN>-*/log.md`, then `awk -f kinds.awk`, `totals.awk`, `summ.awk`, `perkind.awk` (programs in the log) | `a0218571d59724ccb91525eaef8aa47db1b84b6c` | "RESULT step 4 per reviewer kind", "RESULT step 4 totals and summaries", "RESULT step 4 per reviewer kind totals" |
| Merged commit and changed lines | `git show --shortstat --format= <commit>` | `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7` | "RESULT step 1 size and kind" |
| Main-session context per request, compactions | `jq -r -f ctx.jq` and a second `jq` program for compaction boundaries over the session logs of this checkout, selected by `gitBranch` as `xtask/src/tokens.rs` does | `c9d377e166af5b20412c2f30f72b3d567f292b71` | "RESULT step 2 method", "RESULT step 2 per-chunk context", "RESULT step 2 context at the pauses", "RESULT step 2 sharp drops" |
| The maintainer's waits | `metrics` columns; elsewhere `jq -r -f ev.jq` (line kinds and timestamps only) and `gap.awk` | `ac198545703750bb30d34bd1434b23fa0f00db16` | "RESULT step 3 waits, method", "RESULT step 3 waits, figures", "RESULT step 3 waits for the `metrics` gaps" |
| `cargo xtask ci` time | `/usr/bin/time -p cargo xtask ci`, then each step timed alone | `ac198545703750bb30d34bd1434b23fa0f00db16` | "RESULT step 3 `cargo xtask ci` time" |
| Escapes | `git log --grep '^fix'`, `gh issue list --search ...`, `gh issue view` | `ac198545703750bb30d34bd1434b23fa0f00db16` | "RESULT step 3 escapes, commits", "RESULT step 3 escapes, issues", "RESULT step 3 escapes outside the bounded search" |

The Metrics blocks are filled in during review "as each review reports", one count per reviewer kind summed over its rounds, per the template's comment (`docs/chunks/_template/log.md`, `## Metrics`): they are the workflow's self-report, not an independent count (log, "RESULT step 4 can findings unique to a reviewer kind be derived").

## A.3 What the sources did not record

- **013** has a filled Metrics block, but no `## Metrics` heading line from its merge on, so `metrics` prints `-` for it; its rounds, findings and `lesson_covered` are read from the block and its tokens from `cargo xtask tokens 013` (log, "RESULT step 1 013's Metrics block"; "RESULT step 1 tokens 013"). Today's token run matches the block for every role except main, which has grown since close-out; why is *unverified* (a later session on that branch is the likely cause, not checked).
- **016** shows 0 rounds in `metrics` because its `[rounds]` table holds only `code = 0`, `security = 0` and `trial_replay = 0`, and `xtask/src/metrics.rs` sums only the keys present. Its own log says the counts of rounds 2 and 3 were not written when they came in and the totals were left out rather than guessed; it records at least five rounds without totals. Known by reading the code and the log, not by a run (log, "RESULT step 1 why 016 shows 0 rounds"). This note reports 016's rounds and findings as *not recorded*, not as 0.
- **012** records rounds per reviewer kind but no findings tables, so its findings and `lesson_covered` are *not recorded* (log, "RESULT step 1 metrics", notes block: "no findings table for: code, conditional, docs, security, sources, spec").
- **010**'s tokens are `-` in `metrics` (log, "RESULT step 1 metrics"); Part C treats it.
- **Stage times** needed the pull request heads, which the sandbox could not fetch; after the maintainer fetched them, 014 and 016 still print `-` for some columns (014's combined accept-and-plan commit and its close-out subject do not match `metrics`' patterns; 016's Status line names no pull request), and those waits were computed by hand from commit times (log, "RESULT step 1 addendum"; "RESULT step 3 waits for the `metrics` gaps").
- **Overlap between reviewer kinds** is not recorded anywhere (B.5).

## A.4 Outliers and how summaries are given

Two chunks are outliers and stay in the sample, flagged where they appear:

- **014** (exokernel interface, research): 37 rounds, 4 blockers, 93 should-fix, 144 nits, 45 `lesson_covered` (log, "RESULT step 1 metrics"), and tok-main 2443740 with tok-agents 11428564, the largest of both columns (same entry; per-chunk totals are Part C's). Its rounds are more than twice the next research chunk's (012, 15).
- **016** (shim placement, research): 0 rounds in `metrics`, which is a recording gap (A.3), not a figure.

Per-Kind summaries give the **median and the range** (min to max), and the **mean with and without 014**; a `-` is left out of the count, and n is given each time (log, "RESULT step 4 totals and summaries"; `summ.awk` takes the mean of the two middle values when n is even). With 014 in, the research mean of blocker plus should-fix is 39.2; without it, 20.0, against a median of 22 (same entry).

## A.5 Limits

- **Few chunks.** 14 in all; 8 build, of which 5 kernel-adjacent; 6 research, of which 4 have findings recorded and 5 have rounds recorded (B.3). A median over 4 or 5 values moves with one chunk.
- **One maintainer and one assistant setup.** Every chunk was run by the same maintainer with the same agent roster; the figures say nothing about another person's waits or review triage (*reasoning*).
- **One machine.** The `ci` timing ran once on an Apple M4 Pro MacBook Pro, macOS 26.6.2, `rustc 1.100.0`, warm cache (log, "RESULT step 3 `cargo xtask ci` time").
- **Self-reported counts.** Rounds and findings are the counts written into each Metrics block during review (A.2); a finding's severity is the reviewer's call and was not re-judged here.
- **Today's values.** The Size field (A.1) and the token totals are read today: `tokens` totals are "a snapshot of the logs when this ran; sessions still open can add more" (log, "RESULT step 1 tokens 013"), and 013's main role grew after its close-out (A.3).
- **The process changed during the sample** (for example, chunk 010 added `metrics` and 011 added token tables, by their folder names in the `metrics` table, log, "RESULT step 1 metrics"); early and late chunks were not run under identical rules (*reasoning*; what changed between each pair of chunks was not itemised).
