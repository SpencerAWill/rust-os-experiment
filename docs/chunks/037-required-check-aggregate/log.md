# 037 log: One required check that aggregates ci.yml

- **Status:** Living (2026-12-24)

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
