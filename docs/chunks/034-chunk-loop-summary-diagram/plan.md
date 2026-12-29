# 034 plan: Chunk summary, glossary and comprehension check

- **Status:** Historical: executed in PR #215 (2026-12-24); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Template first, so the checker's tests can read it; then the checker (the only code); then the glossary and README rows; then the loop text, written once in `docs/workflow.md` and linked from the stage files (docs-1). The grill and stage 7 text change last because they depend on the workflow bullet. The checker works on the `(files, texts)` pair like `trials::check`, and reuses `markdown.rs` for headings if it gives level-2 headings and fence info; the builder decides how it counts words outside fences and HTML comments (a `pulldown-cmark` pass is the natural way).

## 2. Steps

### Step 1: summary template (R1)

- [x] **Who:** main session
- **Files:** `docs/chunks/_template/summary.md`
- **Test first:** none until step 2 (its R1 test reads this file); check now that `wc -w` of the text outside comments is under 300 and the five headings are in spec §4.1's order.
- **Change:** title `# <NNN>: <title> (summary)`, the five level-2 headings, an HTML comment under each saying what goes there, the line "link a term to `docs/glossary.md` on first use", and a placeholder `mermaid` fence.
- **Verify:** `grep -c '^## ' docs/chunks/_template/summary.md` prints 5 (run after `git add`, specs-8).
- **Commit:** `docs: add the chunk summary template (#207)`

### Step 2: the `check-docs` summary rule (R2, R3, R1's test)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/summary.rs` (new), `xtask/src/check_docs.rs` (`mod summary;` and one call in `check`), `xtask/README.md` (the `check-docs` row, docs-9)
- **Test first:** in `summary.rs`, fixture-tree tests (as `trials.rs` does), each seen failing before the code: missing summary (034), wrong headings (missing, extra, out of order), 301 words fail and 300 pass, words inside a fence and a comment not counted, no mermaid fence (a `rust` fence only), passing case; no problems for chunk 033, a spec whose status value starts `Dropped`, one starting `Superseded`, and `_template`; a test where `- **Status:** Draft (Dropped the old design)` or similar disagrees with a whole-line `starts_with` (xtask-6); the template read with `include_str!` under `docs/chunks/099-x/` reports nothing (R1). A cutoff constant `FIRST_CHUNK: u32 = 34`; the number is read as decimal (`034`, `100` and `1000` all parse).
- **Change:** as spec §4.3; messages name the path and the fix.
- **Verify:** `cargo xtask test` passes; `cargo xtask check-docs` reports 0 problems on this branch (034's own summary passes, R8).
- **Commit:** `feat(xtask): check-docs requires a chunk summary from chunk 034 (#207)`

### Step 3: glossary and README rows (R4)

- [x] **Who:** main session
- **Files:** `docs/glossary.md`, `docs/README.md`, `docs/chunks/README.md`
- **Test first:** `cargo xtask check-docs` fails once a README links `glossary.md` before it exists; write the README links first and see the failure, then the glossary.
- **Change:** glossary terms and definitions, each checked against the document it links (specs-6); a contents row in `docs/README.md`; `summary.md` in the `docs/chunks/README.md` contents and template list.
- **Verify:** `cargo xtask check-docs` reports 0 problems; `grep -rn glossary docs/README.md` finds the row.
- **Commit:** `docs: add the glossary (#207)`

### Step 4: loop text (R5, R6)

- [x] **Who:** main session
- **Files:** `docs/workflow.md` (one new bullet in "The loop", outside the stage table and the pause bullets), `.claude/skills/chunk/stages/1-brainstorm.md`, `stages/2-grill.md`, `stages/7-close-out.md`, `.claude/skills/grill/SKILL.md` (step 5, before the approval request, for a chunk spec only), `docs/chunks/README.md` if step 3 left something
- **Test first:** `cargo xtask check-docs` passes before and after; the check that can fail is the read in Verify.
- **Change:** the workflow bullet holds the rule once (summary timing, when to explain, 2 or 3 questions with at least one application question, log as a `decision` line, record only; merge-wait questions asked in the stage 7 step 4 message and committed before the go-ahead; chores and amendments excluded). Each stage file links it and names its step; stage 1 copies the template, stage 7 step 3's close-out commit updates the summary (tooling-20: the action handed to stage 7 has its step there).
- **Verify:** `git diff` shows the stage table, the pause bullets, `AGENTS.md` and the `SKILL.md` wait list unchanged (R6); `grep -rn 'summary.md' .claude/skills docs/workflow.md` finds each of stages 1, 2, 7 and the grill.
- **Commit:** `docs: add the summary and comprehension check to the chunk loop (#207)`

## 3. Final verification

`cargo xtask ci`, and the spec's Done-when checklist. Each trial `cargo xtask trials` names for the diff (the `chunk` and `grill` skills changed) is replayed in stage 5 (specs-11: the replays are listed in the log), and gaps are closed.

## 4. Lessons

- docs-1: followed (one copy in the workflow bullet; wait texts untouched)
- docs-2: followed (the summary format lives in the template)
- docs-4: followed (run `typos` over the chunk folder before the full CI)
- docs-9: followed (README row in step 2's commit)
- specs-1: followed (the R3 check names the paths it exempts)
- specs-6: followed (glossary definitions checked against their sources)
- specs-7: followed (a review fix that changes a stated rule gets a Deviation)
- specs-11: followed (replays listed, R7's verdict is already logged)
- tooling-7: followed (trial replays in stage 5)
- tooling-20: followed (stage 7 step for the close-out update)
- xtask-6: followed (test where the naive and specified status readings disagree)
- xtask-16, xtask-20: none apply (the check reads no `applies_to`, parses no text a skill writes)

## 5. Deviations

- Spec §4.4 listed `.claude/skills/chunk/SKILL.md` among the files edited; it is not edited. The stage files carry the text, and the claim commit still copies only `spec.md` and `log.md`, so the `resume` "One" check stays valid. Cost: from chunk 035 a branch fails `check-docs` from the claim until stage 1 step 6 commits `summary.md`. Chosen by the maintainer in the stage 5 review (spec review and code review both raised it); §4.4 amended to match (specs-7).
- Spec §4.5 showed the logged comprehension text in double quotes, which run backticks and `$(...)`. Amended to the single-quoted form (security review, round 2), as `docs/workflow.md` and the two skill files now say (specs-7).
