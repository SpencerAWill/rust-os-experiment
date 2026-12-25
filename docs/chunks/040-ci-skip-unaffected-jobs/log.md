# 040 log: ci: skip jobs a change cannot affect

- **Status:** Historical: PR #238 (2026-12-25)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-25T17:25Z done lessons: .github/workflows/ci.yml, xtask/src/**, docs/workflow.md, CONTRIBUTING.md, docs/chunks/** -> ci-3, xtask-1, xtask-6, xtask-11, xtask-17, docs-9, specs-1, specs-6, specs-11
- 2026-12-25T17:25Z decision tier: full, condition 2 fails (ci.yml and xtask/*.rs are not Markdown under docs/)
- 2026-12-25T17:25Z surprise the test job reads real Markdown: log.rs show_reads_every_real_log (all docs/chunks/*/log.md), log.rs template() (_template/log.md), check_docs/summary.rs include_str of _template/summary.md. All are in the light-chunk file set, so gating test on it can hide a failure until main. doc, clippy, boot, book read no docs/ Markdown (checked: grep of include_str!, CARGO_MANIFEST_DIR, repository_root in xtask and crates)
- 2026-12-25T17:26Z decision maintainer: gate test and move its three real-Markdown reads out (to check-docs rules and fixtures), not keep test always on
- 2026-12-25T17:31Z decision grill round 1 (cold read): R9 template rule now runs the six operations the 15 template() tests use (set/add_metric per integer key, add_lesson_id, set_status, replace_tokens, parse_log), since set_metric rejects ids=[] and set_status checks new text; fixtures are not compared with templates; R4 is three const lists tested entry by entry; §3 added. Main session calls: no check-workflows rule for gating, book gated, fmt not
- 2026-12-25T17:48Z decision grill round 2 (maintainer): live evidence of the skipped run comes from the first docs-only PR after the merge, via a follow-up chore (no scratch branch, no throwaway PR); no nightly guard for R8, verified once here and by a lesson
- 2026-12-25T17:50Z decision spec approved by the maintainer ("approve"); the three comprehension questions were not answered in the reply, so no comprehension exchange is recorded
- 2026-12-25T17:50Z decision plan: 7 steps (rule, command, fixtures, check-docs rules, ci.yml, docs, tree-without-docs run); steps 5 to 7 are main session, 1 to 4 builder
- 2026-12-25T17:57Z done step 1: is_docs_only and R4 const-list tests in xtask/src/changed.rs; 18 tests pass, ci --quick passes
- 2026-12-25T17:57Z lesson? cfg_attr(not(test), expect(dead_code)) for code used only by tests until a later step; a plain expect is unfulfilled under cfg(test). Step 2 must delete the four attributes
- 2026-12-25T18:03Z done step 2: cargo xtask changed (R2, R3); default_base shared from check_commits; 45 changed tests pass, ci --quick passes
- 2026-12-25T18:03Z surprise changed::tests::the_base_is_the_merge_base_not_the_tip_of_main failed once in ci --quick (full run), then passed 40 isolated runs, 15 under CPU load and 2 full workspace runs; cause not found, watch for a flake
- 2026-12-25T18:03Z lesson? macOS cannot create non-UTF-8 file names (APFS): test UTF-8 handling of git -z output on bytes, not on real files
- 2026-12-25T18:03Z decision step 2 deviation: builder wrote tests with the code, not first; checked by mutating ... to .. (merge-base test failed); check_commits.rs touched to share default_base
- 2026-12-25T18:06Z done step 3: log and summary template fixtures in xtask/fixtures; three real-Markdown reads removed (log.rs show_reads_every_real_log and template(), summary.rs include_str); README Contents line added; ci --quick and check-docs pass
- 2026-12-25T18:08Z done step 4: check_docs/templates.rs: log show per real log, six template-log operations, summary template shape; tests take text, LF and CRLF
- 2026-12-25T18:08Z decision step 4: 'no tokens block' test = no toml block under Metrics (replace_tokens adds a table when none exists, so only a missing block fails it); keys come from toml integers of the template's own block; missing template files are skipped, not reported
- 2026-12-25T18:08Z lesson? a template-check rule enumerating keys from the template cannot see a deleted key; parse_log's None fields catch that, so keep both
- 2026-12-25T18:10Z done step 5: ci.yml changes job (fetch-depth 0, BASE via env), six jobs gated on needs.changes.outputs.docs_only, changes in ci-pass needs; check-workflows failed on the missing needs first, then passes; ci --quick passes
- 2026-12-25T18:10Z done step 6: docs: workflow.md condition 2 points at changed.rs, CONTRIBUTING CI tiers and check-docs line, xtask README changed row and check-docs row; check-docs 0 problems, typos clean
- 2026-12-25T18:12Z done step 7: copy of the tree without the 284 docs-only files (277 kept): cargo xtask test 1171 passed 6 skipped; cargo xtask test --release --include-ignored 1177 passed 0 skipped (R8 holds). Memory watchdog could not run (ps blocked in the sandbox); bounded by a 40 minute kill instead; step 4 mutation checks are in the step 4 entries
- 2026-12-25T18:12Z surprise ps is denied in the sandbox, so an RSS watchdog for long jobs cannot run there; use a time bound or a capped container
- 2026-12-25T18:34Z done simplify pass over main...HEAD, all 9 changed files read in full by the builder; no cleanup warranted, no commit
- 2026-12-25T18:34Z decision simplify: left the duplicated test git helper (changed.rs, check_commits.rs) and --base parsing in parse_changed; sharing needs new structure for small gain
- 2026-12-25T18:38Z decision review round 1 triage: fix all should-fix (docs set listed again in workflow.md and xtask/README.md; changes missing from CONTRIBUTING table; classifier built from the PR merge commit -> ci.yml guard for xtask/.github) and nits; G18 of light-tier trial fixed by the workflow.md wording (one base, main...HEAD); spec-review claims: step 4 mutation checks are not in the log entries (unit tests with mutated text cover them, xtask-6), no whole-tree CRLF run (string-level only), flake in the_base_is_the_merge_base test unresolved (say so in the PR)
- 2026-12-25T18:39Z done review fixes: ci.yml forces docs_only=false when xtask/.github changed; PR-only setup steps; test stem mutation and no --allow-empty
- 2026-12-25T18:47Z decision review round 2 triage: spec §4.3/§6 do not describe the xtask/.github guard or PR-only setup steps; amendment needs maintainer approval, asked
- 2026-12-25T18:47Z done review review-code 0/1/4: round 1: docs-only set listed again against R4 (should-fix, fixed), test nits, push-case steps, CONTRIBUTING table; round 2: 0/0/3 nits, fixed
- 2026-12-25T18:47Z done review review-security 0/1/0: round 1: classifier runs from the PR merge commit (fixed with an xtask/.github guard in ci.yml); round 2: guard confirmed, spec 4.3 stale (amendment pending maintainer)
- 2026-12-25T18:47Z done review review-docs 0/3/3: round 1: set listed in workflow.md and xtask/README.md, changes missing in CONTRIBUTING, 3 nits; round 2: 0/1/4 spec 4.3 stale (amendment pending), nits fixed
- 2026-12-25T18:47Z done review review-spec 0/0/0: all R1-R10 met; evidence gaps noted in the triage entry
- 2026-12-25T18:47Z done review trial-replay 0/0/0: chore-lane-m02 at fc2ed13: no reopened or new gaps (recorded open gaps unchanged)
- 2026-12-25T18:47Z done review trial-replay 0/0/0: next at fc2ed13: no reopened or new gaps (recorded open gaps unchanged)
- 2026-12-25T18:47Z done review trial-replay 0/0/0: draft-spec at fc2ed13: no reopened or new gaps (recorded open gaps unchanged)
- 2026-12-25T18:47Z done review trial-replay 0/0/0: inbox at fc2ed13: no reopened or new gaps (recorded open gaps unchanged)
- 2026-12-25T18:47Z done review trial-replay 0/2/0: light-tier at dc1a122 and fc2ed13: new gaps G18 and G19, both fixed (d1f10fe, c2d4857); 17 recorded gaps stay closed
- 2026-12-25T18:50Z decision spec amended with maintainer approval (2026-12-25): 4.3 and 6 now describe the xtask/.github guard and the pull_request-only checkout, toolchain and cache steps
- 2026-12-25T18:50Z done review review-spec 0/2/1: amendment 7fff193 checked against ci.yml: matches; R5 and verification-table row lacked the guard, plan deviation stale; fixed, nit in 6 performance fixed
- 2026-12-25T18:52Z decision lessons: added xtask-24, xtask-25, xtask-26, ci-6; edited xtask-6 (helper changes the matched part); recurrences added: docs-1 (R4 set restated; #23 commented), docs-5 (changes missing from CONTRIBUTING table), specs-7 (spec stale after ci.yml fix). dropped: ps denied in sandbox (machine fact, not a repo rule). guard gap (nothing keeps gated jobs off docs-only files) goes to a follow-up issue in stage 7
- 2026-12-25T18:52Z decision finding trace: classifier guard -> ci-6 (new); R4 duplication (3 reviewers) -> recurred docs-1; CONTRIBUTING row -> recurred docs-5; spec 4.3 stale -> recurred specs-7; test-helper nit -> xtask-6 edited; none: review-spec evidence gaps (instruction existed and was followed)
- 2026-12-25T18:53Z decision follow-ups opened: #236 (live evidence of the skip after merge), #237 (guard so gated jobs read no docs-only file)
- 2026-12-25T19:29Z decision comprehension (merge): the three questions were asked; the maintainer gave the merge go-ahead ("Merge once ci succeeds") without answering them. Trial edit to light-tier.md kept by implication; spec amendment approved earlier.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 2
docs = 2
spec = 2
conditional = 0
sources = 0
trial_replay = 2

[findings.code]
blocker = 0
should_fix = 1
nit = 7

[findings.security]
blocker = 0
should_fix = 2
nit = 0

[findings.docs]
blocker = 0
should_fix = 3
nit = 7

[findings.spec]
blocker = 0
should_fix = 2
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
should_fix = 2
nit = 0

[lesson_covered]
count = 3
ids = ["docs-1", "docs-5", "specs-7"]

[simplify]
files = 0
lines = 0

[tokens."builder"."claude-sonnet-5-5"]
input = 136
output = 41288
cache_read = 2996317
cache_create = 447262

[tokens."main"."claude-sonnet-5-5"]
input = 420
output = 118831
cache_read = 19895299
cache_create = 520210

[tokens."review-code"."claude-opus-5-5"]
input = 84
output = 28676
cache_read = 1972275
cache_create = 150658

[tokens."review-docs"."claude-sonnet-5-5"]
input = 24
output = 7576
cache_read = 282483
cache_create = 78917

[tokens."review-security"."claude-opus-5-5"]
input = 40
output = 13640
cache_read = 541107
cache_create = 88192

[tokens."review-spec"."claude-sonnet-5-5"]
input = 26
output = 9465
cache_read = 336055
cache_create = 85500

[tokens."spec-reader"."claude-opus-5-5"]
input = 30
output = 9467
cache_read = 470921
cache_create = 52109

[tokens."trial-replay"."claude-opus-5-5"]
input = 124
output = 53633
cache_read = 1395230
cache_create = 413527
```
