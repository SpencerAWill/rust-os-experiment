# 042 log: metrics in metrics.toml

- **Status:** Living (2026-12-28)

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
