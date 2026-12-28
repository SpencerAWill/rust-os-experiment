# Workflow measurement: C. Tokens and size

Status: Draft (2026-12-15). A part of [the workflow measurement note](README.md).

Tokens per role and per chunk, the headline metric and why it was chosen, each chunk's changed lines against its issue's Size, and how the ordering of the chunks changes when cache reads are counted. The sample, the sources and the treatment of 013, 014 and 016 are in [Part A](a-sample-and-method.md). Log entries are in [the chunk 024 log](../../chunks/024-measure-workflow/log.toml), cited as (log, "<entry's first words>"); all are dated 2026-12-15.

Definitions: **tok-main** and **tok-agents** are `metrics`' columns, "input + output + cache create tokens; cache reads are in the block only" (log, "RESULT step 1 metrics", the table's footer); **main** is the `main` role of the `[tokens."<role>"."<model>"]` tables, **agents** every other role (`builder`, `researcher`, the reviewers, `lessons-researcher`, ...). **Total** is tok-main plus tok-agents. **Changed lines** are the insertions plus deletions of the chunk's squash commit on `main` (`git show --shortstat`), every file included. **Size** is the issue's Size field in the Project, read today.

## C.1 Tokens per role and per chunk

| Chunk | Kind | tok-main | tok-agents | Total | Main share of total |
|---|---|---|---|---|---|
| 010 | build | 383499 | 1290584 | 1674083 | 23% |
| 011 | build | 342454 | 877685 | 1220139 | 28% |
| 012 | research | 793272 | 3509767 | 4303039 | 18% |
| 013 | research | 556083 | 2237140 | 2793223 | 20% |
| 014 (outlier) | research | 2443740 | 11428564 | 13872304 | 18% |
| 015 | build | 435385 | 666545 | 1101930 | 40% |
| 016 | research | 609531 | 3854301 | 4463832 | 14% |
| 017 | research | 724227 | 2792529 | 3516756 | 21% |
| 018 | research | 527493 | 1808550 | 2336043 | 23% |
| 019 (kernel-adjacent) | build | 843111 | 2481814 | 3324925 | 25% |
| 020 (kernel-adjacent) | build | 574613 | 1552594 | 2127207 | 27% |
| 021 (kernel-adjacent) | build | 706354 | 1228130 | 1934484 | 37% |
| 022 (kernel-adjacent) | build | 658951 | 1408101 | 2067052 | 32% |
| 023 (kernel-adjacent) | build | 532090 | 562283 | 1094373 | 49% |

Source: tok-main and tok-agents as printed by `cargo xtask metrics --fetch` at commit `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7` (log, "RESULT step 1 metrics"), unchanged in the re-run at `9d4bb3424f59822f55dae14ab96107060df0bd3b` (log, "RESULT step 1 addendum"); 013's from `cargo xtask tokens 013` at `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7`, summed with the same definition (log, "RESULT step 1 tokens 013"); 010's from `cargo xtask tokens 010` at `2547e3ed082aa124d86fed65f9cadcd38a23647c`, summed the same way (log, "RESULT fix tokens 010"); totals and shares from `awk -F'\t' -f head.awk head.tsv` at `0571968b235c5694e1311a658190884bbf771c69` (log, "RESULT step 5 headline totals"), and 010's row from `awk -F'\t' -f head2.awk head.tsv` at `2547e3ed082aa124d86fed65f9cadcd38a23647c` (log, "RESULT fix token figures with 010").

- **010**'s figures are a `tokens` run made for this note, as for 013: its Metrics block holds no token tables (`grep -c '^\[tokens'` on its `log.md` prints 0) and `metrics` prints `-` (log, "RESULT step 5 headline totals"), but its session logs remain (log, "RESULT fix tokens 010").
- **013**'s figures are today's `tokens` run, not its Metrics block, which `metrics` cannot read (A.3). Its block holds main 543190 (the close-out snapshot); today's run gives 556083, and the agents' figures agree (log, "RESULT step 1 013's Metrics block"; "RESULT step 5 cache-read-inclusive ordering"). Why main grew is *unverified* (A.3).
- **024**, this chunk, is not recorded: its token tables are pasted at close-out (the comment of `docs/chunks/_template/log.toml`, `## Metrics`), after this note was written, and `metrics` prints `-` (log, "RESULT step 1 addendum").
- The token figures are a snapshot of the session logs when each command ran (A.5).

Summed over all 14 chunks, the total is 45829390 (log, "RESULT fix token figures with 010"). Per Kind: build main 4476457 and agents 10067736 over 8 chunks; research main 5654346 and agents 25630851 over 6 chunks (same entry). Agents are therefore 69.2% of build tokens and 81.9% of research tokens (same entry).

## C.2 The headline metric

**Tokens per chunk (tok-main plus tok-agents), split by Kind.**

| Figure | Build, n = 8 | Kernel-adjacent build (019 to 023), n = 5 | Research, n = 6 | Research mean without 014 |
|---|---|---|---|---|
| Total tokens per chunk | median 1804283.5 (1094373 to 3324925), mean 1818024.1 | median 2067052 (1094373 to 3324925), mean 2109608.2 | median 3909897.5 (2336043 to 13872304), mean 5214199.5 | 3482578.6 |
| Tokens per changed line (build only) | median 989.0 (188.6 to 2669.2) | not computed separately | not given (below) | not given |

Source: log, "RESULT fix token figures with 010" (`head2.awk` at `2547e3ed082aa124d86fed65f9cadcd38a23647c`), which repeats "RESULT step 5 headline totals" (`head.awk` at `0571968b235c5694e1311a658190884bbf771c69`) with 010 added; the kernel-adjacent and research columns are unchanged by it. Build n is 8 with 010's `tokens` run; 014 is a research chunk, so the build columns have no mean without it. Per-chunk tokens per changed line for build chunks: 010 863, 011 800, 015 189, 019 982, 020 1299, 021 2224, 022 996, 023 2669 (same entries).

Why this metric (*reasoning*):

- **It is recorded for all 14 chunks and reproduces from logged commands** (`metrics`, plus `tokens 013` and `tokens 010`). Reviewer runs and findings are self-reported counts with two gaps (012, 016; B.6), review batches are only estimated (B.1), and wall-clock is recorded only in part (C.5).
- **It is split by Kind because the Kinds differ by about two to one.** The research median is 3909897.5 against 1804283.5 for build (2.17 times; log, "RESULT fix token figures with 010"), and the research mean without 014 is still 3482578.6 (table above). One figure over both would describe neither.
- **Tokens per changed line is a secondary column for build chunks only.** A research chunk's lines are its note and its records, whose length follows the question rather than the work done; even for build chunks the lines include logs, specs and plans, and 015's total counts moved text twice (C.3). The per-line figure varies about 14 times from lowest to highest (188.6 to 2669.2) where the build totals vary about 3 times (1094373 to 3324925), so the per-line figure says more about how many lines a chunk produced than about its cost.
- **`metrics`' definition (cache reads left out) is used for the headline** because it is what `metrics` prints; cache reads are about 94.5% of all tokens and change the ordering of the chunks (C.4), so they are reported beside it, not instead of it.

## C.3 Changed lines against Size

| Chunk | Kind | Size (today) | Merged commit | Files | Changed lines |
|---|---|---|---|---|---|
| 010 | build | M | `123e36b8b3ce8cea97c8ea15df68662473ea04e3` | 9 | 1939 |
| 011 | build | M | `2c36a600c1c507b79b34ac8e9145d5de87b86f88` | 15 | 1525 |
| 012 | research | M | `b0159d46de024ac5ac78ee8ddd3862909a8bbf3b` | 25 | 1701 |
| 013 | research | M | `b06ac77f21221f6bcfa5623c6407b626038d73ed` | 37 | 1742 |
| 014 | research | M | `946a22a440c6a1671220ce25eb30890ad3a34904` | 49 | 3966 |
| 015 | build | M | `828dd970ef3317ac56f168ac96f1fdfbd21376b7` | 87 | 5844 |
| 016 | research | M | `e4c26a1595bcff5b28545c42ee7f7e3abc060661` | 19 | 1274 |
| 017 | research | M | `eef83ba7322e156d87005de5384f1a920a9963d6` | 66 | 1916 |
| 018 | research | M | `ba201f804eaaa57a4fa6bb68e48bf1161def10e0` | 24 | 1319 |
| 019 | build | M | `0fcbae62774d588c1e5e37cee6c748010f9012c3` | 51 | 3385 |
| 020 | build | M | `717157fd19692901eaa0856938054e38e8703266` | 27 | 1637 |
| 021 | build | M | `2b4588da523c6599223b294da7bd946b0844ab43` | 18 | 870 |
| 022 | build | L | `b8389659a5d800a236d872af4f2b73a66cd87a9d` | 28 | 2076 |
| 023 | build | M | `60bbfb7105f21257e30f43cb8c09791e0233a2a6` | 12 | 410 |

Source: log, "RESULT step 1 size and kind" (`git show --shortstat --format= <commit>` at `96ed0dd8a7f620c4969a7b072a6a19e564beb5d7`; Size from `gh project item-list 8 ...`, the field's value today). Medians from log, "RESULT step 5 headline totals": build 1788 (410 to 5844, n = 8), research 1721.5 (1274 to 3966, n = 6), all 14 chunks 1721.5.

- Thirteen issues read M and one (#114, chunk 022) reads L. The M chunks span 410 to 5844 changed lines; the one L chunk, 2076, has fewer changed lines than three M chunks (015, 014, 019) (same entries; *reasoning* for the comparison).
- 015 moved text between files, so its 5844 counts each moved line twice (log, "RESULT step 1 size and kind").
- The totals include every file of the squash: logs, specs, plans, notes and code (same entry); code lines alone were not separated.

Read from the table (*reasoning*): with one L in 14, Size as recorded today does not separate the chunks, so it cannot be set against cost or findings; changed lines can, with the caveats above. Whether the Size field was M when each chunk was scheduled is not recorded (A.1).

## C.4 With cache reads included

Cache reads are the context a request re-reads, so counting them weights a chunk by how long its sessions ran with a large context. Over the 14 chunks, `metrics`' definition sums to 45816497 by the Metrics blocks (010 by its `tokens` run) and the total with cache reads to 829957317, of which cache reads are 94.5% (main 268421191, agents 515719629) (log, "RESULT step 5 cache-read-inclusive ordering" for 13 chunks; "RESULT fix token figures with 010" for the sums with 010). The blocks' sum differs from C.1's 45829390 only by 013's main role (543190 in its block against 556083 today; same entries). Per chunk, cache reads are 92.7% (010) to 96% of the total (same entries; "RESULT fix tokens 010").

| Rank (largest first) | `metrics`' definition (total) | Total with cache reads | Main role with cache reads |
|---|---|---|---|
| 1 | 014 | 014 (250336371) | 014 (50525753) |
| 2 | 016 | 012 (89989201) | 017 (22596253) |
| 3 | 012 | 016 (80720721) | 019 (21862443) |
| 4 | 017 | 017 (66327135) | 013 (19572893) |
| 5 | 019 | 013 (61778962) | 022 (19340147) |
| 6 | 013 | 018 (54165747) | 023 (18459772) |
| 7 | 018 | 019 (49148847) | 020 (18430009) |
| 8 | 020 | 022 (32710938) | 015 (17597869) |
| 9 | 022 | 020 (30367771) | 012 (17519762) |
| 10 | 021 | 021 (27796131) | 021 (16878951) |
| 11 | 010 | 015 (23764331) | 018 (16735397) |
| 12 | 011 | 010 (22828928) | 016 (14966607) |
| 13 | 015 | 023 (21005820) | 011 (12659909) |
| 14 | 023 | 011 (19016414) | 010 (11393336) |

Source: log, "RESULT step 5 cache-read-inclusive ordering" (`awk -f blk.awk` over each chunk's `log.md` and `awk -F'\t' -f cr.awk blk.tsv` at `0571968b235c5694e1311a658190884bbf771c69`; 013 by its block; with today's `tokens 013` figures its places are unchanged, same entry), with 010 from its `tokens` run placed by `sort` (log, "RESULT fix token figures with 010", at `2547e3ed082aa124d86fed65f9cadcd38a23647c`). Medians of the total with cache reads: build 25780231 (n = 8), research 73523928 (n = 6) (same entry).

Where the orderings differ (*reasoning*, from the table):

- **Totals.** With cache reads, all six research chunks rank 1 to 6 and every build chunk below them; by `metrics`' definition 019 (build) ranks 5th, above 013 and 018. 011 moves from 12th to last, 015 from 13th to 11th, 010 from 11th to 12th. The research-over-build gap widens: the research median is 2.85 times the build median with cache reads (73523928 against 25780231) against 2.17 times without (C.2; log, "RESULT fix token figures with 010").
- **The main role alone** orders the chunks differently from either total: with cache reads its range outside 014 is narrow (11393336 to 22596253), and research chunks 012, 018 and 016 fall to 9th, 11th and 12th; only build chunks 021, 011 and 010 rank below any of them. The main session's context cost is similar across Kinds; the research chunks' larger totals come from the agents (C.1's agents shares). The context growth behind the main role's cache reads is Part D's.

## C.5 Wall-clock per chunk, where recorded

`metrics` prints no whole-chunk wall-clock. Its `work+review` column (from the plan commit to the commit before the lessons commit, by commit dates) is the nearest recorded span: 010 48m, 011 29m, 012 4h09m, 013 1h57m, 014 not recorded, 015 20m, 016 not recorded, 017 1h26m, 018 58m, 019 5h24m, 020 51m, 021 7h36m, 022 45m, 023 5h46m (log, "RESULT step 1 addendum", `cargo xtask metrics` at `9d4bb3424f59822f55dae14ab96107060df0bd3b`). These spans include time the maintainer was away (log, "RESULT step 3 waits, figures"; Part D gives the waits), so they are not a cost of the work alone (*reasoning*), and they are not used in the headline.

## C.6 What was not recorded

- **024**'s tokens, until its close-out (C.1).
- **Whole-chunk wall-clock**, and `work+review` for 014 and 016 (C.5).
- **The Size field at scheduling time**; only today's value was read (C.3).
- **Code lines apart from documents** in each chunk's changed lines (C.3).
