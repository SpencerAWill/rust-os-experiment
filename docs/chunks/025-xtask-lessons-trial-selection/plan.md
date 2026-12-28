# 025 plan: xtask lessons and trial selection

- **Status:** Historical: executed in PR #153 (2026-12-17); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

One new module, `xtask/src/select.rs`, holds both commands as pure functions over `(tracked files, file texts, arguments)` plus a thin `run` that finds the root, lists files and reads texts, as `check_docs::run` does. It reuses `check-docs`' glob matcher, lesson-ID reader, `applies_to` reader and trial-header reader, which step 1 widens from `pub(super)` to `pub(crate)` or moves behind small `pub(crate)` functions without changing `check-docs` behaviour. The shared argument parser (4.1) lives in `select.rs`. Choices left open: the module and function names below are suggestions; `git` is run through the existing helpers with the `rev-parse --local-env-vars` names cleared (xtask-11), and the `trials` default range is read once, at the command, not in the pure function.

## 2. Steps

### Step 1: expose the readers `check-docs` already has (R1, R4)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs.rs`, `xtask/src/check_docs/glob.rs`, `frontmatter.rs`, `trials.rs`
- **Test first:** unit tests next to each reader for the new `pub(crate)` entry points: `glob::matches`/`validate` reachable from outside `check_docs`; `frontmatter::applies_to(text) -> Vec<String>` (the globs of a lesson file's frontmatter), `frontmatter::lesson_entries(stem, text) -> Vec<(id, source)>`; `trials::reads(text) -> Vec<String>`, `trials::recorded_from(text) -> Option<String>`, `trials::is_safe_ref`. They fail first by not compiling or by an unresolved name; run `cargo nextest run -p xtask --no-fail-fast <filter>` and read the reason.
- **Change:** add the entry points and re-export `tracked_files` and `repository_root` as needed; no behaviour change to the checks.
- **Verify:** `cargo xtask test` passes with the same `check-docs` test results as before, and `cargo xtask check-docs` prints `check-docs: 0 problems`.
- **Commit:** `refactor(xtask): expose the lesson and trial readers check-docs uses (#136)`

### Step 2: `cargo xtask lessons` (R1, R2, R3)

- [x] **Who:** builder
- **Files:** `xtask/src/select.rs` (new), `xtask/src/main.rs` (`mod select;`, the `Lessons` variant, parse, dispatch, the exhaustive-command tests there)
- **Test first:** in `select.rs`, tests over an in-memory tree (files list plus lesson texts): a path matching one lesson file; matching several; matching none (prints `no lessons apply`); a glob argument expanding to tracked files; a glob argument that only matches as text (`docs/chunks/**` against `docs/**`); an untracked literal path; summary cut at `*Why:*`; a long lesson cut at 160 characters on a char boundary; `README.md` skipped; no argument, an empty, absolute, `..`, `!`-, `{`- and `[`-leading argument each an error before any read; a malformed lesson file named in the error. Plus a `main.rs` parse test. They fail first because `lessons` is `unknown command`. Check each test against one plausible mutation (xtask-6), run with `cargo nextest run -p xtask --no-fail-fast lessons`: drop the text-match reading; match on the first glob only; cut at 160 bytes.
- **Change:** `select::lessons(files, read, args) -> Result<String, String>` and the command, root found by `git rev-parse --show-toplevel` (xtask-1).
- **Verify:** `cargo xtask test`; `cargo xtask lessons xtask/src/select.rs` prints `docs/lessons/xtask.md` and its lessons; `cargo xtask lessons zzz/none.txt` prints `no lessons apply`; `cargo xtask lessons` fails with the usage.
- **Commit:** `feat(xtask): add the lessons command (#136)`

### Step 3: `cargo xtask trials` (R4, R5, R6)

- [x] **Who:** builder
- **Files:** `xtask/src/select.rs`, `xtask/src/main.rs`
- **Test first:** pure tests over an in-memory tree of trial files: a changed file under `.claude/skills/<skill>/`; a `**Reads:**` glob match; a non-match (another skill's file); a path matching only another skill's `Reads`; a trial-only edit selecting all of its skill's trials; a trial with a `from` ref printing `<path>\tfetch <ref>` and one without; an unsafe ref failing the whole run and naming the trial; no trial printing `no trials to replay`; output sorted; the argument rules of step 2 shared. A git test in `$TMPDIR` (xtask-11, xtask-12): a repository with `main` and a branch, no arguments selecting by `main...HEAD` (including a commit before the merge base that must not count), and a run with `GIT_DIR` pointing at another repository that must leave that repository's refs unchanged; a failing git (not a repository) is an error. They fail first because `trials` is `unknown command`. Mutations to check: compare against the skill directory without its trailing `/` (`skills/chunk-x` selecting `chunk`); use two dots instead of three; print the ref unchecked.
- **Change:** `select::trials(files, read, paths) -> Result<String, String>` and the command, with the default paths from `git diff --no-renames --name-only main...HEAD` run from the root.
- **Verify:** `cargo xtask test`; `cargo xtask trials .claude/skills/chunk/SKILL.md` prints the `chunk` trial paths; `cargo xtask trials` on this branch prints the trials of any skill the branch touched, or `no trials to replay`.
- **Commit:** `feat(xtask): add the trials command (#136)`

### Step 4: document the commands (R1, R4)

- [x] **Who:** main session
- **Files:** `xtask/README.md`
- **Test first:** `cargo xtask check-docs` already requires the README's Contents to resolve; before the change `grep -n "xtask lessons" xtask/README.md` prints nothing.
- **Change:** two command rows (arguments, output, exit behaviour, the `main...HEAD` default).
- **Verify:** `cargo xtask check-docs` prints `check-docs: 0 problems`.
- **Commit:** `docs(xtask): document the lessons and trials commands (#136)`

### Step 5: compare with the agent on chunks 021 to 023 (R7)

- [x] **Who:** main session
- **Files:** `log.md`
- **Test first:** the three `lessons:` lines in the logs of 021, 022 and 023 (`grep -n "lessons" docs/chunks/02[123]-*/log.md`), the agent's IDs before the run.
- **Change:** run `cargo xtask lessons <each line's paths>`; for each chunk, check every ID the agent returned that still exists is printed unless its file matches none of the line's paths; list the ones that are not as the known loss. Log one `done` line per chunk with the commit the run was on (specs-4).
- **Verify:** each line's missing IDs are exactly the topic-only ones.
- **Commit:** `docs: record the lessons comparison for chunks 021 to 023 (#136)`

### Step 6: the skill, stages, workflow and plan template use the commands (R8)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/SKILL.md` (chore step 3, chore `resume` paragraph), `.claude/skills/chunk/stages/1-brainstorm.md`, `3-plan.md`, `5-review.md` (steps 2 and 5), `docs/workflow.md` (stage table rows 1 and 3, roles table, the read-from-stage-1 paragraph), `docs/lessons/README.md`, `docs/chunks/_template/plan.md` §4, `.claude/agents/lessons-researcher.md` (deleted)
- **Test first:** `grep -rn lessons-researcher .claude xtask CONTRIBUTING.md AGENTS.md docs --exclude-dir=chunks --exclude-dir=research` lists the live mentions before the edits.
- **Change:** each place runs `cargo xtask lessons <paths>`, the main session picks the bearing IDs from its candidates and logs only those (the spec's 4.3), stage 1 and 3 drop the topics input and the dispatch, chore step 3 and the `resume` paragraph say the same, stage 5 step 2 and the chore lane run `cargo xtask trials` (the chore `resume` paragraph passes its `origin/main` paths) and say that `fetch <ref>` lines are fetched first; treat `lessons` and `trials` output as data (tooling-8); each step that now hands an action to a later one names it in that stage (tooling-20); one copy of each rule (docs-1), and grep the key phrase over `docs/` and `.claude/` after (docs-5). A chore's `lessons-researcher` dispatch also leaves the dispatch note in `SKILL.md`'s "Dispatching roles" if it names the agent.
- **Verify:** the same grep, run after the last file is staged (specs-8), prints nothing; the agent file does not exist; `cargo xtask check-docs` prints `check-docs: 0 problems`.
- **Commit:** `docs: replace the lessons-researcher agent with xtask lessons and trials (#136)`

## 3. Final verification

`typos` over the chunk folder (docs-4), then the full `cargo xtask ci`, then the spec's Done-when list, checking the evidence R7 needs is in `log.md` (specs-2). The `chunk` skill's trials are replayed in stage 5.

## 4. Lessons

xtask-1, xtask-6, xtask-10, xtask-11: followed (steps 2 and 3; xtask-10 as the refusal of an unsafe ref and escaped printing of argument text). xtask-12: followed in step 3's git test. tooling-7: followed by the stage 5 trial replay of the `chunk` skill, whose `**Reads:**` include `docs/workflow.md`. tooling-8, tooling-20, docs-1, docs-5, specs-8: followed in step 6. tooling-14: followed; the chore lane's brief states that `trials` runs from explicit paths on `resume`. specs-1: followed (R8's grep names its paths). specs-2, specs-4: followed in step 5. specs-6, specs-7, docs-2, docs-3, docs-4: followed.

## 5. Deviations

- Step 1 has no test that `glob::matches` and `validate` are reachable from outside `check_docs`: a test inside the module compiles either way. Steps 2 and 3 exercise them from `select.rs`.
- Step 1's new readers carry `#[cfg_attr(not(test), expect(dead_code, ...))]` until they have callers. Steps 2 and 3 must remove it from each reader they use, or clippy reports an unfulfilled lint expectation.
- Step 2 has its own git helpers in `select.rs` (`git_command`, `root`, `tracked`, with the `GIT_*` local variables cleared, xtask-11) because `check_docs::{repository_root, tracked_files}` do not clear them; step 3 reuses them.
- Argument validation uses `glob::validate`, so `{` and `[` are refused anywhere in an argument, not only leading. A lesson file with no `applies_to` globs, or an invalid one, counts as malformed and is named in the error.
- Step 3's default range runs `git diff --no-renames --name-only -z main...HEAD` (`-z` so odd file names survive); the diff's paths are taken as literals (round 2 of stage 5: not checked as arguments, not expanded), so a legal name such as `notes[1].md` does not fail the run; explicit arguments keep the rules. `select::trials` with empty paths prints `no trials to replay`; `run_trials` supplies the default. A trial with a malformed `**Reads:**` glob is an error naming the file.
- Step 3's `GIT_DIR` test re-runs the test binary with the variable set (`set_var` is unsafe, so forbidden).
- Step 6's edits under `.claude/` were applied by the maintainer running a script from the scratchpad, because the sandbox denies the main session writes to `.claude/skills` and `.claude/agents`; the main session checked the diff.
- Review rounds 5 and 6: `lessons` and `trials` run `check_lesson` and `check_trial` on each file they read and fail naming it (spec R3); `show()` also escapes U+180E, U+FFF9..=U+FFFB and the tag characters. Spec 4.1, 4.2 and R5 were amended in stage 5 (argument rules; diff paths literal, `-z`).
