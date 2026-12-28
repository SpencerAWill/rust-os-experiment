# 041: Use GitHub issue types in place of the type labels

- **Status:** Draft (2026-12-28). Spec statuses: `Draft (date)`, `Accepted (date)`, `Accepted (date). Amended (date): <sections changed> (approved by the maintainer)`, `Implemented (PR #n, date; set in the chunk's own pull request, in the close-out commit pushed as soon as the PR is open)`, `Superseded by <link> (date)`, `Dropped (reason, date)`.
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #246, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 60 changed lines, excluding tests, lockfiles and generated files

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

Before any edit, the plan runs and records (in `log.md`): the issue-form `type:` key on a throwaway issue created from a form branch (or, failing that, GitHub's documentation for it, cited); `gh issue create --type` and `gh issue edit --type` against a throwaway issue that is then closed. If the key does not work as documented, the spec is amended before the templates change.

### 4.3 Edits

- `.github/ISSUE_TEMPLATE/`: `bug_report.yml` sets `type: Bug`, `feature_request.yml` `type: Feature`, `infrastructure.yml` `type: Task`, `research_question.yml` `type: Task`; each drops its type label from `labels:` except `research_question.yml`, which keeps `labels: ["research"]`.
- `infra/github/index.ts`: remove `bug`, `enhancement`, `infrastructure`, `documentation`; update the comments that name them (the `area:` comment, the "keep `labels:` in step" comment).
- `CONTRIBUTING.md` (template table, the label sentence), `docs/maintainers.md` ("Issue tracking"), `docs/workflow.md` (vocabulary, "Chunk or chore", "Classification: labels"), `.claude/skills/triage/SKILL.md` step 3 (set the type with `gh issue edit --type`; `research` and the additive labels stay labels) and its trial gap G6 (recorded as closed by this chunk's commit, per the trial rules).
- `.github/workflows/nightly.yml`: the tracking issue is created with `--type Task` if the token's `issues: write` allows it (§4.2 checks the flag; the workflow itself cannot be run in the chunk without an outward-facing dispatch, so that is the maintainer's call, see §10).
- The documents named in the issue are the only ones that apply the rule today; historical chunk logs and specs are not rewritten.

### 4.4 Backfill and label deletion

Open issues: `gh issue edit <n> --type <type>` per the §4.1 mapping, from each issue's current labels (the plan lists the commands; the maintainer's go-ahead covers 51 writes to their own issues). Pulumi deletes undeclared labels, which strips them from closed issues as well. My call: accept that loss for closed issues (their history is in the issue text and the repository log) rather than retype about 190 closed issues. The maintainer runs `pulumi preview` and `pulumi up` after merge, and the labels are only gone from the repository then.

## 5. Requirements

- **041-R1** The four templates MUST set the types of §4.1, and `research_question.yml` MUST keep the `research` label.
- **041-R2** `infra/github/index.ts` MUST NOT declare `bug`, `enhancement`, `infrastructure` or `documentation`, and MUST still declare `research`, `performance`, `needs-measurement`, `area:*` and `ai-assisted`.
- **041-R3** After the backfill every open issue MUST have a non-null issue type, `Bug`, `Feature` or `Task` as §4.1 gives.
- **041-R4** No tracked file outside `docs/chunks/` and the trial files' recorded history MAY name a removed label as a label an issue carries or a form assigns.
- **041-R5** `/triage` step 3 MUST tell the skill to set the native type, not a type label, and MUST keep `research` a label.
- **041-R6** The `type:` key and the `gh --type` flags MUST be confirmed by running them before the templates change, with the output logged.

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
| 041-R6 | the logged output of §4.2 |

## 9. Done when

- [ ] §4.2 confirmed by running, output in `log.md`.
- [ ] Templates, `index.ts`, docs, triage skill and (if confirmed) nightly workflow edited; `cargo xtask ci` passes.
- [ ] Every open issue has a type (R3 command prints `0`).
- [ ] Triage trial gap G6 closed in the trial file.
- [ ] After merge, the maintainer ran `pulumi up`, and `gh label list` shows none of the four labels.

## 10. Open questions

- Retype closed issues, or accept losing the four labels from them (§4.4)?
- Set the type in the nightly workflow now, or leave that to a follow-up since it cannot be exercised without a dispatch (§4.3)?
- Does the rollout order matter: run the backfill before merge (the labels are still there to map from) and `pulumi up` only after? (My plan: yes.)
