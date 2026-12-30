# Maintainer notes

Status: Accepted (2026-11-17); amended by [M0.2](chunks/002-process-sync/spec.md) (2026-11-27) and by [chunk 006](chunks/006-chunk-sequence-numbers/spec.md) (2026-12-05). Operational checklists for the repository; the engineering rules are in [CONTRIBUTING.md](../CONTRIBUTING.md).

## Repository settings

Declared in [`infra/github`](../infra/github/README.md) (Pulumi): repository settings, the `main` ruleset (pull request required, the `ci-pass` job of `ci.yml`, which aggregates every other job there, and the `commits` job of `commits.yml` the required checks, no force pushes or deletion, admin bypass only through a pull request), labels, milestones, Actions permissions, Dependabot security updates, private vulnerability reporting. Change them there, not in the GitHub UI. For when to run `pulumi preview` and `pulumi up`, see "Before merging a chunk".

- [ ] **Never use a self-hosted runner for pull requests from forks.** A runner executes the pull request's code. If one is ever added (for example for hardware tests), restrict it to scheduled jobs on `main`.
- [ ] **Add `CODE_OF_CONDUCT.md`** once there is a contact method for conduct reports.

## Before merging a chunk

- [ ] `cargo xtask ci` passes and the GitHub run is green.
- [ ] The pull request title ends with the chunk issue's number, for example `(#33)`.
- [ ] The spec's status is `Implemented (PR #n, date)`; the plan's is `Historical: executed in PR #n (date)`, with its Deviations section filled in (or "None"); the log's is `Historical: PR #n (date)`; the pull request says "Closes #<chunk issue>" in plain text.
- [ ] `CHANGELOG.md` is updated.
- [ ] Merge only on the maintainer's explicit go-ahead (in the chunk loop the main session squash-merges, never with `--admin`).
- [ ] For any pull request (chunk or not) that changes `infra/github/`: `pulumi preview`, then `pulumi up` in `infra/github`, before the merge go-ahead from the branch when the chunk's spec rolls it out there (as M0.2 did), otherwise after the merge from `main`. Until then a new required check, label, milestone or setting does not exist in the repository.

## Issue tracking

The path from an idea to a chunk is in [workflow.md](workflow.md#from-issue-to-chunk). This section is the Project's configuration, which lives in GitHub, not in the repository. `/triage` checks the live Project against these names and stops if they differ.

- **Project:** "OS backlog", number 8, user-owned (`SpencerAWill`; `gh project list --owner SpencerAWill` finds it by title), public, linked to this repository.
- **Status:** Inbox, Ready, Scheduled, Done. **Priority:** Now, Next, Later. **Size:** S, M, L, XL. All single-select. **Priority** Now: blocks current work; Next: a candidate for the next few chunks; Later: worth doing, not soon. **Size** S: under about 100 changed lines or a short note; M: one ordinary chunk; L: a large chunk; XL: more than one chunk, so split it first. **Order** (a number field, M0.2) orders scheduled chunks and chores: spaced by 10 so an item can be inserted, ties broken by issue number; Priority ranks unscheduled work only.
- **Issue types** are GitHub's native types: every open issue, and every issue filed from now on, has exactly one of `Bug`, `Feature` or `Task` (closed issues from before the change have none; set by the issue form, or `gh issue create --type <type>` / `gh issue edit <n> --type <type>`); a chunk, chore or tracking issue has the type of its work. They replaced the type labels `bug`, `enhancement`, `infrastructure` and `documentation`.
- **Labels** are declared in `infra/github/index.ts`. `research` marks a research question and is not a type; `performance` and `needs-measurement` are additive; `area:*` is for code and tools. `research` issues are scheduled work like any other, not an icebox; an idea parked for later stays in the Inbox with Priority Later.
- **Milestones** are GitHub milestones `M0` to `M5`, declared in `infra/github/index.ts` (goal in the description; goals and exit criteria in [roadmap.md](roadmap.md#milestones)). The current milestone is the open one with the lowest number. An issue gets a milestone when it is scheduled, or when it belongs to the milestone's work without being scheduled yet.
- **Scheduling a chunk** (the maintainer, or an agent the maintainer asks): the chunk issue is authored by the maintainer's account. Its title carries no ID: a chunk gets its number when it starts ([workflow.md](workflow.md#from-issue-to-chunk), "Chunk identity", which also has the Size rule that makes it a chunk). To schedule a chunk issue: `gh issue edit <chunk issue> --milestone M<N>`, set Status Scheduled, Size and Order on its Project item (`gh project item-edit`; an issue with no Project item, new or not, gets its item from `gh project item-add 8 --owner SpencerAWill --url <issue url> --format json --jq .id`, since auto-add is asynchronous, and before any field is set its Status is polled (`gh project item-list 8 --owner SpencerAWill --limit 1000 --format json`, every few seconds for up to a minute) until it reads Inbox, so the "Item added to project" workflow has run and cannot reset it later; if it never does, say so, set the fields anyway and read Status back; the project id from `gh project view 8 --owner SpencerAWill --format json --jq .id`, the field and option ids from `gh project field-list 8 --owner SpencerAWill --format json`), and `gh issue edit <chunk issue> --add-blocked-by <other issue>` for each issue that must land first.
- **Another author's issue** `<issue>` is never retitled: (1) open a new chunk issue `<chunk issue>` with the same title and type (`--type <type of <issue>>`, `Task` if it has none), linking `<issue>`; (2) schedule the chunk issue as above; (3) move `<issue>`'s links to the chunk issue, so nothing keyed on `<issue>` being open changes: for each issue in `gh api --method GET repos/SpencerAWill/rust-os-experiment/issues/<issue>/dependencies/blocking` and `.../blocked_by`, `gh issue edit <chunk issue> --add-blocking <that issue>` or `--add-blocked-by <that issue>`, and if `gh api --method GET repos/SpencerAWill/rust-os-experiment/issues/<issue>/parent` names a parent (a 404 means none), `gh issue edit <chunk issue> --parent <parent>`; (4) comment on `<issue>` `Scheduled in #<chunk issue>` and close it with `gh issue close <issue> --duplicate-of <chunk issue>`.
- **Scheduling a chore:** as a chunk, with Size S. A change to a scheduled item's Order or blockers comes with a one-line comment on the issue saying why. `/chunk next` skips a chunk in flight (its branch pushed to origin, or an open pull request from this repository closing it); the full selection is in [the chunk skill](../.claude/skills/chunk/SKILL.md#next).
- **Tracking issues:** one per multi-chunk effort, with sub-issues. Milestones replace the per-milestone tracking issue (#2 closed with M0.2).

### Built-in workflows and views (web UI only)

`gh` cannot set these. In the Project, **⋯ → Workflows**:

1. **Auto-add to project:** on, repository `rust-os-experiment`, filter `is:issue` (no label exclusion).
2. **Item added to project:** on, set Status to **Inbox**.
3. **Item reopened:** on, set Status to **Inbox**.
4. **Item closed:** on, set Status to **Done**.
5. Turn off any other default workflow that sets a Status this Project does not have.

Views (**+ New view**): **Next Up**, a table filtered to `status:Scheduled`, sorted by Order ascending and grouped by Milestone: the queue `/chunk next` reads, in the browser. Other views (an Inbox for triage, a board) may be added as needed; none is required.

## The nightly

[`nightly.yml`](../.github/workflows/nightly.yml) runs every day at 03:17 UTC and by `workflow_dispatch`. It is not a required check and is not in the `needs` of `ci-pass`; the tiers are in [CONTRIBUTING](../CONTRIBUTING.md#ci-tiers).

- **What runs:** `drift` every night (the CI tools at their latest versions, except zizmor and the book tools, which stay at their pins; `cargo xtask ci` with fresh advisories, and `cargo check` on the latest stable toolchain); `boot-repeat` (20 boots per architecture, the counts in the run summary, the logs kept as artifacts for 14 days) and `kani`, both skipped on a scheduled run when `main` has not moved since the last green nightly.
- **The tracking issue:** a failed or cancelled job opens "Nightly run failing on <ref>", or adds a comment with the run link if one is open; a green run closes it. A manual run reports only when its `report` input is true. A boot that failed leaves `target/run/<arch>-fail-<i>.log` in the artifact.
- **The 60-day rule:** GitHub disables scheduled workflows in a repository with no activity for 60 days. If the nightly stops, re-enable it in the Actions tab; there is no keep-alive.
- **After the first scheduled runs:** check that the second one skips `boot-repeat` and `kani` when `main` did not move, and that the Actions billing page shows $0 after a week (standard runners are free on a public repository).

## When a milestone completes

- [ ] Tag the commit that completed it: `git tag -a m<N> -m "M<N>: <goal>"`, then `git push origin m<N>`.
- [ ] Close the GitHub milestone (look its API number up by title, since GitHub numbers milestones in creation order: `gh api --method GET 'repos/SpencerAWill/rust-os-experiment/milestones?per_page=100' --jq '.[] | select(.title=="M<N>") | .number'`, then `gh api --method PATCH repos/SpencerAWill/rust-os-experiment/milestones/<that number> -f state=closed`; Pulumi ignores its state, and its entry in `index.ts` stays), move its open chores to the next milestone, and break the next one into chunk issues (scheduled as above) from the rough list in [roadmap.md](roadmap.md#later-milestones).
- [ ] Run `/lessons-refresh` over `docs/lessons/`: its pull request gives the evidence checked for each lesson and a "Memory" list of memories that duplicate the repository, have dangling links or name missing paths; edit those memories yourself (the pass only lists).
- [ ] Run a deletion pass: ask what the loop did this milestone that did not pay for itself. Read `cargo xtask metrics` and the milestone's `metrics.toml` files, and for each chunk its `Tier` from its spec header and its changed lines from `git show --shortstat <squash commit> -- . ':!docs/chunks/<NNN>-*' ':!.claude/skills/*/trials/*'`, the count condition 3 limits (`metrics.toml` records neither; do it by hand). First re-read the 300-line ceiling of the [light tier](workflow.md#light-chunks) against those chunks. Candidates: a pause, a chunk or tier threshold, a review kind, an enforcement. Open one issue per candidate; nothing is deleted without the maintainer.
- [ ] If a new Claude model shipped since the last milestone, re-check the model of each role in `.claude/agents/` against one chunk's results.
