# 042 plan: move the chunk metrics out of log.md into metrics.toml

- **Status:** Historical: executed in PR #254 (2026-12-28); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The reader, the writers, the templates, the fixtures, the `check-docs` rule and the conversion of every chunk folder land in one commit (step 1): `append_entry` appends at the end of the file, so it must not meet an unconverted log (a block would end up above the new entries), and a half-converted tree has two formats. The documents (step 3), the skills (step 4) and the trial replays (step 5) follow, each its own commit. The before and after comparison of `cargo xtask metrics` (R6) is step 2, so it has its own evidence.

Choices the spec leaves to implementation: the writers keep their line-based rules and take the whole text of `metrics.toml` where they took the block's span, so `block_span` and `block_lines` become "the whole file" and `table_lines` is unchanged in behaviour; the symlink refusal and lock helpers `log.rs` has for `log.md` take the file name as an argument and are reused (xtask-18), not copied. The conversion script is written in the scratchpad (`$TMPDIR`), run once and not committed.

**While step 1 is in progress, no `cargo xtask log` call is made** (the builder puts its log lines in its report): until the conversion has run, an appended entry would land after the block of this chunk's own log.

## 2. Steps

### Step 1: reader, writers, templates, rule and conversion (R1 to R7)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs`, `xtask/src/metrics.rs`, `xtask/src/check_docs.rs` and `xtask/src/check_docs/templates.rs`, the test fixtures embedding a block in `xtask/src/close_out.rs`, `pr_body.rs`, `chunk_status.rs` and `xtask/tests/log_concurrent.rs`, `xtask/fixtures/metrics-template.txt` (new) and `log-template.txt`, `docs/chunks/_template/metrics.toml` (new) and `docs/chunks/_template/log.md`, every `docs/chunks/<NNN>-*/log.md` and a new `metrics.toml` in each of those folders (this chunk's included).
- **Test first** (all fail before the change; one test per row of §8):
  - R2: for each of `set`, `add`, `ids add`, `tokens` on the metrics fixture, the edit changes only the targeted line (the tests of today's block edits, moved to the file text); a missing file, a symlinked file and a symlinked folder each fail with the target unchanged (xtask-18); CRLF copies of every edit input (xtask-2).
  - R3: `append_entry` on a log with no heading, LF and CRLF, with and without a trailing line break, and with a stray `## Metrics` line in an entry; `show` does not stop at that line.
  - R4: `parse_metrics` over the template, over a table with a wrong type, over an empty file (every cell `None`, the note "rounds are missing or unreadable"), and a chunk folder without the file (`-` cells, note `no metrics.toml`); a log carrying a stale block is not read.
  - R1 and R7: `check-docs` unit tests on the metrics template with a key removed, with the file missing, and with a failing operation; a test that `_template/log.md` text has no `## Metrics` heading and no toml fence.
  - Round trip (xtask-20): each text the writers accept is read back by `parse_metrics` and counted.
- **Change:** as spec 4.1 to 4.5. Then the conversion script (4.5), run over every chunk folder; the commit holds the script's output only.
- **Verify:** `cargo xtask test` passes. `cargo xtask check-docs` prints `0 problems`. `grep -rEn '^## Metrics$|^```toml$' docs/chunks/*/log.md` prints nothing (it covers every chunk's `log.md` and the template's, R5). `for d in docs/chunks/[0-9]*/; do test -f $d/log.md && test ! -f $d/metrics.toml && echo $d; done` prints nothing. `cargo xtask metrics` runs.
- **Commit:** `feat(xtask): keep the chunk metrics in metrics.toml (#252)`

### Step 2: compare `cargo xtask metrics` before and after (R6)

- [x] **Who:** main session
- **Files:** `docs/chunks/042-metrics-toml/log.md`
- **Test first:** n/a; the before output is `main`'s, saved in the scratchpad (`metrics-before.txt`, made at `8d4c053`).
- **Change:** run `cargo xtask metrics` on step 1's commit into a scratchpad file; compare the table rows cell by cell (the notes block apart); the differences must be chunk 013's metrics cells and nothing else. Log one `done` line with the commit it ran on, 013's before and after cells and the note changes.
- **Verify:** `diff` of the two files' table rows shows only the row of 013.
- **Commit:** `docs: record the metrics before and after comparison (#252)`

### Step 3: the documents (R8)

- [x] **Who:** main session
- **Files:** `docs/workflow.md` (the `log.md` bullet), `docs/maintainers.md` (the deletion-pass line), `docs/chunks/README.md`, `docs/README.md`, `CONTRIBUTING.md`, `xtask/README.md` (the `metrics`, `tokens` and `log` rows and the `fixtures/` line; docs-9)
- **Test first:** `grep -rn 'Metrics block\|## Metrics\|metrics block' <these files>` lists the lines to change.
- **Change:** each names `metrics.toml` and loses "last section", "heading" and "fence" wording; the lists of a chunk folder's files gain `metrics.toml`. `docs/chunks/README.md` also gains a "Metrics" section (anchor `#metrics`) holding, once, the definitions the old template comment carried (a count is a distinct finding summed over all rounds of a reviewer kind; `lesson_covered` and its `covered: <lesson-id>` IDs; `[simplify]`; the `[tokens]` tables from `cargo xtask tokens <NNN>`); the two-line header of `metrics.toml` links to it (spec 4.1, amended after approval).
- **Verify:** the same grep prints nothing in these files; `cargo xtask check-docs` prints `0 problems`; `typos` over the chunk folder (docs-4).
- **Commit:** `docs: describe metrics.toml in the workflow and READMEs (#252)`

### Step 4: the skills (R8)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/SKILL.md` (claim step 3 copies three files; `resume`'s claim checks), `.claude/skills/chunk/stages/5-review.md`, `.claude/skills/chunk/stages/7-close-out.md`, `.claude/skills/grill/SKILL.md` (the step 2 heading check and the step 4 sentence about it go)
- **Test first:** `grep -rn -i 'metrics' .claude/skills/chunk/SKILL.md .claude/skills/chunk/stages .claude/skills/grill/SKILL.md` lists the lines (tooling-23: each step that reads or names the block).
- **Change:** as above. `.claude/settings.json` is not edited.
- **Verify:** the grep shows only mentions of `metrics.toml`, the `cargo xtask metrics` command and `log metrics`; `cargo xtask check-docs` prints `0 problems` (its trial rules apply to skill edits; paths in commands quoted as tooling-22 says).
- **Commit:** `docs(skills): read and write metrics.toml in the chunk and grill skills (#252)`

### Step 5: replay the trials and close G7 (R9)

- [x] **Who:** main session (the replays are `trial-replay` agents)
- **Files:** `.claude/skills/grill/trials/draft-spec.md`, `.claude/skills/chunk/trials/chore-lane-m02.md` and any other trial `cargo xtask trials` prints for the changed skill files, gaps appended as `.claude/README.md` says
- **Test first:** `cargo xtask trials '<each changed skill path>'` lists the trials; a replay at step 4's commit reports G7 `closed` or a gap with the reason.
- **Change:** record each result; set G7's `*Closed:*` to step 4's commit (reachable once on `main`; the `from` ref as stage 7 step 3 says); gaps found go to the trial file and are fixed in the skill text.
- **Verify:** each replay's one-line result is logged; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs: replay the skill trials and close grill gap G7 (#252)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist: a new chunk's `metrics.toml` is edited by `log metrics` and `log metrics tokens` (step 1's tests and a run on this chunk); no `log.md` has a block (step 1's grep); the before and after comparison (step 2); the documents and skills (steps 3 and 4) and G7 (step 5).

## 4. Lessons

- docs-2: followed; the metrics format has one copy, the template `_template/metrics.toml`.
- docs-9: followed; step 3 updates the `xtask/README.md` rows in the same change.
- specs-6: followed; the grill corrected R7's claim about fixtures against chunk 040's spec.
- specs-11: followed; the before and after run (step 2) and the replays (step 5) have their own steps.
- tooling-7: followed; step 5.
- tooling-22: followed; paths given to `cargo xtask lessons` and `trials` are quoted.
- tooling-23: followed; step 4 lists every skill step that names the block.
- xtask-1: followed; the repository root comes from `metrics::repository_root`.
- xtask-2: followed; CRLF copies in step 1's tests.
- xtask-18: followed; symlink refusals and tests for `metrics.toml`.
- xtask-20: followed; the round-trip test of step 1.
- xtask-26: followed; the `None` fields of `parse_metrics` stay checked.

## 5. Deviations

- **Header comment (after approval).** `metrics.toml` has a two-line header and the definitions live once in `docs/chunks/README.md#metrics` (spec 4.1 and 4.5 amended; plan step 3 writes the section), at the maintainer's request.
- **Step 1 test-first.** The builder wrote the code before the tests; a second pass ran a mutation check per new test group (each killed) and fixed one hollow test.
- **G21 (step 5 replay of `light-tier`).** `changed.rs` now counts `docs/chunks/<NNN>-<slug>/metrics.toml` as docs-only, with tests and a clause in workflow condition 2; without it no chunk could be light. Maintainer approved the narrow rule.
- **G22 and G23 (step 5 replay of `light-tier`, fixed in af84afd).** Stage 1 step 4 leaves the lessons glob `docs/chunks/**` out of the tier check, and stage 5 step 2 and the workflow's light column record `n/a: docs-only diff` where they said `n/a: Markdown-only diff`; both follow from every chunk's diff now holding `metrics.toml`, the same cause as G21. No separate approval is logged; the maintainer sees them in the pull request.
- **G29 (step 5 replay of `review-replay`).** `resume` copies the template into a claimed folder that lacks `metrics.toml`. Maintainer approved.
- **Pre-042 claims stop instead of copying (rounds 2 to 6 of stage 5; narrows G29).** `resume` on a branch claimed before this chunk stops and reports when the branch lacks `docs/chunks/_template/metrics.toml` and is not on origin, and gives the delete-and-run-`next` advice only when the guard holds; it copies the template only when the branch is on origin and holds it. Copying and then rebasing made the guard stop (G28), so the copy rule of G29 was cut back. G24 to G30 were found and closed in the `light-tier`, `chore-lane-m02` and `review-replay` trials. The maintainer should confirm that narrowing.
- **No fresh review of the last fix.** `642293a` (one sentence in `.claude/skills/chunk/SKILL.md`) edits `.claude/` and has no fresh `review-security` or trial replay, which stage 5 step 5 asks for. Review stopped after round 6 because the maintainer called it overkill. `check-docs` and the full `cargo xtask ci` pass at it.
