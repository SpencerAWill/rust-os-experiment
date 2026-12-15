# Workflow measurement: B. Reviews and findings

Status: Draft (2026-12-15). A part of [the workflow measurement note](README.md).

Review rounds and findings by severity for each chunk and each reviewer kind, `lesson_covered`, the size of the simplify pass, summaries by Kind, and whether findings unique to one reviewer kind can be derived. The sample, the sources and the treatment of 013, 014 and 016 are in [Part A](a-sample-and-method.md). Log entries are in [the chunk 024 log](../../chunks/024-measure-workflow/log.md), cited as (log, "<entry's first words>"); all are dated 2026-12-15.

Definitions, from the Metrics block's comment in `docs/chunks/_template/log.md`: a **round** is one run of a reviewer kind; **findings** are "distinct findings raised, summed over all rounds of that reviewer kind", by severity `blocker`, `should_fix` and `nit`; **`lesson_covered`** counts findings an existing lesson already covered; **simplify** is the size of the simplify commit, 0 when it changed nothing.

## B.1 Per chunk

| Chunk | Kind | Rounds | Blocker | Should-fix | Nit | Blocker + should-fix | `lesson_covered` | Simplify (files, lines) |
|---|---|---|---|---|---|---|---|---|
| 010 | build | 13 | 0 | 19 | 25 | 19 | 11 | 1, 12 |
| 011 | build | 12 | 0 | 4 | 12 | 4 | 3 | 1, 34 |
| 012 | research | 15 | not recorded | not recorded | not recorded | not recorded | not recorded | 1, 21 |
| 013 | research | 14 | 0 | 27 | 24 | 27 | 4 | 0, 0 |
| 014 (outlier) | research | 37 | 4 | 93 | 144 | 97 | 45 | 1, 16 |
| 015 | build | 8 | 0 | 4 | 9 | 4 | 5 | 0, 0 |
| 016 (gap) | research | not recorded (at least 5) | not recorded | not recorded | not recorded | not recorded | not recorded | 0, 0 |
| 017 | research | 13 | 0 | 17 | 31 | 17 | 9 | 0, 0 |
| 018 | research | 7 | 1 | 15 | 19 | 16 | 5 | 0, 0 |
| 019 (kernel-adjacent) | build | 12 | 7 | 24 | 21 | 31 | 6 | 1, 13 |
| 020 (kernel-adjacent) | build | 12 | 0 | 15 | 40 | 15 | 9 | 2, 29 |
| 021 (kernel-adjacent) | build | 10 | 1 | 9 | 27 | 10 | 10 | 2, 59 |
| 022 (kernel-adjacent) | build | 12 | 0 | 9 | 25 | 9 | 5 | 2, 22 |
| 023 (kernel-adjacent) | build | 8 | 0 | 3 | 15 | 3 | 1 | 0, 0 |

Source: log, "RESULT step 4 totals and summaries" (`awk -f totals.awk kinds.tsv` at commit `a0218571d59724ccb91525eaef8aa47db1b84b6c`), whose per-chunk sums match the `metrics` columns (log, "RESULT step 1 metrics" at `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7`, unchanged in "RESULT step 1 addendum") for every chunk `metrics` prints; 013's row is its Metrics block (log, "RESULT step 1 013's Metrics block"), which `metrics` shows as `-`. Simplify files come from the per-kind entry (log, "RESULT step 4 per reviewer kind"). 016's "at least 5" is from its own log as read in log, "RESULT step 1 why 016 shows 0 rounds"; `metrics` prints 0, which is not used. 012 (21 lines) and 016 (0) record a simplify size although their findings are not recorded: the `[simplify]` table is present in both blocks.

## B.2 Per reviewer kind, per chunk

Each cell is rounds: blocker / should-fix / nit. "not recorded" means the kind's findings keys are absent; a cell of 0 is a kind with 0 rounds (its findings keys, where present, also hold 0).

| Chunk | `code` | `security` | `docs` | `spec` | `conditional` | `sources` | `trial_replay` |
|---|---|---|---|---|---|---|---|
| 010 | 3: 0/5/11 | 3: 0/3/4 | 4: 0/8/10 | 3: 0/3/0 | 0 | 0 | 0 |
| 011 | 1: 0/0/4 | 1: 0/0/1 | 2: 0/2/3 | 2: 0/1/3 | 1: 0/0/1 | 0 | 5: 0/1/0 |
| 012 | 2: not recorded | 2: not recorded | 3: not recorded | 2: not recorded | 3: not recorded | 3: not recorded | 0 |
| 013 | 3: 0/8/5 | 3: 0/3/0 | 3: 0/4/6 | 2: 0/5/0 | 0 | 3: 0/7/13 | 0 |
| 014 | 2: 0/1/12 | 2: 0/1/1 | 11: 0/16/46 | 2: 0/1/4 | 10: 4/49/54 | 10: 0/25/27 | 0 |
| 015 | 2: 0/1/2 | 1: 0/0/0 | 2: 0/1/3 | 3: 0/2/4 | 0 | 0 | 0 |
| 016 | 0 (key present) | 0 (key present) | not recorded | not recorded | not recorded | not recorded | 0 (key present) |
| 017 | 2: 0/2/5 | 2: 0/1/2 | 2: 0/2/4 | 2: 0/4/4 | 3: 0/4/9 | 2: 0/4/7 | 0 |
| 018 | 0 | 0 | 3: 1/7/9 | 2: 0/4/5 | 0 | 2: 0/4/5 | 0 |
| 019 | 3: 1/8/8 | 3: 6/8/2 | 2: 0/6/6 | 2: 0/0/0 | 2: 0/2/5 | 0 | 0 |
| 020 | 2: 0/3/7 | 2: 0/1/3 | 3: 0/5/11 | 2: 0/4/10 | 3: 0/2/9 | 0 | 0 |
| 021 | 4: 1/3/12 | 1: 0/1/1 | 1: 0/0/3 | 2: 0/4/6 | 2: 0/1/5 | 0 | 0 |
| 022 | 6: 0/5/11 | 2: 0/1/4 | 2: 0/3/5 | 1: 0/0/2 | 1: 0/0/3 | 0 | 0 |
| 023 | 2: 0/1/5 | 1: 0/0/0 | 1: 0/0/2 | 1: 0/0/0 | 3: 0/2/8 | 0 | 0 |

Source: log, "RESULT step 4 per reviewer kind" (`awk -f kinds.awk` over each chunk's `log.md` at `a0218571d59724ccb91525eaef8aa47db1b84b6c`). 016's code and security rounds read 0 because the keys hold 0 while its log records rounds of other kinds without totals (A.3).

## B.3 Summaries by Kind

Median (range), mean; for research also the mean without 014. n is the number of chunks with the figure recorded.

| Figure | Build, n = 8 | Kernel-adjacent build (019 to 023), n = 5 | Research | Research mean without 014 |
|---|---|---|---|---|
| Rounds | 12 (8 to 13), mean 10.9 | 12 (8 to 12), mean 10.8 | n = 5: 14 (7 to 37), mean 17.2 | 12.2 |
| Blocker | 0 (0 to 7), mean 1.0 | 0 (0 to 7), mean 1.6 | n = 4: 0.5 (0 to 4), mean 1.2 | 0.3 |
| Should-fix | 9 (3 to 24), mean 10.9 | 9 (3 to 24), mean 12.0 | n = 4: 22 (15 to 93), mean 38.0 | 19.7 |
| Nit | 23 (9 to 40), mean 21.8 | 25 (15 to 40), mean 25.6 | n = 4: 27.5 (19 to 144), mean 54.5 | 24.7 |
| Blocker + should-fix | 9.5 (3 to 31), mean 11.9 | 10 (3 to 31), mean 13.6 | n = 4: 22 (16 to 97), mean 39.2 | 20.0 |
| `lesson_covered` | 5.5 (1 to 11), mean 6.2 | 6 (1 to 10), mean 6.2 | n = 4: 7 (4 to 45), mean 15.8 | 6.0 |
| Simplify lines | 17.5 (0 to 59), mean 21.1 | 22 (0 to 59), mean 24.6 | n = 6: 0 (0 to 21), mean 6.2 | 4.2 |

Research rounds cover 012, 013, 014, 017 and 018; research findings and `lesson_covered` cover 013, 014, 017 and 018; research simplify covers all six. 014 is a research chunk, so the build columns have no mean without it. Source: log, "RESULT step 4 totals and summaries" (`summ.awk`, same commit), including its kernel-adjacent line.

Read from the table (*reasoning*): without 014, research chunks drew more blockers and should-fix than build chunks (mean 20.0 against 11.9, over 013, 017 and 018; medians with 014 in, 22 against 9.5) in a similar number of rounds (mean 12.2 over 012, 013, 017 and 018, against 10.9); the simplify pass changed nothing in 4 of the 6 research chunks and in 2 of the 8 build chunks (B.1). With n = 3 or 4 on the research side, one chunk moves these figures (A.5).

## B.4 Per reviewer kind, summed

Summed over the chunks of each Kind whose findings are recorded (012 and 016 left out). "Ran in" counts chunks with at least one round of that kind; the share is that kind's blockers plus should-fix over all blockers plus should-fix of the Kind.

| Reviewer kind | Build (8 chunks; 95 blocker + should-fix): ran in, rounds, blocker / should-fix / nit, share | Research (013, 014, 017, 018; 157): ran in, rounds, blocker / should-fix / nit, share | Research without 014 (60): share |
|---|---|---|---|
| `code` | 8, 23, 2 / 26 / 60, 29% | 3, 7, 0 / 11 / 22, 7% | 17% |
| `security` | 8, 14, 6 / 14 / 15, 21% | 3, 7, 0 / 5 / 3, 3% | 7% |
| `docs` | 8, 17, 0 / 25 / 43, 26% | 4, 19, 1 / 29 / 65, 19% | 23% |
| `spec` | 8, 16, 0 / 14 / 25, 15% | 4, 8, 0 / 14 / 13, 9% | 22% |
| `conditional` | 6, 12, 0 / 7 / 31, 7% | 2, 13, 4 / 53 / 63, 36% | 7% |
| `sources` | 0 | 4, 17, 0 / 40 / 52, 25% | 25% |
| `trial_replay` | 1, 5, 0 / 1 / 0, 1% | 0 | 0% |

Source: log, "RESULT step 4 per reviewer kind totals" (`awk -f perkind.awk kinds.tsv`, and the same with 014's row removed, at `a0218571d59724ccb91525eaef8aa47db1b84b6c`).

Read from the table (*reasoning*): every blocker in build chunks came from `code` (2) and `security` (6), and the 6 security blockers are all chunk 019's (B.2); in research, 014's `conditional` review alone gave 4 blockers and 49 should-fix, so without 014 the research shares spread across `sources`, `docs`, `spec` and `code`. A kind's share says how many findings it raised, not whether another kind would have raised the same ones (B.5).

## B.5 Can findings unique to a reviewer kind be derived?

No. The Metrics block records counts per reviewer kind, defined as distinct findings within that kind summed over its rounds, and has no field that marks a finding another kind also raised (`docs/chunks/_template/log.md`, `## Metrics` comment; log, "RESULT step 4 can findings unique to a reviewer kind be derived"). A search of the 14 chunk logs for words that would mark such an overlap (the stem of "duplicate", `also raised`, `same finding`, `overlap`, `raised by both` or `two`) found 14 lines, none about one finding raised by two reviewer kinds (same entry). The pull request template's Reviews section is one line per reviewer kind (`.github/PULL_REQUEST_TEMPLATE.md`, lines 18 to 40), and the one body read, pull request #126 for chunk 019, gives counts per kind and round with no cross-kind overlap; the other 13 bodies were not read, so that they hold none is *unverified* (same entry).

What can be reported instead is in B.2 and B.4: counts per reviewer kind and each kind's share of blockers and should-fix. A way to record uniqueness from the next chunk on, as a follow-up and not a change made here: each finding in the log's triage line names any other reviewer kind that raised the same point, and the Metrics block gains a per-kind count of findings no other kind raised (*proposal*; the wording of the follow-up issue belongs to Part F).

## B.6 What was not recorded

- **012**: findings by severity per reviewer kind and `lesson_covered`; rounds are recorded (A.3).
- **016**: rounds and findings for every reviewer kind except the three keys that hold 0; at least five rounds ran (A.3).
- **Whether a finding was fixed.** The Metrics block has no fixed or declined count, so how many findings were fixed cannot be summed across chunks from it; the pull request body read (#126) states "All fixed" for some kinds and says security findings were "Fixed except two gaps the maintainer chose to record", in prose (log, "RESULT step 4 can findings unique to a reviewer kind be derived"). The proxy for #71 item 10 therefore has rounds, findings by severity and `lesson_covered` only.
- **Overlap between reviewer kinds** (B.5).
- **Per-round counts** are summed in the Metrics block; any per-round breakdown lives only in prose log lines and pull request bodies and was not tabulated here.
