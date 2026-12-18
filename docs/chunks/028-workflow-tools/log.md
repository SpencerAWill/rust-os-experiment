# <NNN> log: <title>

- **Status:** Historical: PR #168 (2026-12-18)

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
- 2026-12-18T21:22Z done review review-code 0/6/5: round 1 at 3a81392: close-out writes before failing, resume step 1 has no fallback, pr-body lacks R8 tests, log review blank text, trailer grammar narrower than the skill wording, G16 open
- 2026-12-18T21:22Z done review review-security 0/1/3: round 1 at 3a81392: escape() misses U+FFF9..FFFB and tag characters; pr-body note denylist, folder name not defanged, close-out lenient Recorded reader
- 2026-12-18T21:22Z done review review-docs 0/1/3: round 1 at 3a81392: workflow.md Resuming bullet still the old procedure; spec 4.2 lacks gh key and origin unknown
- 2026-12-18T21:22Z done review review-spec 0/4/3: round 1 at 3a81392: R7 and R10 open at review time, R9 runs predate the simplify commit, pr-body at-sign and hash rewrite not in Deviations
- 2026-12-18T21:22Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/next.md at 3a81392: G1 closed, G2 and G3 still open, no new gaps
- 2026-12-18T21:22Z done review trial-replay 0/0/0: .claude/skills/grill/trials/draft-spec.md at 3a81392: G1 to G3 still open, no new gaps
- 2026-12-18T21:22Z done review trial-replay 0/0/0: .claude/skills/chunk/trials/review-replay.md at 3a81392: G1 to G13 and G15 closed, G14 still open, no new gaps
- 2026-12-18T21:22Z done review trial-replay 0/1/0: .claude/skills/triage/trials/inbox.md at 3a81392: G1 to G6 still open; new gap G7 (ask partly met by merged work no issue records)
- 2026-12-18T21:22Z done review trial-replay 0/1/0: .claude/skills/chunk/trials/light-tier.md at 3a81392: G1 to G16 closed; new gap G17 (Scenario C fixture silent on gh pr list)
- 2026-12-18T21:22Z decision review round 1 triage: xtask code fixes, the Markdown fixes in files the diff changes, and Deviations lines go in now. Skill-file edits (resume step 1 fallback, offline wording, one Merged command, trailer wording, trial G16 Closed, G17, G7) are .claude/skills and need a second patch the maintainer applies. Nits not fixed: 7-close-out repeats the CI recipe, plan step 6 restates spec 4.6, pr-body has no Chunk heading
- 2026-12-18T21:25Z done review round 1 fixes (xtask): close-out checks before writes, shared is_format_char, blank review text rejected, pr-body defangs notes and folder, recorded value from the parsed header, pr-body render tests
- 2026-12-18T21:25Z surprise round 1 fixes: the close_out tests (nothing written on a malformed trial or symlinked CHANGELOG, recorded value from the header) were written with the fix and not seen failing; the two pr-body render tests passed at once
- 2026-12-18T21:25Z lesson? a command that writes several files runs every fallible check before its first write; a lenient re-reader of a documented format calls the parsing module (xtask-16); a format one command writes and another parses gets a round-trip test; one escape helper for repository text in xtask (xtask-10)
- 2026-12-18T21:25Z decision round 1: the skill-file fixes (resume step 1 fallback, offline wording, step 3 gh commands, Lesson-outcome grammar, trial G16 Closed, G17, G7 with follow-up #165) are delivered as skill-edits-2.patch for the maintainer to apply; fixes to xtask and Markdown are committed (95b2729, 81f8023)
- 2026-12-18T21:26Z done R9 re-run on 12c46a8 (after the simplify and fix commits): 'chunk status --chunk 027' and 'pr-body 027' exit 0, output as on 3f2b090; 'pr-body 028' on this branch prints the real Reviews list (9 lines, notes defanged as \u{003a}) and an empty Lessons list (no trailers yet). Output attached (see attachments/r9b-prbody028.txt)
- 2026-12-18T21:30Z decision defang is now an allowlist (alnum, space, -_.,;/()'"); a bare www. autolink can still form
- 2026-12-18T21:30Z done is_format_char gained the missing Cf ranges; defang allowlist; tests fail-first then pass
- 2026-12-18T21:31Z done R9 re-run on 31b9147 (final code): 'log review' on a scratch copy of 027 appended one line, close-out --pr 160 unchanged x3 (same twice), --pr 999 rewrote one status line per file, exit 0 each. The scratch copy has no CHANGELOG.md, so each run prints one todo line for it (the first R9 run on 3f2b090 had none). Output attached (see attachments/r9c-scratch.txt)
- 2026-12-18T21:31Z done review review-code 0/2/2: round 2 at 9973892: round 1 fixes confirmed; SKILL.md resume step 3 names a --state open command step 2 lacks (maintainer patch); R9 log review and close-out re-run missing (done on 31b9147)
- 2026-12-18T21:31Z done review review-security 0/1/3: round 2 at 9973892: defang denylist passes ampersand entities (fixed as an allowlist in b81ac8b); www autolink claim narrowed; more format characters added; patch record differs from applied G7
- 2026-12-18T21:31Z done review review-docs 0/0/1: round 2 at 9973892: workflow Resuming bullet fixed; nit: lesson? tag missing from its log read (fixed in 31b9147)
- 2026-12-18T21:31Z done review review-spec 0/2/2: round 2 at 9973892: chore-lane-m02 replay not logged (logged now); R9 log review and close-out predate fix commits (re-run on 31b9147)
- 2026-12-18T21:31Z done review trial-replay 0/0/0: round 2 next: G1 closed, G2 and G3 still open (#60, #61), no new gaps
- 2026-12-18T21:31Z done review trial-replay 0/0/0: round 2 draft-spec: G1 to G3 still open, no new gaps
- 2026-12-18T21:31Z done review trial-replay 0/0/0: round 2 review-replay: G1 to G15 closed, no new gaps
- 2026-12-18T21:31Z done review trial-replay 0/0/0: round 2 inbox: G1 to G7 still open, no new gaps
- 2026-12-18T21:31Z done review trial-replay 0/0/0: round 2 light-tier: G1 to G16 closed, G17 closable by 12c46a8, no new gaps
- 2026-12-18T21:31Z done review trial-replay 0/1/0: round 2 chore-lane-m02: G1 to G12, G14, G18, G19 closed; G13, G15, G16, G17 still open; new gap G20 (resume reviews use main...HEAD with a possibly stale local main), recorded open with a follow-up
- 2026-12-18T21:34Z done pr-body: defang escapes - after gh (any case); lesson IDs rendered through defang (smaller change than refusing). is_format_char doc reworded. test+ci --quick exit 0
- 2026-12-18T21:34Z decision GH- test caught my own b"gh" literal in production (production_code_never_spawns_gh greps for the quoted literal); used a byte pattern match instead
- 2026-12-18T21:35Z done review review-security 0/1/1: round 2b at 543a4b7: GH-N issue reference form passes the defang allowlist (fixed: hyphen after gh escaped, lesson IDs defanged); is_format_char doc comment understated the set (fixed)
- 2026-12-18T21:35Z done review review-code 1/0/2: round 2b at 543a4b7: typos failed on a cut word in the hunk header of skill-edits-3.patch (fixed); two nits as the security review's (fixed)
- 2026-12-18T21:35Z done review review-security 0/0/2: round 2c on bd9bae3 (third skill patch): command safe and in plain form; nits: branch name check not stated for resume step 3, step 4 never checks headRefOid; not fixed here (each needs a skill patch), one follow-up at close-out
- 2026-12-18T21:35Z decision round 2c nits on SKILL.md resume step 3 (branch name check not named; PR-open case does not check headRefOid against HEAD) left for a follow-up issue: both need a maintainer patch and the exposure predates this chunk (step 2's Merged command)
- 2026-12-18T21:36Z done review review-security 0/0/1: round 2d at 543a4b7..bc6d1ac: GH-n closed in every output path; nit: is_format_char comment does not name the unassigned code points its ranges also cover (left as is: the every-Cf claim holds)
- 2026-12-18T21:36Z decision metrics: lesson_covered counts only the covered: lines of round 2 reports (6 findings: tooling-8 three times, xtask-10, tooling-20, specs-4); round 1 reports' covered lines were not logged, so the count is a lower bound
- 2026-12-18T21:37Z decision stage 6 lessons: tooling-8 edited (allowlist, GH-n, entities) and recurred: 028 (denylist rounds: ampersand, GH-5, www); xtask-18 edited (all fallible checks before the first write) and recurred: 028 (close-out wrote then failed); xtask-10 edited (one shared format-character set) and recurred: 028, now two entries so *Not enforced:* with a reason written; specs-4 recurred: 028 (R9 runs predated fix commits), comment on #53 owed; tooling-20 recurred: 028 (resume step 3 pointed at a command step 2 lacks); xtask-20 and specs-11 added
- 2026-12-18T21:37Z decision trace round 1: code should-fix (close-out wrote then failed, no CRLF/symlink pr-body tests, blank review text, escape set) -> xtask-18, xtask-10 edited, xtask-20 added; security should-fix (escape set) -> xtask-10; docs should-fix (workflow Resuming bullet) -> none: tooling-23 already asks to list every reader and the plan missed this one, no new point
- 2026-12-18T21:37Z decision trace round 1 spec and trials: R10 replays and R9 runs predating commits -> specs-11 added, specs-4 recurred; pr-body rewrite missing from Deviations -> none: specs-7 covers it and the Deviation was added in the same round; trial-replay should-fix (G16, G17) -> none: gaps in skill text, recorded and closed or open with follow-ups
- 2026-12-18T21:37Z decision trace round 2: defang ampersand and GH-n -> tooling-8; SKILL.md step 3 open command -> tooling-20; R9 re-runs -> specs-4; chore-lane replay not logged -> specs-11; typos on a generated patch header -> none: generated files pass typos like any text, fixed in place; new gap G20 -> none: pre-existing skill text, follow-up #166
- 2026-12-18T21:41Z surprise R7: gh pr checks 168 --required --watch started right after the push exited 1 in 82 bytes (3 lines): 'no checks reported on the branch', before CI had registered its checks; a rerun after they appear is needed
- 2026-12-18T21:42Z done R7: gh pr checks 168 --required --watch (second start) exited 0 with 110 lines, 11218 bytes: all 12 required checks passed on 0d1c8a6; the quiet wait still printed the table repeatedly, so reading only the last 15 lines is what saves tokens

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 3
security = 5
docs = 2
spec = 2
conditional = 0
sources = 0
trial_replay = 2

[findings.code]
blocker = 1
should_fix = 8
nit = 9

[findings.security]
blocker = 0
should_fix = 3
nit = 10

[findings.docs]
blocker = 0
should_fix = 1
nit = 4

[findings.spec]
blocker = 0
should_fix = 6
nit = 5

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
should_fix = 3
nit = 0

[lesson_covered]
count = 6
ids = ["tooling-8", "xtask-10", "tooling-20", "specs-4"]

[simplify]
files = 5
lines = 115

[tokens."builder"."claude-sonnet-5-5"]
input = 258
output = 117501
cache_read = 7562765
cache_create = 633731

[tokens."main"."claude-sonnet-5-5"]
input = 492
output = 128800
cache_read = 21541623
cache_create = 605120

[tokens."review-code"."claude-opus-5-5"]
input = 162
output = 57690
cache_read = 5343419
cache_create = 266096

[tokens."review-docs"."claude-sonnet-5-5"]
input = 32
output = 10947
cache_read = 452180
cache_create = 97084

[tokens."review-security"."claude-opus-5-5"]
input = 110
output = 40081
cache_read = 1824653
cache_create = 249922

[tokens."review-spec"."claude-sonnet-5-5"]
input = 28
output = 9510
cache_read = 369521
cache_create = 79262

[tokens."spec-reader"."claude-opus-5-5"]
input = 20
output = 8776
cache_read = 284171
cache_create = 57228

[tokens."trial-replay"."claude-opus-5-5"]
input = 146
output = 62507
cache_read = 1596261
cache_create = 441492
```
