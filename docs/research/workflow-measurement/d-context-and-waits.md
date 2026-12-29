# Workflow measurement: D. Context and waits

Status: Draft (2026-12-15). A part of [the workflow measurement note](README.md).

How large the main session's context grows in each chunk, how large it is at the plan pause and the review pause, what the fresh start at each pause saves, and how long the maintainer's four waits lasted. The sample, the sources and the treatment of 014 and 016 are in [Part A](a-sample-and-method.md). Log entries are in [the chunk 024 log](../../chunks/024-measure-workflow/log.toml), cited as (log, "<entry's first words>"); all are dated 2026-12-15.

Definitions:

- The **main session** of a chunk is every top-level session log of this checkout whose assistant lines carry the chunk's branch (`chunk/<issue>-...`), selected as `xtask/src/tokens.rs` selects the `main` role; subagents are left out (log, "RESULT step 2 method").
- The **context** of one request is its input plus cache-read plus cache-create tokens, each API request counted once by its message id (same entry). For 013 the sum of this column equals `cargo xtask tokens 013`'s main role input plus cache read plus cache create, 20978851 (same entry).
- A **session** is one session log file. Each chunk has three main sessions, split at the plan pause and the review pause, plus one short side session in 014 and in 021 (log, "RESULT step 3 waits, method").
- A **wait** is the time from the last assistant line before the maintainer's input to that input, read from timestamps and line types only, no message text (log, "RESULT step 3 waits, method"). It counts the maintainer's reading and typing, and any time away, as waiting.

The session logs were read with `jq` over named fields only; this part holds counts, sizes and times, no log text, prompt or path (A.2).

## D.1 Context growth per chunk

| Chunk | Kind | Requests | Sessions | First context | Median context | Peak context | Auto-compactions |
|---|---|---|---|---|---|---|---|
| 010 | build | 121 | 3 | 59108 | 85651 | 165063 | 1 |
| 011 | build | 133 | 3 | 60171 | 95143 | 158481 | 0 |
| 012 | research | 170 | 3 | 59223 | 112491 | 165790 | 1 |
| 013 | research | 190 | 3 | 60697 | 109919 | 166489 | 1 |
| 014 (outlier) | research | 538 | 4 | 58718 | 119174 | 166743 | 10 |
| 015 | build | 173 | 3 | 58526 | 108626 | 163070 | 0 |
| 016 | research | 157 | 3 | 67420 | 95222 | 164465 | 1 |
| 017 | research | 215 | 3 | 54906 | 113501 | 166752 | 2 |
| 018 | research | 172 | 3 | 55938 | 106385 | 165828 | 1 |
| 019 (kernel-adjacent) | build | 214 | 3 | 59406 | 106265 | 166807 | 2 |
| 020 (kernel-adjacent) | build | 176 | 3 | 55960 | 106311 | 166334 | 1 |
| 021 (kernel-adjacent) | build | 183 | 4 | 54868 | 106142 | 166807 | 1 |
| 022 (kernel-adjacent) | build | 192 | 3 | 59689 | 103733 | 166457 | 2 |
| 023 (kernel-adjacent) | build | 189 | 3 | 55600 | 111086 | 156606 | 0 |

Source: requests, sessions, first, median and peak from `jq -r -f ctx.jq` over the session logs, then `stats.awk` and `sess.awk`, at commit `c9d377e166af5b20412c2f30f72b3d567f292b71` (log, "RESULT step 2 method"; "RESULT step 2 per-chunk context"); auto-compactions from a second `jq` program that counts compaction boundaries on the chunk's branch, same commit (log, "RESULT step 2 sharp drops"). The rows were rebuilt with the same program at `b3b1c6f19148cdde9f5d363b8bce0db188c052f8` and gave the same 2823 requests (log, "RESULT step 6 context drop at the pauses").

- **Every chunk's context peaks between 156606 and 166807 tokens** (table). The 23 compaction boundaries were all triggered automatically, with 166931 to 173331 tokens before compaction and 67396 to 96239 in the first request after it (log, "RESULT step 2 sharp drops"). 11 of the 14 chunks compacted at least once; 014 compacted 10 times (same entry).
- **A fresh session starts at 50129 to 67420 tokens** (the 42 main sessions' first requests; the two side sessions start at 42461 and 42406; log, "RESULT step 2 per-chunk context").
- **Sharp drops, counts only.** A drop is a request whose context is below 0.7 of the previous request of the same chunk: 54 in all, 30 at a change of session and 24 inside one session (log, "RESULT step 2 sharp drops"). The 30 session-change drops are the 28 later session starts (two per chunk) plus the starts of 014's and 021's side sessions; each of the 23 compactions is one of the 24 same-session drops, and the 24th (in 014) has no compaction boundary, cause unknown (same entry).
- **The two orderings.** The main role's cache reads, which these contexts make up, order the chunks differently from `metrics`' token totals; that comparison is C.4's.

## D.2 Context at the two pauses

The context at a pause is the last request of the session that ended at it, matched to the chunk's plan commit and to the commit before the simplify commit (log, "RESULT step 2 context at the pauses"). The next session's start and the drop are from (log, "RESULT step 6 context drop at the pauses").

| Chunk | Plan pause: context | Next start | Drop | Review pause: context | Next start | Drop |
|---|---|---|---|---|---|---|
| 010 | 110035 | 54863 | 55172 | 92397 | 54858 | 37539 |
| 011 | 132618 | 54853 | 77765 | 95189 | 54877 | 40312 |
| 012 | 126159 | 54861 | 71298 | 158048 | 54887 | 103161 |
| 013 | 129151 | 54880 | 74271 | 157183 (subject) | 54913 | 102270 |
| 014 (outlier) | 124500 | 55007 | 69493 | 141782 | 54826 | 86956 |
| 015 | 129256 | 52934 | 76322 | 163070 (subject) | 52960 | 110110 |
| 016 | 139206 | 50129 | 89077 | 134316 (subject) | 50142 | 84174 |
| 017 | 143417 | 50130 | 93287 | 136754 (subject) | 50156 | 86598 |
| 018 | 133136 | 50838 | 82298 | 105856 (subject) | 50859 | 54997 |
| 019 | 159221 | 50854 | 108367 | 95908 | 50889 | 45019 |
| 020 | 137984 | 50942 | 87042 | 163942 | 50947 | 112995 |
| 021 | 149199 | 50919 | 98280 | 139680 | 50933 | 88747 |
| 022 | 105816 | 50949 | 54867 | 152822 | 50959 | 101863 |
| 023 | 125210 | 50912 | 74298 | 156606 (subject) | 50909 | 105697 |

Source: `awk -f fresh.awk dedup2.tsv | sort -k1,1n -k2,2 | awk -f pause.awk | sort` at `b3b1c6f19148cdde9f5d363b8bce0db188c052f8` (log, "RESULT step 6 context drop at the pauses"); the context columns equal the "cleared at" columns of the "RESULT step 2 context at the pauses" entry, at `c9d377e166af5b20412c2f30f72b3d567f292b71` (log, "RESULT step 2 context at the pauses"). "(subject)": the chunk has no simplify commit, so the review pause is the session change after the commit that entry names, identified from that commit's subject only (same entry). 014's plan pause follows its combined accept-and-plan commit; its side session and 021's are left out (same entries).

| Figure | Plan pause | Review pause |
|---|---|---|
| Context at the pause, median (min to max), n = 14 | 130937 (105816 to 159221) | 140731 (92397 to 163942) |
| Drop on the first request after it, median (min to max) | 77043.5 (54867 to 108367) | 87851.5 (37539 to 112995) |
| Sum of the drops over the 14 chunks | 1111837 | 1160438 |

Source: log, "RESULT step 6 context drop at the pauses". The next sessions started at 50129 to 55007 tokens, median 50948 (n = 28, same entry).

What this implies (*reasoning*, from the figures above):

- **Both pauses come late in a session's growth.** The median context at the plan pause, 130937, and at the review pause, 140731, are both below, but in the upper part of, the range between a fresh start (50129 to 67420) and the lowest context at which auto-compaction fired (166931; D.1).
- **Without the pauses, the next stage would start near the point where the logs show compaction.** The work sessions ended at 92397 to 163942 from a start near 51000 (the review-pause column above is the work session's end), so a work session started from the plan-pause context instead would have reached the compaction range sooner; how much sooner, and how often it would have compacted, is not in the logs (D.3).
- **The pauses do not replace compaction in 014.** 014's fourth session ran 370 requests after its review pause (log, "RESULT step 6 context drop at the pauses"), and the chunk compacted 10 times (D.1).

## D.3 What a fresh start saves

What can be computed: **the drop on the first request after each pause**, the median 77043.5 tokens at the plan pause and 87851.5 at the review pause, 2272275 over all 28 pauses (1111837 plus 1160438; log, "RESULT step 6 context drop at the pauses"; the sum by *reasoning*). Inside one session the context only grows until a compaction (D.1's drops are the only falls), so had the session continued, its first request after the pause would have carried at least the pause's context; the drop is therefore a lower bound on that one request's saving (*reasoning*).

What cannot be computed from the logged data: **the saving over the rest of the chunk.** It needs, for each later request, the context an uncleared session would have carried: how fast it would have grown from the higher start and when auto-compaction would have fired and to what size. The logs hold only what happened (log, "RESULT step 6 context drop at the pauses"). The bounds the logs do give: a compaction brought the context to 67396 to 96239 (D.1), above every session start after a pause (50129 to 55007), so a compaction left a larger context than a session start after a pause in every case recorded (a chunk's first context, 54868 to 67420 in D.1, is not a start after a pause; 016's 67420 is above the lowest compaction result) (*reasoning*, from log, "RESULT step 2 sharp drops" and "RESULT step 6 context drop at the pauses"). No estimate is given in its place.

Not computed either: the cost of rebuilding the context in a fresh session (its first request's cache-create tokens against a continued session's cache reads), since the programs of "RESULT step 2 context at the pauses" and "RESULT step 6 context drop at the pauses" sum the three input counts and do not keep them apart.

## D.4 What the logs cannot show

- **The quality of the work** after a compaction against after a fresh start: the logs record sizes, not whether a step done after compaction needed more fixes. Telling them apart would need the review findings tied to the session they came from; the Metrics block holds counts per reviewer kind only (B.5).
- **Whether each new session began with `/clear` or a fresh start**: reading it would need the message text (log, "RESULT step 2 sharp drops"). Each later session's first input is a slash-command line 2 to 15 s after the previous session's last line (log, "RESULT step 3 waits, method").
- **Whether a gap was the maintainer reading, deciding or away** (D.5).
- **Chunks missing:** none of the 14; every issue has session lines (log, "RESULT step 2 method"). Chunk 024 is not in the sample (A.1).

## D.5 The maintainer's waits

| Chunk | Spec approval (s) | Plan pause (s) | Review pause (s) | `metrics` plan-pause | Go-ahead |
|---|---|---|---|---|---|
| 010 | 70 | 19 | 1165 | 2m | 4m |
| 011 | 81 | 916 | 14 | 17m | 4m |
| 012 | 23 | 18 | 27 | 5m | 16m |
| 013 | 107 | 1478 | 30 | 26m | 7m |
| 014 (outlier) | 35 | 49 | 12976 | 14m (by hand) | 18h34m (by hand; not all waiting) |
| 015 | 161 | 141 | 112 | 4m | 11m |
| 016 | 83 | 277 | 866 | 4m (by hand) | 2m (by hand) |
| 017 | 7 | 28 | 59 | 2m | 8m |
| 018 | 7 | 21 | 13 | 8m | 1m |
| 019 | 32 | 21 | 28 | 0m | 1m |
| 020 | 24 | 24 | 53 | 2m | 1m |
| 021 | 97 | 12 | 21 | 1m | 4m |
| 022 | 3 | 182 | 22 | 6m | 20m |
| 023 | 73 | 136 | 53 | 2m | 41m |

Source: the three seconds columns from `jq -r -f ev.jq` over the session logs and `gap.awk`, at `ac198545703750bb30d34bd1434b23fa0f00db16` (log, "RESULT step 3 waits, method"; "RESULT step 3 waits, figures"); `metrics` plan-pause and go-ahead from `cargo xtask metrics` at `9d4bb3424f59822f55dae14ab96107060df0bd3b` (log, "RESULT step 1 addendum"); "(by hand)": 014's and 016's, where `metrics` prints `-`, by `metrics`' definitions applied to commit times (log, "RESULT step 3 waits for the `metrics` gaps").

| Wait | n | Median | Min to max | Source |
|---|---|---|---|---|
| Spec approval | 14 | 52.5 s | 3 to 161 s | log, "RESULT step 3 waits, figures" |
| Plan pause (session logs) | 14 | 38.5 s | 12 to 1478 s | same entry |
| Review pause (session logs) | 14 | 41.5 s | 13 to 12976 s | same entry |
| Plan pause (`metrics`) | 14 | 4.0 min | 0 to 26 min | log, "RESULT step 6 wait medians from `metrics`" |
| Go-ahead | 14 | 5.5 min | 1 to 1114 min | same entry |
| Go-ahead without 014 | 13 | 4.0 min | 1 to 41 min | same entry |

Read with these caveats:

- **The two plan-pause columns measure different things.** `metrics`' runs from the plan commit to the next commit, so it includes the first step's work; the session-log column is the wait itself (log, "RESULT step 3 waits, figures").
- **The go-ahead runs from the close-out commit to the merge on `origin/main`** (`metrics`' footer; log, "RESULT step 1 addendum"), so it includes the pull request's CI run (*reasoning*: the merge follows CI). 014's 66890 s (18h34m) includes a merge of `main` into the branch and a CI record made after the close-out, so it is not all waiting (log, "RESULT step 3 waits for the `metrics` gaps").
- **The long waits.** 014's review pause, 12976 s (about 3h36m), 013's plan pause, 1478 s (about 25m), 011's plan pause, 916 s, and 010's review pause, 1165 s (log, "RESULT step 3 waits, figures"). A gap counts the maintainer's reading, deciding and any time away alike; which of these a long gap was is not recorded and was not inferred (log, "RESULT step 3 waits, method").
- **014's spec approval** came 99 s before its combined accept-and-plan commit (log, "RESULT step 3 waits, figures").

Not recorded:

- **The go-ahead from the session logs**, for every chunk: the merge happens on GitHub, so its end is a commit time, not a session line (log, "RESULT step 3 waits for the `metrics` gaps").
- **Whether the last assistant line before a gap was the one that asked for the wait**: it would need the message text (log, "RESULT step 3 waits, method").
- **024's own waits**: its row in `metrics` shows a 4m plan-pause and `-` for the go-ahead (log, "RESULT step 1 addendum"); it is outside the sample (A.1).

Summed over the 14 chunks, the session-log gaps are 803 s at spec approval, 3322 s at the plan pause and 15439 s at the review pause (log, "RESULT step 3 waits, figures"); 12976 s of the last is 014's single gap.

## D.6 A field for recording waits (proposal)

The waits above had to be rebuilt from session-log timestamps, and the go-ahead only from commit times; none is written down when it happens (D.5). The proposal is one field in the next chunk's `## Metrics` block: a `[waits]` table with four keys, `spec_approval`, `plan_pause`, `review_pause` and `go_ahead`, each in seconds, from the main session's last message before the wait to the maintainer's next input (for `go_ahead`, from the close-out message to the merge). The main session writes a dated log line when it stops for a wait and computes the key when it resumes; a key that is absent means not recorded, as for the block's other tables. The field still cannot tell reading from time away (D.4).

This is a proposal only: adding the table to `docs/chunks/_template/log.toml`, and teaching `metrics` to print it, are a template change and an `xtask` change, which this note does not make; they are follow-ups for Part F.

## D.7 What was not recorded

- **The saving of a fresh start beyond the first request after each pause** (D.3), and the cost of rebuilding a fresh session's cache (D.3).
- **Quality of work after compaction against after a fresh start** (D.4).
- **Whether a gap was reading or idle time** (D.5), and the go-ahead from the session logs (D.5).
- **Whether each new session started with `/clear`** (D.4).
