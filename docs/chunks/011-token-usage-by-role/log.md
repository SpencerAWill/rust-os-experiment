# 011 log: Token usage by role per chunk

- **Status:** Historical: PR #82 (2026-12-06)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->
- 2026-12-06 done Measurement (issue's first step), on 45 session logs in `~/.claude/projects/<project>/`: a main session is `<id>.jsonl`; its subagents are `<id>/subagents/agent-<hash>.jsonl` with an `agent-<hash>.meta.json` (`agentType`, `model`, `description`, `finished`); `<id>/custom-title.json` holds the `/rename` title. Line types are many and mostly irrelevant; the ones needed are `assistant` (has `message.model`, `message.id`, `message.usage.{input_tokens,output_tokens,cache_read_input_tokens,cache_creation_input_tokens}`, and the 5m/1h cache split in `usage.cache_creation`), and `cost-state` (one per session: `modelUsage` per model).
- 2026-12-06 surprise An API message is written once per content block: 255 `assistant` lines for 110 distinct `message.id` (up to 10 copies, identical usage). Summing lines overcounts; the reader must dedupe by `message.id`.
- 2026-12-06 surprise Sessions cross branches: 29 of 45 span two branches (most start on `main` and then switch) (the claim creates the branch), so `gitBranch` is per line, not per session. Subagent lines carry the same `gitBranch` as the parent. A chunk's tokens are the lines whose `gitBranch` is its branch.
- 2026-12-06 surprise `cost-state.modelUsage` is not an exact cross-check: for sessions without subagents, 9 of 12 deduped sums match it exactly on output and cache-read tokens; the other 3 are lower (e.g. 20642 vs 30916 output) and it holds extra haiku calls (side requests not written as `assistant` lines). So the check needs a stated tolerance, and `cost-state` is an upper bound, not the truth.
- 2026-12-06 surprise `meta.json` `model` can differ from the `message.model` of the subagent's lines (a `trial-replay` agent says `claude-opus-5-5`; its lines too, but the `pickedEffortModel` field says sonnet). Role = `agentType`; model = `message.model` of the lines.
- 2026-12-06 decision (main session's call) The reader fails loudly on: an unreadable line, an `assistant` line without `message.id`/`model`/`usage` token fields, a `meta.json` without `agentType`. Unknown extra keys and line types are ignored; those are the undocumented, changing parts, so only the fields it uses are checked.
- 2026-12-06 done lessons: xtask/src/**, xtask/README.md, docs/chunks/**, .claude/skills/chunk/stages/7-close-out.md, docs/workflow.md, CHANGELOG.md -> xtask-1, xtask-2, xtask-6, xtask-11, xtask-12, tooling-8, tooling-16, tooling-17, docs-1, docs-2, docs-3, docs-4, docs-5, specs-3, specs-4, specs-6
- 2026-12-06 decision Output shape: `cargo xtask tokens <NNN>` prints a `[tokens]` TOML fragment; the main session pastes it at close-out; `metrics` reads it (maintainer chose this over live columns and over a command that writes log.md). Chunk identification by `gitBranch`, columns `tok-main`/`tok-agents`, and exclusion of cache reads are the main session's calls, for the grill.
- 2026-12-06 decision Grill, main session's calls (cold read): tokens are a snapshot at the close-out commit; footer to stderr; `--branch` override and Issue-line parse (first `#<digits>`); logs dir from the main checkout via `--git-common-dir`, other project dirs via `--logs`; `<synthetic>` lines (zero tokens, no API call) skipped; names limited to `[A-Za-z0-9._:-]+`; a role sum with no entries is 0 when the table is readable; R7 compares a chunk, exactly, with an independent sum and bounds it by `cost-state` (which includes subagents: checked on 4 sessions); `docs/workflow.md` in scope.
- 2026-12-06 surprise Two spec claims were wrong and are corrected: logs total 283 MB (not about 200); the `**Issue:**` line is free text after the number in older chunks.
- 2026-12-06 decision Maintainer: the columns `tok-main` and `tok-agents` are input + output + cache_create; cache reads stay in the block only.
- 2026-12-06 done Spec approved by the maintainer; status Accepted.
- 2026-12-06 done Plan written (5 steps: three builder, two main session); every requirement R1 to R9 has a step; added lessons: none beyond stage 1's.

- 2026-12-06 done Step 1: `tokens.rs` aggregation core with 18 tests (LF and CRLF); red first on `todo!()`, then green; seven mutations each caught by a named test.
- 2026-12-06 decision `Branch::Prefix` holds only the issue digits (builds `chunk/<issue>-` itself); `tokens.rs` carries `#![cfg_attr(not(test), allow(dead_code))]` that step 2 must remove.
- 2026-12-06 lesson? clippy `-D warnings` rejects unused items and `push_str(&format!(..))`, so a test-first stub step in `xtask` needs a temporary `cfg_attr(not(test), allow(dead_code))` and `write!` for string building.
- 2026-12-06 done Step 2: `cargo xtask tokens` and its parser; 440 tests pass; empty logs dir exits 1 with the no-match error (checked by the main session); a run on the real logs printed TOML (tooling-16); five mutations caught.
- 2026-12-06 decision `--branch` skips the `spec.md` read but the chunk folder must still exist; a flag value starting with `-` is refused.
- 2026-12-06 surprise `clippy::single_match_else` rejects `match opt { Some => .., None => { long } }`; use `if let ... else`.
- 2026-12-06 lesson? xtask-6: a mutation whose replacement still matches the same line is equivalent; check that each mutation changes behaviour on the test input.
- 2026-12-06 done Step 3: `tok-main` and `tok-agents` columns in `cargo xtask metrics` (18-column header, footer line, six tests on LF and CRLF); 445 tests pass; the output for chunks 000 to 011 equals the old output apart from the two new `-` columns and the footer line (diffed by the main session).
- 2026-12-06 decision Any unreadable token entry makes both columns `None` with one note; a readable table with only `main` gives `tok_agents = Some(0)`.
- 2026-12-06 lesson? Tests on a new `parse_log` field should assert the absence of their own note, not an empty `notes`, since a minimal block always gets other notes.
- 2026-12-06 done Step 4: documents (log template, stage 7 step 3, workflow.md, xtask README, CHANGELOG); the grep found nothing before and each file after; `check-docs` 0 problems, `typos` clean. The stage 7 file was written with the Edit tool.
- 2026-12-06 done Step 5, real-log check (R7), `cargo xtask tokens 010 --branch chunk/40-xtask-metrics-table` run on commit df52c3e against an independent `python3 -I` sum (deduped by `message.id`, `<synthetic>` skipped, 3 sessions, no shared code). Fail criteria written first: any difference in the 8 role/model rows, or a model above its `cost-state` bound. Result: equal on all 8 rows and 4 counts each (e.g. main/sonnet output 64652, cache_read 11009837; builder/sonnet output 89122; review-code/opus output 59733). Per-model sums vs `cost-state` bound (input, output, cache_read, cache_create): haiku 12/3555/60288/22904 vs 73022/10612/60288/22904, within; opus 192/84960/3836559/384186 vs the same, within (equal); sonnet 586/187026/17257998/990662 vs 13366/195573/19291170/1029732, within.
- 2026-12-06 done simplify pass: Counts::checked_add replaces four overflow chains, parse_issue uses match_indices, dropped a redundant test import (tokens.rs only)
- 2026-12-06 done Stage 5 round 1 (HEAD 81f571e, agents dispatched by name): review-code 4 nits (logs_dir `.`/space, bare `[tokens]`, two unguarded branches, fixture cleanup); review-security 1 nit (symlinks followed); review-docs 2 should-fix (spec §3/§6 name log entries that do not exist, covered: docs-3; R7 ran before simplify); review-spec all R met, same R7 staleness (covered: specs-4) plus Deviations and a wording slip; review-conditional (performance only) 1 nit (spec says streaming, code reads each file whole; 0.56 s release, 2.9 s dev); the other perspectives n/a.
- 2026-12-06 done Trial replays at 81f571e: chunk/next (G1 closed, G2 and G3 open), chunk/chore-lane-m02 (G13 open, rest closed; tracked in #59), chunk/review-replay (G9 open, new G11), grill/draft-spec (G1 open), triage/inbox (G1 to G3 open). The one new gap, G11 (which trials stage 5 step 5 re-replays after a fix), is a gap in a skill this chunk does not change: proposed to leave open with a follow-up issue, for the maintainer's agreement in the merge go-ahead message.
- 2026-12-06 decision Triage: all code and security nits fixed (a1f3d48: symlinks skipped, `--logs` hint, bare `[tokens]` absent, non-table `tokens` unreadable, two mutation-guarded branches, fixtures cleaned; each new test red first, six mutations caught). Spec §3, §6 reworded to what was measured and built (8e9f9b2): unlogged counts said to be unlogged, no client version claimed, whole-file read per file. The `logs_dir` mapping stays `/` only, as §4.1 says; the error names `--logs`.
- 2026-12-06 done R7 re-run on a1f3d48 (the final code commit, after simplify and the fixes): `cargo xtask tokens 010 --branch chunk/40-xtask-metrics-table` equals the df52c3e output on the rows compared (main/sonnet input 294, output 64652, cache_read 11009837, cache_create 318553; builder/sonnet output 89122; review-code/opus output 59733; haiku row equal to its df52c3e row); the independent python sum was not re-run, only the output of the command compared with the logged one.
- 2026-12-06 lesson? A real-log check logged against a commit goes stale when a simplify or fix commit changes the code after it; re-run it on the final code commit (engine M3.6 says this already; specs-4 names the commit).
- 2026-12-06 lesson? A spec that says "streaming" or any memory claim should have the plan name the API that delivers it.
- 2026-12-06 done Stage 5 round 2 (fresh review-docs and review-spec at aa63896): docs 3 nits, all fixed in bc57b4a (unlogged size claim dropped, symlink and bare-table rules in spec §4.2 and §4.4); spec: no blocker or should-fix, R7 staleness closed, one nit (the haiku row wording above) fixed; Deviations are filled at close-out.
- 2026-12-06 decision Stage 6, findings: review-docs should-fix (spec names log entries the log lacks) recurred: docs-3 (011 added to its `*Recurred:*`; `*Not enforced:*` kept, commented on #56); review-docs and review-spec should-fix (R7 ran before the simplify pass) recurred: specs-4 (011 added; `*Not enforced:*` kept, commented on #53); trial replay G11 (new gap, should-fix) none: it is in stage 5's text, which this chunk does not touch; left open, follow-up issue at close-out.
- 2026-12-06 decision Stage 6, `lesson?` lines: the unguarded-branch finding recurred: xtask-6 (011 added; `*Not enforced:*` kept, commented on #54). Dropped as not costly to miss or not likely to recur: the clippy `-D warnings` stub step (clippy reports it at once), the new-`parse_log`-field note-absence test (a failing test shows it), "streaming" needs the plan to name the API and "equal vs within" wording (each seen once, caught by a reviewer). The stale real-log check line is specs-4 (above).

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). -->

```toml
[rounds]
code = 1
security = 1
docs = 2
spec = 2
conditional = 1
sources = 0
trial_replay = 5

[findings.code]
blocker = 0
should_fix = 0
nit = 4

[findings.security]
blocker = 0
should_fix = 0
nit = 1

[findings.docs]
blocker = 0
should_fix = 2
nit = 3

[findings.spec]
blocker = 0
should_fix = 1
nit = 3

[findings.conditional]
blocker = 0
should_fix = 0
nit = 1

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 1
nit = 0

[lesson_covered]
count = 3
ids = ["docs-3", "specs-4", "xtask-6"]

[simplify]
files = 1
lines = 34

[tokens."builder"."claude-sonnet-5-5"]
input = 114
output = 44967
cache_read = 2817641
cache_create = 252208

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 8
output = 3915
cache_read = 52844
cache_create = 27929

[tokens."main"."claude-sonnet-5-5"]
input = 304
output = 72507
cache_read = 12317455
cache_create = 269643

[tokens."review-code"."claude-opus-5-5"]
input = 44
output = 13572
cache_read = 1046343
cache_create = 72736

[tokens."review-conditional"."claude-opus-5-5"]
input = 16
output = 4603
cache_read = 165894
cache_create = 30618

[tokens."review-docs"."claude-sonnet-5-5"]
input = 22
output = 6678
cache_read = 192001
cache_create = 66130

[tokens."review-security"."claude-opus-5-5"]
input = 12
output = 4253
cache_read = 114992
cache_create = 44291

[tokens."review-spec"."claude-sonnet-5-5"]
input = 32
output = 10012
cache_read = 333058
cache_create = 69875

[tokens."spec-reader"."claude-opus-5-5"]
input = 30
output = 7972
cache_read = 370682
cache_create = 35518

[tokens."trial-replay"."claude-opus-5-5"]
input = 48
output = 21536
cache_read = 385365
cache_create = 160546
```
