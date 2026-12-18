# <NNN> log: <title>

- **Status:** Living (2026-12-18)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->
- 2026-12-18T20:44Z decision scope (maintainer): all four items in one L chunk; item 1 as a documented single gh call, no settings change, no xtask wrapper. Background 'gh pr checks 160 --required --watch' ran sandbox-excluded, exit 0, 26 lines; --watch with --json is rejected by gh
- 2026-12-18T20:44Z done lessons: xtask/src/*, xtask/README.md, .claude/skills/chunk/*, docs/workflow.md, docs/chunks/** -> docs-2 docs-9 specs-3 specs-6 specs-10 tooling-8 tooling-16 tooling-17 tooling-20 tooling-22 tooling-23 xtask-1 xtask-6 xtask-10 xtask-11 xtask-16 xtask-17 xtask-18
- 2026-12-18T20:44Z decision tier: full, condition 2 fails (xtask code and .claude/skills files)
- 2026-12-18T20:46Z decision grill: maintainer chose a builder-written skill-edits.patch applied by the maintainer, one L chunk; cold read fixed G15 (already closed), seven agents, status gaps, pr-body fields
- 2026-12-18T20:51Z decision spec approved by the maintainer (2026-12-18)
- 2026-12-18T20:52Z decision plan committed: 8 steps, skill edits delivered as skill-edits.patch applied by the maintainer (step 7)
- 2026-12-18T20:57Z done step 1: log review (R1) in xtask/src/log.rs, 8 tests in review_tests; README log row updated; tests failed first on missing Review/REVIEW_AGENTS (compile error)
- 2026-12-18T20:57Z surprise cargo xtask test does not accept '-- log'; ran cargo test -p xtask --bin xtask log instead; empty review text needed an explicit check since the prefix made it non-empty
- 2026-12-18T21:01Z done step 2: chunk status (xtask/src/chunk_status.rs, 23 tests); tests failed first with E0425 cannot find type Facts / fn escape; log.rs visibility: REVIEW_AGENTS, reject_symlink, read_locked, repo_top now pub(crate)
- 2026-12-18T21:01Z surprise chunk status origin: git ls-remote fails in the sandbox (Proxy CONNECT aborted), so origin prints 'unknown (...)' there, not 'not pushed'
- 2026-12-18T21:06Z done step 3 close-out built: xtask/src/close_out.rs (+ pub(crate) on chunk_status escape/status_line/git/issue_and_tier and log::edit_locked); 21 close_out tests, 723 xtask tests pass, 5 mutations caught; ran on a scratch repo copy of HEAD (027 closed): idempotent for --pr 160, --pr 999 rewrites 3 lines
- 2026-12-18T21:08Z done step 4 pr-body: xtask/src/pr_body.rs, main.rs, README row; chunk_status review_lines/header_line made pub(crate); 8 tests, 6 mutations caught (one added a test case)
- 2026-12-18T21:08Z surprise step 4: tests and code were written together, so no failing run was observed before the code; mutation checks stand in
- 2026-12-18T21:09Z done step 5: docs/workflow.md (log review, quiet CI wait), log template, CHANGELOG 028; check-docs and typos pass
- 2026-12-18T21:10Z done step 6: skill-edits.patch built in a scratch repo (SKILL.md resume 1/3/4, stage 5 step 7, stage 7 steps 2/3/5, light-tier Scenario C and G16, settings allow rules); git apply --check ok; applied to a git-archive copy: check-docs 0 problems, check-settings ok; remaining --tag done hits read lessons: lines (grill, 3-plan) or are G15 history
- 2026-12-18T21:10Z decision G16 is recorded open in the patch (Closed needs a commit that does not exist yet); after step 7's commit the maintainer sets its Closed value to that hash (trial files are under .claude/skills)
- 2026-12-18T21:11Z done step 7: maintainer applied skill-edits.patch; applied diff equals the patch (5 files); check-settings ok, check-docs 0 problems
- 2026-12-18T21:11Z done R9 on 3f2b090: 'chunk status --chunk 027' ran in place: spec Implemented, plan 8 of 8, log Historical, stage 7 (reviews: 0 because 027 predates the review line; branch, commits and origin describe THIS branch, origin unknown in the sandbox). Output attached (see attachments/r9-status.txt)
- 2026-12-18T21:11Z done R9 on 3f2b090: 'pr-body 027' ran in place: Chunk, Kind, Spec, Plan lines, empty Reviews (no review lines) and empty Lessons (027's commits are merged, so main..HEAD holds none of its trailers). Output attached (see attachments/r9-prbody.txt)
- 2026-12-18T21:11Z done R9 on 3f2b090: 'log review review-code 0/2/3' and 'close-out 027' on a scratch git copy of 027's folder: one done line appended; close-out --pr 160 unchanged x3, --pr 999 rewrote exactly one status line per file, no todo lines, exit 0. Output attached (see attachments/r9-scratch.txt)
- 2026-12-18T21:16Z done simplify pass over xtask/src: shared read_optional, is_chunk_number, is_counts, replace_status_line; status_line reuses header_line; close_out_in no longer indexes a Vec
- 2026-12-18T21:16Z decision simplify: duplicated test helpers (Scratch, git, write, commit) across chunk_status, close_out and log left, to avoid moving tests in a cleanup pass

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
