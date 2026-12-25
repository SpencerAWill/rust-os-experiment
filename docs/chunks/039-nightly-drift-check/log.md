# <NNN> log: <title>

- **Status:** Historical: PR #235 (2026-12-25)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-24T23:19Z decision failure report: one tracking issue, issues:write on one job (WRITE_ALLOWLIST entry), closed on next green run (maintainer, brainstorm)
- 2026-12-24T23:19Z decision long checks: Kani (cargo kani -p kernel) only; mutation/fuzzing stay out (maintainer)
- 2026-12-24T23:19Z decision repeat-boot: 20x normal boot per arch via new xtask run --repeat N with per-arch counts in the run summary; other modes once (maintainer)
- 2026-12-24T23:19Z decision drift: cargo xtask ci + cargo deny fresh advisories + cargo check on latest stable, nightly; boot-repeat and Kani skipped when main HEAD equals the last green nightly's SHA (maintainer)
- 2026-12-24T23:19Z done lessons: .github/workflows/*, xtask/src/check_workflows.rs, xtask/src/image.rs, CONTRIBUTING.md, docs/maintainers.md, docs/chunks/** -> ci-1, ci-2, ci-3, xtask-14, xtask-15, specs-1, specs-8, specs-11, docs-9, docs-10
- 2026-12-24T23:20Z decision tier: full, condition 1-4 fail: edits CI workflows, xtask and CONTRIBUTING What CI enforces
- 2026-12-24T23:24Z decision grill: dispatch needs the file on main -> temporary push trigger on chunk branch + scratch/201-forced-failure, removed in last commit, test issue per ref (maintainer approved)
- 2026-12-24T23:24Z decision grill calls (main session): cron 03:17; gate skips only on schedule, no host test, persistent drift failure accepted; drift = ci.yml tool installs + xtask ci (deny already fetches advisories) + cargo check on stable (maintainer's earlier choice, spec had said clippy); issue per ref; fail-<i> = boot number, old fail logs removed; PR-tier budget 15 min
- 2026-12-24T23:25Z decision spec approved by the maintainer ("yes"); comprehension questions were asked, not answered
- 2026-12-24T23:26Z done plan written: 6 steps; lessons followed
- 2026-12-24T23:30Z done step 1: run --repeat N (prepare/boot_once split, repeat_boots, parse rules, docs); local run: repeat riscv64: 3/3 boots passed; 1107 tests pass
- 2026-12-24T23:30Z decision repeat_boots takes the log path and keeps <arch>-fail-<i>.log beside it; the summary is printed and also returned as the Err (main sees it last on both streams); crates/kernel-image/README.md not edited (lists cargo features, not xtask flags)
- 2026-12-24T23:30Z surprise builder wrote step 1 code before its tests (test-first not followed; red run not seen); tests checked by me and pass
- 2026-12-24T23:32Z done step 2: WRITE_ALLOWLIST entry for nightly.yml/report/issues; test red then green; 1108 tests pass, check-workflows ok
- 2026-12-24T23:33Z decision nightly.yml: drift uses fetch-depth 0; gate has no checkout and compares github.sha; report omits contents: read; kani job runs cargo kani -p kernel (untested locally)
- 2026-12-24T23:33Z done step 3: nightly.yml (gate, drift, boot-repeat, kani 0.68.0, report); check-workflows ok; ci.yml untouched; untested on a runner until step 4
- 2026-12-24T23:42Z done step 4a live run on a59593b (push, chunk branch) https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51687121567 : gate, drift, kani, report and all boot-repeat legs success (R3, R4 non-scheduled case: both long jobs ran); logs show repeat riscv64/aarch64/x86_64: 20/20 boots passed (R7; the GITHUB_STEP_SUMMARY page itself not read, the step that appends to it succeeded); artifacts boot-logs-<arch> created 2026-12-24T23:35Z expire 2027-01-07 = 14 days (R9); gate log: last green nightly on main: none; changed=true
- 2026-12-25T05:08Z done step 4b R8: scratch/201-forced-failure de1481b (banner broken) run https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51688224813 failed and opened issue #232 'Nightly run failing on scratch/201-forced-failure'; restore commit e23936d run https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51727923334 attempt 1 failed only on the aarch64 apt-get step (runner flake), report commented on #232 and left it open; attempt 2 (rerun-failed-jobs) green, report closed #232; no 'Nightly run failing' issue open; scratch branch deleted on origin
- 2026-12-25T05:08Z surprise an apt-get failure on one boot-repeat leg (attempt 1 of the restore run) is the kind of runner drift the nightly exists to report; the report job handled it as designed (comment, not close)
- 2026-12-25T05:08Z done step 5: CONTRIBUTING 'CI tiers' (tier table: every ci.yml job; grep loop over jobs: ids prints no missing id, was red before), docs/maintainers.md 'The nightly', CHANGELOG; check-docs 0 problems, typos ok
- 2026-12-25T05:08Z done step 6: temporary push trigger removed; grep -n push nightly.yml prints nothing (after staging); check-workflows ok
- 2026-12-25T05:12Z done simplify pass: boot_once mode chain is a match, --repeat error text uses MAX_REPEAT, module doc names --repeat
- 2026-12-25T05:19Z done review review-code 1/1/3: round 1 on 3c0e282: pipefail blocker, RUSTFLAGS should-fix, cron comment/tier rule/budget nits; fixed in 5f0a54e
- 2026-12-25T05:19Z done review review-security 1/1/0: round 1 on 3c0e282: pipefail blocker (same as code), issue lookup adopted outsider issues; fixed in 5f0a54e
- 2026-12-25T05:19Z done review review-docs 0/1/1: round 1 on 3c0e282: 15-minute budget wrong (book is 30), tier is not one workflow file; fixed in 5f0a54e
- 2026-12-25T05:19Z done review review-spec 0/2/0: round 1 on 3c0e282: budget claim wrong; plan Deviations omit the step 1 test-first miss. R7 summary page not viewed
- 2026-12-25T05:19Z done review trial-replay 0/2/0: memory-pass at 3c0e282: G1 closed, G2-G4 open, new G5 and G6 (skill not touched by this chunk)
- 2026-12-25T05:19Z done review trial-replay 0/0/0: chore-lane-m02 at 3c0e282: G1-G12,G14,G18,G19 closed; G13,G15,G16,G17,G20 open; no new gaps
- 2026-12-25T05:19Z done review trial-replay 0/0/0: next at 3c0e282: G1 closed, G2 and G3 open, no new gaps
- 2026-12-25T05:19Z done review trial-replay 0/0/0: milestone-pass at 3c0e282: G4,G5 closed; G1,G2,G3,G6,G7,G8 open; no new gaps
- 2026-12-25T05:19Z done review trial-replay 0/0/0: inbox at 3c0e282: G8 closed, G1-G7 open, no new gaps
- 2026-12-25T05:19Z decision triage round 1: blocker/should-fix fixed in 5f0a54e; rule 7 (tee needs shell: bash) kept with a spec amendment (maintainer); second live test of a boot-only failure approved (maintainer); budget text keeps 15 with book 30 noted, raise at go-ahead; replay gaps G5,G6 of memory-pass proposed unfixed (skill outside chunk)
- 2026-12-25T05:19Z surprise default run shell is bash -e without pipefail: cmd | tee || status=$? hid every boot failure; the forced-failure test also failed drift and masked it
- 2026-12-25T05:19Z lesson? a run: step that pipes a command whose status matters needs shell: bash (pipefail); a forced-failure test must break only the job under test
- 2026-12-25T05:24Z done review round 2 fixes: pipe_findings requires the step own shell: to be bash or contain pipefail, matches tee pipes on raw lines (|tee, |& tee, sudo tee, quoted #); defaults shell documented as not counting
- 2026-12-25T05:24Z decision defaults: run: shell is not interpreted by rule 7; documented in the module doc, CONTRIBUTING and a test
- 2026-12-25T05:24Z lesson? a line-based workflow check must not strip YAML comments inside run values (a quoted # hides the rest) and must test the shell value, not only that the key exists; tests include a wrong value (shell: sh)
- 2026-12-25T05:28Z done review round 3 fixes: drift installs stable before the check and prints its version; the summary step takes the last repeat line or says no count; rule 7 rejects +o pipefail and catches path tee, sudo options and a line-ending pipe
- 2026-12-25T05:28Z lesson? a CI step meant to run the latest toolchain installs or updates it itself and prints the version; a runner image stable can be a week old
- 2026-12-25T05:31Z done rule 7 false positives fixed: grouped -euo pipefail accepted, run: | block marker not a pipe, tee.sh and || not a pipe into tee
- 2026-12-25T05:31Z lesson? a line scanner must skip the YAML block marker on the key line, and match the whole basename (tee), not a prefix
- 2026-12-25T05:35Z done tee rule regressions fixed: the word after the pipe is cut at the first non-name character before the basename test (tee>log, tee", tee&& flagged again); shell_has_pipefail counts only options before {0} and rejects --foo and -no
- 2026-12-25T05:35Z lesson? a change that removes false positives from a pattern check keeps every earlier true-positive input as a test; match a word by cutting at shell metacharacters, not by trimming a few trailing ones
- 2026-12-25T05:39Z done step 7 (1): chunk branch run 51732555742 at d5fa156 (push trigger re-added) green: gate, drift (with the stable install step), boot-repeat x3 (with shell: bash and the repeat-line summary), kani, report; https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51732555742
- 2026-12-25T05:47Z done step 7 (2): scratch/201-forced-failure at 2e2d55a (x86_64 OVMF link removed, workflow only): run 51733486847: drift, gate, kani, boot-repeat riscv64 and aarch64 green; boot-repeat (x86_64) failed at the repeat step (shell: bash, the failure passes tee); report opened issue #233 by app/github-actions; https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51733486847
- 2026-12-25T05:57Z done step 7 (3): second failing push 12e0d24, run 51734423545 failed (boot-repeat x86_64); the same issue #233 got a comment, no duplicate (R15: the --app github-actions lookup finds the workflow own issue); https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51734423545
- 2026-12-25T06:07Z done step 7 (4): restore cdd3cb2, run 51735646685 green, issue #233 closed by the workflow (R15 and R8 end to end); https://github.com/SpencerAWill/rust-os-experiment/actions/runs/51735646685
- 2026-12-25T06:07Z done step 8: temporary push trigger removed again; grep -n push .github/workflows/nightly.yml prints nothing; check-workflows ok
- 2026-12-25T06:09Z done shell_has_pipefail: the no-n exclusion applies only to - groups; +no and +eno turn pipefail off
- 2026-12-25T06:09Z lesson? in shell-option parsing - and + groups have opposite meanings; an exclusion written for the on case must not apply to the off case
- 2026-12-25T06:12Z done shell_has_pipefail is a closed allowlist: plain bash, or bash with only --noprofile --norc -[eux]+ and -[eux]*o pipefail pairs ending in {0}; everything else is flagged (denylist forms kept slipping through: -n, -s, -D, +no, other programs)
- 2026-12-25T06:12Z lesson? parse CI-config option strings with an allowlist, not by hunting for bad forms; each new form slipped past the denylist in 039 (six review rounds on one rule)
- 2026-12-25T06:13Z decision round 8 review-security nits not fixed: bash -o pipefail --norc {0} and a U+00A0 inside shell: both make the step fail loudly (nothing hidden); rule 7 is a guard against accident, not a boundary
- 2026-12-25T06:13Z done review review-security 0/0/3: round 8 on the shell allowlist: no blocker or should-fix; three nits (long option after a short one, Unicode space, docs pointed to the module doc); first two accepted, docs fixed
- 2026-12-25T06:14Z decision rounds 2-7 of review-code and review-security were triaged and fixed in their commits (see the done lines) but their b/s/n counts were not logged as they came in and are not reconstructed; Metrics records rounds only where sure (code and the findings.* keys left absent, not guessed)
- 2026-12-25T06:14Z decision Metrics are lower bounds: round 1 of all four reviewers, round 8 of review-security, rounds 3 and 4 of review-code counted as rounds; later rounds findings (2-7) not added, see the earlier decision
- 2026-12-25T06:16Z decision lessons: added ci-4 (pipe needs shell bash, forced-failure test breaks one job; Enforced by rule 7), ci-5 (latest stable installs itself; check a new filter live), xtask-22 (allowlist for option strings, - and + groups), xtask-23 (line scanner rules); recurred: specs-6 (the 15-minute budget claim copied into spec 4.3 without checking ci.yml, found by review-docs and review-spec; already Not enforced, reason stands)
- 2026-12-25T06:16Z decision trace of blockers and should-fix: pipefail blocker -> ci-4; RUSTFLAGS and issue-lookup should-fix, drift stable -> ci-5/ci-3 area, none: followed review; budget claim -> recurred specs-6; step 1 test-first miss -> none: AGENTS.md Always already says test first and was not followed; rule 7 rounds -> xtask-22, xtask-23

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 3
security = 8
docs = 1
spec = 1
conditional = 0
sources = 0
trial_replay = 1

[findings.code]
blocker = 1
should_fix = 1
nit = 3

[findings.security]
blocker = 1
should_fix = 1
nit = 3

[findings.docs]
blocker = 0
should_fix = 1
nit = 1

[findings.spec]
blocker = 0
should_fix = 2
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
should_fix = 2
nit = 0

[lesson_covered]
count = 0
ids = ["specs-1"]

[simplify]
files = 1
lines = 29

[tokens."builder"."claude-sonnet-5-5"]
input = 206
output = 62197
cache_read = 3974961
cache_create = 554034

[tokens."main"."claude-sonnet-5-5"]
input = 452
output = 119854
cache_read = 22907116
cache_create = 678427

[tokens."review-code"."claude-opus-5-5"]
input = 132
output = 55915
cache_read = 3017548
cache_create = 240494

[tokens."review-docs"."claude-sonnet-5-5"]
input = 26
output = 7448
cache_read = 262957
cache_create = 76316

[tokens."review-security"."claude-opus-5-5"]
input = 148
output = 58178
cache_read = 1792615
cache_create = 284515

[tokens."review-spec"."claude-sonnet-5-5"]
input = 22
output = 9329
cache_read = 264979
cache_create = 95858

[tokens."spec-reader"."claude-opus-5-5"]
input = 28
output = 8566
cache_read = 423341
cache_create = 47307

[tokens."trial-replay"."claude-opus-5-5"]
input = 66
output = 23301
cache_read = 774626
cache_create = 196045
```
