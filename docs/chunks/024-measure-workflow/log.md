# 024 log: Measure the workflow over chunks 010 to 023

- **Status:** Living (2026-12-15)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-15 done milestone M2 completed at 60bbfb7: tagged m2 and pushed, GitHub milestone M2 closed (checklist items for /lessons-refresh and the model re-check remain with the maintainer); M3 is current.
- 2026-12-15 done claimed chunk 024 for #135 on chunk/135-measure-workflow (dispatch: registered agents).
- 2026-12-15 decision item 10 of #71 gets a proxy (findings per reviewer kind, fixed, lesson_covered), recommendation defer, replay named as the follow-up (maintainer agreed).
- 2026-12-15 decision `escaped-from` defined in docs/workflow.md only, no issue-form field (maintainer agreed).
- 2026-12-15 decision headline metric: tokens per chunk split by kind (my call; spec 4.3).
- 2026-12-15 done lessons: docs/chunks/**, docs/research/**, docs/workflow.md -> docs-1, docs-2, docs-3, docs-4, docs-5, specs-1, specs-2, specs-4, specs-5, specs-6, specs-8
- 2026-12-15 surprise `cargo xtask metrics` offline shows `-` for tokens in 010, 013 and stage times for chunks after 009, and 0 rounds for 016; 4.1 plans `--fetch` and says why a chunk is missing.

- 2026-12-15 done grill cold read: main session's calls: sample described by declared Kind (8 build, 6 research; 019 to 023 are kernel code); outliers kept and flagged, median and range with mean with and without 014; headline tokens use metrics' definition and §4.4 counts cache reads; Size for item 3 is actual changed lines of the merged commit; sessions chosen by gitBranch, stages by commit timestamps; no autocompact cap cited (not in the repository); item 5 defers if logs for fewer than 6 chunks remain.

- 2026-12-15 decision waits: from metrics --fetch columns, else session-log timestamps only (no text), else not recorded; escapes: bounded retrospective over fix: commits and issues since 010, attributed only where named (maintainer agreed to both).

- 2026-12-15 decision spec approved by the maintainer; status Accepted.

- 2026-12-15 done plan written: 9 steps (3 evidence, 4 note parts, workflow edit, recommendations); no extra lesson paths beyond stage 1's list.

- 2026-12-15 done RESULT step 1 metrics: `cargo xtask metrics --fetch` at HEAD 96ed0dd8a7f620c4969a7b072a6a19e564beb5d7 (`git rev-parse HEAD`), exit 0. Every fetch failed in the sandbox: `git fetch ... origin main` and each `pull/<n>/head` (79, 82, 84, 86, 92, 105, 110, 119, 126, 128, 130, 133, 134) printed "fatal: unable to access 'https://github.com/SpencerAWill/rust-os-experiment.git/': Proxy CONNECT aborted; continuing without it" (the sandbox's network proxy does not allow github.com). A re-run declaring github.com as an allowed host was refused by the auto-mode permission classifier, so this table is the offline result. Local `origin/main` and `main` are both 60bbfb7105f21257e30f43cb8c09791e0233a2a6 (`git rev-parse origin/main main`), so every merged chunk commit is present; no `refs/pull/<n>/head` for 79 to 134 is local (`git for-each-ref refs/pull`), which is why every stage-time column is `-` for 010 to 023. Output (cargo's two lines and the fetch warnings left out):
    chunk                             rounds  blocker  should_fix  nit  lessons  simplify  tok-main  tok-agents  spec  plan  work  review  compound  close-out  work+review  plan-pause  go-ahead
    000-foundations                        -        -           -    -        -         -         -           -     -     -     -       -         -          -            -           -         -
    001-dev-environment*                  11        -           -    -        -         0         -           -     -     -     -       -         -          -            -           -         -
    002-process-sync*                     10        -           -    -        -         -         -           -     -     -     -       -         -          -            -           -         -
    003-host-safety*                      19        -           -    -        -         -         -           -     -     -     -       -         -          -            -           -         -
    004-spike-runner*                      8        -           -    -        -         -         -           -     -     -     -       -         -          -            -           -         -
    005-goals-hardware-baseline*           7        0          13   20        -         0         -           -     -     -     -       -         -          -            -           -         -
    006-chunk-sequence-numbers             -        -           -    -        -         -         -           -     -    0m     -       -        0m         0m          53m          1m        1m
    007-lesson-recurs-becomes-check        -        -           -    -        -         -         -           -    9m    0m    9m     17m        1m         0m          27m          2m        1m
    008-replayable-skill-trials            -        -           -    -        -         -         -           -    6m    0m   43m     14m        2m         1m          57m          2m        1m
    009-privilege-model                    -        -           -    -        -         -         -           -   44m    0m     -       -        0m         1m        1h03m         10m       11m
    010-xtask-metrics-table               13        0          19   25       11        12         -           -     -     -     -       -         -          -            -           -         -
    011-token-usage-by-role               12        0           4   12        3        34    342454      877685     -     -     -       -         -          -            -           -         -
    012-boot-path-toolchain               15        -           -    -        -        21    793272     3509767     -     -     -       -         -          -            -           -         -
    013-test-strategy-unsafe-policy        -        -           -    -        -         -         -           -     -     -     -       -         -          -            -           -         -
    014-exokernel-interface               37        4          93  144       45        16   2443740    11428564     -     -     -       -         -          -            -           -         -
    015-split-research-notes               8        0           4    9        5         0    435385      666545     -     -     -       -         -          -            -           -         -
    016-shim-placement                     0        -           -    -        -         0    609531     3854301     -     -     -       -         -          -            -           -         -
    017-crate-workspace-layout            13        0          17   31        9         0    724227     2792529     -     -     -       -         -          -            -           -         -
    018-kernel-external-crates             7        1          15   19        5         0    527493     1808550     -     -     -       -         -          -            -           -         -
    019-workspace-skeleton                12        7          24   21        6        13    843111     2481814     -     -     -       -         -          -            -           -         -
    020-xtask-build-run-riscv64-boot      12        0          15   40        9        29    574613     1552594     -     -     -       -         -          -            -           -         -
    021-boot-aarch64-qemu-serial          10        1           9   27       10        59    706354     1228130     -     -     -       -         -          -            -           -         -
    022-boot-x86-64-limine-qemu           12        0           9   25        5        22    658951     1408101     -     -     -       -         -          -            -           -         -
    023-headless-boot-tests-ci             8        0           3   15        1         0    532090      562283     -     -     -       -         -          -            -           -         -
    024-measure-workflow                   0        0           0    0        0         0         -           -    6m    0m     -       -         -          -            -           -         -
    
    notes:
      000-foundations: no `## Metrics` heading
      001-dev-environment: no findings table for: spec
      002-process-sync: no findings table for: spec
      003-host-safety: no findings table for: code, conditional, docs, spec
      004-spike-runner: no findings table for: conditional, spec
      006-chunk-sequence-numbers: no `## Metrics` heading
      007-lesson-recurs-becomes-check: no `## Metrics` heading
      008-replayable-skill-trials: no `## Metrics` heading
      009-privilege-model: no `## Metrics` heading
      010-xtask-metrics-table: refs/pull/79/head is not local (run with --fetch)
      011-token-usage-by-role: refs/pull/82/head is not local (run with --fetch)
      012-boot-path-toolchain: no findings table for: code, conditional, docs, security, sources, spec
      012-boot-path-toolchain: refs/pull/84/head is not local (run with --fetch)
      013-test-strategy-unsafe-policy: no `## Metrics` heading
      013-test-strategy-unsafe-policy: refs/pull/86/head is not local (run with --fetch)
      014-exokernel-interface: refs/pull/92/head is not local (run with --fetch)
      015-split-research-notes: refs/pull/105/head is not local (run with --fetch)
      016-shim-placement: no findings table for: conditional, docs, sources, spec
      016-shim-placement: the status line names no PR and is not Living
      017-crate-workspace-layout: refs/pull/110/head is not local (run with --fetch)
      018-kernel-external-crates: refs/pull/119/head is not local (run with --fetch)
      019-workspace-skeleton: refs/pull/126/head is not local (run with --fetch)
      020-xtask-build-run-riscv64-boot: refs/pull/128/head is not local (run with --fetch)
      021-boot-aarch64-qemu-serial: refs/pull/130/head is not local (run with --fetch)
      022-boot-x86-64-limine-qemu: refs/pull/133/head is not local (run with --fetch)
      023-headless-boot-tests-ci: refs/pull/134/head is not local (run with --fetch)
    
    `-`: not recorded or not found, never estimated. `*`: counts reconstructed (backfilled).
    Times are differences of commit committer dates.
    work+review runs from the plan commit to the commit before the lessons commit.
    The plan pause (plan commit to the first step commit) is part of work, not extra time.
    The spec-approval wait is inside spec; the pause before review is inside review.
    go-ahead runs from the close-out commit to the merge on origin/main.
    tok-main and tok-agents are input + output + cache create tokens; cache reads are in the block only.
- 2026-12-15 done RESULT step 1 tokens 013: `cargo xtask tokens 013` at HEAD 96ed0dd8a7f620c4969a7b072a6a19e564beb5d7, exit 0 (the logs for branch `chunk/5-...` still exist). Output, one table per line (fields as printed):
    [tokens."builder"."claude-sonnet-5-5"] input = 122 output = 47577 cache_read = 3250271 cache_create = 276445
    [tokens."lessons-researcher"."claude-haiku-5-5"] input = 6 output = 3169 cache_read = 25291 cache_create = 29225
    [tokens."main"."claude-sonnet-5-5"] input = 462 output = 111026 cache_read = 20533794 cache_create = 444595
    [tokens."researcher"."claude-opus-5-5"] input = 492 output = 161994 cache_read = 21670520 cache_create = 615885
    [tokens."review-code"."claude-opus-5-5"] input = 148 output = 55649 cache_read = 4395759 cache_create = 259426
    [tokens."review-docs"."claude-sonnet-5-5"] input = 58 output = 15013 cache_read = 838407 cache_create = 147604
    [tokens."review-security"."claude-opus-5-5"] input = 56 output = 14706 cache_read = 685718 cache_create = 106291
    [tokens."review-sources"."claude-opus-5-5"] input = 224 output = 55732 cache_read = 8474627 cache_create = 271735
    [tokens."review-spec"."claude-sonnet-5-5"] input = 32 output = 11765 cache_read = 438064 cache_create = 113664
    [tokens."spec-reader"."claude-opus-5-5"] input = 16 output = 7427 cache_read = 190272 cache_create = 42679
    totals are a snapshot of the logs when this ran; sessions still open can add more
  Summed with metrics' definition (input + output + cache create; `awk` over the output, main role vs the rest): tok-main = 556083, tok-agents = 2237140; cache reads main 20533794, agents 39968929.
- 2026-12-15 surprise RESULT step 1 013's Metrics block: 013's `log.md` does hold a filled Metrics block with token tables, but no `## Metrics` heading line, so `metrics` reports "no `## Metrics` heading" and prints `-`. `git show <commit>:docs/chunks/013-test-strategy-unsafe-policy/log.md | grep -c '^## Metrics'` prints 0 at both commits that touched it (b06ac77f21221f6bcfa5623c6407b626038d73ed, the merge, and 828dd970ef3317ac56f168ac96f1fdfbd21376b7): the heading was missing from the merge on. Block values read with `sed -n 136,195p` on that file: rounds code 3, security 3, docs 3, spec 2, conditional 0, sources 3, trial_replay 0 (total 14); findings blocker 0, should_fix 27 (code 8, security 3, docs 4, spec 5, sources 7), nit 24 (code 5, docs 6, sources 13); lesson_covered 4 (docs-3, docs-5, specs-4, spikes-1); simplify 0 files, 0 lines. Its token tables match today's run on every role except main (block: input 434, output 107544, cache_read 19029703, cache_create 435212; today: 462, 111026, 20533794, 444595), by `diff` of the block's tables against the run's; why main grew since close-out is not known (a later session on that branch is the likely cause, unverified).
- 2026-12-15 done RESULT step 1 size and kind: at HEAD 96ed0dd8a7f620c4969a7b072a6a19e564beb5d7. Commands: PR number from each `log.md` Status line (`grep -m1 Status`); merged commit by `git log main --format='%H %s' | grep "(#<pr>)$"` (016's Status names no PR; `git log main --oneline --grep='#7)'` gives e4c26a1, PR #108); `git show --shortstat --format= <commit>`; each is a single-parent squash commit (`git rev-list --parents -n1`); Kind from the spec's `**Kind:**` line; Size from `gh project item-list 8 --owner SpencerAWill --limit 1000 --format json --jq '...'` (the field's value today, not necessarily at scheduling). Total = insertions + deletions.
    chunk issue Kind     Size PR   merged commit                             files  ins   del   total
    010   #40   build    M    #79  123e36b8b3ce8cea97c8ea15df68662473ea04e3   9   1934     5   1939
    011   #41   build    M    #82  2c36a600c1c507b79b34ac8e9145d5de87b86f88  15   1499    26   1525
    012   #4    research M    #84  b0159d46de024ac5ac78ee8ddd3862909a8bbf3b  25   1685    16   1701
    013   #5    research M    #86  b06ac77f21221f6bcfa5623c6407b626038d73ed  37   1721    21   1742
    014   #6    research M    #92  946a22a440c6a1671220ce25eb30890ad3a34904  49   3941    25   3966
    015   #91   build    M    #105 828dd970ef3317ac56f168ac96f1fdfbd21376b7  87   3248  2596   5844
    016   #7    research M    #108 e4c26a1595bcff5b28545c42ee7f7e3abc060661  19   1266     8   1274
    017   #8    research M    #110 eef83ba7322e156d87005de5384f1a920a9963d6  66   1817    99   1916
    018   #109  research M    #119 ba201f804eaaa57a4fa6bb68e48bf1161def10e0  24   1310     9   1319
    019   #111  build    M    #126 0fcbae62774d588c1e5e37cee6c748010f9012c3  51   3339    46   3385
    020   #112  build    M    #128 717157fd19692901eaa0856938054e38e8703266  27   1612    25   1637
    021   #113  build    M    #130 2b4588da523c6599223b294da7bd946b0844ab43  18    803    67    870
    022   #114  build    L    #133 b8389659a5d800a236d872af4f2b73a66cd87a9d  28   1966   110   2076
    023   #115  build    M    #134 60bbfb7105f21257e30f43cb8c09791e0233a2a6  12    408     2    410
  Kind count: 8 build (010, 011, 015, 019 to 023), 6 research (012, 013, 014, 016, 017, 018). Every issue is Size M except #114 (L). Totals include every file of the squash (logs, specs, plans, notes, code); 015 moved text between files, so its total counts moves twice.
- 2026-12-15 done RESULT step 1 why 016 shows 0 rounds, known by reading the code and the log, not by a run: 016's Metrics `[rounds]` holds only `code = 0`, `security = 0`, `trial_replay = 0` (`grep -n -A3 '^\[rounds\]'` on its `log.md`, lines 137 to 140), and `xtask/src/metrics.rs` lines 112 to 117 sum the values of the keys present, so the absent kinds count nothing and the total is 0. The log's line 127 says why they are absent: "the counts of rounds 2 and 3 were not written to this log when they came in ... the totals below are therefore left out rather than guessed". What the log does record: round 1 at 64fe13c (spec 2 should-fix 2 nit; docs 4 should-fix 5 nit; sources 1 should-fix 9 nit; conditional 1 blocker 2 should-fix 4 nit), rounds 2 to 4 at three later heads (round 4: one conditional blocker, docs 2 should-fix, sources nits only, counts otherwise not given), round 5 at 4fb30a2 (docs 0/0/4; conditional 0/3/3). So at least five rounds ran and 016's real round and finding totals are not recorded. Its findings columns show `-` because the spec, docs, sources and conditional findings tables are absent (metrics note "no findings table for: conditional, docs, sources, spec"); tokens are present (tok-main 609531, tok-agents 3854301). The metrics note "the status line names no PR and is not Living" is because 016's Status reads "Historical (2026-12-13)" with no PR number.
- 2026-12-15 lesson? a `## Metrics` block without its heading line (013) or with kinds left out rather than written as unknown (016) reads as `-` or 0 in `metrics`; a missing heading is silent and a 0 total looks like a real figure. Candidate check: `metrics` notes a kind with rounds absent, or `check-docs` requires the heading in a Historical log.
- 2026-12-15 done step 1 checked: only log.md changed, 5 RESULT entries, typos clean, privacy grep empty; the fetch was blocked by the sandbox proxy (offline table only, see plan Deviations).
- 2026-12-15 done RESULT step 2 method (context growth): at HEAD c9d377e166af5b20412c2f30f72b3d567f292b71 (`git rev-parse HEAD`). Session selection follows `xtask/src/tokens.rs`: the log directory is `~/.claude/projects/` plus the main checkout's root with `/` as `-` (`logs_dir`, lines 201 to 207); the main session is every top-level `*.jsonl` file of it, read with role `main` (`collect`, lines 267 to 271; subagent files under `<session>/subagents/` are other roles and are left out here); a line counts when `type` is `assistant`, `gitBranch` starts `chunk/<issue>-` (`Branch::Prefix` and `matches`, lines 30 to 48; issue digits from the spec's Issue line, `parse_issue`, lines 181 to 199), `message.model` is not `<synthetic>` (lines 102 to 104), and each `message.id` counts once (lines 134 to 142). Issues: 010 #40, 011 #41, 012 #4, 013 #5, 014 #6, 015 #91, 016 #7, 017 #8, 018 #109, 019 #111, 020 #112, 021 #113, 022 #114, 023 #115. Context of one request = `input_tokens + cache_read_input_tokens + cache_creation_input_tokens`. Fields read: `type`, `gitBranch`, `timestamp`, `message.model`, `message.id`, `message.usage` (three counts), the file name's first 8 characters as a session key (kept in the scratchpad, not logged); no text field. jq program `ctx.jq`:
    select(.type == "assistant")
    | select((.gitBranch // "") | test("^chunk/(4|5|6|7|8|40|41|91|109|111|112|113|114|115)-"))
    | select(.message.model != "<synthetic>")
    | [ (.gitBranch | capture("^chunk/(?<n>[0-9]+)-").n),
        (input_filename | split("/") | last | .[0:8]),
        .timestamp, (.timestamp | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601),
        .message.id,
        (.message.usage.input_tokens + .message.usage.cache_read_input_tokens + .message.usage.cache_creation_input_tokens) ]
    | @tsv
  Run: `jq -r -f ctx.jq "$D"/*.jsonl | sort -t$'\t' -k3,3 | awk -F'\t' '!seen[$5]++' > dedup2.tsv` with `D` the directory above (96 top-level session files, 670M, by `ls | wc -l` and `du -sh`), exit 0: 5760 matching lines, 2823 after keeping the first line per `message.id` (one API request each). Check against `cargo xtask tokens 013`: the sum of 013's context column is 20978851 (`awk -F'\t' '$1==5{s+=$6}'`), equal to its main role's input 462 + cache_read 20533794 + cache_create 444595. No chunk's logs are gone: all 14 issues have lines.
- 2026-12-15 done RESULT step 2 per-chunk context: `cut -f1,2,3,5,6 dedup2.tsv | awk -f stats.awk | sort -n`, where `stats.awk` counts rows per issue, takes the first row's context, the maximum, and the median (insertion sort; mean of the two middle values when even). Distinct sessions from `sess.awk` (rows grouped by session key). Output, as a table (contexts in tokens; times UTC):
    chunk issue requests sessions first   median  max     first request         last request
    010   #40   121      3        59108   85651   165063  2026-12-06T15:54:32Z  2026-12-06T16:54:32Z
    011   #41   133      3        60171   95143   158481  2026-12-06T19:30:24Z  2026-12-06T20:13:56Z
    012   #4    170      3        59223   112491  165790  2026-12-06T20:24:30Z  2026-12-07T01:02:44Z
    013   #5    190      3        60697   109919  166489  2026-12-07T01:08:25Z  2026-12-07T03:45:53Z
    014   #6    538      4        58718   119174  166743  2026-12-07T03:55:56Z  2026-12-08T18:10:53Z
    015   #91   173      3        58526   108626  163070  2026-12-08T19:06:00Z  2026-12-08T19:48:30Z
    016   #7    157      3        67420   95222   164465  2026-12-12T02:26:22Z  2026-12-13T18:32:15Z
    017   #8    215      3        54906   113501  166752  2026-12-13T18:39:44Z  2026-12-13T20:24:22Z
    018   #109  172      3        55938   106385  165828  2026-12-14T22:34:38Z  2026-12-14T23:46:43Z
    019   #111  214      3        59406   106265  166807  2026-12-14T23:48:01Z  2026-12-15T05:25:32Z
    020   #112  176      3        55960   106311  166334  2026-12-15T05:27:46Z  2026-12-15T06:31:44Z
    021   #113  183      4        54868   106142  166807  2026-12-15T06:32:50Z  2026-12-15T14:25:15Z
    022   #114  192      3        59689   103733  166457  2026-12-15T14:31:35Z  2026-12-15T15:53:42Z
    023   #115  189      3        55600   111086  156606  2026-12-15T15:56:43Z  2026-12-15T22:34:50Z
  A fresh session's first request is 50129 to 67420 tokens (the 42 sessions' `ctx_start` from `sess.awk`; two one- or two-request side sessions start at 42461 and 42406).
- 2026-12-15 done RESULT step 2 context at the pauses: branch commits from `git log --reverse --format='%h%x09%ct%x09%s' origin/chunk/<branch> --not main` (the branches are gone locally except 014's and 015's, but all 14 remote-tracking refs `origin/chunk/*` are local; 387 commits). After the maintainer fetched the pull request heads, `git rev-parse refs/pull/<N>/head` equals `git rev-parse origin/chunk/<branch>` for all 14 (PRs 79, 82, 84, 86, 92, 105, 108, 110, 119, 126, 128, 130, 133, 134), and `git rev-list --count refs/pull/<N>/head --not main` gives the same counts (18, 20, 24, 26, 59, 20, 30, 30, 19, 36, 29, 26, 26, 24; sum 387), so the commits below are the PR heads' commits. Boundaries by the subject patterns of `xtask/src/metrics.rs` lines 211 to 216 (`docs: accept the * spec`, `docs: add the * plan`, `refactor: simplify`, lessons, close out); the review pause is the commit before `refactor: simplify`. 014 has no separate accept or plan subject: its `docs: accept the exokernel interface spec and add its plan` (2126959) is used for both, and its close is `docs(chunk): close out chunk 014` (612f713). Context at a commit = the last request at or before its `%ct` (`at.awk`); "cleared at" = the last request before the next session started (`sess.awk`, `ctx_end` of the session, and the drop list below), with the commit that preceded the new session:
    chunk plan commit ctx  cleared at  review-pause commit ctx  cleared at  next session started after
    010   109694           110035      91734 (868ae1c)          92397       plan 6b87c36; 868ae1c
    011   126340           132618      93975 (daaed3a)          95189       plan ac19f89; daaed3a
    012   120500           126159      155950 (f14a832)         158048      plan b468094; f14a832
    013   128224           129151      no simplify commit       157183      plan bb0bc28; 8b07e23 "point the unsafe policy at ADR 0006"
    014   122063           124500      141028 (9a6ef28)         141782      2126959; 9a6ef28 (plus a one-request session after c202d2a)
    015   128495           129256      no simplify commit       163070      plan b4830ab; d2c36d0 "record the work stage result"
    016   131833           139206      no simplify commit       134316      a91c815 "amend the ... spec and plan" (after the plan); 64fe13c
    017   136480           143417      no simplify commit       136754      plan a19b630; 6c5ae7f "record the layout chunk's closing evidence"
    018   132403           133136      no simplify commit       105856      plan a77b8d8; ac0dafd "record what ADR 0011 settled"
    019   158146           159221      95216 (1db29de)          95908       plan 9a1402e (session started 3 s after f600cce); 1db29de
    020   137451           137984      163389 (c5b09e5)         163942      plan 3d8bf60; c5b09e5
    021   148051           149199      138382 (c4978ab)         139680      plan d59e5de (plus a two-request session after 7ea1b8a); c4978ab
    022   105549           105816      151038 (f5512a0)         152822      plan d0ca6e9; f5512a0
    023   121318           125210      no simplify commit       156606      plan befff38; 5311abf "say CI boots all three architectures"
  Plan-pause context ranges 105816 to 159221 (median of the 14 "cleared at" values 130937, by `sort -n` of the column: 129256 and 132618 are the middle pair); every chunk started a second session after its plan commit (016 after a91c815, 280 s after the plan commit) and a third later; for the 6 chunks without a simplify commit the third started after the commit named in the last column, so whether that was the review pause is read from the subject only. Context at accept, lessons and close-out commits is in the `at.awk` output (e.g. 010 accept 101686, lessons 163359, close 81843), not tabled here.
- 2026-12-15 done RESULT step 2 sharp drops: `cut -f1,2,3,5,6 dedup2.tsv | awk -f drops.awk`, a drop = a request whose context is below 0.7 of the previous request of the same chunk; 54 drops, 30 at a change of session file and 24 inside one session. Compactions counted with a second jq program over the same files, fields `type`, `subtype`, `gitBranch`, `timestamp`, `compactMetadata.trigger`, `compactMetadata.preTokens` only: `select(.type == "system" and .subtype == "compact_boundary") | select((.gitBranch // "") | test("^chunk/(4|5|6|7|8|40|41|91|109|111|112|113|114|115)-")) | [ (.gitBranch | capture("^chunk/(?<n>[0-9]+)-").n), .timestamp, (.compactMetadata.trigger // "-"), (.compactMetadata.preTokens // "-") ] | @tsv`, deduplicated on chunk and timestamp: 23 boundaries, all `trigger` auto, `preTokens` 166931 to 173331; the chunk's first request after each boundary comes 0 to 32 s later (whole seconds; 21 of 23 within 6 s), and each such request is one of the same-session drops. Per chunk (compactions; same-session drops before -> after where they differ): 010 1; 011 0; 012 1; 013 1; 014 10, plus one same-session drop with no boundary (2026-12-08T17:06:39Z, 145699 -> 88323, cause unknown); 015 0; 016 1; 017 2; 018 1; 019 2; 020 1; 021 1; 022 2 (one in the brainstorm session, before the plan pause); 023 0. Contexts after a compaction: 67396 to 96239. The 30 session-change drops are the two later session starts per chunk (28) plus the starts of 014's one-request and 021's two-request side sessions (a return from a side session to the earlier session is not a drop); whether each new session began with `/clear` or a fresh start was not read (it would need message text).
- 2026-12-15 surprise every chunk's main context reached 156606 to 166807 at its peak and auto-compaction fired near 167k to 173k (`preTokens`) in 11 of 14 chunks, 014 ten times; the pauses keep a fresh session at about 50k to 60k, so a session gains roughly 100k before it compacts.
- 2026-12-15 lesson? `tokens` sums cache reads but cannot show context at a point in time; a `cargo xtask context <NNN>` (per-request context and compaction count by `gitBranch`) would make R6-style evidence one command instead of four ad hoc programs.
- 2026-12-15 done step 2 checked: only log.md changed; privacy grep matches only lines 122 and 132, which name the log directory pattern; typos clean; 013's context sum reproduces `tokens`' main figures exactly.
- 2026-12-15 done RESULT step 1 addendum, metrics offline with PR heads local: the maintainer ran `git fetch origin 'refs/pull/*/head:refs/pull/*/head'` outside the sandbox, then `cargo xtask metrics` (offline) at HEAD 9d4bb34 (`git rev-parse HEAD`), exit 0. This replaces the stage-time and wait columns of the first step 1 table; rounds, findings and tokens are unchanged. Still `-`: 014 (no spec, plan, work, close-out times), 016 (status line names no PR), 013 and 024 as shown. 013's plan-pause column is 26m and its work+review 1h57m while work and review are `-`.
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
         Running `target/debug/xtask metrics`
    chunk                             rounds  blocker  should_fix  nit  lessons  simplify  tok-main  tok-agents  spec  plan   work  review  compound  close-out  work+review  plan-pause  go-ahead
    000-foundations                        -        -           -    -        -         -         -           -     -     -      -       -         -          -            -           -         -
    001-dev-environment*                  11        -           -    -        -         0         -           -     -     -      -       -         -          -            -           -         -
    002-process-sync*                     10        -           -    -        -         -         -           -     -     -      -       -         -          -            -           -         -
    003-host-safety*                      19        -           -    -        -         -         -           -     -     -      -       -         -          -            -           -         -
    004-spike-runner*                      8        -           -    -        -         -         -           -     -     -      -       -         -          -            -           -         -
    005-goals-hardware-baseline*           7        0          13   20        -         0         -           -     -     -      -       -         -          -            -           -         -
    006-chunk-sequence-numbers             -        -           -    -        -         -         -           -     -    0m      -       -        0m         0m          53m          1m        1m
    007-lesson-recurs-becomes-check        -        -           -    -        -         -         -           -    9m    0m     9m     17m        1m         0m          27m          2m        1m
    008-replayable-skill-trials            -        -           -    -        -         -         -           -    6m    0m    43m     14m        2m         1m          57m          2m        1m
    009-privilege-model                    -        -           -    -        -         -         -           -   44m    0m      -       -        0m         1m        1h03m         10m       11m
    010-xtask-metrics-table               13        0          19   25       11        12         -           -    5m    0m     8m     40m        0m         1m          48m          2m        4m
    011-token-usage-by-role               12        0           4   12        3        34    342454      877685    6m    0m    22m      7m        0m         1m          29m         17m        4m
    012-boot-path-toolchain               15        -           -    -        -        21    793272     3509767    9m    0m    46m   3h22m        0m         1m        4h09m          5m       16m
    013-test-strategy-unsafe-policy        -        -           -    -        -         -         -           -   22m    0m      -       -        8m         1m        1h57m         26m        7m
    014-exokernel-interface               37        4          93  144       45        16   2443740    11428564     -     -      -  14h55m        4m          -            -           -         -
    015-split-research-notes               8        0           4    9        5         0    435385      666545    8m    0m      -       -        0m         1m          20m          4m       11m
    016-shim-placement                     0        -           -    -        -         0    609531     3854301     -     -      -       -         -          -            -           -         -
    017-crate-workspace-layout            13        0          17   31        9         0    724227     2792529    5m    0m      -       -        1m         1m        1h26m          2m        8m
    018-kernel-external-crates             7        1          15   19        5         0    527493     1808550    9m    0m      -       -        1m         1m          58m          8m        1m
    019-workspace-skeleton                12        7          24   21        6        13    843111     2481814    8m    1m    21m   5h02m        0m         1m        5h24m          0m        1m
    020-xtask-build-run-riscv64-boot      12        0          15   40        9        29    574613     1552594    8m    0m    14m     36m        0m         1m          51m          2m        1m
    021-boot-aarch64-qemu-serial          10        1           9   27       10        59    706354     1228130    6m    1m  7h16m     19m        1m         2m        7h36m          1m        4m
    022-boot-x86-64-limine-qemu           12        0           9   25        5        22    658951     1408101    8m    2m    17m     27m        0m         3m          45m          6m       20m
    023-headless-boot-tests-ci             8        0           3   15        1         0    532090      562283    7m    0m      -       -        0m         0m        5h46m          2m       41m
    024-measure-workflow                   0        0           0    0        0         0         -           -    6m    0m      -       -         -          -            -          4m         -
    
    notes:
      000-foundations: no `## Metrics` heading
      001-dev-environment: no findings table for: spec
      002-process-sync: no findings table for: spec
      003-host-safety: no findings table for: code, conditional, docs, spec
      004-spike-runner: no findings table for: conditional, spec
      006-chunk-sequence-numbers: no `## Metrics` heading
      007-lesson-recurs-becomes-check: no `## Metrics` heading
      008-replayable-skill-trials: no `## Metrics` heading
      009-privilege-model: no `## Metrics` heading
      012-boot-path-toolchain: no findings table for: code, conditional, docs, security, sources, spec
      013-test-strategy-unsafe-policy: no `## Metrics` heading
      016-shim-placement: no findings table for: conditional, docs, sources, spec
      016-shim-placement: the status line names no PR and is not Living
    
    `-`: not recorded or not found, never estimated. `*`: counts reconstructed (backfilled).
    Times are differences of commit committer dates.
    work+review runs from the plan commit to the commit before the lessons commit.
    The plan pause (plan commit to the first step commit) is part of work, not extra time.
    The spec-approval wait is inside spec; the pause before review is inside review.
    go-ahead runs from the close-out commit to the merge on origin/main.
    tok-main and tok-agents are input + output + cache create tokens; cache reads are in the block only.
    

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
