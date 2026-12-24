# 034 log: Chunk summary, glossary and comprehension check

- **Status:** Historical: PR #215 (2026-12-24)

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
- 2026-12-24T15:06Z done review review-code 0/2/5: round 1: grill 5.3 not for amendments; SKILL.md claim gap (maintainer chose spec amendment + Deviation); nits fixed
- 2026-12-24T15:06Z done review review-security 0/1/0: round 1: double-quoted comprehension log text runs backticks; single-quote it (patch 2, workflow bullet)
- 2026-12-24T15:06Z done review review-docs 0/1/2: round 1: docs/README.md and CONTRIBUTING.md chunk-folder lists; spec 4.4 SKILL.md; replays pending at review time
- 2026-12-24T15:06Z done review review-spec 0/0/0: round 1: R1-R8 met; weak evidence for R5/R7 (bare yes) and test-first noted; 4.4 SKILL.md raised, Deviation added
- 2026-12-24T15:06Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/chore-lane-m02.md at 1f8585f: G13,G15,G16,G17,G20 still open, rest closed, no new
- 2026-12-24T15:06Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/light-tier.md at 1f8585f: all 17 closed, no new
- 2026-12-24T15:06Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/next.md at 1f8585f: G1 closed, G2,G3 still open, no new
- 2026-12-24T15:06Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/review-replay.md at 1f8585f: G14 still open, rest closed, no new
- 2026-12-24T15:06Z done review trial-replay 0/1/0: .claude/skills/grill/trials/draft-spec.md at 1f8585f: G1-G3 still open; new G4 (grill 5.3 names summary.md that a pre-034 chunk lacks)
- 2026-12-24T15:06Z done review trial-replay 0/0/0: .claude/skills/triage/trials/inbox.md at 1f8585f: G1-G7 still open, G8 closed, no new
- 2026-12-24T15:06Z decision stage5 triage: fixed README/CONTRIBUTING lists, spec 4.4 amended + plan Deviation (maintainer chose amend, SKILL.md unchanged), glossary Wait entry, log heading, summary glossary link, summary.rs comment, workflow bullet quoting; skill-edits-2.patch (grill 5.3 amendment, single-quoted comprehension log) is the maintainer to apply; draft-spec G4 left open with a follow-up issue (trial file is under .claude/skills), to agree at the go-ahead; log step-2 test count (15 vs 14) not corrected: log is append-only, cargo xtask test shows 15
- 2026-12-24T15:06Z lesson? widen tooling-22: free text (maintainer words, questions) in a shell argument to cargo xtask log must be single-quoted or --attach; double quotes run backticks
- 2026-12-24T15:08Z decision stage5 round1 re-review (docs): fixed patch-2 header apply path and summary wait wording
- 2026-12-24T15:08Z decision stage5: maintainer applied skill-edits-2.patch (grill 5.3 amendment exemption; single-quoted comprehension log in stage 7 step 4 and grill); check-docs 0 problems
- 2026-12-24T15:09Z done review review-security 0/1/2: round 2 (e76c91e..af8d8e4): skill fix confirmed; should-fix spec 4.5 double-quoted example fixed with plan Deviation; nits (stage 7 --attach wording, grill step 4 line 45 double quotes) go to a follow-up issue
- 2026-12-24T15:09Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/next.md at af8d8e4: G1 closed, G2,G3 still open, no new
- 2026-12-24T15:09Z done review trial-replay 0/0/0: .claude/skills/grill/trials/draft-spec.md at af8d8e4: G1-G3 and new G4 still open (same gap as round 1, not counted again)
- 2026-12-24T15:09Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/chore-lane-m02.md at af8d8e4: G13,G15,G16,G17,G20 still open, rest closed, no new
- 2026-12-24T15:09Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/light-tier.md at af8d8e4: all 17 closed, no new
- 2026-12-24T15:09Z done review trial-replay 0/0/0: .claude/skills/triage/trials/inbox.md at af8d8e4: G1-G7 still open, G8 closed, no new
- 2026-12-24T15:09Z done review review-code 0/0/1: round 2: earlier findings confirmed fixed; spec 4.5 finding already fixed in ddf6299; one comment nit sent to a builder
- 2026-12-24T15:09Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/review-replay.md at af8d8e4: G14 still open; G9 and G15 now handled by the skill (left recorded open, outside this chunk); no new
- 2026-12-24T15:12Z decision lesson outcome: tooling-22 edited (free text to cargo xtask log: single-quote or --attach); tooling-31 added (run a deliverable's command from its stated directory before review)
- 2026-12-24T15:12Z decision trace: grill 5.3 applying to amendments (code should-fix): none: the skill step was new in this chunk and the review fixed it
- 2026-12-24T15:12Z decision trace: SKILL.md claim gap (code should-fix): none: maintainer chose to amend the spec and accept the gap; plan Deviations records it
- 2026-12-24T15:12Z decision trace: double-quoted comprehension log in stage 7 step 4 and grill 5.3 (security should-fix): edited tooling-22
- 2026-12-24T15:12Z decision trace: spec 4.5 double-quoted example (security and code should-fix, round 2): recurred: docs-9 (spec line for a changed command not updated); *Recurred:* 034 added, Not enforced kept
- 2026-12-24T15:12Z decision trace: README and CONTRIBUTING chunk-folder lists stale (docs should-fix): recurred: docs-1; *Recurred:* 034 added, Not enforced kept, comment on #23
- 2026-12-24T15:12Z decision trace: skill-edits-2.patch apply path (docs should-fix): added tooling-31
- 2026-12-24T15:12Z decision trace: draft-spec G4 (trial-replay should-fix): none: recorded as an open gap with an Inbox follow-up issue, named in the merge go-ahead message
- 2026-12-24T15:13Z decision follow-ups opened: #213 (draft-spec G4: grill 5.3 and chunks before 034), #214 (two skill nits: stage 7 --attach wording, grill line 45 double quotes). G4 is recorded in skill-edits-3.patch for the maintainer to apply; it is named in the merge go-ahead message because the trial file is under .claude/skills
- 2026-12-24T15:17Z decision comprehension (merge): Q1 what check-docs requires from 034 on and which chunks it skips; A1 a summary document in a specific format, skips chores and amendments (corrected: skips chunks 000 to 033 and dropped or superseded ones; chores have no chunk folder, amendments are not checked separately). Q2 how to pass the maintainer's words to cargo xtask log; A2 unsure (answer: single-quote with each quote written as quote-backslash-quote-quote, or --attach; double quotes run backticks). Q3 amendment to an Accepted spec: questions again and summary; A3 no questions, summary unchanged or slightly revised (corrected: the amendment updates summary.md). Application question Q3 mostly right, Q2 missed.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 2
docs = 2
spec = 1
conditional = 0
sources = 0
trial_replay = 2

[findings.code]
blocker = 0
should_fix = 3
nit = 6

[findings.security]
blocker = 0
should_fix = 2
nit = 2

[findings.docs]
blocker = 0
should_fix = 2
nit = 3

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
should_fix = 1
nit = 0

[lesson_covered]
count = 1
ids = ["docs-9"]

[simplify]
files = 2
lines = 14

[tokens."builder"."claude-sonnet-5-5"]
input = 70
output = 15815
cache_read = 1422114
cache_create = 173637

[tokens."main"."claude-sonnet-5-5"]
input = 280
output = 73373
cache_read = 12283950
cache_create = 370684

[tokens."review-code"."claude-opus-5-5"]
input = 74
output = 24223
cache_read = 1705124
cache_create = 133506

[tokens."review-docs"."claude-sonnet-5-5"]
input = 24
output = 6049
cache_read = 281208
cache_create = 76358

[tokens."review-security"."claude-opus-5-5"]
input = 46
output = 10637
cache_read = 482953
cache_create = 99828

[tokens."review-spec"."claude-sonnet-5-5"]
input = 14
output = 4105
cache_read = 163853
cache_create = 39225

[tokens."spec-reader"."claude-opus-5-5"]
input = 20
output = 5890
cache_read = 224500
cache_create = 38085

[tokens."trial-replay"."claude-opus-5-5"]
input = 144
output = 57010
cache_read = 1587011
cache_create = 477243
```
