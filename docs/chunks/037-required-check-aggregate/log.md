# 037 log: One required check that aggregates ci.yml

- **Status:** Historical: PR #223 (2026-12-24)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-24T19:33Z decision book job: no exception; the needs rule has no allowlist, so book becomes blocking at rollout (maintainer, option 1)
- 2026-12-24T19:33Z decision live checks: temporary failing and cancelled commits on this chunk's own PR, reverted; no extra PRs (maintainer)
- 2026-12-24T19:33Z decision rollout: pulumi preview and up by the maintainer after merge, from main; the 'exactly ci-pass and commits' item is checked post-merge (maintainer)
- 2026-12-24T19:33Z done lessons: xtask/src/check_workflows.rs .github/workflows/ci.yml infra/github/index.ts CONTRIBUTING.md docs/maintainers.md infra/github/README.md xtask/README.md docs/chunks/** -> xtask-1, xtask-2, xtask-6, specs-1, specs-3, specs-6, specs-11, docs-9
- 2026-12-24T19:33Z decision tier: full, condition 2 and 4 fail (non-Markdown files; edits What CI enforces in CONTRIBUTING.md)
- 2026-12-24T19:35Z decision grill, main session's calls: needs forms = flow one-line, block, scalar (multi-line flow reported unreadable); always() only as plain job-level key; fifth case: ci-pass must have no name:; cancel check is a whole-run cancel, end state logged; R5 grep strings named; twelve not thirteen names
- 2026-12-24T19:38Z decision R4 evidence: pre-merge index.ts plus maintainer's read-only pulumi preview from the branch; post-merge pulumi up and rulesets check noted by the maintainer in a comment on the merged PR; chunk done at merge, PR closes #202 (maintainer chose A)
- 2026-12-24T19:38Z decision comprehension (spec approval): maintainer approved without answering the three questions
- 2026-12-24T19:38Z decision spec 037 approved by the maintainer (2026-12-24)
- 2026-12-24T19:39Z done plan 037 written: 4 steps (ci-pass job, needs rule, Pulumi and docs, live checks on the chunk's own draft PR); lessons followed: xtask-1, xtask-2, xtask-6, specs-1, specs-3, specs-6, specs-11, docs-9
- 2026-12-24T19:40Z done step 1: ci-pass job added to ci.yml; check-workflows ok, grep prints 1, diff is the addition only
- 2026-12-24T19:41Z done step 3: requiredChecks = ci-pass, commits; four docs edited; R5 grep prints nothing; check-docs ok; tsc --noEmit passed (npx tried the network, node_modules present)
- 2026-12-24T19:43Z done 037 step 2: aggregate_findings in check_workflows.rs (rule 6, cases 1-5 + unreadable needs), called from run_in; README row updated; 40 check_workflows tests, 1045 xtask tests pass; clippy clean; whole-file contains(always()) mutation fails the 3 case-2 tests
- 2026-12-24T19:43Z surprise clippy too_many_lines (100) forced aggregate_findings into read_jobs/read_needs/needs_findings helpers
- 2026-12-24T19:43Z lesson? a test per mutation target: one test looping over three always() forms showed 1 failure under the mutation, so split into one test per form to make the mutation visible per case (xtask-6)
- 2026-12-24T19:52Z done R2 case (a): head fca88b3 (fmt step exit 1), run https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51655894664: fmt fail, ci-pass fail (red as required); baseline head 9bf6e55 run 51655266506 ci-pass pass, all checks green
- 2026-12-24T19:57Z done R2 case (b): head 6588858 (revert of the failing step), run https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51656449257 cancelled by gh api POST .../cancel while jobs ran; ci-pass job https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51656449257/job/159675099048 ended conclusion=failure (not cancelled, not success); gh run is refused in the sandbox, gh api worked
- 2026-12-24T20:02Z done R2 final: head cfbc857 run https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51657112646 ci-pass pass and every other check pass
- 2026-12-24T20:04Z done R4 pre-merge: maintainer's pulumi preview from the branch (infra/github): 1 to update, main-ruleset diff ~rules only, 14 unchanged; no pulumi up (post-merge, from main)
- 2026-12-24T20:10Z done review review-code 0/1/2: round 1: depth guards in aggregate_findings untested (mutations survive); misleading unreadable-needs message for dashes at key indent; final-head record stale
- 2026-12-24T20:10Z done review review-security 0/0/2: round 1: nits: ci-pass step not pinned (outside 4.2); same-named job in another workflow
- 2026-12-24T20:10Z done review review-docs 0/0/2: round 1: nits: spec 6 points at 8 for end state (log.md has it); plan restates spec
- 2026-12-24T20:10Z done review review-spec 0/2/2: round 1: R1-R3,R5,R6 met; R4 pre-merge met, post-merge is maintainer's; should-fix: green head stale after simplify; end state to state in PR
- 2026-12-24T20:10Z done review review-conditional 0/0/0: n/a: CI check and workflow aggregate; no interface, portability, concurrency or performance surface
- 2026-12-24T20:10Z done review trial-replay 0/1/0: chunk/trials/next.md at 0378d9d: G1 closed, G2 G3 open, no new gaps
- 2026-12-24T20:10Z decision review triage r1: fix code should-fix (two depth-guard fixtures) and message nit via builder; spec 6 clause fixed by main session; security nits and trial gaps (memory-pass G5, milestone-pass G9) go to follow-up issues, maintainer asked at merge go-ahead; stale green head handled by step 6 re-verify
- 2026-12-24T20:11Z done review trial-replay 0/0/0: chore-lane-m02.md at 0378d9d: G1-G12,G14,G18,G19 closed; G13,G15,G16,G17,G20 still open; no new gaps
- 2026-12-24T20:11Z done review trial-replay 0/0/0: triage/inbox.md at 0378d9d: G8 closed; G1-G7 still open; no new gaps
- 2026-12-24T20:11Z done review trial-replay 0/1/0: lessons-refresh/memory-pass.md at 0378d9d: G1 closed; G2-G4 still open; new gap G5 (process-rule memory has no list category)
- 2026-12-24T20:11Z done review trial-replay 0/1/0: lessons-refresh/milestone-pass.md at 0378d9d: G4,G5 closed; G1-G3,G6-G8 still open; new gap G9 (Recurred entries not checked against README recurrence definition)
- 2026-12-24T20:11Z decision CORRECTION: the trial-replay line above for chunk/trials/next.md (0/1/0) is wrong: next.md at 0378d9d had G1 closed, G2 G3 open and no new gaps (0/0/0). The one new gap each is in memory-pass (G5) and milestone-pass (G9), logged next. Read the trial-replay lines as: next 0/0/0 (that line mislabelled 0/1/0), chore-lane 0/0/0, inbox 0/0/0, memory-pass 0/1/0, milestone-pass 0/1/0
- 2026-12-24T20:15Z done review review-code 0/0/1: round 2 on d943f1a: both fixes confirmed by mutation; nit: lower bound of indent >= 4 untested (fixed in next commit)
- 2026-12-24T20:15Z done review review-security 0/0/2: round 2 on 0378d9d..62f05a6: nits: mixed or deeper needs item indents read as one list (fail closed at GitHub; fixed in next commit)
- 2026-12-24T20:15Z decision round 2: nits only; fixed via builder (pin needs block item indent, test the >= 4 lower bound); fresh review-security on that commit as the rule for xtask edits after reviews requires
- 2026-12-24T20:16Z done review review-security 0/0/0: round 3 on aef45d0: no findings
- 2026-12-24T20:16Z done full cargo xtask ci exit 0 on final code commit aef45d0 (after simplify, fix d943f1a and fix aef45d0); supersedes the 'green on cfbc857' record; the ci-pass run on the pushed final head is logged after the push
- 2026-12-24T20:17Z decision lesson? one test per mutation target: edited xtask-6 (new clause on one test per input and mutating depth/indent bounds, Why entry, From and Recurred 037); also recurred: xtask-6 (code should-fix: depth guards untested); commented on follow-up #54
- 2026-12-24T20:17Z decision lesson? builder note on extra findings at indent 2: dropped, too specific to one test
- 2026-12-24T20:17Z decision lesson? security note on pinning ci-pass's failing step: dropped, no mistake made; the nit is a follow-up issue
- 2026-12-24T20:17Z decision finding review-code should-fix depth guards untested: recurred: xtask-6
- 2026-12-24T20:17Z decision finding review-spec should-fix green head stale after simplify: none: stage 5 step 6 re-verify exists and was followed (full ci exit 0 on aef45d0)
- 2026-12-24T20:17Z decision finding review-spec should-fix end state in PR text: none: stated in the pull request, no file should have prevented it
- 2026-12-24T20:17Z decision finding trial-replay new gaps memory-pass G5 and milestone-pass G9: none: gaps in skills this chunk does not change; appended as open to their trials with Inbox follow-up issues in stage 7
- 2026-12-24T20:20Z decision comprehension (merge): maintainer gave the go-ahead without answering the three questions; go-ahead taken as agreement to leave the review-security nits (#224) and trial gaps G5, G9 (#225, #226) open; the two gap bullets could not be appended to the trial files (write-protected under .claude/skills) and are left to the maintainer

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 3
docs = 1
spec = 1
conditional = 0
sources = 0
trial_replay = 1

[findings.code]
blocker = 0
should_fix = 1
nit = 3

[findings.security]
blocker = 0
should_fix = 0
nit = 4

[findings.docs]
blocker = 0
should_fix = 0
nit = 2

[findings.spec]
blocker = 0
should_fix = 2
nit = 2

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
should_fix = 2
nit = 0

[lesson_covered]
count = 3
ids = ["specs-11", "xtask-6", "specs-6"]

[simplify]
files = 1
lines = 39

[tokens."builder"."claude-sonnet-5-5"]
input = 88
output = 24522
cache_read = 1746356
cache_create = 209672

[tokens."main"."claude-sonnet-5-5"]
input = 356
output = 64894
cache_read = 14972658
cache_create = 269341

[tokens."review-code"."claude-opus-5-5"]
input = 62
output = 22517
cache_read = 1123865
cache_create = 98345

[tokens."review-docs"."claude-sonnet-5-5"]
input = 14
output = 3150
cache_read = 137516
cache_create = 37967

[tokens."review-security"."claude-opus-5-5"]
input = 52
output = 17108
cache_read = 516161
cache_create = 89210

[tokens."review-spec"."claude-sonnet-5-5"]
input = 10
output = 3122
cache_read = 100945
cache_create = 32860

[tokens."spec-reader"."claude-opus-5-5"]
input = 12
output = 7292
cache_read = 116333
cache_create = 36025

[tokens."trial-replay"."claude-opus-5-5"]
input = 54
output = 20263
cache_read = 500859
cache_create = 161690
```
