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
