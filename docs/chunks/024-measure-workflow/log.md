# 024 log: Measure the workflow over chunks 010 to 023

- **Status:** Historical: PR #144 (2026-12-15)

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
      000-foundations: no `- 2026-12-15 done reviews, round 1 at 8d2ac0b (agents review-spec, review-docs, review-sources, dispatched by name; review-code, review-security, review-conditional n/a: docs only, no spike code, no interface design; no trial replay: the diff touches no skill or trial `**Reads:**` path). review-docs: 1 should-fix (E.6 stale). review-spec: 12 of 12 requirements met, 1 should-fix (E.6), 1 nit (E.4 wording), 1 nit (spec's "37 rounds" left as written, covered by the plan's Deviations, no action). review-sources: 3 should-fix (E.6; F.5 follow-up 2 wrongly said `metrics` prints a silent `-` for 013; spec and plan citations in E and F), 3 nits (D.3 "every case", B definition cited the wrong source for `[rounds]`, B.3 "every research chunk"). All fixed by a researcher in 8f872fe.
- 2026-12-15 done reviews, round 2 at 8f872fe (fresh review-spec, review-docs, review-sources): no blocker, no should-fix; review-spec none; review-docs 1 nit (log entries cited by plan step in D and C); review-sources 3 nits (F.5 "stage times print -" for 014, "the rule this note set", plan-step wording in D). Nits fixed by the main session in the next commit except the plan-step wording in c-tokens-and-size.md line 112, left as is (it names the log entries it cites).

- 2026-12-15 decision stage 6 lesson? lines: lines for `metrics` silent `-` or 0 (013, 014, 016), a `context` command, the "rounds" label, and `tokens` for 010 dropped as lessons: each is an `xtask` change, worded as follow-ups 1 to 6 in F.5 of the note and not a lesson; the sandbox `sysctl` fact is a machine fact, not a repository lesson; the stem-of-a-word `typos` failure is docs-3 (recurred); the zsh word-splitting loop is tooling-15 (recurred); the derived-figures line is a sharpening of docs-3.
- 2026-12-15 decision recurred: docs-3 (the note cited the spec and a plan step; F.5 claimed a metrics gap the log showed was covered; follow-up #56 commented); sharpened with the derived-figures sentence.
- 2026-12-15 decision recurred: docs-5 (E.6 kept an old form of a rule that step 8 changed; review-docs, the enforcing file, caught it, so the enforcement did not miss it).
- 2026-12-15 decision recurred: tooling-15 (zsh word splitting, one entry, no enforcement field needed).
- 2026-12-15 decision trace: should-fix E.6 -> recurred: docs-5; should-fix F.5 follow-up 2 -> recurred: docs-3; should-fix spec and plan citations -> recurred: docs-3. No template, skill or check change: docs-5 and docs-3 already cover them.

- 2026-12-15 done follow-ups opened (stage 7 step 1): F.5's six as #138 to #143 (1 #138, 2 #139, 3 #140, 4 #142, 5 #141, 6 #143), each at Inbox.

## Metrics` heading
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
    
- 2026-12-15 done RESULT step 3 waits, method: at HEAD ac198545703750bb30d34bd1434b23fa0f00db16 (`git rev-parse HEAD`). Plan-pause and go-ahead come from the step 1 addendum's `metrics` table where it shows a figure (010 to 013, 015, 017 to 023); `metrics` has no column for the spec-approval wait or the pause before review (its notes: "inside spec", "inside review"), so those two come from the session logs for all 14 chunks, and the plan pause too, as a second measure. Sessions selected as in step 2 (same directory `$D`, same branch pattern; subagent lines left out with `isSidechain != true`). Each line is reduced to a kind, read from structure only: `A` assistant (model not `<synthetic>`), `T` user line whose content array holds a `tool_result`, `M` `isMeta`, `C` `isCompactSummary`, `K` a user string that begins with a slash-command tag (a `test()` on the string, nothing printed), `H` any other user line (a prompt). jq program `ev.jq`, output chunk, session key (scratchpad only), epoch seconds, kind:
    select(.type == "assistant" or .type == "user")
    | select((.gitBranch // "") | test("^chunk/(4|5|6|7|8|40|41|91|109|111|112|113|114|115)-"))
    | select(.isSidechain != true)
    | (if .type == "assistant" then (if .message.model == "<synthetic>" then "S" else "A" end)
       elif (.isMeta == true) then "M"
       elif (.isCompactSummary == true) then "C"
       elif (.message.content | type) == "array" and (.message.content | map(.type) | index("tool_result")) then "T"
       elif (.message.content | type) == "string" and (.message.content | test("^\\s*<(command-name|local-command)")) then "K"
       else "H" end) as $k
    | [ (.gitBranch | capture("^chunk/(?<n>[0-9]+)-").n), (input_filename | split("/") | last | .[0:8]),
        (.timestamp | sub("\\.[0-9]+Z$"; "Z") | fromdateiso8601), $k ] | @tsv
  Run `jq -r -f ev.jq "$D"/*.jsonl | sort -t$'\t' -k3,3n > ev.tsv`, exit 0: 9378 lines (A 5760, T 2753, M 506, H 289, K 32, C 23, S 15). Every chunk has 3 sessions (014 and 021 have 4: one short side session each); every second and third session's first input is a `K` line 2 to 15 s after the previous session's last line, so each pause's wait is the end of the session before. Wait = the time of the maintainer's input (`H` or `K`) minus the last `A` line before it, by `gap.awk` over `ev.tsv` with the chunk's accept commit time (`git show -s --format=%ct`): spec approval = the last input at or before the accept commit; plan pause = the first input of the second session; review pause = the first input of the third session (the session started after the commit before `refactor: simplify`, or after the commit step 2's table names where there is none). This counts the maintainer's reading and typing as waiting; whether the last `A` line was the message that asked for the wait is not read (it would need text).
- 2026-12-15 done RESULT step 3 waits, figures: session-log gaps in seconds (`gap.awk`; accept commits 717b178, c3f406b, c6eeb50, aaecbd2, 2126959, c568801, 7574156, fe49abe, fa67616, ba4114e48f52cded0db52d9a28c8ef81ba9958ff (019, in full: its short form trips `typos`), 4b65476, 5a89a71, 2c097f3, 054c687), next to the `metrics` columns (step 1 addendum, minutes):
    chunk spec-approval(s) plan-pause(s) review-pause(s)  metrics plan-pause  metrics go-ahead
    010    70                19            1165            2m                  4m
    011    81               916              14           17m                  4m
    012    23                18              27            5m                 16m
    013   107              1478              30           26m                  7m
    014    35                49           12976            -                   -
    015   161               141             112            4m                 11m
    016    83               277             866            -                   -
    017     7                28              59            2m                  8m
    018     7                21              13            8m                  1m
    019    32                21              28            0m                  1m
    020    24                24              53            2m                  1m
    021    97                12              21            1m                  4m
    022     3               182              22            6m                 20m
    023    73               136              53            2m                 41m
  Summary over the 14 (`awk | sort -n` over the three columns): spec approval min 3, median 52.5, max 161, sum 803 s; plan pause min 12, median 38.5, max 1478, sum 3322 s; review pause min 13, median 41.5, max 12976, sum 15439 s. 014's approval input came 99 s before its combined accept-and-plan commit; 014's side session (246 s) and 021's (3 s) are not pauses and are left out. `metrics`' plan-pause runs from the plan commit to the next commit, so it includes the first step's work; the session-log column is the wait itself.
- 2026-12-15 done RESULT step 3 waits for the `metrics` gaps, by `metrics`' own definitions applied by hand to commit times (`git log --reverse --format='%h %ct %s' origin/chunk/<branch> --not main`, `git show -s --format='%h %ct %s'`): 014 plan-pause: 2126959 (1796617078, accept and plan in one commit, so `metrics` finds no plan commit) to 130acf7 (1796617945) = 867 s (14m); 014 go-ahead: close-out 612f713 (1796686553; subject `docs(chunk): close out chunk 014`, which `metrics`' pattern `docs: close out chunk *` does not match) to merge 946a22a (1796753443) = 66890 s (18h34m), which includes a merge of main into the branch and a CI record after the close-out (113aa4c, 36ee57f), so it is not all waiting; 016 plan-pause: 785a415 (1797043296) to a91c815 (1797043576, a spec and plan amendment, not a step) = 280 s (4m); 016 go-ahead: close-out 8c5f9f7 (1797186574) to merge e4c26a1 (1797186740) = 166 s (2m). With these every wait of chunks 010 to 023 has a figure. Not recorded: the go-ahead wait from the session logs for any chunk (the merge is done on GitHub, so the go-ahead's end is a commit time, not a session line; whether any session line falls between close-out and merge was not checked), and anything that would need message text (whether a gap was idle or the maintainer was reading).
- 2026-12-15 done RESULT step 3 `cargo xtask ci` time: at HEAD ac198545703750bb30d34bd1434b23fa0f00db16 (`git rev-parse HEAD`), working tree clean (`git status --porcelain` empty). `/usr/bin/time -p cargo xtask ci > "$TMPDIR/ci-out.txt" 2>&1` (run in the background; `time`'s lines landed in the same file), exit status 0. Totals: real 10.00, user 12.07, sys 14.34 (seconds). Warm cache: the output holds 0 `Compiling` lines (`grep -c Compiling`); nextest summaries: debug 566 tests run, 566 passed, 5 skipped [1.553s]; release with ignored 571 run, 571 passed, 0 skipped [1.742s]; `cargo deny` "advisories ok, bans ok, licenses ok, sources ok"; spike check ends "ok spike testing: deny". `ci` prints no per-step times (`xtask/src/main.rs` `ci_steps`, lines 347 to 373, and `Command::Ci`, line 435: the steps run in order with no timer), so each step's command was timed separately right after, same HEAD, tree clean, `/usr/bin/time -p cargo xtask <step> > "$TMPDIR/steps/<n>.txt" 2>&1`, every exit 0 (seconds, real):
    step                               real
    fmt --check                        0.49
    clippy (host and three triples)    0.56
    test (nextest debug + doctests)    2.21
    test --release --include-ignored   2.48
    doc                                0.32
    check-workflows                    0.26
    check-settings                     0.27
    check-docs                         0.44
    check-unsafe                       0.54
    typos                              0.37
    deny                               1.18
    spike check                        3.86
  Sum 12.98 s, more than the 10.00 s total because each separate run pays `cargo xtask`'s own start (cargo checks the xtask build each time). Slowest: spike check, the release tests, the debug tests, deny. A first try with the step in one zsh variable failed for fmt, the release tests and spike check (exit 1, "unknown command `fmt --check`": zsh does not split a variable) and was re-run with the words written out; those three figures are the re-run's. Not timed: a cold build (it needs `cargo clean` of the maintainer's `target/` or a fresh target directory, a long job not asked for here). Machine: `uname -m` arm64; `sysctl -n machdep.cpu.brand_string` failed in the sandbox ("sysctl: sysctl fmt -1 1024 1: Operation not permitted"), so `system_profiler SPHardwareDataType`: MacBook Pro, Apple M4 Pro, 12 cores (8 performance, 4 efficiency), 24 GB; `sw_vers` macOS 26.6.2 (25G83); `rustc -V` rustc 1.100.0 (0ef1bc386 2026-11-09); `cargo -V` cargo 1.100.0 (3acc79c0c 2026-11-05). One run on one machine.
- 2026-12-15 done RESULT step 3 escapes, commits: at HEAD ac198545703750bb30d34bd1434b23fa0f00db16, `main` = 60bbfb7105f21257e30f43cb8c09791e0233a2a6. Chunk 010's merge is 123e36b (2026-12-06T16:54:34Z, `git show -s --format='%h %cI %s'`). `git log --grep '^fix' --oneline 123e36b8b3ce8cea97c8ea15df68662473ea04e3..main` prints nothing, exit 0: no commit on `main` after 010 has a line beginning `fix`; 20 commits in the range (`git log --oneline ... | wc -l`), all squash merges. 14 of them hold `* fix` lines in their bodies (`git log --grep '^\* fix' --format=%h ... | wc -l`): fixes made on a chunk's branch before its merge, not escapes.
- 2026-12-15 done RESULT step 3 escapes, issues: `gh issue list --state all --search 'fix' --limit 1000 --json number,title,body,createdAt,state` (plain, with `--jq`): 28 issues match; 7 were opened after 010's merge (`select(.createdAt > "2026-12-06T16:54:34Z")`): 81, 91, 93, 107, 109, 131, 135. Read by body; none is a fix for a defect that reached `main` in a merged chunk: #81 a skill-trial gap ("found in chunk 011, #41"), a process change; #91 a split of large notes ("Opened as a follow-up of chunk 014 (#6)"), whose one fix is a README sentence; #93 a research question ("Opened as a follow-up of chunk 014 (#6)"); #107 a rename after ADR 0009 ("ADR 0009 (chunk 016, #7)"); #109 a research question ("ADR 0010 (chunk 017, #8) assumes none"); #131 hardening "found in chunk 022 (#114) security review and left as nits", a known limitation shipped on purpose, not counted (candidate if the note counts accepted nits); #135 this chunk. `gh issue list --state all --search 'fix in:title' ...` (the plan's form) finds 2, #81 and #68, neither an escape (#68 opened 2026-12-06T03:05:46Z, before 010's merge). `gh issue list --state all --search 'escaped-from in:body' --limit 1000 --json number,title --jq ...`: 2 (#135, #71), both mention the term, neither is a fix issue. Count by the bounded search: 0 escapes.
- 2026-12-15 done RESULT step 3 escapes outside the bounded search: the 20 subjects after 010 include `docs(adr): point ADR 0008's G.3 link at the file that holds G.3 (#104) (#106)` (525876c). `gh issue view 104 --json number,title,state,createdAt,body --jq ...`: "ADR 0008 links G.3 to the part that holds G.4 to G.9", a wrong link on `main`: "Found by the code review of chunk 015 (#91). The link is already like this on `main`, so it is outside that chunk's scope" and "any checkout of `main` at or after ADR 0008". It names no chunk as the origin; ADR 0008 was merged as ed9c5a7, `(#99) (#103)`, issue #99 (not one of chunks 010 to 023). So one escape found outside `fix`-prefixed search, unattributed to a chunk (its origin sentence names ADR 0008, from #99). `gh issue view 99 ...`: "Amend ADR 0003's riscv64 minimum to require the A extension", a disagreement between ADR 0007 (chunk 014) and ADR 0003 that the issue itself calls a consequence of a decision ("The maintainer accepted this assumption on 2026-12-08"), not a defect; not counted.
- 2026-12-15 surprise the waits are short: medians 52.5 s (spec approval), 38.5 s (plan pause) and 41.5 s (review pause) over 14 chunks; the long ones (014 review pause 12976 s, 013 plan pause 1478 s, 010 review pause 1165 s) are the maintainer away, not the pause itself. A warm `cargo xtask ci` takes 10 s.
- 2026-12-15 surprise the only escape found is a `docs(adr):` commit for a wrong link (#104), which a `fix`-only search misses; `escaped-from` counting depends on the fix issue saying so, not on the commit type.
- 2026-12-15 lesson? `metrics`' close-out pattern `docs: close out chunk *` misses 014's `docs(chunk): close out chunk 014`, and its plan pattern misses a combined accept-and-plan commit, so 014's waits print `-`; candidate: `metrics` notes a chunk whose close-out or plan commit it cannot find instead of a silent `-`.
- 2026-12-15 lesson? `sysctl` is blocked in the sandbox ("Operation not permitted"); `system_profiler SPHardwareDataType` gives the chip; and a zsh loop over `cargo xtask $s` with a multi-word `$s` fails because zsh does not split words (use an array or `${=s}`).
- 2026-12-15 done RESULT step 4 per reviewer kind: at HEAD a0218571d59724ccb91525eaef8aa47db1b84b6c (`git rev-parse HEAD`). Each chunk's log read at that commit (`git show <HEAD>:docs/chunks/<NNN>-*/log.md > logs/<NNN>`, 010 to 023, scratchpad), then `awk -f kinds.awk logs/* > kinds.tsv`. `kinds.awk` reads each file from its `[rounds]` line to the closing fence (013's block has no `## Metrics` heading but one `[rounds]` line, like every other file: `grep -c '^\[rounds\]'` prints 1 for all 14), and prints per kind rounds/blocker/should_fix/nit, `-` where the key is absent:
    FNR==1 { if (NR>1) emit(); chunk=FILENAME; sub(/.*\//,"",chunk); f=0; sec=""; delete v }
    /^\[rounds\]/ { f=1 }
    f && /^```/ { f=0 }
    f && /^\[/ { sec=$0; gsub(/[\[\]]/,"",sec); next }
    f && /=/ { k=$1; val=$3; v[sec "." k]=val }
    END { emit() }
    function g(key) { return (key in v) ? v[key] : "-" }
    function emit(  out, i, n, kinds) { n=split("code security docs spec conditional sources trial_replay", kinds, " "); out=chunk;
      for (i=1;i<=n;i++) out=out "\t" kinds[i] "=" g("rounds." kinds[i]) "/" g("findings." kinds[i] ".blocker") "/" g("findings." kinds[i] ".should_fix") "/" g("findings." kinds[i] ".nit");
      out=out "\tlessons=" g("lesson_covered.count") "\tsimplify=" g("simplify.files") "f/" g("simplify.lines") "l"; print out }
  Output (kind=rounds/blocker/should_fix/nit):
    010 code=3/0/5/11 security=3/0/3/4 docs=4/0/8/10 spec=3/0/3/0 conditional=0/0/0/0 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=11 simplify=1f/12l
    011 code=1/0/0/4 security=1/0/0/1 docs=2/0/2/3 spec=2/0/1/3 conditional=1/0/0/1 sources=0/0/0/0 trial_replay=5/0/1/0 lessons=3 simplify=1f/34l
    012 code=2/-/-/- security=2/-/-/- docs=3/-/-/- spec=2/-/-/- conditional=3/-/-/- sources=3/-/-/- trial_replay=0/-/-/- lessons=- simplify=1f/21l
    013 code=3/0/8/5 security=3/0/3/0 docs=3/0/4/6 spec=2/0/5/0 conditional=0/0/0/0 sources=3/0/7/13 trial_replay=0/0/0/0 lessons=4 simplify=0f/0l
    014 code=2/0/1/12 security=2/0/1/1 docs=11/0/16/46 spec=2/0/1/4 conditional=10/4/49/54 sources=10/0/25/27 trial_replay=0/0/0/0 lessons=45 simplify=1f/16l
    015 code=2/0/1/2 security=1/0/0/0 docs=2/0/1/3 spec=3/0/2/4 conditional=0/0/0/0 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=5 simplify=0f/0l
    016 code=0/-/-/- security=0/-/-/- docs=-/-/-/- spec=-/-/-/- conditional=-/-/-/- sources=-/-/-/- trial_replay=0/-/-/- lessons=- simplify=0f/0l
    017 code=2/0/2/5 security=2/0/1/2 docs=2/0/2/4 spec=2/0/4/4 conditional=3/0/4/9 sources=2/0/4/7 trial_replay=0/0/0/0 lessons=9 simplify=0f/0l
    018 code=0/0/0/0 security=0/0/0/0 docs=3/1/7/9 spec=2/0/4/5 conditional=0/0/0/0 sources=2/0/4/5 trial_replay=0/0/0/0 lessons=5 simplify=0f/0l
    019 code=3/1/8/8 security=3/6/8/2 docs=2/0/6/6 spec=2/0/0/0 conditional=2/0/2/5 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=6 simplify=1f/13l
    020 code=2/0/3/7 security=2/0/1/3 docs=3/0/5/11 spec=2/0/4/10 conditional=3/0/2/9 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=9 simplify=2f/29l
    021 code=4/1/3/12 security=1/0/1/1 docs=1/0/0/3 spec=2/0/4/6 conditional=2/0/1/5 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=10 simplify=2f/59l
    022 code=6/0/5/11 security=2/0/1/4 docs=2/0/3/5 spec=1/0/0/2 conditional=1/0/0/3 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=5 simplify=2f/22l
    023 code=2/0/1/5 security=1/0/0/0 docs=1/0/0/2 spec=1/0/0/0 conditional=3/0/2/8 sources=0/0/0/0 trial_replay=0/0/0/0 lessons=1 simplify=0f/0l
  Per-chunk sums match the `metrics` columns of the step 1 addendum for every chunk it prints (rounds, blocker, should_fix, nit, lessons, simplify), and 013's match the step 1 "013's Metrics block" entry.
- 2026-12-15 done RESULT step 4 totals and summaries: same HEAD a0218571d59724ccb91525eaef8aa47db1b84b6c, `awk -f totals.awk kinds.tsv > totals.tsv; awk -f summ.awk totals.tsv`. `totals.awk` sums the kinds per chunk, sets Kind research for 012, 013, 014, 016, 017, 018 (the specs' Kind lines, step 1 "size and kind"), writes `-` for 016's rounds (not recorded: step 1 "why 016 shows 0 rounds") and for the findings of a chunk with a kind that ran but has no findings keys (012, 016); `summ.awk` gives per Kind n, median (mean of the middle pair when n is even), min, max, mean and the mean without 014, skipping `-`:
    chunk kind     rounds blocker should_fix nit b+sf lessons simplify_lines
    010   build    13     0       19         25  19   11      12
    011   build    12     0       4          12  4    3       34
    012   research 15     -       -          -   -    -       21
    013   research 14     0       27         24  27   4       0
    014   research 37     4       93         144 97   45      16
    015   build    8      0       4          9   4    5       0
    016   research -      -       -          -   -    -       0
    017   research 13     0       17         31  17   9       0
    018   research 7      1       15         19  16   5       0
    019   build    12     7       24         21  31   6       13
    020   build    12     0       15         40  15   9       29
    021   build    10     1       9          27  10   10      59
    022   build    12     0       9          25  9    5       22
    023   build    8      0       3          15  3    1       0
    build    rounds         n=8 median=12   min=8  max=13  mean=10.9
    build    blocker        n=8 median=0    min=0  max=7   mean=1.0
    build    should_fix     n=8 median=9    min=3  max=24  mean=10.9
    build    nit            n=8 median=23   min=9  max=40  mean=21.8
    build    b+sf           n=8 median=9.5  min=3  max=31  mean=11.9
    build    lessons        n=8 median=5.5  min=1  max=11  mean=6.2
    build    simplify_lines n=8 median=17.5 min=0  max=59  mean=21.1
    research rounds         n=5 median=14   min=7  max=37  mean=17.2 mean_wo_014=12.2 (012 013 014 017 018)
    research blocker        n=4 median=0.5  min=0  max=4   mean=1.2  mean_wo_014=0.3  (013 014 017 018)
    research should_fix     n=4 median=22   min=15 max=93  mean=38.0 mean_wo_014=19.7
    research nit            n=4 median=27.5 min=19 max=144 mean=54.5 mean_wo_014=24.7
    research b+sf           n=4 median=22   min=16 max=97  mean=39.2 mean_wo_014=20.0
    research lessons        n=4 median=7    min=4  max=45  mean=15.8 mean_wo_014=6.0
    research simplify_lines n=6 median=0    min=0  max=21  mean=6.2  mean_wo_014=4.2  (012 013 014 016 017 018)
  Kernel-adjacent build chunks 019 to 023 (`awk -F'\t' 'BEGIN{OFS="\t"} NR==1||$1~/^(019|020|021|022|023)$/{ if(NR>1)$2="build"; print}' totals.tsv | awk -f summ.awk`), n=5 each, median (min to max), mean: rounds 12 (8 to 12), 10.8; blocker 0 (0 to 7), 1.6; should_fix 9 (3 to 24), 12.0; nit 25 (15 to 40), 25.6; b+sf 10 (3 to 31), 13.6; lessons 6 (1 to 10), 6.2; simplify lines 22 (0 to 59), 24.6.
- 2026-12-15 done RESULT step 4 per reviewer kind totals: same HEAD, `awk -f perkind.awk kinds.tsv` (sums per chunk Kind and reviewer kind over the chunks with findings keys, so 012 and 016 are left out; `ran_in` counts chunks with rounds > 0; share = that kind's blocker + should_fix over the Kind's total), and `grep -v '^014' kinds.tsv | awk -f perkind.awk` for research without 014:
    build (010 011 015 019 020 021 022 023), total b+sf 95
      code         ran_in=8 rounds=23 blocker=2 should_fix=26 nit=60 share=29%
      security     ran_in=8 rounds=14 blocker=6 should_fix=14 nit=15 share=21%
      docs         ran_in=8 rounds=17 blocker=0 should_fix=25 nit=43 share=26%
      spec         ran_in=8 rounds=16 blocker=0 should_fix=14 nit=25 share=15%
      conditional  ran_in=6 rounds=12 blocker=0 should_fix=7  nit=31 share=7%
      sources      ran_in=0
      trial_replay ran_in=1 rounds=5  blocker=0 should_fix=1  nit=0  share=1%
    research (013 014 017 018), total b+sf 157
      code         ran_in=3 rounds=7  blocker=0 should_fix=11 nit=22 share=7%
      security     ran_in=3 rounds=7  blocker=0 should_fix=5  nit=3  share=3%
      docs         ran_in=4 rounds=19 blocker=1 should_fix=29 nit=65 share=19%
      spec         ran_in=4 rounds=8  blocker=0 should_fix=14 nit=13 share=9%
      conditional  ran_in=2 rounds=13 blocker=4 should_fix=53 nit=63 share=36%
      sources      ran_in=4 rounds=17 blocker=0 should_fix=40 nit=52 share=25%
      trial_replay ran_in=0
    research without 014 (013 017 018), total b+sf 60
      code 17%, security 7%, docs 23% (1 blocker, 13 should_fix), spec 22%, conditional 7%, sources 25%
- 2026-12-15 done RESULT step 4 can findings unique to a reviewer kind be derived: no. The Metrics block's comment (`docs/chunks/_template/log.md`, `## Metrics`) defines counts as "distinct findings raised, summed over all rounds of that reviewer kind", with no field naming a finding another kind also raised. `git grep -n -i -E '<STEM>|also raised|same finding|overlap|raised by (both|two)' a0218571d59724ccb91525eaef8aa47db1b84b6c -- 'docs/chunks/01[0-9]-*/log.md' 'docs/chunks/02[0-3]-*/log.md'`, where `<STEM>` is the word "duplicate" without its final "e" (written out it trips `typos`), prints 14 lines, none about one finding raised by two reviewer kinds (they concern duplicated code, a cargo-deny duplicate check and spike runs). The pull request template's Reviews section (`.github/PULL_REQUEST_TEMPLATE.md` lines 18 to 40) is one line per reviewer kind. One body read as a sample, `gh pr view 126 --json body --jq .body` (chunk 019): per-kind counts per round, one line "Architecture portability (`review-conditional`): covered by the same runs", no cross-kind overlap; whether findings were fixed is prose ("All fixed" on the code line; security "Fixed except two gaps the maintainer chose to record (#120, #121)"), not a count; the other 13 bodies were not read.
- 2026-12-15 done step 4 written: docs/research/workflow-measurement/README.md (parts C to F listed without links, their files come in later steps), a-sample-and-method.md, b-reviews-and-findings.md, and the folder's entry in docs/research/README.md; B.1 and B.2 rows checked by a script against `totals.tsv` and `kinds.tsv` (0 mismatches); staged, `git grep -n workflow-measurement -- docs/research/README.md` prints line 25; typos clean; `cargo xtask check-docs` 0 problems; privacy grep over the folder prints nothing.
- 2026-12-15 decision 016's rounds and findings are reported as not recorded (its log names at least five rounds), not as `metrics`' 0; research summaries therefore have n = 5 for rounds and n = 4 for findings.
- 2026-12-15 lesson? a logged search regex containing a word stem (here the stem of "duplicate") fails `typos` in both the log and the note; describe the stem in words when logging it, as docs-3 says for flagged names.
- 2026-12-15 done RESULT step 5 headline totals: at HEAD 0571968b235c5694e1311a658190884bbf771c69 (`git rev-parse HEAD`). `head.tsv` holds per chunk Kind, tok-main and tok-agents as printed by `metrics` (log, "RESULT step 1 metrics"; 013 from "RESULT step 1 tokens 013", tok-main 556083, tok-agents 2237140; 010 `-`) and the changed lines of "RESULT step 1 size and kind". `awk -F'\t' -f head.awk head.tsv` (total = tok-main + tok-agents; main share = tok-main / total; tokens per line = total / changed lines; per Kind n, median, min, max, mean, mean without 014, sums; insertion-sort median, mean of the middle pair when n is even), exit 0:
    010 build    total not recorded                     lines 1939
    011 build    total 1220139  main 28%  lines 1525  tok/line 800
    012 research total 4303039  main 18%  lines 1701  tok/line 2530
    013 research total 2793223  main 20%  lines 1742  tok/line 1603
    014 research total 13872304 main 18%  lines 3966  tok/line 3498
    015 build    total 1101930  main 40%  lines 5844  tok/line 189
    016 research total 4463832  main 14%  lines 1274  tok/line 3504
    017 research total 3516756  main 21%  lines 1916  tok/line 1835
    018 research total 2336043  main 23%  lines 1319  tok/line 1771
    019 build    total 3324925  main 25%  lines 3385  tok/line 982
    020 build    total 2127207  main 27%  lines 1637  tok/line 1299
    021 build    total 1934484  main 37%  lines 870   tok/line 2224
    022 build    total 2067052  main 32%  lines 2076  tok/line 996
    023 build    total 1094373  main 49%  lines 410   tok/line 2669
    build total n=7 median=1934484 min=1094373 max=3324925 mean=1838587.1 sum=12870110 main_sum=4092958 agents_sum=8777152
    build tok_per_line median=995.7 min=188.6 max=2669.2
    research total n=6 median=3909897.5 min=2336043 max=13872304 mean=5214199.5 mean_wo_014=3482578.6 sum=31285197 main_sum=5654346 agents_sum=25630851
    research tok_per_line median=2182.6 min=1603.5 max=3503.8
  Kernel-adjacent 019 to 023 (`awk` over the same rows, `sort -n`): 1094373, 1934484, 2067052, 2127207, 3324925; median 2067052, mean 2109608.2. All 13 chunks with tokens: sum 44155307. Changed lines (`awk | sort -n` over `head.tsv`'s lines column): build n=8 median 1788 (410 to 5844); research n=6 median 1721.5 (1274 to 3966); all 14 median 1721.5. Why 010 has no tokens: `git show 0571968b235c5694e1311a658190884bbf771c69:docs/chunks/010-xtask-metrics-table/log.md | grep -c '^\[tokens'` prints 0 (its Metrics block has no token tables; `cargo xtask tokens 010` was not run). 024: its Metrics block gets token tables at close-out (the template's comment), so `metrics` prints `-` while it runs.
- 2026-12-15 done RESULT step 5 cache-read-inclusive ordering: same HEAD. Each chunk's `log.md` at that commit (`git show <HEAD>:docs/chunks/<NNN>-*/log.md > logs/<NNN>`), then `awk -f blk.awk logs/*`, which sums every `[tokens."<role>"."<model>"]` table's `input`, `output`, `cache_create` and `cache_read`, role `main` against the rest. Its metrics-definition sums equal `metrics`' tok-main and tok-agents for every chunk `metrics` prints (011, 012, 014 to 023); for 013 the block gives main 543190 (the close-out snapshot) where `tokens 013` today gives 556083, so the 13-chunk sum is 44142414 by the blocks against 44155307 above. `awk -F'\t' -f cr.awk blk.tsv` (total with cache reads; cache-read share of it; main with cache reads), exit 0:
    011 build    incl_cr 19016414   cache-read share 94%  main_incl_cr 12659909
    012 research incl_cr 89989201   95%  17519762
    013 research incl_cr 61778962   95%  19572893
    014 research incl_cr 250336371  94%  50525753
    015 build    incl_cr 23764331   95%  17597869
    016 research incl_cr 80720721   94%  14966607
    017 research incl_cr 66327135   95%  22596253
    018 research incl_cr 54165747   96%  16735397
    019 build    incl_cr 49148847   93%  21862443
    020 build    incl_cr 30367771   93%  18430009
    021 build    incl_cr 27796131   93%  16878951
    022 build    incl_cr 32710938   94%  19340147
    023 build    incl_cr 21005820   95%  18459772
    build incl_cr n=7 median 27796131; research incl_cr n=6 median 73523928
    13 chunks: metrics-definition sum 44142414, incl cache reads 807128389, cache reads main 257411354 agents 505574621, share 94.5%
  Ranks, largest first (`sort -k<col>nr | awk '{print NR, $1}'`, pasted side by side): metrics' definition 014, 016, 012, 017, 019, 013, 018, 020, 022, 021, 011, 015, 023; total with cache reads 014, 012, 016, 017, 013, 018, 019, 022, 020, 021, 015, 023, 011; main with cache reads 014, 017, 019, 013, 022, 023, 020, 015, 012, 021, 018, 016, 011. With 013 from `tokens 013` instead of its block (main 556083, cache read 20533794) its places are unchanged (total with cache reads 63295946, between 017 and 018; main 21089877, between 019 and 022).
- 2026-12-15 done step 5 written: docs/research/workflow-measurement/c-tokens-and-size.md (C.1 to C.6) and its README row; C.1, C.3 and C.4 rows checked by a shell script against the step 1 and step 5 RESULT entries (0 mismatches); 010 and 024 tokens reported as not recorded, 013 from `tokens 013`; wall-clock only as `metrics`' work+review (C.5).
- 2026-12-15 lesson? `cargo xtask tokens 010` could fill 010's tokens as `tokens 013` filled 013's (its session logs exist, step 2 found 121 requests), but it was not run; a chunk whose Metrics block lacks token tables could get them from `tokens` at measurement time when its logs remain.
- 2026-12-15 done RESULT fix tokens 010: `cargo xtask tokens 010` at HEAD 2547e3ed082aa124d86fed65f9cadcd38a23647c (`git rev-parse HEAD`, tree clean), exit 0; run twice, same tables both times. Output (stdout and stderr; the blank lines between tables left out; no path or log text in it, checked by `grep -c -E '/Users/|\.jsonl'` printing 0):
        Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.09s
         Running `target/debug/xtask tokens 010`
    [tokens."builder"."claude-sonnet-5-5"]
    input = 196
    output = 89122
    cache_read = 5302992
    cache_create = 418890
    [tokens."lessons-researcher"."claude-haiku-5-5"]
    input = 12
    output = 3555
    cache_read = 60288
    cache_create = 22904
    [tokens."main"."claude-sonnet-5-5"]
    input = 294
    output = 64652
    cache_read = 11009837
    cache_create = 318553
    [tokens."review-code"."claude-opus-5-5"]
    input = 110
    output = 59733
    cache_read = 2884206
    cache_create = 234981
    [tokens."review-docs"."claude-sonnet-5-5"]
    input = 58
    output = 16066
    cache_read = 525671
    cache_create = 126515
    [tokens."review-security"."claude-opus-5-5"]
    input = 62
    output = 20229
    cache_read = 706184
    cache_create = 111764
    [tokens."review-spec"."claude-sonnet-5-5"]
    input = 38
    output = 17186
    cache_read = 419498
    cache_create = 126704
    [tokens."spec-reader"."claude-opus-5-5"]
    input = 20
    output = 4998
    cache_read = 246169
    cache_create = 37441
    totals are a snapshot of the logs when this ran; sessions still open can add more
  Summed with `metrics`' definition (`awk -f sum.awk` over the output: per table input + output + cache_create, role `main` against the rest; cache reads apart): `tok_main=383499 tok_agents=1290584 total=1674083 main_share=23% cr_main=11009837 cr_agents=10145008 incl_cr=22828928 cr_share=92.7% main_incl_cr=11393336`. This supersedes the step 5 statement that `tokens 010` was not run; 010's Metrics block still has no token tables.
- 2026-12-15 done RESULT fix token figures with 010: same HEAD 2547e3ed082aa124d86fed65f9cadcd38a23647c. `head.tsv` = the 13 rows of "RESULT step 5 headline totals" and "RESULT step 5 cache-read-inclusive ordering" (013: tokens from `tokens 013`, cache-read columns from its block, as before) plus 010 from "RESULT fix tokens 010"; columns chunk, Kind, tok-main, tok-agents, changed lines, total with cache reads, main with cache reads. `awk -F'	' -f head2.awk head.tsv` (per chunk total, main share, tokens per line; per group n, median (mean of the middle pair when n is even), min, max, mean, sum), then `sort -k<col>nr` for the ranks, exit 0:
    010 build total=1674083 main_share=23% tok_per_line=863.4
    011 build total=1220139 main_share=28% tok_per_line=800.1
    012 research total=4303039 main_share=18% tok_per_line=2529.7
    013 research total=2793223 main_share=20% tok_per_line=1603.5
    014 research total=13872304 main_share=18% tok_per_line=3497.8
    015 build total=1101930 main_share=40% tok_per_line=188.6
    016 research total=4463832 main_share=14% tok_per_line=3503.8
    017 research total=3516756 main_share=21% tok_per_line=1835.5
    018 research total=2336043 main_share=23% tok_per_line=1771.1
    019 build total=3324925 main_share=25% tok_per_line=982.3
    020 build total=2127207 main_share=27% tok_per_line=1299.5
    021 build total=1934484 main_share=37% tok_per_line=2223.5
    022 build total=2067052 main_share=32% tok_per_line=995.7
    023 build total=1094373 main_share=49% tok_per_line=2669.2
    build total n=8 median=1804283.5 min=1094373.0 max=3324925.0 mean=1818024.1 sum=14544193
    kernel total n=5 median=2067052.0 min=1094373.0 max=3324925.0 mean=2109608.2 sum=10548041
    research total n=6 median=3909897.5 min=2336043.0 max=13872304.0 mean=5214199.5 sum=31285197
    research total wo 014 n=5 median=3516756.0 min=2336043.0 max=4463832.0 mean=3482578.6 sum=17412893
    build tok_per_line n=8 median=989.0 min=188.6 max=2669.2 mean=1252.8 sum=10022
    build incl_cr n=8 median=25780231.0 min=19016414.0 max=49148847.0 mean=28329897.5 sum=226639180
    research incl_cr n=6 median=73523928.0 min=54165747.0 max=250336371.0 mean=100553022.8 sum=603318137
    build main_sum=4476457 agents_sum=10067736 agents_share=69.2%
    research main_sum=5654346 agents_sum=25630851 agents_share=81.9%
    all 14 total=45829390
    ranks, metrics' definition: 014 016 012 017 019 013 018 020 022 021 010 011 015 023
    ranks, total with cache reads: 014 012 016 017 013 018 019 022 020 021 015 010 023 011
    ranks, main with cache reads: 014 017 019 013 022 023 020 015 012 021 018 016 011 010
  C.4 sums (`awk` adding 010 to the step 5 13-chunk sums): `metrics`' definition 45816497 (blocks, 010 from its `tokens` run), with cache reads 829957317, cache reads main 268421191 agents 515719629, share 94.5%. Ratios (`awk`): research over build median, `metrics`' definition 3909897.5 / 1804283.5 = 2.17; with cache reads 73523928 / 25780231 = 2.85.
- 2026-12-15 done RESULT fix estimated review batches: same HEAD 2547e3ed082aa124d86fed65f9cadcd38a23647c. The workflow's round is a batch, one fresh reviewer per kind per round (`docs/workflow.md` line 107; `.claude/skills/chunk/stages/5-review.md` step 5), while `metrics`' `rounds` column sums the `[rounds]` values over the kinds present (`xtask/src/metrics.rs` lines 112 to 117) and the template counts per kind (`docs/chunks/_template/log.md` line 11, "summed over all rounds of that reviewer kind"); so the column counts reviewer runs. Estimate: batches = the highest per-kind count in `[rounds]`, `trial_replay` left out (a trial replay is run per changed skill trial, not once per round: 011 records 5 replays against at most 2 for any reviewer kind) and reported apart. `sed -n 289,302p` of this log (the "RESULT step 4 per reviewer kind" output) > `kinds.txt`, then `awk -f batches.awk kinds.txt | sort` (runs = sum over reviewer kinds without `trial_replay`; 016 skipped because its kinds are absent; group stats as in `summ.awk`), exit 0:
    010 build runs=13 batches=4 trial_replay=0
    011 build runs=7 batches=2 trial_replay=5
    012 research runs=15 batches=3 trial_replay=0
    013 research runs=14 batches=3 trial_replay=0
    014 research runs=37 batches=11 trial_replay=0
    015 build runs=8 batches=3 trial_replay=0
    016 research runs=- batches=- trial_replay=0
    017 research runs=13 batches=3 trial_replay=0
    018 research runs=7 batches=3 trial_replay=0
    019 build runs=12 batches=3 trial_replay=0
    020 build runs=12 batches=3 trial_replay=0
    021 build runs=10 batches=4 trial_replay=0
    022 build runs=12 batches=6 trial_replay=0
    023 build runs=8 batches=3 trial_replay=0
    build n=8 median=3 min=2 max=6 mean=3.5
    kernel n=5 median=3 min=3 max=6 mean=3.8
    research n=5 median=3 min=3 max=11 mean=4.6
    research_wo_014 n=4 median=3 min=3 max=3 mean=3.0
  Cross-check against the rounds each log numbers: `git show a0218571d59724ccb91525eaef8aa47db1b84b6c:<log> | grep -o -i -E 'rounds? ?-?[0-9]+( to [0-9]+)?' | grep -o -E '[0-9]+' | sort -n | tail -1` per chunk: 010 4, 011 2, 012 3, 013 3, 014 11, 015 3, 016 6, 017 3, 018 3, 019 3, 020 3, 021 4, 022 6, 023 3. Equal to the estimate for all 13 chunks that have one. 016's 6 comes from "no round 6 by choice"; its log records rounds 1 to 5 (rounds 2 to 4 at three heads, round 5 at 4fb30a2), so 5 batches, not estimated from its block. 022's 6 is real batches: its log says "review rounds 3 to 6 (code only ...)", batches of one kind. The highest number a log mentions is not a defined count (a prose phrase such as "no round 6" breaks it), so it is a cross-check, not a source. `runs` above leaves `trial_replay` out, so 011's 7 is `metrics`' 12 less its 5 trial replays; every other chunk's `runs` equals `metrics`' `rounds`. 016, read in its own log at HEAD (`grep -n` for its round lines): line 118 round 1 at 64fe13c (review-spec, review-docs, review-sources, review-conditional), line 123 rounds 2 to 4 at three heads, line 125 round 5 (review-docs, review-conditional), line 127 "Only the review rounds this log records are certain: round 1 (spec, docs, sources, conditional), round 4 (all four), round 5 (docs, conditional)". So 016 ran 5 batches and at least 10 reviewer runs (4 + 4 + 2), plus rounds 2 and 3 whose kinds are not recorded.
- 2026-12-15 lesson? `metrics` labels a sum of per-kind reviewer runs "rounds" while the workflow's round is a batch (one fresh reviewer per kind), so "12 rounds" reads as twelve batches when it is about three or four; candidate follow-up: rename the column (reviewer runs) or add a batches column (the highest per-kind count, or a recorded `[batches]` key). An `xtask` change, out of scope for this chunk (spec §2 non-goals).
- 2026-12-15 done correction (maintainer's finding): parts A, B, C and the README call `metrics`' `rounds` reviewer runs and B gains an estimated-batches column and row; 010's tokens added from `tokens 010` and every C figure that excluded it recomputed (build n = 8). Changed rows script-checked against the "RESULT fix" and step 4/5 entries: 111 checks, 0 mismatches once tokens per line are read as `head.awk` prints them (truncated: 020 1299.5 is logged as 1299). Staged; typos clean; `cargo xtask check-docs` 0 problems; privacy grep prints nothing. Spec §4.1 still says "014: 37 rounds" and §4.3 "tokens are recorded for 011 to 023" (spec not edited).
- 2026-12-15 done RESULT step 6 context drop at the pauses: at HEAD b3b1c6f19148cdde9f5d363b8bce0db188c052f8 (`git rev-parse HEAD`). `dedup2.tsv` rebuilt with the step 2 `ctx.jq` and the same run line, exit 0: 2823 rows, 013's context sum 20978851, both as in "RESULT step 2 method", so the logs for these branches have not changed. `fresh.awk` groups rows by chunk and session (sessions in order of their first request; session key kept in the scratchpad only) and prints each session's requests, first and last context; `pause.awk` drops the side sessions (2 requests or fewer: 014's and 021's) and for each chunk prints the plan pause (end of the 1st session to the start of the 2nd) and the review pause (end of the 2nd to the start of the 3rd), with drop = end minus next start and the next session's request count. `awk -f fresh.awk dedup2.tsv | sort -k1,1n -k2,2 | awk -f pause.awk | sort`, exit 0 (the end values equal step 2's "cleared at" columns for all 28 pauses):
    chunk pause   end     next_start drop    next_requests
    010   plan    110035  54863      55172   21
    010   review   92397  54858      37539   75
    011   plan    132618  54853      77765   30
    011   review   95189  54877      40312   68
    012   plan    126159  54861      71298   57
    012   review  158048  54887     103161   91
    013   plan    129151  54880      74271   66
    013   review  157183  54913     102270   99
    014   plan    124500  55007      69493  107
    014   review  141782  54826      86956  370
    015   plan    129256  52934      76322   70
    015   review  163070  52960     110110   63
    016   plan    139206  50129      89077   42
    016   review  134316  50142      84174   81
    017   plan    143417  50130      93287   89
    017   review  136754  50156      86598   94
    018   plan    133136  50838      82298   68
    018   review  105856  50859      54997   71
    019   plan    159221  50854     108367   75
    019   review   95908  50889      45019   98
    020   plan    137984  50942      87042   63
    020   review  163942  50947     112995   82
    021   plan    149199  50919      98280   57
    021   review  139680  50933      88747   92
    022   plan    105816  50949      54867   51
    022   review  152822  50959     101863   93
    023   plan    125210  50912      74298  107
    023   review  156606  50909     105697   56
  Summaries (`awk | sort -n | awk` over a column): plan drop n=14 min 54867 median 77043.5 max 108367 sum 1111837; review drop n=14 min 37539 median 87851.5 max 112995 sum 1160438; next-session start n=28 min 50129 median 50948 max 55007; context at the review pause n=14 min 92397 median 140731 max 163942; at the plan pause n=14 min 105816 median 130937 max 159221. A total saving over the rest of a chunk is not computed: it needs the context an uncleared session would have carried on each later request (how it would have grown and when auto-compaction would have fired), which no log holds.
- 2026-12-15 done RESULT step 6 wait medians from `metrics`: same HEAD. `waitsmin.tsv` = the `plan-pause` and `go-ahead` columns of "RESULT step 1 addendum" in minutes for 010 to 013, 015, 017 to 023, plus 014's and 016's from "RESULT step 3 waits for the `metrics` gaps" (014 plan-pause 867 s = 14m, go-ahead 66890 s = 1114m by `int(s/60)`; 016 plan-pause 4m, go-ahead 166 s = 2m); `cut -f<col> | sort -n | awk` (median = mean of the middle pair when n is even), exit 0: plan-pause n=14 min 0 median 4.0 max 26 sum 93; go-ahead n=14 min 1 median 5.5 max 1114 sum 1234; go-ahead without 014 n=13 min 1 median 4.0 max 41 sum 120.
- 2026-12-15 done step 6 written: docs/research/workflow-measurement/d-context-and-waits.md (D.1 to D.7) and its README row; D.1, D.2 and D.5 rows script-checked against the step 2, step 3 and step 6 RESULT entries (42 rows, 0 mismatches; 014's and 016's by-hand waits checked against "RESULT step 3 waits for the `metrics` gaps"); the total saving of a fresh start is not computed (no counterfactual in the logs), only the drop on the first request after each pause.
- 2026-12-15 decision part D gives no percentage of the compaction threshold at the pauses: a first draft did, and a hand count of "within 10000 tokens" in it was wrong (it missed 013's review pause and 019's plan pause); figures not printed by a logged command were removed rather than logged after the fact.
- 2026-12-15 lesson? a figure derived while writing (a ratio, a "within N of" count) is either computed by a logged command or left out; hand counts in prose drift from the tables they summarise even when every table row checks out.
- 2026-12-15 done RESULT step 7 ci step shares: at HEAD ced630b382da5eeef3f45f1c5819141445d543ce (`git rev-parse HEAD`), from the 12 step rows of "RESULT step 3 `cargo xtask ci` time" (this log's lines 257 to 268 at that commit). Share = step time / sum of the 12 separately timed steps (12.98 s), not of the 10.00 s total. `sed -n 257,268p docs/chunks/024-measure-workflow/log.md | awk '{t=$NF; $NF=""; sub(/ +$/,""); n[NR]=$0; v[NR]=t; s+=t} END{for(i=1;i<=NR;i++) printf "%s\t%.2f\t%.1f%%\n", n[i], v[i], 100*v[i]/s; printf "sum\t%.2f\n", s}' | sort -t$'\t' -k2,2nr`, exit 0:
    spike check                       3.86  29.7%
    test --release --include-ignored  2.48  19.1%
    test (nextest debug + doctests)   2.21  17.0%
    deny                              1.18   9.1%
    clippy (host and three triples)   0.56   4.3%
    check-unsafe                      0.54   4.2%
    fmt --check                       0.49   3.8%
    check-docs                        0.44   3.4%
    typos                             0.37   2.9%
    doc                               0.32   2.5%
    check-settings                    0.27   2.1%
    check-workflows                   0.26   2.0%
    sum                               12.98
  Four slowest together: `... | awk '{print $NF}' | sort -nr | awk '{s+=$1; if(NR<=4)t+=$1; if($1<1)u++} END{printf "top4=%.2f top4_share=%.1f%% sum=%.2f under_1s=%d\n", t, 100*t/s, s, u}'` prints `top4=9.73 top4_share=75.0% sum=12.98 under_1s=8`.
- 2026-12-15 done step 7 written: docs/research/workflow-measurement/e-ci-time-and-escapes.md (E.1 to E.7) and its README row; the 12 per-step rows checked by a script against "RESULT step 7 ci step shares" and 22 other figures against the step 3 entries (34 checks, 0 mismatches); escapes: 0 by the bounded search, 1 unattributed (#104), #131 and #99 not counted; `escaped-from` described as the convention step 8 adds, its command marked as not yet verified.
- 2026-12-15 done RESULT step 8 escaped-from command: run alone in plain form (main session) with `HEAD` at 079d342fd0206d165ab5aa8bbc4095afa2fd274b (the parent of the step 8 commit). `gh issue list --state all --limit 1000 --search 'escaped-from: in:body' --json number --jq 'length'` printed 2 (#135 and #71, which mention the word in prose: the search matches words, not the marker). `gh issue list --state all --limit 1000 --search 'escaped-from in:body' --json number,body --jq '[.[] | select(.body | test("(^|\n)escaped-from: [0-9]+"))] | length'` printed 0; that is the command in docs/workflow.md. A positive match was not tested: it needs an issue carrying the line, and creating one is outside the chunk's branch.
- 2026-12-15 decision step 8 wrote `escaped-from` into docs/workflow.md with the `--jq` filter, not the spec's bare `--search` form, because the bare form overcounts (spec 4.7 says the exact command is checked when written). Part E's `escaped-from today` bullet was changed to match (docs-1).
- 2026-12-15 done step 8: docs/workflow.md paragraph `Escapes` added; `git grep -n escaped-from` over docs, AGENTS.md, CONTRIBUTING.md and .claude lists only the paragraph, the chunk's spec, plan and log, and part E; typos and check-docs clean.
- 2026-12-15 done RESULT step 9 lesson_covered share: at HEAD 1a2e3d8eb35b1061198fddd8d3f21d5e8543987a (`git rev-parse HEAD`), over the per-chunk rows of "RESULT step 4 totals and summaries" (this log's lines 306 to 319 at that commit): `sed -n '306,319p' docs/chunks/024-measure-workflow/log.md | awk '$4!="-"{k=$2; f=$4+$5+$6; t[k]+=f; l[k]+=$8; bs[k]+=$7; if($1!="014"){t2[k]+=f; l2[k]+=$8}} END{...printf...}'` (findings = blocker + should_fix + nit; chunks with `-` findings, 012 and 016, skipped), exit 0:
    build findings=269 b+sf=95 lesson_covered=50 share=18.6% wo014_findings=269 wo014_lc=50 wo014_share=18.6%
    research findings=375 b+sf=157 lesson_covered=63 share=16.8% wo014_findings=134 wo014_lc=18 wo014_share=13.4%
  The Metrics block does not record `lesson_covered` by severity, so how many of these were blockers, should-fix or nits is not known (template comment, `docs/chunks/_template/log.md`, `## Metrics`).
- 2026-12-15 decision item 5 is defer although logs remain for 14 of 14 chunks (the under-6 rule does not apply): the measured saving is the pause waits, medians 38.5 s and 41.5 s, and the possible cost (quality of an orchestrating subagent, cache rebuild) is not measured.
- 2026-12-15 decision follow-up 6 (an earlier check for lesson-covered findings) is worded as a measurement first (`needs-measurement`): 18.6% and 16.8% of findings were lesson_covered, but their severity is not recorded, so the figures do not support building the check yet.
- 2026-12-15 done step 9 written: docs/research/workflow-measurement/f-recommendations.md (F.1 to F.5: item 3 defer, item 5 defer, item 10 defer as a proxy; limits; six follow-ups worded, none opened) and the README row, verdict line and status line.
- 2026-12-15 done RESULT fix 2 metrics notes: `cargo xtask metrics` (offline) with `HEAD` at 8d2ac0b27989e560fb62e318981b3cc43e233199 prints under `notes:` the lines "013-test-strategy-unsafe-policy: no `## Metrics` heading", "016-shim-placement: no findings table for: conditional, docs, sources, spec" and "016-shim-placement: the status line names no PR and is not Living"; no note names 016's rounds summing to 0 or 014's unmatched plan and close-out commits (014's stage columns print `-`). F.5 follow-up 2 rewritten: the 013 case dropped from the problem, Done-when and Verification, which now cover 016's 0 rounds and 014's patterns, and the problem says what the notes already cover.
- 2026-12-15 done RESULT fix 3 files changed: `git diff --stat main...HEAD` (main at 60bbfb7105f21257e30f43cb8c09791e0233a2a6, `HEAD` 8d2ac0b27989e560fb62e318981b3cc43e233199) lists 12 files, all under `docs/` (this chunk's spec, plan and log, `docs/research/README.md`, the seven files of `docs/research/workflow-measurement/`, `docs/workflow.md`). F.5's intro now cites this instead of the spec's non-goals.
- 2026-12-15 done review fixes (docs-3): spec and plan references removed from the note. E: "(spec §4.7)" dropped from the attribution definition; "The plan's form" now "The narrower form"; "`HEAD` of the step 8 commit" now the full hash 079d342fd0206d165ab5aa8bbc4095afa2fd274b from the "RESULT step 8 escaped-from command" entry. F: "read for this step" dropped; the §4.4 rule (defer if logs of fewer than 6 chunks remain) and the §2 and §4.6 non-goal (no chunk re-run) stated inline. Left: D's "step 2 and step 6 programs" and "step 2's ... columns" (lines 63 and 85) name log entries by their plan step; not in the findings, not changed.
- 2026-12-15 done review fix E.6: the unverified spec form and "for Part F" replaced by a pointer to the command in `docs/workflow.md` "Escapes", verified for the zero case only (printed 0, per "RESULT step 8 escaped-from command"; no issue carries the line, so a positive match is untested); the issue-form field points to F.5 follow-up 5.
- 2026-12-15 done review fix E.4: the opening says 0 by the bounded search and sends the total to E.5 (0 attributed, 1 unattributed, #104). `grep -rn "0 escape\|no escape"` over the note, `docs/research/README.md` and `docs/workflow.md` finds only E.4 and E.5; the README verdict line and F.4 ("1 escape, unattributed") already agreed.
- 2026-12-15 done review fix D.3: "above every fresh start (50129 to 55007)" now "above every session start after a pause"; checked against D.1, the first contexts are 54868 to 67420 and 016's 67420 is above the lowest compaction result 67396, so the claim is limited to starts after a pause and 016 is named.
- 2026-12-15 done review fixes B: the `[rounds]` definition now cites `.claude/skills/chunk/stages/5-review.md` step 7 ("rounds per reviewer kind, round 1 included"); the template comment's phrase defines the findings counts (B's Findings bullet keeps it). B.3: "every research chunk with an estimate except 014 ran 3 (016, counted from prose, ran 5)", checked against B.2 (012, 013, 017 and 018 each have a highest per-kind count of 3).

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 2
spec = 2
conditional = 0
sources = 2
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
should_fix = 1
nit = 1

[findings.spec]
blocker = 0
should_fix = 1
nit = 2

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 3
nit = 6

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 6
ids = ["docs-5", "docs-2", "docs-5", "docs-3", "docs-7", "docs-3"]

[simplify]
files = 0
lines = 0

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 8
output = 2162
cache_read = 42663
cache_create = 23498

[tokens."main"."claude-sonnet-5-5"]
input = 336
output = 82182
cache_read = 13231504
cache_create = 306423

[tokens."researcher"."claude-opus-5-5"]
input = 502
output = 217714
cache_read = 14614958
cache_create = 858751

[tokens."review-docs"."claude-sonnet-5-5"]
input = 20
output = 4324
cache_read = 166929
cache_create = 63037

[tokens."review-sources"."claude-opus-5-5"]
input = 82
output = 25106
cache_read = 2250846
cache_create = 153712

[tokens."review-spec"."claude-sonnet-5-5"]
input = 28
output = 6049
cache_read = 322827
cache_create = 72311

[tokens."spec-reader"."claude-opus-5-5"]
input = 14
output = 4375
cache_read = 136513
cache_create = 31082
```
