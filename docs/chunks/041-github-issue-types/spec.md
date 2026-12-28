# 041: Use GitHub issue types in place of the type labels

- **Status:** Accepted (2026-12-28). Spec statuses: `Draft (date)`, `Accepted (date)`, `Accepted (date). Amended (date): <sections changed> (approved by the maintainer)`, `Implemented (PR #n, date; set in the chunk's own pull request, in the close-out commit pushed as soon as the PR is open)`, `Superseded by <link> (date)`, `Dropped (reason, date)`.
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #246, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 120 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

Every issue carries exactly one of five type labels (`bug`, `enhancement`, `infrastructure`, `documentation`, `research`); "exactly one" is a convention `/triage` polices, and the `infrastructure`/`documentation` line is unclear (triage trial gap G6). This chunk moves the type to GitHub's native single-valued issue type (`Task`, `Bug`, `Feature`, already enabled on the repository), keeps `research` as a flag label, removes the four other labels, and backfills the type on the 51 open issues (none has one today). At the end `gh issue list --state open --json issueType` shows no null and `gh label list` shows none of the four labels.

## 2. Goals and non-goals

Goals: the mapping of §4.1 is the only classification of an issue's kind; every template, doc, skill and workflow that names the labels names the type instead; the four labels are gone from `infra/github/index.ts` and from the repository.

Non-goals (from the issue): custom issue types or managing types from Pulumi; making chunk, chore or tracking issues types (they stay derived from Size, `research` and sub-issues); changing how a chunk or chore is chosen. Also out: retyping closed issues (see §4.4, my call).

## 4. Reference-level design

### 4.1 Mapping

| Label today | Native type |
|---|---|
| `bug` | `Bug` |
| `enhancement` | `Feature` |
| `infrastructure`, `documentation` | `Task` |
| `research` | `Task`, and the `research` label stays |

### 4.2 Confirm first

Before any edit, the plan runs and records (in `log.md`): `gh issue create --type`, `gh issue edit --type` and the read field (`gh issue view` and `gh issue list` with `--json issueType`) against one throwaway issue in the chunk's own name, closed afterwards. The issue-form `type:` key is cited from GitHub's documentation (forms are read only from the default branch, so it cannot be run from the chunk branch); it is checked after merge by the maintainer filing an issue from a form, and a wrong key is a follow-up fix. The throwaway issue is covered by the maintainer's approval of this spec.

### 4.3 Edits

- `.github/ISSUE_TEMPLATE/`: `bug_report.yml` sets `type: Bug`, `feature_request.yml` `type: Feature`, `infrastructure.yml` `type: Task`, `research_question.yml` `type: Task`; each drops its type label from `labels:` except `research_question.yml`, which keeps `labels: ["research"]`.
- `infra/github/index.ts`: remove `bug`, `enhancement`, `infrastructure`, `documentation`; update the comments that name them (the `area:` comment, the "keep `labels:` in step" comment).
- `CONTRIBUTING.md` (template table, the label sentence), `docs/maintainers.md` ("Issue tracking"), `docs/workflow.md` (vocabulary, "Chunk or chore", "Classification: labels"), `.claude/skills/triage/SKILL.md` step 3 (set the type with `gh issue edit --type`; `research` and the additive labels stay labels) and its trial gap G6 (recorded as closed by this chunk's commit, per the trial rules).
- `.github/workflows/nightly.yml`: the tracking issue is created as today, then a separate `gh issue edit "$number" --type Task` sets the type and is allowed to fail (`|| true` with a warning line), so a rejected flag or token never loses the failure alert. It cannot be run without a dispatch; it is exercised by the next real nightly failure.
- Issue creators: `.claude/skills/chunk/SKILL.md` (step 2, a chunk issue created from the Definition of Ready headings) and `.claude/skills/chunk/stages/7-close-out.md` (follow-up issues) pass `--type Task` (`Bug` or `Feature` when the work is one); `CONTRIBUTING.md` tells people and assistants to add `--type` to `gh issue create`. The chunk skill changes, so a trial of it is replayed (tooling-7). A chunk, chore or tracking issue has the type of its work, never a type of its own.
- `/triage` step 3: an issue with a type keeps it unless it contradicts the issue (then the proposal says so); a null type is proposed from the §4.1 mapping; step 4's write list gains `gh issue edit <n> --type <type>`; the trial fixture records each issue's type.
- The documents named in the issue are the only ones that apply the rule today; historical chunk logs and specs are not rewritten.

### 4.4 Backfill and label deletion

Open issues: `gh issue edit <n> --type <type>` per the §4.1 mapping, from each issue's current labels (the plan lists the commands). Checked on 2026-12-28: all 51 open issues are authored by the maintainer's account and carry exactly one of the five type labels, so the mapping is total; the plan re-checks this before writing, and an issue that fails either check is reported and skipped, not guessed. The maintainer's approval of this spec covers the 51 writes. Pulumi deletes undeclared labels, which strips them from closed issues as well. My call: accept that loss for closed issues (their history is in the issue text and the repository log) rather than retype about 190 closed issues. The maintainer runs `pulumi preview` and `pulumi up` after merge, and the labels are only gone from the repository then.

## 5. Requirements

- **041-R1** The four templates MUST set the types of §4.1, and `research_question.yml` MUST keep the `research` label.
- **041-R2** `infra/github/index.ts` MUST NOT declare `bug`, `enhancement`, `infrastructure` or `documentation`, and MUST still declare `research`, `performance`, `needs-measurement`, `area:*` and `ai-assisted`.
- **041-R3** After the backfill every open issue MUST have a non-null issue type, `Bug`, `Feature` or `Task` as §4.1 gives.
- **041-R4** No tracked file outside `docs/chunks/` and the trial files' recorded history MAY name a removed label as a label an issue carries or a form assigns.
- **041-R5** `/triage` step 3 MUST tell the skill to set the native type, not a type label, and MUST keep `research` a label.
- **041-R6** The `gh issue create --type`, `gh issue edit --type` and `--json issueType` commands MUST be confirmed by running them before the backfill, with the output logged, and the `type:` key MUST be cited from GitHub's documentation.
- **041-R7** The chunk skill's issue creation, stage 7's follow-up issues and the nightly workflow MUST set a type, and the nightly type step MUST NOT be able to fail the step that opens the alert.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, no code.
- **Privilege and trust boundaries:** the nightly workflow keeps `issues: write` only; no new permission. Issue text stays data.
- **Architecture portability:** n/a.
- **Concurrency and memory ordering:** n/a.
- **Interfaces and ABI:** the issue-form `type:` key and `gh --type` are external interfaces, confirmed in §4.2.
- **Goals and scenarios (ADR 0003):** no effect, because this changes how issues are classified, not the system.
- **Hardware and specification assumptions:** GitHub's issue types feature as enabled on this repository (types `Task`, `Bug`, `Feature`, read from the API on 2026-12-28).
- **Testing level:** `cargo xtask ci`; `gh` queries for R3 and the label list.
- **Performance:** n/a.
- **Documentation:** the files of §4.3.
- **Policy changes:** replaces "exactly one type label" in `docs/maintainers.md` and the labels-as-classification rule in `docs/workflow.md`; no CI-enforced policy changes. If `check-docs` or another xtask check reads the removed labels, that is a stop-and-ask (the repository search found none).

## 7. Alternatives considered

- Keep the labels and add types: two classifications that can disagree. Rejected.
- Custom types (`Documentation`, `Research`): Pulumi cannot manage them and the issue defers them. Rejected for now.
- Keep the four labels until closed issues are retyped: no loss of history, but the labels live on and `/triage` could still apply them. Rejected (my call, §4.4).

## 8. Verification

| Requirement | Verified by |
|---|---|
| 041-R1 | `grep -n '^type:\|^labels:' .github/ISSUE_TEMPLATE/*.yml` read against §4.1; `cargo xtask ci` (YAML checks) |
| 041-R2 | `grep` of `infra/github/index.ts`; `pulumi preview` run by the maintainer |
| 041-R3 | `gh issue list --state open --limit 1000 --json number,issueType --jq '[.[] \| select(.issueType == null)] \| length'` prints `0` |
| 041-R4 | `grep -rnE '`(bug\|enhancement\|infrastructure\|documentation)`' .` over tracked files, remaining hits reviewed |
| 041-R5 | `review-spec` reads the triage step; trial replay of the triage trial |
| 041-R6 | the logged output of §4.2 and the cited documentation |
| 041-R7 | `review-spec` and `review-security` read the edits; replay of the chunk skill trial; the nightly step by `actionlint`/`cargo xtask check-workflows` through `cargo xtask ci` |

## 9. Done when

- [ ] §4.2 confirmed by running, output in `log.md`; the `type:` key cited.
- [ ] Templates, `index.ts`, docs, triage skill and (if confirmed) nightly workflow edited; `cargo xtask ci` passes.
- [ ] Every open issue has a type (R3 command prints `0`).
- [ ] Triage trial gap G6 closed in the trial file.
- [ ] After merge, the maintainer ran `pulumi up`, and `gh label list` shows none of the four labels.

## 10. Open questions

None. Decided with the maintainer on 2026-12-28: closed issues are not retyped and lose the four labels (§4.4); the open issues are retyped before merge, with `pulumi up` after it (§4.4); every issue creator sets a type, a chunk issue is `Task` unless the work is a bug or feature (§4.3); the `type:` key is cited and checked after merge, the `gh` flags are run (§4.2); `/triage` checks a set type against the mapping and proposes a type for a null one (§4.3); the nightly type is set by a separate step that may fail (§4.3).
