# 010 log: cargo xtask metrics

- **Status:** Historical: PR #79 (2026-12-06)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->
- 2026-12-06 done chunk claimed: branch chunk/40-xtask-metrics-table pushed; number 010.
- 2026-12-06 surprise chunks 000 and 006 to 009 have no `## Metrics` block; merges are squash-only, so stage commits live only on `refs/pull/<n>/head`.
- 2026-12-06 decision (maintainer) stage times from PR head refs, fetched on demand with `--fetch`; stages matched by commit subject via a table in code, no trailer.
- 2026-12-06 done lessons: xtask/src/**, docs/chunks/** -> xtask-1, xtask-2, xtask-6, docs-2, docs-3, docs-4, specs-3, specs-6 (registered lessons-researcher).
- 2026-12-06 done draft spec written; stage-end subjects in §4.3 are my call, to be checked in the grill.
- 2026-12-06 done grill: spec-reader returned 8 questions (registered agent); the main session's calls: R2a partial blocks (rounds 0 counts 0), plan pause is an "of which" part of work, review pause stays inside review, merge found first-parent on origin/main (squash suffix or `Merge pull request #n`), close-out subject matched as practised with no process change, `--fetch` also fetches origin main, stage table rewritten with explicit start and end.
- 2026-12-06 decision (maintainer, grill) research chunks have no simplify commit: add a work+review column from the plan commit to the commit before the lessons commit (R4a); work and review stay `-` without a simplify commit.


- 2026-12-06 done step 1: `parse_log` plus 10 LF/CRLF tests in xtask/src/metrics.rs; mutation checks run; `cargo xtask ci --quick` green.
- 2026-12-06 decision `backfilled = true` is read as a top-level key of the metrics block (the template does not show it); R2a kinds are the keys of `[rounds]` plus any `[findings.*]`; the block must follow the `## Metrics` heading.
- 2026-12-06 surprise clippy `map_unwrap_or` and `unreachable-pub` apply to xtask: use `map_or_default` and `pub(crate)`; `#![allow(dead_code)]` in metrics.rs until step 3 wires the command in (remove then).


- 2026-12-06 done step 2: `stage_times`, `format_duration` and 13 tests in xtask/src/metrics.rs; per-pattern mutation checks run; `cargo xtask ci --quick` green.
- 2026-12-06 decision STAGES are named consts with one-`*` globs, not a data table (stages share anchors); start, lessons and close-out patterns end in `*` because real subjects carry the chunk number. Compound is computed without a simplify commit; a negative span prints `-`.
- 2026-12-06 lesson? the spec's §4.3 subject patterns were prefixes of real subjects: check patterns against real subjects (specs-6 already covers it).


- 2026-12-06 done step 3: `metrics::run`, git layer, table, footer, `Command::Metrics`; 34 metrics tests; 8 mutations killed (two survived until tests were added); `cargo xtask ci --quick` green; `cargo xtask metrics` exits 0 with a row for 000 to 010. Stage times are `-` for merged chunks until `--fetch` (no PR refs local).
- 2026-12-06 decision a failed `git fetch` under `--fetch` is a stderr warning, not a failure (R8). Living status = walk from HEAD, Historical = `refs/pull/<n>/head`; both walk first-parent back to the last `docs: start chunk <NNN>`; if absent, stage columns `-` with a note. Go-ahead = oldest first-parent commit on origin/main matching the PR number.
- 2026-12-06 surprise `GIT_COMMITTER_DATE=99999 +0000` is rejected by git; use `@<secs> +0000`. Fixture stage commits must sit on a branch, not main's first-parent, or the go-ahead matches them.
- 2026-12-06 lesson? fixture repos for git-date logic: `@epoch +0000` dates, stage commits branched off main (candidate; compare with xtask-6 before adding).


- 2026-12-06 done step 4: README row and `src/` mention, CHANGELOG entry; `check-docs` and `typos` pass before and after.

- 2026-12-06 done simplify pass over main...HEAD: 12 lines in xtask/src/metrics.rs (redundant test import removed, fetch_pr_args built like fetch_main_args); main.rs unchanged; ci --quick green, 407 tests.
- 2026-12-06 decision left the duplicate `Command::new("git")` in git() and repository_root() as is; merging them would change error handling.

- 2026-12-06 done review round 1 (registered agents): review-code 2 should-fix 4 nit; review-security 1 should-fix 1 nit; review-docs 2 should-fix 3 nit (1 covered: specs-6); review-spec 1 should-fix (Deviations incomplete; its other points were the same walk/STAGES drift). review-conditional n/a: no interface, concurrency or performance change. trial-replay n/a: no skill or trial path in the diff.
- 2026-12-06 decision triage: all should-fix and nits fixed. Code: walk back to merge base (spec §4.3, not the start commit), R2a over fixed kinds, `--no-write-fetch-head` plus stderr in the fetch warning, GIT_* scrubbed from git children, fixture dirs removed. Spec: R7 names `refs/remotes/origin/main`, §4.3 says named patterns; plan: specs-6 claim, Deviations, Approach trimmed. R7 and §4.3 wording are spec edits for the merge go-ahead to flag.
- 2026-12-06 decision walk for merge-commit PRs (000 to 004) is empty on the merge base, so the code falls back to `--exclude-first-parent-only head ^origin/main`; the spec does not cover it.
- 2026-12-06 lesson? a plan or builder call that changes what a spec algorithm or requirement does (walk boundary, R2a kinds) amends the spec in the same chunk or stops and asks, not only "plan's call" in the plan and log (candidate).
- 2026-12-06 lesson? a test that builds a git fixture removes GIT_DIR, GIT_WORK_TREE, GIT_INDEX_FILE, GIT_COMMON_DIR from the child env (review-security and review-code both verified a hook run would rewrite the real repository) (candidate; compare with xtask-6).
- 2026-12-06 lesson? a mutation widening a git range survives unless the fixture has an old commit before the base (candidate).
- 2026-12-06 done review round 2 (fresh reviewers): review-code 3 should-fix (tags, untested open-chunk walk, Deviations) 4 nit; review-security 2 should-fix (tags, R7 test incomplete) 2 nit; review-docs 3 should-fix 3 nit; review-spec 2 should-fix (merge-commit fallback and `Living` choice not in spec or Deviations). All fixed (code in the next fix commit, spec and plan text amended: §4.3 (a), (b), STAGES name, §4.2 kinds).
- 2026-12-06 done `cargo xtask metrics --fetch` run here, exit 0: stage times filled for 006 to 009; 000 to 005 stay `-` (subjects end ` (M0.x)`, not ` (#n)`, spec §4.3). Only tag in the repo is `m0`, present before.
- 2026-12-06 decision `pr_commits` returns a note when the fallback git call fails (git before 2.38).
- 2026-12-06 lesson? a `git fetch` with a `src:dst` refspec follows tags; a read-only-by-promise command passes `--no-tags --no-auto-maintenance` and its test asserts them (candidate).
- 2026-12-06 lesson? a stage-subject commit used as a mutation witness needs a committer time after the chunk's accept commit; a negative span prints `-` and hides the mutation (candidate).
- 2026-12-06 surprise correction to the 2026-12-06 entry on squash-only merges: chunk 000 (PR #1) was merged with a merge commit; 001 to 004 are squash commits. Spec §4.3 and the plan's Deviations now say so.
- 2026-12-06 done review round 3 (fresh reviewers): review-code 3 nit (covered: xtask-6 x2, specs-7 x1); review-security 1 nit; review-docs 2 should-fix (merge-commit claim, lesson_covered count) 4 nit; review-spec 0 should-fix (Deviations gaps, same as docs). Round 2 covered findings: code xtask-6 x3 and specs-7 x1, security xtask-6 x1, spec specs-6 x1. All fixed or answered: R7 now allows fetched objects and derived caches (commit-graph); git 2.38 added to the spec's assumptions.
- 2026-12-06 done round-3 nits in metrics.rs: fallback_note/fallback_result/stderr_reason pure helpers tested; env-scrub test asks git rev-parse --local-env-vars; arg-vector test lists vectors production runs plus repository_root_args.
- 2026-12-06 lesson? A note built inline in a match arm is untested; split the arm into a pure fn over the git result so mutating Some(note) to None is caught.
- 2026-12-06 done review round 4: review-docs 1 should-fix (plan Deviations still said chunks 000 to 004; covered: specs-7), fixed; Metrics block sums checked by the reviewer. The git 2.38 minimum is unverified and said so in the spec.
- 2026-12-06 decision compound: lesson? lines promoted: git env scrub and fetch flags -> xtask-11 (added); git date fixtures and mutation witness -> xtask-12 (added, with the `@epoch` and branch-off-main lines); inline untested note -> recurred: xtask-6 (also tests that did not reach their branch; Not enforced kept, comment on #54); plan or builder call changing the spec -> recurred: specs-7; spec claims about history and patterns unchecked -> recurred: specs-6.
- 2026-12-06 decision compound: dropped `lesson?` that prose naming a code identifier goes stale (one occurrence, cheap to catch in docs review; not costly to miss) and the `lesson_covered` cross-check (stage 7 already checks the block).
- 2026-12-06 decision compound: finding trace. code walk departed from spec: recurred: specs-7. code R2a kinds: recurred: specs-7. security FETCH_HEAD and tags: xtask-11. security GIT_* scrub: xtask-11. code untested open-chunk walk and R7 test lists: recurred: xtask-6. docs/spec spec §4.3 text and plan specs-6 claim wrong: recurred: specs-6. docs/spec Deviations incomplete (rounds 1 to 4): recurred: specs-7. docs Metrics count not traceable: none: the Metrics comment already says IDs reviewers named; my arithmetic, fixed.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). -->

```toml
[rounds]
code = 3
security = 3
docs = 4
spec = 3
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 5
nit = 11

[findings.security]
blocker = 0
should_fix = 3
nit = 4

[findings.docs]
blocker = 0
should_fix = 8
nit = 10

[findings.spec]
blocker = 0
should_fix = 3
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
count = 11
ids = ["specs-6", "xtask-6", "specs-7"]

[simplify]
files = 1
lines = 12
```
