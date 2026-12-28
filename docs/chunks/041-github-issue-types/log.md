# <NNN> log: <title>

- **Status:** Historical: PR #248 (2026-12-28)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-28T15:29Z done lessons: .github/ISSUE_TEMPLATE/*, infra/github/index.ts, CONTRIBUTING.md, docs/maintainers.md, docs/workflow.md, .claude/skills/triage/**, docs/chunks/** -> tooling-7, tooling-8, tooling-10, tooling-12, tooling-13
- 2026-12-28T15:29Z decision tier: full, infra/github/index.ts is not in the docs-only set
- 2026-12-28T15:30Z decision maintainer: accept closed-issue label loss; nightly sets --type Task unverified until next run; backfill 51 open issues before merge, pulumi up after
- 2026-12-28T15:32Z decision grill round 1 (maintainer): all issue creators set type; type: key cited + checked after merge, gh flags run; triage checks set type vs mapping; nightly sets type in separate allowed-to-fail edit
- 2026-12-28T15:33Z decision comprehension (spec approval): maintainer approved without answering the three questions; recorded as skipped
- 2026-12-28T15:33Z decision spec approved by the maintainer: continue the grill if needed, otherwise approve (no further grill needed)
- 2026-12-28T15:33Z decision plan: six main-session steps, backfill last; type: key cited from GitHub docs
- 2026-12-28T15:35Z done step 1: gh issue create --type Task on #247 then gh issue view --json issueType printed Task; gh issue edit 247 --type Bug read back as Bug via issue list --json number,issueType; #247 closed (not planned)
- 2026-12-28T15:35Z done step 1: issue form key is top-level 'type: <name>' (optional string, sibling of name/labels/body; example 'type: bug'), Top-level syntax table, https://docs.github.com/en/communities/using-templates-to-encourage-useful-issues-and-pull-requests/syntax-for-issue-forms ; page marks forms public preview; fragment #top-level-syntax inferred; not run here
- 2026-12-28T15:35Z surprise docs say issue types are org-level, but the gh --type flag worked on this user-owned repo; form key behaviour on a user-owned repo is unverified until the first issue made from a form
- 2026-12-28T15:36Z done step 2: forms set type (Bug, Feature, Task, Task), type labels dropped from forms and index.ts; ci --quick exit 0
- 2026-12-28T15:36Z done step 3: CONTRIBUTING, maintainers, workflow describe issue types; check-docs 0 problems
- 2026-12-28T15:38Z done step 4: triage skill and trial edited (patch applied by the maintainer; sandbox blocks .claude/skills); check-docs ok
- 2026-12-28T15:38Z done step 5: chunk skill, stage 7 and nightly.yml set the issue type; ci --quick and check-workflows ok; trials to replay in stage 5: chore-lane-m02, light-tier, next, review-replay
- 2026-12-28T15:40Z done step 6: backfilled 51 open issues (all maintainer-authored, one type label each) by the spec 4.1 mapping: Feature 5 (enhancement), Task 46 (34 infrastructure, 10 research, 2 documentation), Bug 0; verify: open issues with null type = 0
- 2026-12-28T15:47Z done review review-code 0/2/4: round 1: forms/index.ts/nightly ok; should-fix: another-author chunk issue lacked --type (maintainers.md), area comment contradicted area:docs; nits: fixture type provenance, no contradiction fixture, 'every issue' wording, lessons-refresh --type
- 2026-12-28T15:47Z done review review-security 0/2/0: round 1: no security findings; should-fix: trial fixtures do not reach the type-contradiction path or the chunk/stage-7 --type creation
- 2026-12-28T15:47Z done review review-docs 0/2/3: round 1: should-fix: G6 *Closed:* still open; summary said decisions open; nits: log lacks command output, maintainers.md history, duplicated command
- 2026-12-28T15:47Z done review review-spec 0/1/1: round 1: R1-R7 met or backed by log (gh not runnable in reviewer sandbox); G6 open; no replay entries yet
- 2026-12-28T15:47Z done review review-conditional 0/0/0: n/a: none of interfaces/ABI, portability, concurrency, performance apply
- 2026-12-28T15:47Z decision triage round 1: fix all should-fix; .claude/skills edits are blocked in the sandbox so a patch goes to the maintainer; G26 proposed unfixed with a follow-up issue for the maintainer to agree; grill G5 reword is out of scope
- 2026-12-28T15:47Z done review trial-replay 0/1/0: milestone-pass.md at 62b2711: new G10 (--type for issues the pass opens); G4,G5 closed, others still open
- 2026-12-28T15:47Z done review trial-replay 0/1/0: review-replay.md at 62b2711: G1-G25 closed, new G26 (fixture lacks the next replay after one fix)
- 2026-12-28T15:47Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/chore-lane-m02.md at 62b2711: no new gap
- 2026-12-28T15:47Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/light-tier.md at 62b2711: no new gap
- 2026-12-28T15:47Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/next.md at 62b2711: no new gap
- 2026-12-28T15:47Z done review trial-replay 0/0/0: .claude/skills/grill/trials/draft-spec.md at 62b2711: no new gap
- 2026-12-28T15:47Z done review trial-replay 0/0/0: .claude/skills/lessons-refresh/trials/memory-pass.md at 62b2711: no new gap
- 2026-12-28T15:47Z done review trial-replay 0/0/0: .claude/skills/triage/trials/inbox.md at 62b2711: no new gap
- 2026-12-28T15:51Z done review review-code 0/2/2: round 2 at 6784093: 3 should-fix (inbox #9049 not in Inbox list/JSON; next.md C6 lacks facts and states its answer, #51 is a real number; area comment still contradicts area:docs), 1 nit (G10 wording); all fixed or patched
- 2026-12-28T15:51Z done review review-security 0/2/0: round 2 at 6784093: no security findings; fixture findings as review-code (C6 facts, expected command in Fixture, Five variants header, G26/G10 closure, roadmap line)
- 2026-12-28T15:51Z done review review-docs 0/1/1: round 2 at 6784093: #9049 fixture inconsistency; no stated purpose for #9049; fixed in patch 041-fixes
- 2026-12-28T15:51Z done review review-spec 0/0/0: round 2 at 6784093: R1-R7 met or backed by the log; G6 closed; lessons-refresh --type deviation recorded in plan; replays after fixes still owed (tooling-7)
- 2026-12-28T15:51Z done review trial-replay 0/0/0: round 2 at 6784093: chore-lane (G1-G23 closed), light-tier (G1-G20 closed), memory-pass (G1 closed, G2-G5 open) found no new gap; milestone-pass G10 closed
- 2026-12-28T15:51Z done review trial-replay 0/3/0: round 2 at 6784093: next G1-G12 closed, new G13-G15 (C6); review-replay G26 closed, new G27-G28; inbox G6, G8 closed, new G9 (area for CI, same as G1 #62); G10 was a fixture flaw (permissions check already built), fixture changed
- 2026-12-28T15:51Z decision Round 2 fixes: skills/trials via patch 041-fixes (C6 facts and chunk skill search/draft rule, #9049 swapped for an unbuilt CI chore, review-replay fixture adds trials output, G10/G26 closed 6784093), index.ts comment via builder. Fix commit touches .claude so needs fresh review-security and replays of next, inbox, review-replay
- 2026-12-28T15:53Z done review review-security 0/2/3: round 3 on 66a60ea: next search lane untested (C7), closed matches ignored (now --state open), body line and label unnamed, apostrophe in search terms; nit on G9 not taken (G9 stays: replay reports it open, follow-up #62)
- 2026-12-28T15:53Z done review trial-replay 0/0/0: round 3 at 66a60ea: next G1-G15 closed; review-replay G1-G28 closed; chore-lane G1-G23 closed; light-tier G1-G20 closed; inbox G6, G8 closed, G9 open (#62); no new gaps
- 2026-12-28T15:53Z decision Round 3 fix 041-fixes2: chunk SKILL.md search uses --state open, plain-word terms, names body line and ai-assisted label; next.md gains C7 (open match by the maintainer). Touches .claude: fresh review-security and replays again
- 2026-12-28T15:55Z done review review-security 0/1/1: round 4 on b750993: C6 fixture still answered the old --state all command; C7 answered one exact query; fixed in 041-fixes3 (closed matches by design: for the maintainer)
- 2026-12-28T15:55Z done review trial-replay 0/2/0: round 4 at b750993: chore-lane G1-G23, light-tier G1-G20 closed; review-replay G1-G26, G28 closed, G27 open (fixture lacks review-security for fourth variant); next G1-G15 closed, new G16 (fixture search terms), G17 (--type on named issues); fixes in 041-fixes3
- 2026-12-28T15:57Z done review review-security 0/1/1: round 5 on 23a51cd: a named issue with no type stayed untyped (--type on created issues only); C7 answered only terms containing serial; fixed in 041-fixes4
- 2026-12-28T15:57Z done review trial-replay 0/0/0: round 5 at 23a51cd: next G1-G17, review-replay G1-G28, chore-lane G1-G23, light-tier G1-G20 all closed; no new gaps
- 2026-12-28T16:00Z done review review-security 0/0/1: round 6 on 24b85bf: no findings; nit: G17 and G18 still open (set after the replay)
- 2026-12-28T16:00Z done review trial-replay 0/1/0: round 6 at 24b85bf: chore-lane, light-tier, review-replay all closed; next G1-G18 closed, new G19 (checks on a created issue run before it exists); fix in 041-fixes5
- 2026-12-28T16:01Z done review review-security 0/0/0: round 7 on 174b6fe: no findings
- 2026-12-28T16:01Z done review trial-replay 0/0/0: round 7 at 174b6fe: next G1-G19, review-replay G1-G28, chore-lane G1-G23, light-tier G1-G20 all closed; no new gaps
- 2026-12-28T16:03Z decision lesson?: fixture states facts not answers; command change updates trial Fixtures; keep-unless-Y needs a Y case: kept, edited tooling-7 (not a recurrence: new points)
- 2026-12-28T16:03Z decision trace: every should-fix from review-code/docs/spec/security and each trial-replay gap: none: recorded as G<k> in its trial, or fixed in the round's commit; wording gaps in text added by the prior round, covered by tooling-7 edit

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 7
docs = 2
spec = 2
conditional = 1
sources = 0
trial_replay = 15

[findings.code]
blocker = 0
should_fix = 4
nit = 6

[findings.security]
blocker = 0
should_fix = 8
nit = 6

[findings.docs]
blocker = 0
should_fix = 3
nit = 4

[findings.spec]
blocker = 0
should_fix = 1
nit = 1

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
should_fix = 8
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0

[tokens."builder"."claude-sonnet-5-5"]
input = 42
output = 4895
cache_read = 563594
cache_create = 121932

[tokens."main"."claude-sonnet-5-5"]
input = 448
output = 108664
cache_read = 20755199
cache_create = 620872

[tokens."review-code"."claude-opus-5-5"]
input = 70
output = 23416
cache_read = 1493743
cache_create = 133193

[tokens."review-docs"."claude-sonnet-5-5"]
input = 32
output = 6808
cache_read = 345010
cache_create = 73692

[tokens."review-security"."claude-opus-5-5"]
input = 94
output = 26896
cache_read = 1185973
cache_create = 230563

[tokens."review-spec"."claude-sonnet-5-5"]
input = 26
output = 8599
cache_read = 275413
cache_create = 70970

[tokens."spec-reader"."claude-opus-5-5"]
input = 16
output = 4921
cache_read = 165370
cache_create = 33761

[tokens."trial-replay"."claude-opus-5-5"]
input = 512
output = 239853
cache_read = 6791624
cache_create = 1549381

[tokens."web-fetch"."claude-haiku-5-5"]
input = 4
output = 1066
cache_read = 4722
cache_create = 10491
```
