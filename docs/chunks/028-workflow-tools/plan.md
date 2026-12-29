# 028 plan: Workflow tools: chunk status, close-out, pr-body and a quiet CI wait

- **Status:** Historical: executed in PR #168 (2026-12-18); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Pure functions on strings and plain structs first, a thin IO layer after, as `log.rs` does. `log review` lives in `log.rs` and reuses its parse, validation and locked append. The other three commands are new modules (`chunk_status.rs`, `close_out.rs`, `pr_body.rs`) that find the chunk with `log::find_chunk_folder` and use `log`'s symlink refusal and locked edit, made `pub(crate)` where they are private. Spec and plan status lines are set with the function `log::set_status` already uses for `log.md`, generalised to take the file (a builder checks it works on all three files' header line; if the line formats differ, one small parser per file kind). Git runs through `metrics::git_command` (clears `GIT_*`, xtask-11). Nothing calls `gh`.

The `.claude/skills/**` and `.claude/settings.json` edits cannot be written by an agent: the main session builds them in a scratch repository and delivers `skill-edits.patch` (step 6); the maintainer applies it (step 7).

## 2. Steps

### Step 1: `log review` (R1)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs`, `xtask/README.md` (the `log` row)
- **Test first:** in `log.rs` tests: `parse_accepts` a `log review review-code 0/2/3` and with text and `--chunk`; `parse_rejects` an unknown agent, `0/2`, `a/b/c`, `0/2/3/4`, a negative count, a missing counts argument, `--attach`; `review_entry` returns the `done` text `review review-code 0/2/3: <text>`; a run against a scratch chunk appends exactly one line and a rejected call writes nothing. Fails: no `review` subcommand (compile error, then wrong text).
- **Change:** `Args::Review(Review { agent, counts, text, chunk })`; `parse_review`; `review_entry` builds the text and goes through `validate_entry("done", ..)`; `run_review` appends with `append_to_file`. The seven agent names are one `const REVIEW_AGENTS`.
- **Verify:** `cargo xtask test -- log` passes; `cargo xtask clippy`.
- **Commit:** `feat(xtask): add log review (#161)`

### Step 2: `chunk status` (R2, R3)

- [x] **Who:** builder
- **Files:** `xtask/src/chunk_status.rs` (new), `xtask/src/main.rs` (`mod`, `Command::Chunk`, parse for `chunk status [--chunk NNN]`, and the existing tests that list the modules), `xtask/src/log.rs` (visibility), `xtask/README.md` (row and Contents)
- **Test first:** `infer_stage(Facts) -> String` is pure: one test per rule of spec §4.2 in order (Draft; Accepted without plan; unticked steps; all ticked without a `review` line; with one; Implemented with Historical; Implemented without Historical; an unmatched state gives `unknown: ...`), including a legacy free-text review line not counting. A scratch git repository test (as `log.rs` tests build, `$TMPDIR`, xtask-12) checks the printed keys, that a non-matching branch name prints `stage: unknown` and no `gh` command, that `uncommitted` tags a path named in an unticked plan step `step N` and others `stray`, and that the working tree is byte-identical before and after (R2). A CRLF `log.md` and a symlinked folder test. Fail: module missing.
- **Change:** `Facts` gathered by one function (spec status word and date, `Tier`, plan steps `- [ ]`/`- [x]` and their `**Files:**` lists, `review` log lines via `log::show` with tag `done`, log status, `git status --porcelain`, `git rev-list --count`, `git ls-remote --heads origin <branch>`), `infer_stage`, `print`. The plan commit is the last commit whose subject starts `docs: add the` and ends with `plan (#<issue>)`; `commits` counts since it, else since `main`. The `gh` command is `gh pr list --head <branch> --state all --limit 1000 --json number,state,isCrossRepository,headRefOid`, printed as one line.
- **Verify:** `cargo xtask test -- chunk_status`; `cargo xtask chunk status` run on this branch prints every key and `stage: 4` once the plan is ticked, `stage: 3`-or-later before.
- **Commit:** `feat(xtask): add chunk status (#161)`

### Step 3: `close-out` (R4, R5)

- [x] **Who:** builder
- **Files:** `xtask/src/close_out.rs` (new), `xtask/src/main.rs`, `xtask/src/log.rs` (visibility), `xtask/README.md`
- **Test first:** pure tests for the three status strings and for idempotence (a second run with the same `--pr` and a later date leaves each line unchanged; a different `--pr` rewrites it); report tests for an unticked done-when item without a note, a `CHANGELOG.md` without the `- <NNN> (#<issue>)` line, an empty Deviations section, and a trial whose `**Recorded:**` commit is in the branch and lacks `from pull/<n>/head`; a scratch-repo test that the diff of the three files is one line each; a symlinked folder and a symlinked `spec.md` are refused with nothing written; exit non-zero when a status line is missing. Fail: module missing.
- **Change:** `close_out::run(chunk, pr)`; the date is today UTC (`log::format_stamp` date part); reports are printed as `todo:` lines and do not change the exit status (R5).
- **Verify:** `cargo xtask test -- close_out`; a copy of chunk 027's folder in the scratchpad run through it (R9, logged in step 8).
- **Commit:** `feat(xtask): add close-out (#161)`

### Step 4: `pr-body` (R6)

- [x] **Who:** builder
- **Files:** `xtask/src/pr_body.rs` (new), `xtask/src/main.rs`, `xtask/README.md`
- **Test first:** pure tests: `reviews(log_lines)` keeps only `review` entries (a `done` line that merely contains the word does not count) and escapes a control and a bidi character in `<text>`; `lessons(commit_bodies)` keeps the ID or file and the outcome word of a `Lesson-outcome:` trailer, lists an unparsable one as `<hash> unparsed`, and never prints an `@` or `Closes #` from a trailer; the header lines come from the spec header. Fail: module missing.
- **Change:** prints Markdown to standard output: `Chunk`, `Kind`, `Spec`, `Plan`, flat `Reviews`, `Lessons`, and a placeholder comment for Walkthrough and Follow-ups. Trailers are read from `git log --format=%H%x1f%B%x1e main..HEAD`.
- **Verify:** `cargo xtask test -- pr_body`; `cargo xtask pr-body 028` on this branch.
- **Commit:** `feat(xtask): add pr-body (#161)`

### Step 5: documentation (R8)

- [x] **Who:** main session
- **Files:** `docs/workflow.md` (the `log.md` bullet: `log review`; the after-go-ahead bullet: the background CI wait), `docs/chunks/_template/log.toml` (comment: the review line format), `xtask/README.md` (the Contents line names the three modules and chunk 028), `CHANGELOG.md` (entry `028 (#161)`)
- **Test first:** `cargo xtask check-docs` stays green; before the edit, `grep -n 'watch' docs/workflow.md` finds no CI-wait text.
- **Change:** as listed; the changelog entry says the skill patch and allow rules need the maintainer (as 027's did).
- **Verify:** `cargo xtask check-docs`, `cargo xtask typos`.
- **Commit:** `docs: describe the workflow tools (#161)`

### Step 6: the skill, trial and settings patch (R10)

- [x] **Who:** main session
- **Files:** `docs/chunks/028-workflow-tools/skill-edits.patch` (new)
- **Test first:** `git apply --check` of the patch on a clean checkout of `main` fails before it is written (no file); after, passes.
- **Change:** in a scratch repository holding copies of the files at the same relative paths, edit: `.claude/skills/chunk/SKILL.md` (`resume` steps 1, 3, 4: start from `cargo xtask chunk status`; keep step 2's checks), `stages/5-review.md` step 7 (`log review`), `stages/7-close-out.md` steps 2, 3 and 5 (`pr-body`, `close-out`, background `gh pr checks <n> --required --watch`, read exit status and the last 15 lines, then the SHA), `.claude/skills/chunk/trials/light-tier.md` (G16 recorded, Scenario C changed to `chunk status`), `.claude/settings.json` (three allow rules, nothing else); `git diff` there is the patch. Every step and agent brief that read the review results by a text search is listed and changed (tooling-23). Say in the patch's header comment (a plain-text file) that it is the maintainer's to apply.
- **Verify:** `git apply --check docs/chunks/028-workflow-tools/skill-edits.patch` exits 0 on this branch; `grep -rn 'no Reviews recorded\|--tag done' .claude/skills docs/workflow.md` after applying shows no stale text.
- **Commit:** `docs: add the skill edits patch (#161)`

### Step 7: maintainer applies the patch

- [x] **Who:** main session, with the maintainer
- **Files:** those of step 6
- **Test first:** `git apply --check` exits 0 before.
- **Change:** ask the maintainer to run `git apply docs/chunks/028-workflow-tools/skill-edits.patch` (typed with `!`), then `cargo xtask check-settings` and `cargo xtask check-docs`; the main session reads the diff against the patch and commits it.
- **Verify:** `cargo xtask check-settings`, `cargo xtask check-docs`, `git diff --stat` equals the patch's file list.
- **Commit:** `docs: move the chunk skill onto the workflow tools (#161)`

### Step 8: runs against chunk 027 (R9)

- [x] **Who:** main session
- **Files:** `log.md` entries only
- **Test first:** none (evidence step); each run states the commit it ran on (specs-4).
- **Change:** `cargo xtask chunk status --chunk 027`, `pr-body 027`, and on a scratchpad copy of 027's folder `log review` and `close-out` (real output, captured; specs-10), logged with `cargo xtask log done` and `--attach` for long output.
- **Verify:** the log entries exist; `cargo xtask log show --tag done --tail 4`.
- **Commit:** `docs: log the runs against chunk 027 (#161)`

## 3. Final verification

`cargo xtask ci`; the spec's Done-when list. R7 (the background `gh pr checks --watch` on a live pull request) is run at close-out on this chunk's own pull request, its size and exit recorded in `log.md` and pushed with the close-out commit.

## 4. Lessons

- docs-2: followed (the review line format goes in the log template, step 5).
- docs-9: followed (README rows land in the step that adds each command).
- specs-3: followed (one test per stage rule, step 2).
- specs-6: followed (the cold read checked the claims against the code).
- specs-10: followed (step 8 uses real output from 027).
- tooling-8: followed (`pr-body` keeps only structured fields from trailers).
- tooling-16, tooling-17: followed (nothing runs `gh` or leaves the sandbox).
- tooling-20, tooling-23: followed (step 6 lists each reader of review results).
- tooling-22: followed (paths quoted when passed to commands).
- xtask-1, xtask-11: followed (repo root and git environment as `log.rs`).
- xtask-6, xtask-16, xtask-17: followed (a test per branch; no second lenient reader; git-printed names as literals).
- xtask-10, xtask-18: followed (escaping; symlink refusal).

## 5. Deviations

- Step 1: the plan's verify form `cargo xtask test -- <filter>` is rejected (`unknown flag '--' for 'test'`). Steps 1 to 4 verify with `cargo test -p xtask --bin xtask <filter>` instead; the same applies to their verify lines.
- Step 2: `chunk status` also prints a `gh:` line (the command, as its own key), prints `origin: unknown (...)` when `git ls-remote` fails (it does in the sandbox), and treats a plan step without a checkbox line as an error.
- Step 3: `close_out::run` takes `&Args` (a testable `close_out_in(root, args, today)` underneath). A done-when item has a note when it holds a non-empty `( ... )` group. A status line already holding this PR keeps its date only if it matches the exact shape with a `YYYY-MM-DD` date. All three files are checked before any is written. A malformed trial or a symlinked `CHANGELOG.md` fails the run before any status is written (review round 1 moved those checks ahead of the writes). `chunk_status.rs` helpers made `pub(crate)` for reuse.
- Step 2 (review round 1): spec 4.2 calls `chunk status` offline; it is not, because `origin` runs `git ls-remote` (it prints `unknown (<error>)` where that fails). The README says so; the spec text stands as approved.
- Step 5 (review round 1): `pr-body` writes `@` and `#` (and, after the review fixes, `<`, `!`, `[`, `]`, `:`) in review text as `\u{...}`, more than spec 4.4's "no mention or closing keyword"; it is the defence for tooling-8.
- Step 4: the builder wrote tests and code in one pass, so the tests were never seen failing first; it mutation-checked them instead (five mutations caught, one added test case after a survivor). The Chunk line reads `- Chunk: <folder> (issue N)`; the author adds `Closes`.
- Step 6: gap G16 is recorded with `*Closed:* open`, since its fixing commit (step 7's) does not exist when the patch is written; step 7 ends with the maintainer setting that value, a second edit under `.claude/skills`.
