# Workflow measurement: F. Recommendations

Status: Draft (2026-12-15). A part of [the workflow measurement note](README.md).

A verdict, **do**, **defer** or **decline**, on items 3, 5 and 10 of [#71](https://github.com/SpencerAWill/rust-os-experiment/issues/71), each from the figures of Parts B to E; the limits of those figures; and the follow-up issues this note recommends, worded but not opened. The sample, the sources and the treatment of 013, 014 and 016 are in [Part A](a-sample-and-method.md). Log entries are in [the chunk 024 log](../../chunks/024-measure-workflow/log.toml), cited as (log, "<entry's first words>"); all are dated 2026-12-15.

Definitions: **reviewer runs**, **review batches**, **estimated batches**, findings and `lesson_covered` are as in [Part B](b-reviews-and-findings.md) (Definitions); tokens and **Size** as in [Part C](c-tokens-and-size.md); context and **waits** as in [Part D](d-context-and-waits.md). A verdict is the note's reading of the figures (*reasoning*), not a decision: #71 is sorted by the maintainer. A figure that a part reports as *not recorded* stays so here.

The three items, as #71 states them: item 3, "Scale ceremony to Size: a short spec and one review round for small process changes; docs-only nits fixed by the main session without a re-review round"; item 5, "Remove the two context-clearing pauses by design: run stages 4 and 5 each as one orchestrating subagent or a headless `claude -p "/chunk resume"`, so each stage starts fresh"; item 10, "Test which stages earn their keep: replay a past chunk's spec with one stage removed ... and compare findings" (`gh issue view 71`).

## F.1 Item 3, scale ceremony to Size: defer

The figures cannot test item 3, because the chunks it is about are not in the sample and the field it scales by does not vary. 13 of the 14 issues read Size M and one (022) reads L, today's values (A.1; C.3); no S chunk is in the sample, since Size S without `research` is run as a chore, not a chunk (`docs/workflow.md`, "Chunk or chore"). Within M, changed lines run from 410 (023) to 5844 (015), and the L chunk's 2076 is below three M chunks' (C.3), so Size as recorded does not separate small work from large. The figures that would show what a single review batch misses are not recorded: the Metrics block sums findings over all batches of a reviewer kind, so how many findings a second or later batch raised is *not recorded* (B.6, "Per-batch counts"), and batches themselves are only estimated, 3 at the median for both Kinds, 2 to 6 for build (B.3). Even the smallest build chunk by lines, 023 (410 lines), drew 3 should-fix findings over an estimated 3 batches and cost 1094373 tokens, against a build median of 9.5 blocker plus should-fix and 1804283.5 tokens (B.1, B.3, C.2); the three process chunks 010, 011 and 015 drew 19, 4 and 4 blocker plus should-fix over an estimated 4, 2 and 3 batches (B.1). For the second half of item 3: nits are 9 to 40 per build chunk (B.3), but whether fixing them caused a re-review batch is not recorded, and 022's later batches 3 to 6 already ran `code` alone (B.1), so re-review is already narrowed to the kinds with fixes in at least one chunk. **Defer** until the Metrics block records batches and per-batch findings (F.5, follow-up 1), and until Size is recorded when a chunk is scheduled (C.6) or replaced by changed lines as the scaling key.

## F.2 Item 5, remove the two pauses by design: defer

The session logs needed for this item remain for all 14 chunks (D.4, "Chunks missing: none"), so the rule set before the logs were read, that the verdict is defer if the logs of fewer than 6 chunks remain, does not apply; the verdict comes from what the logs show. The pauses already give each next stage the fresh start item 5 wants: the context at the plan pause has a median of 130937 tokens and at the review pause 140731, and the next session starts at 50129 to 55007, median 50948 (D.2), a drop on the first request of 77043.5 and 87851.5 tokens at the median (D.2, D.3). Item 5 would keep that fresh start and remove the maintainer's wait at the two pauses, which the logs measure as a median of 38.5 s (plan pause, 12 to 1478 s) and 41.5 s (review pause, 13 to 12976 s), n = 14 (D.5); 12976 s of the 15439 s summed over the review pauses is 014's single gap (D.5). So the time item 5 would save is, at the median, under a minute per pause; what the long gaps were (reading, deciding, away) is not recorded (D.4). What item 5 might cost is not measured: the quality of stages 4 and 5 run by an orchestrating subagent or a headless session against the main session (D.4), and the cost of rebuilding a fresh session's cache (D.3, not computed). Neither does a fresh start per stage stop growth within a stage: 11 of 14 chunks auto-compacted at least once and 014 ten times, with every peak at 156606 to 166807 tokens (D.1). **Defer**: on the measured cost alone the payoff is small, and the risk it carries has no figure here. The `[waits]` field (F.5, follow-up 3) would show from the next chunks on whether the pause waits grow.

## F.3 Item 10, which stages earn their keep: defer (proxy)

This is a **proxy**, not the test item 10 asks for: it uses findings per reviewer kind, how many were fixed and how many were `lesson_covered`, from the Metrics blocks; it removes no stage and compares nothing against a run without one, since this note re-runs no chunk. What it shows: in the 8 build chunks every reviewer kind that ran raised blocker or should-fix findings, `code` 29%, `docs` 26%, `security` 21%, `spec` 15%, `conditional` 7% and `trial_replay` 1% of the 95 (B.4); the 8 build blockers came from `code` (2) and `security` (6, all chunk 019's) (B.4). In research (013, 014, 017, 018; 157 blocker plus should-fix) `conditional` has 36%, almost all from 014, and without 014 the shares are `sources` 25%, `docs` 23%, `spec` 22%, `code` 17%, `security` and `conditional` 7% each (B.4). Of all findings, 50 of 269 in build (18.6%) and 63 of 375 in research (16.8%; 13.4% without 014) were `lesson_covered` (log, "RESULT step 9 lesson_covered share", over B.1's rows); their severity is not recorded (same entry). How many findings were fixed is **not recorded as a number**: the Metrics block has no fixed or declined count, and the one pull request body read (#126) says it in prose (B.6). Whether a finding was unique to its reviewer kind cannot be derived (B.5), so a kind's share is not what removing it would lose. The proxy covers only the reviewer kinds of stage 5; it has no figure for the brainstorm, grill, plan, simplify or close-out stages, except that the simplify pass changed nothing in 2 of the 8 build chunks (B.3). **Defer**: the figures cannot say which stage or reviewer kind could go. The follow-up that would answer it is the stage-removal replay (F.5, follow-up 4), with per-kind overlap recorded first (follow-up 1).

## F.4 Limits

- **Sample of 14** chunks, 8 build (5 kernel-adjacent) and 6 research, of which 4 have findings and 5 have reviewer runs recorded; a median over 4 or 5 values moves with one chunk (A.5; B.3).
- **One maintainer, one assistant setup**: the waits and the review triage are one person's (A.5).
- **One machine** for the `ci` timing, one warm run, no repeat (E.3).
- **Small counts**: 8 blockers in build, 5 in research (B.4); 1 escape, unattributed (E.5).
- **Outliers and gaps**: 014 (37 reviewer runs, an estimated 11 batches, 13872304 tokens, 10 compactions) stays in and moves every research mean (A.4; B.3; C.1; D.1); 016's reviewer runs and findings and 012's findings are *not recorded* (A.3); 013's and 010's tokens are today's `tokens` runs (C.1).
- **Size values are today's**, and 13 of 14 read M (A.1; C.3).
- **No quality measure**: nothing here says whether a chunk's output was better or worse, only what it cost and what reviewers counted (D.4); findings and severities are self-reported (A.5).
- **No counterfactual**: no chunk was run without a pause, a stage or a reviewer kind, so every verdict above reads what happened, not what would have happened; re-running old chunks was outside this note's scope.
- **The process changed during the sample** (A.5).

## F.5 Follow-up issues

Worded as issue bodies under the headings of the Definition of Ready (`docs/workflow.md`, "Definition of Ready"); they are opened as #138 (1), #139 (2), #140 (3), #142 (4), #141 (5) and #143 (6). Each changes `xtask/`, a template, a skill or `.github/`, which this chunk leaves unchanged (it changes only files under `docs/`; log, "RESULT fix 3 files changed"), and a change to a CI-enforced policy is a stop-and-ask (`AGENTS.md`, "Stop and ask").

**1. Record review batches, per-batch findings and per-kind overlap in the Metrics block.**
- *Problem and cost:* `metrics`' `rounds` column sums reviewer runs, which reads as batches (B, Definitions); batches are estimated, per-batch findings and overlap between reviewer kinds are not recorded (B.5, B.6), so items 3 and 10 of #71 cannot be judged (F.1, F.3).
- *Done when:* the template's Metrics block has a `[batches]` count and a per-kind count of findings no other kind raised, stage 5 says how to fill them, and `metrics` prints a batches column and calls the current column reviewer runs (or only renames it, if the maintainer chooses the smaller change).
- *Verification:* `cargo xtask test` with a fixture log holding the new keys; `cargo xtask metrics` on `main` shows the renamed column; `cargo xtask check-docs`.
- *Dependencies:* none.
- *Size:* M.

**2. Make `metrics` say why a chunk's figures are missing.**
- *Problem and cost:* `metrics`' `notes:` block already names a log with no `## Metrics` heading (013) and absent findings tables (016's conditional, docs, sources and spec) (log, "RESULT fix 2 metrics notes"). It says nothing about two cases: 016's `[rounds]` holds only kinds with 0 while its log records five rounds, so its rounds sum to a 0 that looks like a figure, with no reason given; and 014's combined accept-and-plan commit and `docs(chunk): close out` subject miss `metrics`' patterns, so its spec, plan, work and close-out times print `-` with no note (A.3; log, "RESULT step 1 why 016 shows 0 rounds"; "RESULT step 1 addendum"). Each took a hand reconstruction here.
- *Done when:* `metrics` lists in its `notes:` block a `[rounds]` table that sums to 0 while the log records review rounds (or whose kinds are absent), and a chunk whose plan or close-out commit it cannot find; or the patterns accept 014's forms.
- *Verification:* `cargo xtask test` with fixtures for the two cases; `cargo xtask metrics` names 016 and 014 in `notes:`.
- *Dependencies:* none.
- *Size:* S.

**3. Record the maintainer's waits in a `[waits]` table.**
- *Problem and cost:* the four waits had to be rebuilt from session-log timestamps and commit times; none is written when it happens (D.5, D.6).
- *Done when:* the template's Metrics block has the `[waits]` table of D.6 (`spec_approval`, `plan_pause`, `review_pause`, `go_ahead`, seconds), the chunk skill says when the main session writes each key, and `metrics` prints them.
- *Verification:* `cargo xtask test` with a fixture; the next chunk's block has all four keys or says which is not recorded.
- *Dependencies:* none.
- *Size:* M.

**4. Replay a past chunk with one stage removed (#71 item 10).**
- *Problem and cost:* the proxy in F.3 cannot say whether a stage or reviewer kind earns its keep; only a run without it can.
- *Done when:* one merged chunk's accepted spec is replayed with one named stage or reviewer kind removed, the findings compared with the original's by severity and by overlap, and the result written as a research note.
- *Verification:* the replay's commands, commit and findings in its `log.md`; `review-sources` checks the comparison.
- *Dependencies:* follow-up 1 (overlap recorded); the trial infrastructure #71 names (#39). The cost of a replay is one chunk's tokens or more (C.2).
- *Size:* M, label `research`.

**5. An issue-form field for `escaped-from`, once escapes are recorded.**
- *Problem and cost:* the `escaped-from` line (`docs/workflow.md`, "Escapes") depends on whoever writes a fix issue remembering it; the one escape found was missed by a `fix`-only search (E.5, E.6).
- *Done when:* the bug issue form (`.github/ISSUE_TEMPLATE/bug_report.yml`) has an optional `escaped-from` field whose output matches the line `docs/workflow.md` counts.
- *Verification:* the count command of `docs/workflow.md` finds an issue opened through the form.
- *Dependencies:* the first issue carrying `escaped-from:`; until then there is nothing to check the form against (E.4).
- *Size:* S.

**6. Record `lesson_covered` by severity, before any earlier check for it.**
- *Problem and cost:* 18.6% of build findings and 16.8% of research findings were already covered by a lesson (F.3; log, "RESULT step 9 lesson_covered share"), so a check before review might catch them more cheaply. The figures do not yet support building that check: their severity is not recorded, and if most are nits the saving is small.
- *Done when:* the Metrics block records `lesson_covered` per severity, and after at least 5 chunks a note says whether blocker plus should-fix findings covered by a lesson are enough to justify a pre-review check; the check itself is a later issue.
- *Verification:* `cargo xtask metrics` prints the split; the note cites it.
- *Dependencies:* follow-up 1 if both change the template together.
- *Size:* S, label `needs-measurement`, the measurement as its first step.
