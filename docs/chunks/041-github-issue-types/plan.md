# 041 plan: Use GitHub issue types in place of the type labels

- **Status:** Accepted (2026-12-28). Plan statuses: `Draft (date)`, `Accepted (date)`, `Historical: executed in PR #n (date); the spec and the code are authoritative`.
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.md](log.md).

## 1. Approach

No product code, so every step is the main session's (documentation, skills, configuration). Order: confirm the `gh` commands, then the label declarations and templates, then the docs, then the skills and the workflow, then the backfill last, while the labels still exist. The `gh` writes run alone, in plain form, with body files in the scratchpad (tooling-30). The `type:` key is cited from GitHub's documentation, fetched from the publisher's site, not run.

## 2. Steps

### Step 1: confirm the gh commands (R6)

- [x] **Who:** main session
- **Files:** `docs/chunks/041-github-issue-types/log.md`
- **Test first:** run `gh issue create --type Task` on one throwaway issue titled "041 throwaway: delete me"; expect `gh issue view <n> --json issueType` to print `Task`. If the flag is rejected, stop and amend the spec.
- **Change:** run `gh issue edit <n> --type Bug`, read it back with `gh issue list --state open --limit 1000 --json number,issueType`, then close the issue. Log each command's output (`cargo xtask log done`). Fetch GitHub's documentation page for issue form syntax and log the `type:` key's exact form and URL.
- **Verify:** the log holds the outputs; the throwaway issue is closed.
- **Commit:** `docs: log the issue type command checks (#246)`

### Step 2: labels and templates (R1, R2)

- [x] **Who:** main session
- **Files:** `.github/ISSUE_TEMPLATE/{bug_report,feature_request,infrastructure,research_question}.yml`, `infra/github/index.ts`
- **Test first:** `grep -c '^type:' .github/ISSUE_TEMPLATE/*.yml` prints 0 for the four forms today; `grep -nE 'name: "(bug|enhancement|infrastructure|documentation)"' infra/github/index.ts` finds four lines.
- **Change:** per spec §4.3; update the two comments in `index.ts` that name the removed labels; `research_question.yml` keeps `labels: ["research"]`.
- **Verify:** the greps above now print `type:` for each form and no line in `index.ts`; `cargo xtask ci --quick`.
- **Commit:** `ci: set issue types in the forms and drop the type labels (#246)`

### Step 3: docs (R4)

- [x] **Who:** main session
- **Files:** `CONTRIBUTING.md`, `docs/maintainers.md`, `docs/workflow.md`
- **Test first:** `grep -rnE 'type label|`(bug|enhancement|infrastructure|documentation)`' CONTRIBUTING.md docs/maintainers.md docs/workflow.md` lists the lines to change.
- **Change:** the template table and `--type` advice in CONTRIBUTING.md; "Issue tracking" in maintainers.md (the type is native, `research` a label, the 2026-12-28 rollout order: backfill, merge, `pulumi up`); vocabulary and "Classification" in workflow.md.
- **Verify:** the grep prints no label-as-type use; `cargo xtask check-docs`.
- **Commit:** `docs: describe issue types instead of type labels (#246)`

### Step 4: triage skill (R5)

- [x] **Who:** main session
- **Files:** `.claude/skills/triage/SKILL.md`, `.claude/skills/triage/trials/inbox.md`
- **Test first:** read steps 3 and 4: both name a type label and neither names `gh issue edit --type`.
- **Change:** step 3 per spec §4.3 (keep a set type unless it contradicts the issue, propose one for a null type, `research` stays a label); step 4's write list gains `gh issue edit <n> --type <type>`; add the issue type to the trial's fixture list; leave G6's `*Closed:*` to the close-out step once the fixing commit exists.
- **Verify:** `cargo xtask check-docs`; replay of the triage trial in stage 5.
- **Commit:** `docs(triage): set the native issue type (#246)`

### Step 5: issue creators and the nightly workflow (R7)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/SKILL.md`, `.claude/skills/chunk/stages/7-close-out.md`, `.github/workflows/nightly.yml`
- **Test first:** `grep -n 'issue create' .github/workflows/nightly.yml .claude/skills/chunk/SKILL.md .claude/skills/chunk/stages/7-close-out.md`; none passes `--type`.
- **Change:** `--type Task` (or `Bug`/`Feature` where the work is one) in the chunk skill's issue creation and stage 7's follow-ups; in nightly.yml a `gh issue edit "$number" --type Task || echo "::warning::..."` after creation, with the number read back from the create output.
- **Verify:** `cargo xtask ci --quick`, then `cargo xtask check-workflows`; stage 5 replays the chunk skill trials `cargo xtask trials` selects.
- **Commit:** `ci: set the issue type where issues are created (#246)`

### Step 6: backfill the open issues (R3)

- [x] **Who:** main session, after a fresh check that every open issue is the maintainer's and has exactly one of the five labels
- **Files:** `docs/chunks/041-github-issue-types/log.md`
- **Test first:** `gh issue list --state open --limit 1000 --json number,issueType --jq '[.[] | select(.issueType == null)] | length'` prints the open issue count (51 now, plus the throwaway if open).
- **Change:** one `gh issue edit <n> --type <type>` per issue by §4.1, each alone and in plain form; skip and report any issue failing the check. Log the count per type.
- **Verify:** the first command prints `0`.
- **Commit:** `docs: log the issue type backfill (#246)`

## 3. Final verification

`cargo xtask ci`; the spec's Done-when checklist, leaving the post-merge `pulumi up` to the maintainer.

## 4. Lessons

- tooling-7: followed (the triage and chunk skill trials are replayed in stage 5 and G6 recorded).
- tooling-8: followed (issue text stays data in the triage step).
- tooling-10: followed (`--limit 1000` on every list).
- tooling-12: followed (backfill only for the maintainer's own issues).
- tooling-13: followed (triage names what to do with a null type).

## 5. Deviations

- Review round 1 found two issue creators the spec's §4.3 list left out: the lessons-refresh skill ("open an issue to bring the code in line") and the route for another author's issue in `docs/maintainers.md`. Both now name `--type`, in the same direction as the spec's rule that every issue creator sets a type.
