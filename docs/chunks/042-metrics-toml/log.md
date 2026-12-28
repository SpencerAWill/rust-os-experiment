# 042 log: metrics in metrics.toml

- **Status:** Historical: PR #254 (2026-12-28)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-28T20:04Z decision scope: metrics.toml per chunk folder; chunks 000, 006-009 (no block today) get an empty (zero-byte) metrics.toml so their values stay "-"; the maintainer picked "add an empty metrics.toml" and the zero-count reading would print zeros, so the empty-file reading is the call to confirm in the grill
- 2026-12-28T20:04Z decision scope: claim copies _template/metrics.toml; log metrics errors when the file is absent (keys fixed, none created); no create-on-first-use
- 2026-12-28T20:04Z decision scope: the grill skill heading check goes away and G7 of #249 is closed here with a replay; G8/G9 stay for #249 (comment on it); #138 and #169 are out of scope
- 2026-12-28T20:04Z done lessons: xtask/src/{log,metrics,close_out,chunk_status,pr_body}.rs, xtask/src/check_docs/templates.rs, xtask/fixtures/*, docs/chunks/**, docs/workflow.md, docs/maintainers.md, xtask/README.md, .claude/skills/{chunk,grill}/** -> docs-2, docs-9, specs-6, specs-11, tooling-7, tooling-22, tooling-23, xtask-1, xtask-2, xtask-18, xtask-20, xtask-26
- 2026-12-28T20:04Z decision tier: full, condition 2 fails (xtask code and skills are not docs-only)
- 2026-12-28T20:07Z decision grill: chunk 013 has a filled block but no heading line, so metrics prints "-" today; the maintainer chose to move its data, making 013 the one named exception to R6 (4.5, R6, summary)
- 2026-12-28T20:07Z decision grill calls (main session): R7 drops the fixture byte-copy check (040 decided fixtures are not compared; I had written it without checking, specs-6) and check-docs reads _template/metrics.toml directly; the conversion is a one-off script run in the code commit, handles a block with entries after it (042 itself), and gives converted files the new template comment, not the old ones; unit-test fixtures embedding the block are updated; lock is on metrics.toml itself; trials to replay named in R9
- 2026-12-28T20:09Z decision comprehension (spec approval): the maintainer approved with "yes" and did not answer the three comprehension questions (empty metrics.toml cells, missing file at log metrics add, which check catches a new template key); not scored, no gate
- 2026-12-28T20:09Z decision spec approved by the maintainer ("yes"); Accepted (2026-12-28)
- 2026-12-28T20:09Z done plan written: 5 steps (code+conversion, before/after metrics, docs, skills, trial replays); no cargo xtask log during step 1
- 2026-12-28T20:21Z decision amended spec 4.1/4.5 at the maintainer's request after approval: metrics.toml gets a two-line header pointing to docs/chunks/README.md#metrics; the long definitions move once to a Metrics section there (plan step 3)
- 2026-12-28T20:21Z decision dispatched the step 1 builder via the registered builder agent; it skipped test-first, so a second pass ran mutation checks: every new test group failed under a mutation; one hollow test (show_stops_at_the_metrics_heading) was renamed
- 2026-12-28T20:21Z decision check-docs reports a missing metrics template only when _template/log.md is in the tree, so unrelated fixture trees stay clean
- 2026-12-28T20:21Z surprise an empty metrics.toml (000, 006-009) yields two notes: rounds missing or unreadable, and no findings table for: ...; the spec names only the first
- 2026-12-28T20:21Z done step 1: reader, writers, templates, check-docs rule and conversion of 44 folders (000, 006-009 empty, 013 moved, 021 kept one line after its block); cargo xtask test 1182 passed, check-docs 0 problems, greps clean
- 2026-12-28T20:22Z done step 2: cargo xtask metrics before (pre-change tree) and after (commit 8e3a0b0): table rows differ only for 013 (- x8 -> 14 0 27 24 4 0 543190 2237140, the named R6 exception) and for 042's plan-pause cell (- -> 12m, a timing cell from live commit times, not from the metrics file); notes: 000, 006-009 swap the heading note for two empty-file notes, 013's note goes, footer says metrics.toml
- 2026-12-28T20:22Z done step 3: documents name metrics.toml (workflow, maintainers, chunks README with the new Metrics section, docs README, CONTRIBUTING, xtask README); check-docs 0 problems, typos clean
- 2026-12-28T20:23Z decision file name kept as metrics.toml (the maintainer considered agent-metrics.toml): it also holds lesson_covered, simplify and the main role's tokens, and matches cargo xtask metrics and log metrics
- 2026-12-28T20:23Z done step 4: chunk skill (claim copies three files, resume claim check, always-bullet), stage 5 and 7 and the grill skill read and write metrics.toml; the grill heading check and its step 4 sentence are gone; check-docs 0 problems
- 2026-12-28T20:25Z done replay grill/draft-spec at dc11fe6: G1-G7 closed (G7: the heading check is gone, fix commits 8e3a0b0 and dc11fe6), G8 and G9 still open for #249, no new gap
- 2026-12-28T20:25Z done replay chunk/next at dc11fe6: all 19 gaps closed, no new gap
- 2026-12-28T20:25Z done replay chunk/chore-lane-m02 at dc11fe6: all 23 gaps closed, no new gap
- 2026-12-28T20:25Z done replay chunk/light-tier at dc11fe6: G1-G20 closed; new gap G21: claim copies metrics.toml, so changed.rs (Markdown-only docs-only set) prints full on every chunk branch; fix needs the maintainer (040 policy)
- 2026-12-28T20:25Z done replay chunk/review-replay at dc11fe6: G1-G28 closed; new gap G29: a chunk claimed before the template had metrics.toml has none and log metrics fails; the skill says nothing on it
- 2026-12-28T20:27Z decision replay gaps G21 (changed.rs prints full because metrics.toml is not Markdown) and G29 (a chunk claimed before 042 has no metrics.toml): the maintainer chose the narrow changed.rs rule for docs/chunks/<NNN>-<slug>/metrics.toml, and a resume rule that copies the template; both are deviations from the plan, fixed in this chunk
- 2026-12-28T20:29Z done G21 fixed in 8392fa7 (changed.rs counts a chunk folder's metrics.toml as docs-only, workflow condition 2 says so) and G29 in 362e93b (resume copies the template into an older chunk's folder); both appended to their trials, fixtures B1 and B6 list metrics.toml; replays follow
- 2026-12-28T20:34Z done step 5 done: replays at af84afd all closed (chore-lane-m02 23, next 19, light-tier G1-G23, review-replay G1-G29, draft-spec G1-G7 with G8/G9 open for #249, inbox unchanged); G22, G23 and G29 (reopened) fixed in af84afd
- 2026-12-28T20:35Z decision stage 5 resume: tier full confirmed; simplify builder dispatched via the registered builder agent
- 2026-12-28T20:44Z done review review-code 0/1/2: round 1 at 519d4d6: should-fix spec did not name the changed.rs docs-only rule (fixed cf8d3f2); nits: resume claim check for pre-042 folders, stale block stays (both fixed 290ace9)
- 2026-12-28T20:44Z done review review-security 0/1/0: round 1 at 519d4d6: should-fix no trial scenario enters the resume lane for a missing metrics.toml (fixed 290ace9, light-tier C4)
- 2026-12-28T20:44Z done review review-docs 0/2/2: round 1 at 519d4d6: should-fix xtask README check-docs row, spec omits changed.rs rule (fixed cf8d3f2); nits: spec points at plan, summary omits G21/G29 (fixed cf8d3f2)
- 2026-12-28T20:44Z done review review-spec 0/2/2: round 1 at 519d4d6: should-fix plan Deviations lacks G22/G23 (fixed cf8d3f2), replays after af84afd not stated (re-replayed at 290ace9); nits 024 line and empty-file notes accepted, no change
- 2026-12-28T20:44Z done review trial-replay 0/0/0: round 1 at 519d4d6: chore-lane-m02, next, light-tier, review-replay, draft-spec (G8/G9 open for #249), memory-pass, milestone-pass, inbox: no gap reopened, no new gap
- 2026-12-28T20:44Z decision stage 5 round 1 triage: review-conditional n/a (no ABI, portability, memory-ordering or performance change); the spec, code and docs findings on the changed.rs rule are one finding, fixed by naming it in spec 6 (maintainer approved the rule at G21)
- 2026-12-28T20:55Z done review review-docs 0/0/0: round 2 at 290ace9: no findings
- 2026-12-28T20:55Z done review review-spec 0/2/1: round 2 at 290ace9: C4 stated its outcome; no pre-042 unpushed-claim scenario; fixed in e76a13e
- 2026-12-28T20:55Z done review review-code 0/1/0: round 2: C4 outcome stated; fixed in e76a13e
- 2026-12-28T20:55Z done review review-security 0/2/2: round 2: pre-042 unpushed claim, C4 wording; fixed in e76a13e
- 2026-12-28T20:55Z done review review-security 0/1/1: round 3 at e76a13e: C5 state not stated as inspected state; fixed in 5fad5f9
- 2026-12-28T20:55Z done review review-code 0/1/2: round 3: same C5 should-fix, B1 lacks spec.md; fixed in 5fad5f9
- 2026-12-28T20:55Z done review review-security 0/4/1: round 4 at 5fad5f9: rebase makes the guard stop (G28), G25 partly closed, no scenario for the new lane; fixed in eba51d4 by removing the rebase
- 2026-12-28T20:55Z done review review-code 0/2/3: round 4: same rebase should-fix and xtask point; fixed in eba51d4
- 2026-12-28T20:55Z done review review-security 0/1/1: round 5 at eba51d4: stop message advises bringing origin/main in, which fails the guard; renumber before the template check; fixed in dbb8e1a
- 2026-12-28T20:55Z done review review-code 0/1/2: round 5: same should-fix, C6 inherits C4 log metrics claim; fixed in dbb8e1a
- 2026-12-28T20:55Z done review review-security 0/1/0: round 6 at dbb8e1a: delete advice given before the guard checks; fixed in 642293a, no fresh review of 642293a
- 2026-12-28T20:55Z done review trial-replay 0/3/0: rounds 2 to 6: new gaps G24 to G30 in light-tier, chore-lane-m02 and review-replay trials, all closed; round 6 replays of light-tier, review-replay, chore-lane and next found none
- 2026-12-28T20:55Z decision pre-042 branches: resume stops instead of copying or rebasing when the branch lacks _template/metrics.toml; narrows the approved G29 copy rule; maintainer to decide in the PR
- 2026-12-28T20:55Z decision stopped review after round 6 on the maintainer's word that it was overkill; 642293a (one sentence) has no fresh review-security or replay, deviating from stage 5 step 5
- 2026-12-28T20:55Z decision lesson: edited tooling-7 (own-state variants, inspected-state fixtures, pin the merge base, stop after two rounds on a rare lane); not a recurrence
- 2026-12-28T20:55Z decision trace: every should-fix of rounds 2 to 6 was in text this chunk added to resume and its trials; none: recorded as G24-G30 in the light-tier, chore-lane-m02 and review-replay trials, or covered by the tooling-7 edit
- 2026-12-28T20:55Z decision correction: trial-replay new gaps over rounds 2 to 6 are 8 (light-tier G24-G29, chore-lane G24, review-replay G30), not the 3 in the summary review line; metrics.toml holds 8
