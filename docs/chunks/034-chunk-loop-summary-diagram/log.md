# <NNN> log: <title>

- **Status:** Living (2026-12-24)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-24T14:30Z done lessons: docs/chunks/**, docs/chunks/_template/summary.md, docs/glossary.md, docs/workflow.md, docs/README.md, docs/chunks/README.md, .claude/skills/chunk/**, xtask/src/check_docs*, xtask/README.md -> docs-1 docs-2 docs-4 docs-9 specs-1 specs-6 specs-7 specs-11 tooling-7 tooling-20 xtask-6 xtask-16 xtask-20
- 2026-12-24T14:31Z decision summary.md: drafted in stage 1 beside the spec, final in the close-out commit; check-docs requires it for chunks >= 034 (Dropped excepted) (maintainer)
- 2026-12-24T14:31Z decision comprehension questions at spec approval and merge go-ahead: record only, no new wait, no gate; Q&A logged as decision lines (maintainer)
- 2026-12-24T14:31Z decision check-docs rule: summary exists, five fixed headings in order, <=300 words outside code fences and comments, >=1 mermaid fence; glossary links not checked (maintainer)
- 2026-12-24T14:31Z decision tier: full, condition 2 fails (xtask/src/check_docs is code) and 4 (workflow.md loop text, check-docs)
- 2026-12-24T14:34Z decision grill round 1: go-ahead Q&A asked in the stage 7 step 4 message, answers committed before go-ahead; coverage all chunks build/research/light, no chores or amendments; 033 verdict by maintainer at spec approval (maintainer)
- 2026-12-24T14:34Z decision main session calls: Dropped and Superseded exempt, status read as the value after '- **Status:** '; template has placeholder mermaid fence and passes; wait texts and AGENTS.md unedited, one new workflow bullet; research chunks use same headings
- 2026-12-24T14:40Z decision comprehension (spec approval): Q1-Q3 asked, not answered; maintainer replied only 'yes'. Trial verdict on the 033 summary (R7): 'yes' to a single combined reply, no reason given; recorded as is, not read further
- 2026-12-24T14:40Z decision spec 034 approved by the maintainer ('yes'), status Accepted (2026-12-24)
- 2026-12-24T14:40Z done plan: lessons docs-1 docs-2 docs-4 docs-9 specs-1 specs-6 specs-7 specs-11 tooling-7 tooling-20 xtask-6 followed; xtask-16 xtask-20 none apply
- 2026-12-24T14:42Z done step 1: summary template added; 5 headings, 31 words, placeholder mermaid fence
- 2026-12-24T14:45Z done step 2: check_docs/summary.rs (15 tests), mod + call in check, xtask README row; test, check-docs (0 problems) and ci --quick pass
- 2026-12-24T14:45Z decision summary rule: folder number is 3 or more decimal digits then '-' (plan says 1000 parses); fence/comment scan is line-based, so a fence nested in a list or quote is not recognised
- 2026-12-24T14:46Z done step 3: glossary (13 terms, definitions checked against ADRs 0003/0007/0009 and workflow.md), README rows; check-docs failed before the file existed, 0 problems after
- 2026-12-24T14:50Z decision step 4: .claude/skills is not writable in the sandbox; skill edits delivered as skill-edits.patch (built in a scratch repo, git apply --check ok, applied to a full copy: check-docs 0 problems), applied by the maintainer as in chunk 028
- 2026-12-24T14:51Z done step 4: skill-edits.patch applied by the maintainer; diff is 4 skill files; stage table, pause bullets, AGENTS.md and chunk SKILL.md unchanged; check-docs 0 problems
- 2026-12-24T14:53Z done simplify: summary.rs scan() declares rest/visible after the fence early-continue and computes the indent test once (indented_code); behaviour unchanged, ci --quick exit 0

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
