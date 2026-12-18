# 027 log: cargo xtask log

- **Status:** Historical: PR #160 (2026-12-18)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-18 done claimed chunk 027 for #147 on chunk/147-xtask-log; the issue was Inbox with no milestone, so scheduled it first on the maintainer's request (M3, Scheduled, Size M, Order 1; no other Scheduled item).
- 2026-12-18 done lessons: xtask/src/**, .claude/agents/**, .claude/skills/**, docs/workflow.md, docs/chunks/**, .claude/settings.json, xtask/README.md -> xtask-1, xtask-2, xtask-6, xtask-11, xtask-12, tooling-3, tooling-7, docs-1, docs-9, specs-1
- 2026-12-18 decision tier: full, condition 2 fails (xtask Rust code and `.claude/settings.json` are outside the Markdown set).
- 2026-12-18 decision (my calls in the draft) 600-byte entry limit, `attachments/` folder, lock on `log.md` itself, `--full` for continuation lines, closed key set for `metrics`; listed in spec §10 for the grill.
- 2026-12-18 decision grill Q1: close-out edits the closed key set cannot make get commands, not an exemption: `log status`, `log metrics ids add`, `log metrics tokens` (stdin) added; size estimate about 620 lines (maintainer agreed).
- 2026-12-18 decision grill, facts and main session's calls from the cold read: Metrics heading is the first exact `## Metrics` line, as metrics.rs (024's line 65 is not one); `--attach` path is relative to the cwd; a tab is allowed, a trailing CR is stripped; `review-spec` is passed `log show --full` of all tags by the main session.
- 2026-12-18 decision grill Q2: allow rule stays `Bash(cargo xtask log *)`; reviewers are held to read-only by their prompts, not by the rule (maintainer agreed).
- 2026-12-18 decision grill Q3: logs stay Markdown; storage is behind the command, so a later chunk can change it (maintainer agreed).
- 2026-12-18 decision grill Q4: entries carry a UTC time to the minute, `- <date>T<HH:MM>Z <tag> <text>`; `log show` reads both forms; no dependency added (maintainer chose option b).
- 2026-12-18 decision grill Q5: entry limit 1000 bytes (measured over 2096 entries: median 329, 5% over 1000, under 1% over 1500; maintainer agreed).
- 2026-12-18 decision grill Q6: attachments are committed and `docs/chunks/*/attachments/` is excluded in `_typos.toml` (maintainer agreed); my call: a file already in the chunk's `attachments/` is referenced, not copied.
- 2026-12-18 decision grill, main session's calls: lock `log.md` itself and write through the locked handle; `--full` for continuation lines; closed key set for `metrics`; `attachments/` folder; a file already in `attachments/` is referenced, not copied. Tier re-checked on the final paths: full.
- 2026-12-18 decision spec approved by the maintainer; status Accepted.
- 2026-12-18 done plan written: 8 steps (4 builder steps for xtask/src/log.rs, 4 main-session steps for typos, docs, prompts and a use-it check); no lesson IDs added to stage 1's list; R9 is the maintainer's settings edit before the merge.
- 2026-12-18 done step 1 built: xtask/src/log.rs (parse, validate_entry, append_entry, format_stamp, find_chunk_folder, locked append), `log` wired in main.rs, xtask/tests/log_concurrent.rs (8 processes); 29 unit tests plus the process test pass, clippy and fmt clean.
- 2026-12-18 surprise `cargo xtask test log` is not valid (`test` takes only --release/--include-ignored); the step's verify command ran as `cargo nextest run -p xtask --no-fail-fast log` and `cargo xtask test`.
- 2026-12-18 lesson? every integration-test file under xtask/tests/ is a crate root and needs `#![forbid(unsafe_code)]` or `check_unsafe_passes_the_real_tree` fails.
- 2026-12-18T16:11Z done step 2 done: log show (Show/Append arg split, entry_tag, show) with tests; unit tests plus a run over every real log.md pass
- 2026-12-18T16:11Z lesson? xtask/src/main.rs usage string still lists only the append form of log; step 1/2 left it since the step names log.rs only
- 2026-12-18T16:13Z done Step 3 --attach done: attach_and_append copies via temp + hard_link (no overwrite), prechecks entry, heading, symlinks; 11 tests
- 2026-12-18T16:13Z surprise Step 3 test list had 'a/b' as a bad name but attach_name takes the last path component (out/x.txt must work); dropped it
- 2026-12-18T16:18Z done step 4: log metrics set/add/ids add/tokens and log status (R6, R10) implemented in xtask/src/log.rs; usage string updated; 23 edit tests, mutation-checked (table match, token skip)
- 2026-12-18T16:18Z surprise template comment contains the text [tokens."<role>"...], so a test counting "[tokens." in a whole log must count "\n[tokens." or stay inside the block
- 2026-12-18T16:18Z done step 5: probe attachment with misspelled words failed cargo xtask typos before the exclusion and passed after it; probe removed, not committed; reworded the plan's probe text, which the spell-check also flagged
- 2026-12-18T16:19Z done step 6 docs: README row (every flag) and a tests/ Contents entry that check-docs required for step 1's xtask/tests, workflow log bullet (the one description), template comment; check-docs and typos pass
- 2026-12-18T16:19Z done step 7 test first: every log.md mention in .claude/agents, skills SKILL.md files and chunk stages, before the edits (see attachments/step7-grep-before.txt)
- 2026-12-18T16:21Z decision step 7 remaining log.md mentions (after-grep attached), none an instruction to read or edit the file: reviewer files (do not read it before forming a view), template copy at claim, commit-the-log and status-description lines, chore no-log notes, tier and resume state descriptions, and the stage 1 heading fill-in (by hand once, stated) (see attachments/step7-grep-after.txt)
- 2026-12-18T16:21Z done step 8: before the appends, show --tag decision --tail 3 mixed date-only and timed entries; a 1001-byte append was rejected with the --attach hint; full log unit-test run attached (see attachments/log-tests-run.txt)
- 2026-12-18T17:06Z done simplify pass (builder) changed one thing: git env-var list fetched once in log_concurrent.rs, not per child; 672 xtask tests pass
- 2026-12-18T17:06Z decision simplify: duplicated flag parsing in log.rs stays, a merge would change error text
- 2026-12-18T17:10Z decision review round 1 triage: fix symlink guard (sec1), Hinnant citation (sec2), deterministic lock test (cond1), chore-lane G12/G18, resume reviews G15, review-spec brief, rollout tag, workflow.md resuming line, cheap Rust nits (trailing ws, replace_tokens comments, show lock_shared, create_dir race, status error text, scratch cleanup). Not fixed: attach source restriction (spec accepts), '--' separator, attach cleanup on failed append (plan accepts), tokens real-output fixture (to Deviations), triage trial G6 (not this chunk's change; follow-up issue, maintainer asked in merge go-ahead)
- 2026-12-18T17:12Z done Review fixes in log.rs and log_concurrent.rs: symlink rejection (log.md, chunk folder), Hinnant citation, held-lock test (mutation: removing file.lock() fails it), trailing-space, token comments, shared lock on reads, create_dir race, status error text, scratch drop guard.
- 2026-12-18T17:12Z lesson? A deterministic lock test needs a wait longer than child start-up: at 200 ms it still passed with file.lock() removed (the child had not run yet); 1000 ms fails as it should.
- 2026-12-18T17:12Z done review round 1 fixes: symlink guard, Hinnant citation, held-lock test (mutation: fails without file.lock at a 1000 ms wait), trailing-whitespace and replace_tokens comment fixes, shared lock in show, create_dir race, status error text, scratch cleanup; 677 xtask tests pass
- 2026-12-18T20:16Z done review round 2 (HEAD d3862e9): review-docs none; review-security 0 blocker/0 should-fix/3 nit; review-conditional 0/0/2 nit, lock test sound (fails without lock); review-code 0 blocker/2 should-fix/3 nit; replays chore-lane-m02, light-tier, next, review-replay, draft-spec, triage/inbox: no reopened gaps
- 2026-12-18T20:16Z decision review round 2 triage: fix code A (chore error hint) and B (resume done query without --tail), nits C (blank gap lines), D (neutral symlink text, show rejects symlinked log.md), E (cfg(unix) on symlink tests); not fixed: O_NOFOLLOW check-then-open race and symlinked docs/chunks parent (need a local attacker or a visible committed symlink); new gap draft-spec G3 (old log without Metrics heading) goes to a follow-up with triage G6
- 2026-12-18T20:16Z done review round 2 fixes bb4b30b and 1a3ebb: chore error names no --chunk, blank gap lines trimmed, log show rejects a symlinked log.md, symlink text generic, cfg(unix) on symlink tests, resume's done query has no --tail; 679 xtask tests pass; review-security on bb4b30b: 1 nit (message), fixed in 1a3ebbf
- 2026-12-18T20:16Z lesson? A resume check that keys on log lines written at the end of a stage must not use --tail when a later stage logs an unbounded number of lines with the same tag.
- 2026-12-18T20:16Z lesson? A shared validation helper's error message must make sense for every caller; grep the callers before rewording it.
- 2026-12-18T20:16Z lesson? Check-then-open on a path is a race, and a last-component check misses symlinked parents; open with O_NOFOLLOW or check every part. Not fixed here: needs a local attacker.
- 2026-12-18T20:19Z done stage 5 complete: full cargo xtask ci exit 0 at 1a3ebbf (first run failed only on an advisory-db network fetch in the testing spike's cargo deny; rerun passed); Metrics filled
- 2026-12-18T20:20Z decision stage 6 trace: review-spec brief gap (code 1, docs) -> recurred docs-1 (027 added; #23 commented, stays not enforced); workflow.md:142 stale log.md line -> recurred docs-1 (same recurrence)
- 2026-12-18T20:20Z decision stage 6 trace: rollout tag, resume review check (trial G15) and resume --tail (code B) -> added tooling-23
- 2026-12-18T20:20Z decision stage 6 trace: chore lane G12/G18 and the chore error hint (code A) -> recurred tooling-14 (027 added; one entry, no enforcement field yet needed)
- 2026-12-18T20:20Z decision stage 6 trace: symlink guard (security) -> added xtask-18; Hinnant citation (security) -> added xtask-19
- 2026-12-18T20:20Z decision stage 6 trace: lock test (conditional) -> recurred xtask-6 (027 added; #54 commented, stays not enforced); tokens fixture (spec, nit-level) -> added specs-10
- 2026-12-18T20:20Z decision stage 6 trace: triage G6 and draft-spec G3 (old log without Metrics heading) -> none: recorded as open trial gaps with a follow-up issue, maintainer asked to agree in the merge go-ahead
- 2026-12-18T20:20Z decision stage 6 lessons dropped: integration-test forbid(unsafe) (check-unsafe already catches it); usage string in main.rs (one-off, fixed); lock-test wait length (kept in this log; xtask-6 covers it)

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 3
docs = 2
spec = 1
conditional = 2
sources = 0
trial_replay = 2

[findings.code]
blocker = 0
should_fix = 5
nit = 7

[findings.security]
blocker = 0
should_fix = 2
nit = 5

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
should_fix = 1
nit = 7

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 1
should_fix = 4
nit = 0

[lesson_covered]
count = 4
ids = ["docs-1", "xtask-6"]

[simplify]
files = 1
lines = 9

[tokens."builder"."claude-sonnet-5-5"]
input = 206
output = 99104
cache_read = 5479832
cache_create = 486450

[tokens."general-purpose"."claude-sonnet-5-5"]
input = 20
output = 6629
cache_read = 351100
cache_create = 69648

[tokens."main"."claude-sonnet-5-5"]
input = 468
output = 119718
cache_read = 19283658
cache_create = 689411

[tokens."review-code"."claude-opus-5-5"]
input = 90
output = 37320
cache_read = 2718862
cache_create = 232898

[tokens."review-conditional"."claude-opus-5-5"]
input = 52
output = 16985
cache_read = 717761
cache_create = 134836

[tokens."review-docs"."claude-sonnet-5-5"]
input = 34
output = 7332
cache_read = 281744
cache_create = 92901

[tokens."review-security"."claude-opus-5-5"]
input = 60
output = 18051
cache_read = 608203
cache_create = 166708

[tokens."review-spec"."claude-sonnet-5-5"]
input = 16
output = 6814
cache_read = 235825
cache_create = 48014

[tokens."spec-reader"."claude-opus-5-5"]
input = 14
output = 4908
cache_read = 139001
cache_create = 35616

[tokens."trial-replay"."claude-opus-5-5"]
input = 228
output = 101253
cache_read = 2323095
cache_create = 734252
```
