# 026 plan: scale the chunk loop's ceremony to risk

- **Status:** Historical: executed in PR #157 (2026-12-18); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

All steps are documents and skill text, so the main session does them; no `builder` is dispatched. The rule is written once, in `docs/workflow.md` (step 1); every other file links to it ([docs-1](../../lessons/docs.md)). Order follows the links: the rule, the template, then the files that point at them, and the trial last, since it reads the final text of the skill and the workflow. "Test first" for a document is a grep or `check-docs` run that fails before the change. A new `Tier` mention outside `workflow.md` and the template is a link, not a restatement.

## 2. Steps

### Step 1: the light tier in the workflow (R1, R2)

- [x] **Who:** main session
- **Files:** `docs/workflow.md`
- **Test first:** `grep -c "light tier\|Tier" docs/workflow.md` prints 0.
- **Change:** a `### Light chunks` subsection after the simplify bullet in "The loop": the four conditions of spec 4.2 (with the pathspec, the file set and the rule-text list), promotion and no demotion, the table of 4.3 as prose or a table, the docs-only nit rule of 4.4 (replays unchanged), the #135 evidence of 4.1 (F.1: 13 of 14 M; 300 is provisional and re-read at the deletion pass), and that a research chunk and a chore are never light chunks. Status line amended: `chunk 026 (2026-12-17)`. The four waits, table and pause bullets are untouched (diff shows no changed line there).
- **Verify:** `grep -c "Tier\|light" docs/workflow.md` is above 0; `git diff -U0 docs/workflow.md` has no hunk in the stage table or pause bullets; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs: define the light chunk tier (#137)`

### Step 2: the template's `Tier` field (R3)

- [x] **Who:** main session
- **Files:** `docs/chunks/_template/spec.md`
- **Test first:** `grep -c "Tier" docs/chunks/_template/spec.md` prints 0.
- **Change:** `· **Tier:** full | light` after **Kind** in the header, and one sentence in the opening paragraph: a light spec leaves out §3, §6 (except the one line of spec 4.3), §7 and §11, and links to the workflow's rule; no restated conditions.
- **Verify:** `grep -rn "Tier" docs .claude --include=*.md` lists the template, the workflow rule, this chunk's documents and the links only; `cargo xtask check-docs`.
- **Commit:** `docs: add the tier to the spec template (#137)`

### Step 3: the panel's other copies (R4a)

- [x] **Who:** main session
- **Files:** `CONTRIBUTING.md`, and `.claude/agents/review-*.md` only if one says a reviewer always runs in a way the light tier contradicts
- **Test first:** `git grep -n "Always (build" CONTRIBUTING.md` prints the heading with no mention of a light chunk.
- **Change:** one sentence under "Always (build chunks)" saying a light chunk's panel is the one in the workflow, linked. Read each `review-*.md`; edit one only if it contradicts spec 4.3 (the agents take their scope from the brief, so none is expected to change); say in `log.md` which were read.
- **Verify:** `git grep -n "light" CONTRIBUTING.md` shows the link; `git diff --name-only` lists only the files edited; `cargo xtask check-docs`.
- **Commit:** `docs: point the review panel at the light tier (#137)`

### Step 4: the chunk skill (R4)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/stages/1-brainstorm.md`, `.claude/skills/chunk/stages/5-review.md`, `.claude/skills/chunk/SKILL.md`
- **Test first:** `grep -c "Tier\|light" ` over the three files prints 0 for each.
- **Change:** stage 1: after step 4's path list, set `Tier` from the paths and the four conditions (the pathspec single-quoted, [tooling-22](../../lessons/tooling.md)); say a research chunk is never light. Stage 5: a new step 0a (after the research paragraph) re-checks the tier on `main...HEAD`, promotes by editing the header and logging in one commit, never demotes; step 1 skips the simplify pass for a light chunk; step 2's reviewer list gets the light panel (`n/a: Markdown-only diff` for `review-code` and `review-conditional`, `review-security` only outside `docs/`); step 5 gets the prose-only re-review rule; the docs-only nit is fixed by the main session, replays unchanged. `SKILL.md`: `resume` step 4 reads `Tier` from the header when it decides stage 5 and says a promotion committed before the session died is already in the header; `chore` step 5 points at the nit rule. Each rule is a link to `docs/workflow.md`, not a copy ([tooling-20](../../lessons/tooling.md): stage 1 sets, stage 5 re-checks, each names the other).
- **Verify:** `grep -n "workflow.md#light" ` finds a link in each of the three files; `cargo xtask check-docs`; `cargo xtask trials` prints the trials that replay in stage 5 for these paths (recorded in `log.md`).
- **Commit:** `docs: make the chunk skill follow the light tier (#137)`

### Step 5: the deletion pass (R5)

- [x] **Who:** main session
- **Files:** `docs/maintainers.md`
- **Test first:** `grep -n "delete" docs/maintainers.md` prints nothing under "When a milestone completes".
- **Change:** the checklist item of spec 4.5, after the `/lessons-refresh` item: what to read (`cargo xtask metrics`, each chunk's tier from its spec header, its changed lines from `git show --shortstat`), the candidates (pauses, chunk and tier sizing including the 300-line figure, review kinds, enforcement), that each becomes an issue and nothing is deleted without the maintainer.
- **Verify:** `grep -n "delete" docs/maintainers.md` finds the item; `cargo xtask check-docs`.
- **Commit:** `docs: add a deletion pass to the milestone checklist (#137)`

### Step 6: the trial and the changelog (R7)

- [x] **Who:** main session (the trial agent is a fresh general-purpose agent, dispatched read-only)
- **Files:** `.claude/skills/chunk/trials/light-tier.md`, `CHANGELOG.md`
- **Test first:** `cargo xtask check-docs` fails if the trial file is malformed; the first fresh-agent run against the fixture is the test, and each guess it reports is a gap.
- **Change:** write the trial in the format of [.claude/README.md](../../../.claude/README.md#skill-trials) with the fixture cases of R7, fictional issue numbers ([tooling-7](../../lessons/tooling.md)), `Reads:` the workflow and the template. Run a fresh agent with the skill's own rules; append each gap as `G<k>`; fix gaps by editing the skill or workflow (a Deviation if it goes past the spec, [specs-7](../../lessons/specs.md)); run a fresh agent again after the fix. Then add the `026 (#137)` entry to `CHANGELOG.md`.
- **Verify:** the last fresh run reports no new gap, or each remaining one is `open` with a reason; `cargo xtask check-docs`; `cargo xtask trials` lists `light-tier` for the diff.
- **Commit:** `docs: trial the light tier and note it in the changelog (#137)`; gap fixes are their own `fix:` commits.

## 3. Final verification

`typos` over the chunk folder first ([docs-4](../../lessons/docs.md)), then `cargo xtask ci`, and the spec's Done-when list. `git diff --name-only main...HEAD` lists none of the paths of R6.

## 4. Lessons

- docs-1: followed. The rule has one copy in `docs/workflow.md`; the skill, the template and `CONTRIBUTING.md` link to it; step 4 greps the key phrase across `docs/` and `.claude/` before commit.
- docs-2: followed. The `Tier` field lives in the template only.
- docs-4: followed. `typos` runs over the chunk folder before the full `ci`.
- docs-5: followed. A rule changed here (the review panel) is re-applied in `CONTRIBUTING.md` and the skill, by grep.
- specs-6: followed. The spec's claims about #37 and chunk 007 were checked against the pull request and the log.
- specs-7: followed. A review fix that goes past the spec gets a Deviation or an amendment.
- tooling-7: followed. Step 6 trials the new lane, with a fresh run after each fix.
- tooling-14: followed. `resume` is a fixture case and says what a promotion committed before the session died leaves.
- tooling-20: followed. Stage 1 and stage 5 name each other's action; `SKILL.md` links both.
- tooling-22: followed. The pathspec in stage 1 is single-quoted, with the stop on a `'`, control character or leading `"`.

## 5. Deviations

Found by the first replay of the new trial (commit d40bd01); each is a clarification or an addition to spec 4.2 and 4.3, listed here as specs-7 asks:

- Condition 2: `README.md` and the other three names are the repository root files.
- Condition 3 at stage 1 uses the spec's estimated size, counted without the chunk folder and trial files.
- Promotion also deletes the `Light:` line and writes the sections a light spec left out, in the promotion commit `docs: promote chunk <NNN> to the full tier (#<issue>)`; a failing condition 4 is a stop-and-ask, not a promotion. Spec 4.2 says only that the header is set and the reason logged.
- "Prose only" no longer excludes a changed link target: a link repointed at the right anchor is prose only (spec 4.3 contradicted itself).
- Promotion is not an amendment; a decision the spec does not make is a stop-and-ask. A condition 4 stop ends once the spec is amended to name the edit (then promote). A docs-only nit is fixed by the main session only in a file the chunk's diff already changes; one elsewhere is a follow-up issue.
- Stage 5 step 0a runs on every entry to stage 5 (`resume` included) and after a fix that adds a file; a docs-only nit is fixed by the main session only in a file the chunk's diff already changes.

Found by the stage 5 reviews and the replays of the trial's fixes, rounds 1 to 3 (each goes past or corrects spec 4.2 to 4.4; the spec text stays as approved):

- Spec 4.2's pathspec `':!.claude/skills/*/trials'` excludes nothing; the rule uses `':!.claude/skills/*/trials/*'` (checked by running both on this branch).
- Stage 5 step 2: when no `review-conditional` perspective applies it is not dispatched and all four are recorded `n/a` (this holds in the full tier too).
- Stage 5 step 0a: in a light chunk a file outside `docs/` that a fix adds also gets `review-security`; step 0a runs after every fix commit, not only one that adds a file, and lists paths with `git -c core.quotePath=false`.
- Spec 4.4's docs-only nit applies to a Markdown nit; one in a Markdown file the diff does not change goes to a follow-up issue, any other file to a `builder` as before.
- Stage 2 re-checks the tier on the final spec's paths before approval.
- A fix commit after the reviews that edits `AGENTS.md`, `CONTRIBUTING.md` or anything under `.claude/`, `.github/` or `xtask/` gets a fresh `review-security` in every tier, a nit or prose-only fix included (review-security's finding, widened in round 2 to stage 6's list, and stage 6 and chore step 6 gained `CONTRIBUTING.md` to match; a broader "any file outside `docs/`" trigger is a follow-up, as it would change full chunks). A commit that only adds trial gap bullets, `*Closed:*` values or a `from` ref is exempt.
- The 300-line figure is described in `docs/workflow.md` as the midpoint of the 200 to 400 lines a Cisco/SmartBear study found effective, with Baum et al. 2019 cited separately for review effectiveness falling as size grows, unverified; spec 4.2 says only "review-size literature (Cisco/SmartBear)".
- A promotion after a fix commit, partway through review (round 3): spec 4.2 says promotion happens at the start of stage 5 and runs the full panel; the workflow's Promotion paragraph adds that mid-review it runs no simplify pass, dispatches the skipped reviewer kinds fresh, has `review-docs` and `review-spec` re-review their fixed findings (`review-spec` also the sections the promotion wrote), and takes the prose-only exemption from the fix that caused it only.
- Stage 2 and the grill skill: any failing condition at the grill sets `Tier: full`; there is no condition 4 stop there, since the spec names its own edits. A standalone `/grill` re-checks the tier too.
- Round 2 left one should-fix unfixed: the stage table row at `docs/workflow.md:15` still says simplify runs without exception; spec R6 forbids a hunk in the stage table. For the maintainer at the merge go-ahead.
- The deletion pass counts changed lines with the same exclusions as condition 3 (spec 4.5 says only "changed lines").
