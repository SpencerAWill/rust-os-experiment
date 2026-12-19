# <NNN> log: <title>

- **Status:** Historical: PR #172 (2026-12-19)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-19T00:23Z done lessons: xtask/**, .github/workflows/**, CONTRIBUTING.md, infra/github/**, docs/chunks/** -> ci-2, docs-9, xtask-1, xtask-2, xtask-6, specs-1, specs-3, specs-11, tooling-8
- 2026-12-19T00:23Z decision tier: full, touches xtask code, a workflow and 'What CI enforces' (conditions 2 and 4 fail)
- 2026-12-19T00:25Z decision dependabot: set commit-message prefix chore(deps) in dependabot.yml; a --number-optional flag lets a title/subject lack (#N), used only when the PR author is dependabot[bot] (maintainer choice)
- 2026-12-19T00:25Z decision workflow: new .github/workflows/commits.yml, job 'commits', pull_request types opened/edited/synchronize/reopened, title via env var; added to requiredChecks (maintainer choice)
- 2026-12-19T01:12Z decision grill 1 (main session's calls): R1 parser returns data (parse_subject/parse_title); Revert titles allowed for titles only; fixup!/squash! rejected; commit subjects stay checked (title-only noted as non-goal); commits.yml gets concurrency group, job timeout 10, rustup-show step timeout 5 (ci-2); no merge_group; CHANGELOG entry and requiredChecks comment updated; open-PR cleanup before pulumi up goes in the PR Follow-ups. Maintainer approved suggestions 1-6.
- 2026-12-19T05:24Z decision grill 2: R6 live run happens in stage 7 after the PR opens (maintainer choice); review-spec treats the row as pending
- 2026-12-19T05:24Z decision spec approved by the maintainer; Accepted (2026-12-19)
- 2026-12-19T15:32Z done lessons added at plan: xtask-10, xtask-11, xtask-20 (paths: xtask/src/check_commits.rs, xtask/src/main.rs, xtask/README.md, infra/github/README.md, CHANGELOG.md, .github/dependabot.yml)
- 2026-12-19T15:32Z decision plan written: 5 steps (parser, command+wiring, workflow+dependabot+required check, docs, live run in stage 7); self-check: R1-R7 each have a step
- 2026-12-19T15:33Z decision resume: stage 4 step 1; dispatching builder via agent type builder
- 2026-12-19T15:35Z done step 1: xtask/src/check_commits.rs parse_subject/parse_title with table tests (red with todo!(), then green); xtask test 763 passed, clippy clean
- 2026-12-19T15:35Z decision check_commits items are pub(crate) (unreachable_pub is denied); mod has #[allow(dead_code, reason)] in main.rs until step 2 uses it - remove it then
- 2026-12-19T15:35Z surprise with --number-optional, 'feat: a (#x)' is still NonDigitNumber, but 'feat: a (#x) b' is accepted (a description with its own parens)
- 2026-12-19T15:35Z decision step 1 checked: tests 763 pass, clippy clean; with --number-optional 'feat: a (#x) b' is accepted (the (#x) is description), 'feat: a (#x)' rejected NonDigitNumber; kept, review-spec to glance
- 2026-12-19T15:38Z done step 2: check-commits run(args)/check, Args, Command::CheckCommits, ci_steps entry after CheckUnsafe, dead_code allow removed; 22 check_commits+main tests, cargo xtask test 780 pass, clippy clean
- 2026-12-19T15:38Z surprise real-history run (origin/main=151ce32, local main identical; range root bfb5f5c..origin/main) exits 1 naming d814fe0 "Merge pull request #1 from SpencerAWill/m0.0-foundations": it has ONE parent (bfb5f5c), so --no-merges does not skip it; the plan's expectation of an empty output was wrong. It is a real non-conforming subject, out of scope for any PR range (default range origin/main..HEAD passes, exit 0). The root 'Initial commit' is excluded by the range.
- 2026-12-19T15:38Z lesson? A 'Merge pull request' subject on main can be a single-parent commit (d814fe0), so --no-merges does not skip it; a plan's verify over real history must be run, not predicted
- 2026-12-19T15:38Z decision step 2 checked: 780 tests pass, clippy clean; check-commits on d814fe0..origin/main (151ce32) exits 0; deviation recorded in plan
- 2026-12-19T15:39Z done step 3: commits.yml, dependabot prefix, requiredChecks; check-workflows failed first for no permissions/unpinned/persist-credentials, then ok; check-settings ok; tsc unverified (npm registry blocked in sandbox, no local tsc bin)
- 2026-12-19T15:39Z decision correction: tsc IS verified for step 3 (infra/github/node_modules/.bin/tsc --noEmit, rc 0); the earlier 'unverified' line was wrong
- 2026-12-19T15:39Z done step 4: docs (CONTRIBUTING, xtask and infra READMEs, CHANGELOG); check-docs 0 problems, typos clean
- 2026-12-19T15:57Z done stage 5 simplify: one cleanup in parse_check_commits (main.rs)
- 2026-12-19T15:58Z done review review-docs 0/3/1: round 1: maintainers.md:7 required-check wording, CONTRIBUTING.md:79 dependabot link target, xtask/README.md:13 check_commits misplaced in ported list; nit infra README history note
- 2026-12-19T15:59Z done review review-security 0/0/1: round 1: workflow env-only handling, argument/log/NUL injection checked, no blockers; nit: commits.yml comment cites tooling-8 wrongly
- 2026-12-19T15:59Z lesson? workflow values from github.event (title, login, branch) must go in env:, never a ${{ }} expression in run:; check-workflows could enforce it (review-security)
- 2026-12-19T15:59Z done review review-spec 0/3/2: round 1: R1-R7 met, R6 live pending by design; should-fix: check_docs::repository_root unscrubbed (xtask-1/11); NumberTooLarge and --range hardening not in spec/plan deviations; R5 wording 'ci output naming check-commits' not literally true
- 2026-12-19T15:59Z lesson? check_docs::repository_root and metrics::repository_root look alike but only metrics scrubs git env; a plan naming one invites the other (review-spec)
- 2026-12-19T16:00Z done review review-code 0/1/3: round 1: should-fix %s is first paragraph not first line (spec 4.1); nits: no test for origin/main preference, README ported-list wording, unescaped git stderr
- 2026-12-19T16:00Z lesson? git log --format=%s is the first paragraph with newlines folded to spaces, not the first line; checks defined on the first line read %B and split at the first newline (review-code)
- 2026-12-19T16:00Z decision triage round 1: fix all. builder: %B first line, metrics::repository_root, origin/main preference test, escape git stderr. main session: docs fixes (maintainers.md, CONTRIBUTING link, xtask README, infra README note, commits.yml comment), plan Deviations for NumberTooLarge/--range refusal/R5 wording
- 2026-12-19T16:01Z done review review-docs 0/0/0: round 2: all four findings fixed, check-docs 0 problems
- 2026-12-19T16:01Z done review review-spec 0/0/0: round 2: root lookup scrubbed, deviations recorded, first-line parse holds; R6 live pending by design
- 2026-12-19T16:02Z done review review-security 0/0/0: round 2: %B record parsing cannot be forged (NUL cut by git, tab after hex hash), stderr escaped, root scrubbed
- 2026-12-19T16:02Z done review review-code 0/0/1: round 2: should-fix fixed; nit: round-trip test every_accepted_subject_survives_git_commit_and_log reads %s, not the reader check uses (xtask-20)
- 2026-12-19T16:02Z decision triage round 2: fix the round-trip test nit via builder; then fresh review-security on the xtask/ fix commit, then full ci
- 2026-12-19T16:03Z done review review-security 0/0/0: round 3: test-only commit 2211e95, no findings
- 2026-12-19T16:05Z decision lesson? real-history verify (d814fe0): dropped, already covered by AGENTS.md 'Verify before claiming'; not a repeatable rule beyond that
- 2026-12-19T16:05Z decision lesson? workflow env-only: added ci-3 (check-workflows enforcement would be a new CI policy the spec did not name; left to the maintainer, noted in PR follow-ups)
- 2026-12-19T16:05Z decision lesson? repository_root twin: recurred: xtask-11 (wording sharpened to name the scrubbing helper)
- 2026-12-19T16:05Z decision lesson? %s vs first line: added xtask-21
- 2026-12-19T16:05Z decision trace: review-code should-fix %s first line -> xtask-21 added
- 2026-12-19T16:05Z decision trace: review-spec should-fix root lookup unscrubbed -> recurred: xtask-11
- 2026-12-19T16:05Z decision trace: review-spec should-fix NumberTooLarge/--range not in Deviations -> none: specs-7 exists and review-spec (its Enforced by) caught it
- 2026-12-19T16:05Z decision trace: review-spec should-fix R5 wording 'ci output names check-commits' -> none: step prints nothing on success; spec verify wording was inexact, recorded in plan Deviations
- 2026-12-19T16:05Z decision trace: review-docs should-fix x3 (maintainers.md required-check wording, CONTRIBUTING link target, xtask README ported list) -> none: one-off prose slips caught by review-docs, no recurring pattern yet
- 2026-12-19T16:08Z decision R6 live run on PR #172, head 144421f: commits run 50508810693 passed on the conforming title; after retitling to 'update the thing' run 50508910927 FAILED; after restoring the title run 50509013037 passed (job logs not readable in the sandbox, so the failure reason is inferred from the title edit being the only change)

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 3
docs = 2
spec = 2
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 1
nit = 4

[findings.security]
blocker = 0
should_fix = 0
nit = 1

[findings.docs]
blocker = 0
should_fix = 3
nit = 1

[findings.spec]
blocker = 0
should_fix = 3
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
should_fix = 0
nit = 0

[lesson_covered]
count = 3
ids = ["xtask-1", "xtask-6", "xtask-20"]

[simplify]
files = 1
lines = 20

[tokens."builder"."claude-sonnet-5-5"]
input = 124
output = 42025
cache_read = 2860929
cache_create = 255595

[tokens."main"."claude-sonnet-5-5"]
input = 278
output = 67483
cache_read = 11974148
cache_create = 475501

[tokens."review-code"."claude-opus-5-5"]
input = 44
output = 20896
cache_read = 773147
cache_create = 106100

[tokens."review-docs"."claude-sonnet-5-5"]
input = 20
output = 4392
cache_read = 210726
cache_create = 64738

[tokens."review-security"."claude-opus-5-5"]
input = 38
output = 12590
cache_read = 392883
cache_create = 92545

[tokens."review-spec"."claude-sonnet-5-5"]
input = 24
output = 7658
cache_read = 315990
cache_create = 74935

[tokens."spec-reader"."claude-opus-5-5"]
input = 20
output = 10946
cache_read = 240198
cache_create = 40766
```
