# 025 log: xtask lessons and trial selection

- **Status:** Historical: PR #153 (2026-12-17). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-15 done claimed chunk 025 for #136 (branch `chunk/136-xtask-lessons-trial-selection`); no chores were scheduled; the other scheduled issue, #137 (order 30), is not next.
- 2026-12-15 decision `lessons` prints every lesson of each matching file with a one-line summary, no topic filter (maintainer's choice over file names only and a `--topic` flag).
- 2026-12-15 decision my calls, in the spec: second command named `trials`; no-argument default is `git diff --no-renames --name-only main...HEAD`; a glob argument matches both by tracked-file expansion and as text; summary is the lesson up to its first `*Why:*`, capped at 160 characters.
- 2026-12-15 done lessons: xtask/src/**, xtask/README.md, .claude/skills/chunk/**, .claude/agents/lessons-researcher.md, docs/workflow.md, docs/lessons/README.md, docs/chunks/**, .claude/README.md -> xtask-1, xtask-6, xtask-10, xtask-11, tooling-7, tooling-8, tooling-14, tooling-20, specs-1, specs-2, specs-4, specs-6, specs-7, specs-8, docs-1, docs-2, docs-3, docs-4, docs-5 (dispatched by agent name; `xtask/README.md` matched no lesson file)
- 2026-12-15 decision grill cold read, main session's calls written into the spec: summary cut at `*Why:*` or 160 characters; `trials` shares `lessons`' argument rules; an unsafe `from` ref fails the whole `trials` run; R7 counts only path matches (chunk 021's spikes-1, -2, -3, -10 were topic picks: the known loss); R8's grep excludes `docs/chunks`, `docs/research` and `CHANGELOG.md` as historical; the chore resume paragraph passes its paths to `trials` explicitly (it diffs `origin/main`).
- 2026-12-15 decision grill: the main session selects the bearing IDs from `lessons`' candidates; only those go in the log line, plan, and briefs (maintainer's choice over carrying every ID or file names).
- 2026-12-15 decision spec accepted by the maintainer.
- 2026-12-15 done plan written (six steps: expose readers, `lessons`, `trials`, README, R7 comparison, skill and workflow edits); xtask-12 (git-date fixtures, an existing lesson) was selected from the stage 1 candidates.

- 2026-12-15 done step 1: `pub(crate)` readers `frontmatter::{applies_to, lesson_entries}`, `trials::{reads, recorded_from, is_safe_ref}`; `glob` fns, `tracked_files` and the three submodules widened; check-docs unchanged (575 tests pass, 0 problems).
- 2026-12-15 lesson? new readers unused until steps 2 and 3: `#[cfg_attr(not(test), expect(dead_code, ...))]` marks them; steps 2 and 3 must remove it or clippy fails with "unfulfilled lint expectation". A bare `#[expect]` fails in the test build, where the unit tests use them.
- 2026-12-15 done step 2: `xtask/src/select.rs` (`lessons`, `run`), `Command::Lessons` in `main.rs`; removed the dead_code expectation from `applies_to` and `lesson_entries`. 15 `select::` tests plus a parse test; mutations (drop literal/text reading, first glob only, cut at 160 bytes) each fail tests.
- 2026-12-15 surprise: `check_docs::{repository_root, tracked_files}` do not clear the `GIT_*` local variables (xtask-11), so `select.rs` has its own `git_command`, `root` and `tracked` that do; step 3 should reuse them. `cargo nextest ... lessons` as a filter matches only the metrics tests, use `select::`.
- 2026-12-15 lesson? clippy `case_sensitive_file_extension_comparisons` rejects `ends_with(".md")`; use `strip_suffix(".md")`.
- 2026-12-15 done step 3: `cargo xtask trials` (`select::trials`, `changed_paths`, `run_trials`; `Command::Trials` in main.rs); removed the dead_code expectations from `reads`, `recorded_from`, `trial_header`. Mutations caught: skill dir without `/` (`{skill}*/**`), `main..HEAD`, unchecked ref, `GIT_DIR` not cleared.
- 2026-12-15 decision the default range runs `git diff --no-renames --name-only -z main...HEAD` (`-z` added so odd file names survive); a changed file whose name fails the argument rules (for example contains `..`, `[`, `{`) fails the run, escaped, as an explicit argument would.
- 2026-12-15 lesson? a test that needs `GIT_DIR` set in the child cannot call `set_var` (unsafe, forbidden): re-run the test binary with `--exact <child test> --nocapture` and the variable in its environment; the child test returns at once when its probe variable is unset.
- 2026-12-15 done step 4: `xtask/README.md` rows for `lessons` and `trials`; `check-docs` 0 problems.
- 2026-12-15 done R7, chunk 021 (run on commit 44c18fe): `cargo xtask lessons` on the paths of its `lessons:` line printed every ID the agent returned except the known loss, the topic picks spikes-1, spikes-2, spikes-3 and spikes-10 (their file's `applies_to` is `spikes/**` and `docs/research/**`, matched by no path of the line).
- 2026-12-15 done R7, chunk 022 (run on commit 44c18fe): every one of the agent's 17 IDs printed; nothing missing.
- 2026-12-15 done R7, chunk 023 (run on commit 44c18fe): every one of the agent's 11 IDs printed; nothing missing. The command also prints many more lessons than the agent picked (the whole files, as spec 4.1 decided).
- 2026-12-15 done step 6: skill, stages 1, 3 and 5, workflow, lessons README and plan template use `cargo xtask lessons` and `trials`; `lessons-researcher.md` deleted; the R8 grep prints nothing; `check-docs` 0 problems.
- 2026-12-15 surprise the sandbox denies the main session writes under `.claude/skills` and `.claude/agents`; the maintainer ran the step's edit script.
- 2026-12-15 done stage 5 simplify pass (builder): `select.rs` reuses `check_docs::existing_files` and `trials::{SKILLS, trial_parts}`; `tracked_files` back to private; 12 insertions, 23 deletions in 3 files.
- 2026-12-15 decision simplify left `select::{git_command, root, tracked}` apart from the `check_docs` git calls, which do not clear the repository variables (xtask-11).
- 2026-12-16 done stage 5 round 1: review-code (1 should-fix, 4 nits), review-security (1 blocker, 2 should-fix, 1 nit), review-docs (2 should-fix, 1 nit), review-spec (none), conditional n/a (no interface, ABI, portability, concurrency or performance change); six trial replays at 72d4090.
- 2026-12-16 done fix (builder): `trials` fails on a non-kebab skill or stem (path escaped), `lessons` fails on a non-kebab lesson file and prints IDs and summaries escaped, the `GIT_DIR` test now differs between inner and outer repo, module doc names both commands. Mutation: removing the summary escape and the `GIT_DIR` clearing each fail tests.
- 2026-12-16 decision security nit 4 not fixed: changed paths in the default range keep going through the argument rules (decision of 2026-12-15); a name with `..`, `[` or `{` fails the run loudly and no tracked file has one.
- 2026-12-16 lesson? a fixture that adds a file already in the base tree is shadowed by the first match, so the test passes or fails for the wrong reason: use a new name.
- 2026-12-16 lesson? an env-redirect test must make the outer repository's result differ from the inner one's, or it passes with the clearing removed (xtask-6, xtask-11).
- 2026-12-16 lesson? a command whose output a skill turns into a later shell command validates or escapes every printed field, paths included, not only the field the spec names (tooling-8, xtask-10).
- 2026-12-16 done R7 repeated on HEAD by review-docs and review-spec: chunks 022 and 023 print every ID the agent returned, as on 44c18fe (the simplify commit came after).
- 2026-12-16 done trial gaps: review-replay G12 closed by ec4ea4f; new open gaps grill G2 (#145) and lessons-refresh G7 (#146), to be agreed in the merge go-ahead message (stage 5 step 3).
- 2026-12-17 done stage 5 round 2: review-code (4 should-fix, 3 nits), review-security (2 should-fix, 1 nit), review-docs (2 should-fix, 3 nits), trial replays of the three `chunk` trials at 305250c (new gap review-replay G13 only).
- 2026-12-17 decision reversed the round 1 call on diff paths: two reviewers raised it independently, so `trials` takes the diff's paths as literals (no argument check, no expansion); the plan's Deviations says so.
- 2026-12-17 done fix (builder): `show()` escapes only control and format characters (`escape_debug` also escaped `'`, `"` and `\`, which broke the shell commands quoted in lessons, tooling-21); diff paths literal; two tests that could not fail now do (mutations: argument check moved after the loop, tracked-file expansion removed); one test that could not fail deleted.
- 2026-12-17 lesson? `str::escape_debug` also escapes `'`, `"` and `\`: not for text that carries shell commands; escape control and format characters only.
- 2026-12-17 lesson? a command that takes file names from git output keeps them apart from user arguments: a legal name (`notes[1].md`) must not fail the user-argument rules.
- 2026-12-17 lesson? a skill step that passes repository paths or globs to a command says to single-quote each and stop on `'` or a control character (zsh expands or rejects an unquoted glob and a name with `$(...)` runs).
- 2026-12-17 decision spec 4.1 and 4.2 edited to match the build (argument rules; diff paths literal, `-z`; a leading `-` rejected): the maintainer is asked to agree to these amendments in the merge go-ahead message.
- 2026-12-17 lesson? when a review round reverses an accepted-spec decision, edit the spec section and the README row in the same fix commit, not only the plan's Deviations.
- 2026-12-17 done stage 5 rounds 3 to 6: fixes for non-ASCII and quoted paths in skill text (stage 1 step 4 single-sources the quoting rule), `-` and `.` argument segments, `lessons` failing on a lesson file `check-docs` rejects (fa8ff0d), `trials` running `check_trial` on every trial file and `show()` escaping more invisible characters (db06457); review-code round 6 found 1 should-fix and 3 nits, all fixed; no round 7 (maintainer asked why it took so many rounds; the remaining new trial gaps are recorded open with follow-ups, not fixed).
- 2026-12-17 decision the Metrics findings counts are not recorded: the per-round counts of rounds 3 to 5 were not written to this log as the reviews reported, and rebuilding them would be a guess; only the rounds, simplify size and trial gaps are recorded.
- 2026-12-17 decision trial gaps left open, follow-ups opened: grill G2 #145, lessons-refresh G7 #146, review-replay G14 #149 and G15 #151, chore-lane G15 #150 and G16/G17 #152; the stage 5 step 5 range text (ends at the round's last fix commit) was not replayed.
- 2026-12-17 lesson? a selector that reuses a checker's readers also runs the checker's validation, so nothing the checker rejects is dropped silently (`lessons` fa8ff0d, `trials` db06457: the second time in this chunk).
- 2026-12-17 lesson? `check_lesson` requires every `applies_to` glob to match a tracked file, so select-test fixtures need an anchor tracked file per glob.
- 2026-12-17 lesson? a test helper that runs `git add <file>` needs `--` for a name starting with `-`.
- 2026-12-17 decision stage 6 lessons: xtask-10 edited and recurred 025 (unvalidated printed fields; `escape_debug`), xtask-6 recurred 025 (tests that could not fail; follow-up #54 stays, comment added), docs-9 recurred 025 (spec, README row and R5 not edited together after a reversed decision), xtask-12 edited (fixture new-name and `git add --` points), xtask-16, xtask-17 and tooling-22 added; the `check_lesson` anchor-file line is dropped: a check-docs error says it at once.
- 2026-12-17 decision trace of blocker and should-fix findings: forged `fetch` line and unescaped printed fields -> recurred xtask-10; tests that could not fail -> recurred xtask-6; spec, README and R5 out of step -> recurred docs-9; diff paths run through argument rules -> xtask-17; unquoted paths and non-ASCII names in skill text -> tooling-22; `lessons` and `trials` skipping files check-docs rejects -> xtask-16; skill and fixture gaps found by trial replays -> recorded as trial gaps (G-numbers above), not lessons.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 6
security = 4
docs = 5
spec = 1
trial_replay = 5

[simplify]
files = 3
lines = 35

[tokens."builder"."claude-sonnet-5-5"]
input = 284
output = 90974
cache_read = 6241074
cache_create = 680071

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 12
output = 6836
cache_read = 91542
cache_create = 36794

[tokens."main"."claude-sonnet-5-5"]
input = 558
output = 134824
cache_read = 20958161
cache_create = 806880

[tokens."review-code"."claude-opus-5-5"]
input = 210
output = 95382
cache_read = 5620341
cache_create = 501756

[tokens."review-docs"."claude-sonnet-5-5"]
input = 106
output = 25321
cache_read = 1367274
cache_create = 230474

[tokens."review-security"."claude-opus-5-5"]
input = 90
output = 30954
cache_read = 1351007
cache_create = 211051

[tokens."review-spec"."claude-sonnet-5-5"]
input = 14
output = 3668
cache_read = 149930
cache_create = 35885

[tokens."spec-reader"."claude-opus-5-5"]
input = 20
output = 7502
cache_read = 256400
cache_create = 43087

[tokens."trial-replay"."claude-opus-5-5"]
input = 184
output = 97729
cache_read = 1675100
cache_create = 655572
```
