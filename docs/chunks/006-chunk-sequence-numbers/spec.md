# 006: Number chunks in the order they run

- **Status:** Implemented (PR #52, 2026-12-05)
- **Kind:** build · **Milestone:** M1 (Research and architecture decisions) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #50, the chunk issue (the pull request closes it)
- **Estimated size:** about 250 changed lines of Markdown, excluding the six folder renames

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

A chunk gets a three-digit sequence number when it starts, not an `M<N>.<n>` ID when it is scheduled, so `docs/chunks/` lists chunks in the order they ran. Before a chunk starts, its issue number identifies it; its branch and commit messages keep using the issue number after it starts. At the end, `/chunk next` picks a chunk issue with no ID in its title and numbers its folder one above the highest existing, and the six existing folders are `000` to `005`.

## 2. Goals and non-goals

Goals:

- `docs/chunks/` reads in the order chunks started, with no gaps or jumps once every started chunk has merged. A chunk that merges before an earlier-started one leaves the earlier number missing on `main` until it merges; with one maintainer working mostly serially this is accepted. *(main session's call)*
- Nothing identifies a chunk before it runs except its issue number.
- Every live rule, template and skill step uses the new scheme; documents that ran under the old scheme stay readable through a mapping table.

Non-goals:

- Milestones, the Project's fields and options, Order, the seven stages and the four waits do not change.
- Old commit messages, closed issues' titles, lesson `From:` lines, requirement IDs in old specs (`M0.2-R5`) and text references to chunks that already ran (M0.0 to M0.4, M1.7) are not rewritten.
- Chores do not change, apart from the shared wording that distinguishes them from chunks.

## 3. Guide-level explanation

The maintainer schedules a chunk issue as before, minus the ID: milestone, Status Scheduled, Size (M or L, or any Size with the `research` label), Order. The title is plain, for example `A lesson that recurs becomes a check`.

`/chunk next` picks it, works out the next number (say `007`), and in one push creates branch `chunk/33-lesson-recurrence-check` with a first commit adding `docs/chunks/007-lesson-recurrence-check/` (`docs: start chunk 007 (#33)`). From then on the chunk is "chunk 007" in documents, its commits end with `(#33)`, and its requirements are `007-R1`, `007-R2`, ...

## 4. Reference-level design

### 4.1 Identity

- A **chunk issue** is a scheduled issue authored by the maintainer's account that is a chunk by the Size rule: Size M or L, or labelled `research` (any Size). Size S without `research` is a chore; Size XL is split before scheduling (unchanged, [maintainers.md](../../maintainers.md#issue-tracking)). Its title carries no ID.
- **Before it starts**, a chunk is named by its issue number (`#33`) everywhere: issues, the roadmap, research notes, ADRs, other chunks' specs.
- **When it starts**, it gets a **chunk number**: three decimal digits, zero-padded, one above the highest number among the folders `docs/chunks/[0-9][0-9][0-9]-*` on `main` and on every chunk branch on origin. The branches are read from the remote, not from local tracking refs, which keep deleted branches: `git ls-remote --heads origin 'chunk/*'` lists them, `git fetch origin main <each branch>` fetches them, and `git ls-tree --name-only <ref> docs/chunks/` lists each one's folders. If the fetch fails, or `main` has no numbered folder, `next` reports it and stops instead of numbering. *(main session's call, tooling-13)* Numbers are never reused or renumbered once pushed. The first chunk number under this scheme after this chunk is `007`.
- **Folder** `docs/chunks/<NNN>-<slug>/`. **Branch** `chunk/<issue>-<slug>`. **Commit messages and pull request titles** end with ` (#<issue>)`, as a chore's do. **Requirement IDs** are `<NNN>-R<k>`. **Spec and plan titles** start with `<NNN>:`; a reference from another document after the chunk started says `chunk <NNN>` (a section: `spec 006 §4.2`). **Lesson `From:`** for a new lesson names the chunk number (`006`) or, for a chore, `#<issue>`.
- **Claiming** (`next` step 3): create the branch, copy `spec.md` and `log.md` from `_template/` into the folder, commit `docs: start chunk <NNN> (#<issue>)` by explicit path, and push with `git push -u origin chunk/<issue>-<slug>` before stage 1. The push claims the number and marks the chunk in flight. Stage 1 then fills in the copied files instead of copying them. *My call:* claiming in the first push, rather than pushing an empty branch, so a second session computing a number sees the folder.
- **An abandoned chunk** keeps its number: its branch is merged in a pull request titled `docs: drop chunk <NNN> (#<issue>)` with its spec set to `Dropped (<reason>, <date>)` and its log's last line saying why, so the sequence has no gap and the reason stays in the repository (maintainer, 2026-12-05). The pull request says `Refs #<issue>`, not `Closes`: whether the issue goes back to the Inbox or is closed as not planned is the maintainer's choice at the time. Code on the branch is not merged; only the chunk folder is. *(main session's call, for the last two points)* `docs/workflow.md` "From issue to chunk" states this rule.
- **An interrupted claim** is finished by `resume`, which is then the only other place a claim happens (stage 1's "push if not on origin" step points to it). On a chunk branch that is not on origin: if the branch added no chunk folder, `resume` runs the claim from the number rule onward; if it added one, `resume` recomputes the number, and if it differs, `git mv`s the folder, fixes the number in its `spec.md` and `log.md` titles, commits `docs: renumber chunk <old> to <new> (#<issue>)`, then pushes. *(main session's call)*

### 4.2 `/chunk` skill (`.claude/skills/chunk/`)

- **`next` candidates:** as today, with "titled `M<N>.<n>: ...`" replaced by "a chunk by the Size rule (§4.1)". The current-milestone query, author check, `--limit 1000` and `--method GET` forms stay word for word (tooling-9, tooling-10, tooling-12).
- **In flight:** a candidate with a branch `chunk/<issue>-*` on origin (`git ls-remote --heads origin 'chunk/<issue>-*'`), or an open same-repository pull request closing it (unchanged).
- **Next:** lowest `order`, ties by issue number.
- **Other lists:** chores (Size S, not `research`) as today; a Scheduled issue with no `order`, no milestone or no Size, as needing that field; a Scheduled chunk issue not authored by the maintainer's account, as not a candidate. The "needing a chunk ID" list is removed.
- **Naming unscheduled work** schedules it as today, without a chunk ID: milestone, Status Scheduled, Size, Order below the current lowest.
- **`resume`:** on a branch that is not `chore/*`, the chunk folder is the one whose `spec.md` the branch added: `git diff --find-renames --name-only --diff-filter=A origin/main...HEAD -- 'docs/chunks/*/spec.md'`. `--find-renames` is explicit so that a `diff.renames` setting cannot turn this chunk's six renames into additions. *(main session's call, specs-6)* This works for this chunk's own branch, `m1.12-chunk-sequence-numbers`, which predates the scheme. If it finds none on a branch that is on origin, or more than one, report and stop; none on a branch not on origin is an interrupted claim (§4.1).
- **Stage files:** commit message examples end with `(#<issue>)`; the pause lines say `/rename <NNN> spec and plan` and `/rename <NNN> work`; stage 1 step 2 fills the claimed folder; stage 7's pull request title ends with `(#<issue>)`.

### 4.3 Other live documents

- **One copy of the rules (docs-1):** `docs/workflow.md`, "From issue to chunk", holds §4.1's identity rules for people: the Size rule, when a number is given and the naming (folder, branch, commit suffix, requirement IDs, `From:`). The `chunk` skill holds the commands that apply them (`next` step 3, `resume`) and links to that section for the rules. Every other file links to the section instead of restating it. *(main session's call)*
- `docs/workflow.md`, `docs/maintainers.md` ("Scheduling a chunk", "Another author's issue", the Order tie-break, the merge checklist), `docs/README.md` (the `chunks/` row and "Chunk folders" convention), `docs/chunks/README.md`, `docs/chunks/_template/{spec,plan,log}.md`, `docs/lessons/README.md` (the `*From:*` format), `AGENTS.md`, `CONTRIBUTING.md`, `.github/PULL_REQUEST_TEMPLATE.md` and `.claude/skills/triage/SKILL.md` use §4.1 and keep nothing of the old scheme except as history. "The next unused chunk ID" rule is deleted. "Another author's issue" opens a chunk issue with no ID and comments `Scheduled in #<chunk issue>`. The split rule (`docs/workflow.md`, "a chunk that proves too big") keeps the issue and first pull request with the chunk; the remainder is a new chunk issue, numbered when it starts.
- `docs/chunks/README.md` gets a table mapping each old ID to its number and pull request: M0.0 → `000` (PR #1), M0.1 → `001` (#11), M0.2 → `002` (#14), M0.3 → `003` (#17), M0.4 → `004` (#19), M1.7 → `005` (#42).
- The roadmap's frozen M0 table and its history stay, with links updated; its description of chunk issues is updated.
- `CHANGELOG.md` entry for this chunk starts `006 (#50):`; later chunks' entries use the same form. *My call.*

### 4.4 Renames and references

- `git mv` the six folders: `m0.0-foundations` → `000-foundations`, `m0.1-dev-environment` → `001-dev-environment`, `m0.2-process-sync` → `002-process-sync`, `m0.3-host-safety` → `003-host-safety`, `m0.4-spike-runner` → `004-spike-runner`, `m1.7-goals-hardware-baseline` → `005-goals-hardware-baseline`. Their contents are not edited except relative links that the rename breaks.
- Every relative link to an old folder path, anywhere in the repository, is rewritten to the new path.
- Every reference to M1.1 to M1.6 outside `docs/chunks/` becomes the issue number: M1.1 → #3, M1.2 → #4, M1.3 → #5, M1.4 → #6, M1.5 → #7, M1.6 → #8. In a Markdown file, the first mention per file links the issue (`[#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3)`); later ones are plain `#3`. *My call.* In ADR 0003 this changes references only, not its decision.
- References to M1.8 to M1.12 in files on `main` become issue numbers by the same rule.

### 4.5 GitHub

- Done in stage 4, by the main session: set Size M on #3 to #8 (research, so chunks by the Size rule either way; Size keeps the "needing a Size" list empty).
- Done after the merge go-ahead, at stage 7 step 5: retitle every open chunk issue to drop its `M<N>.<n>: ` prefix (#3 to #8, #33, #39, #40, #41; #50 is closed by the merge). Retitling earlier would hide them from the `next` on `main` until the merge. Closed issues keep their titles.
- No change to `infra/github/index.ts` beyond its comment at line 50, which says the pull request title carries "the chunk ID": it becomes "the issue number".

## 5. Requirements

- **006-R1** A chunk's folder MUST be `docs/chunks/<NNN>-<slug>/`, with `<NNN>` given when the chunk starts as in §4.1, and the six existing folders MUST be renamed as in §4.4.
- **006-R2** `/chunk next` MUST select chunk issues by the Size rule and the other conditions of §4.2, with no reference to a chunk ID in issue titles, and MUST break Order ties by issue number.
- **006-R3** `/chunk next` MUST claim the number in the branch's first push, which adds the chunk folder, as in §4.1.
- **006-R4** `/chunk resume` MUST find the chunk folder from the spec the branch added (§4.2), and MUST stop when it finds none or several.
- **006-R5** Chunk branches MUST be `chunk/<issue>-<slug>`, and chunk commit messages and pull request titles MUST end with ` (#<issue>)`.
- **006-R6** No live rule, template or skill step (§4.3's files, the `chunk` skill and its stage files, and `.claude/README.md`) MAY describe `M<N>.<n>` IDs, `m<N>.<n>-` folders or branches, or the next-unused-ID rule, except the mapping table and text marked as history.
- **006-R7** `docs/chunks/README.md` MUST hold the mapping table of §4.3.
- **006-R8** References to unstarted chunks outside `docs/chunks/` MUST use issue numbers as in §4.4.
- **006-R9** Every relative link in the repository MUST resolve after the renames.
- **006-R10** The GitHub changes of §4.5 MUST be made at the stage it names.
- **006-R11** `docs/workflow.md` MUST state that an abandoned chunk's folder is merged with its spec `Dropped`, as in §4.1, and that numbers are never reused.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, no code.
- **Privilege and trust boundaries:** the number rule reads folder names on `origin/main` and on origin branches, both writable only by the maintainer's account and its agents (tooling-12). Issue titles are no longer read to decide anything; candidates are filtered by author and Project fields first, as today.
- **Architecture portability:** n/a, no code.
- **Concurrency and memory ordering:** two sessions starting chunks at once could compute the same number if both fetch before either pushes; the claim-in-first-push rule narrows this to seconds, and with one maintainer that is accepted. A duplicate number would show as two folders with the same prefix on `main`; nothing checks for it. *My call* not to add a check.
- **Interfaces and ABI:** n/a.
- **Goals and scenarios (ADR 0003):** no effect; process only. ADR 0003's text changes only in its references to #3 to #8.
- **Hardware and specification assumptions:** n/a.
- **Testing level:** documentation checks (`cargo xtask ci`), and a trial of the changed skill by a fresh agent (tooling-7).
- **Performance:** n/a.
- **Documentation:** §4.3 and §4.4; a `CHANGELOG.md` entry.
- **Policy changes:** none to CI-enforced policy; no sandbox exclusion changes, since the new commands (`git fetch`, `git ls-tree`, `git ls-remote`) are plain git run inside the sandbox, and `git push -u origin <branch>` is the excluded form already in use (tooling-3, tooling-16).

## 7. Alternatives considered

- **A `chunk` label** to mark chunk issues: stores a fact the Size rule already derives, and the two could disagree. Rejected (maintainer, log 2026-12-05).
- **Branch and commits by chunk number** (`007-<slug>`, `(007)`): the branch no longer names its issue, so the in-flight check would have to read every branch's spec. Rejected (maintainer).
- **Keep M1.x for unstarted chunks:** the old IDs would live on for chunks that never carry them. Rejected (maintainer).
- **Number new chunks after the old folders without renaming:** keeps old links but leaves the `m*` folders out of sequence. Rejected when the change was proposed.
- **Use the issue number as the folder prefix:** issue numbers follow filing order, not run order, so the folders would still jump.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 006-R1 | `ls docs/chunks` shows `000-` to `006-` folders and no `m*` folder; `git diff --stat -M origin/main...HEAD -- docs/chunks` shows the six as renames |
| 006-R2, 006-R3, 006-R4, 006-R5 | A fresh read-only agent holding only the changed skill files (tooling-7) walks `next` against the live Project after #3 to #8 have a Size, as if this branch were merged: this branch's `HEAD` stands in for `origin/main` and #50 counts as closed (its branch predates the scheme, so the new in-flight check cannot see it). It reports the candidate picked (expected #33: Order 1, unblocked once #50 closes), the number (expected `007`), and the branch and first commit it would create (`chunk/33-<slug>`, `docs: start chunk 007 (#33)`). It also walks `resume` on this branch, which must find `docs/chunks/006-chunk-sequence-numbers/` |
| 006-R6 | `grep -rnE 'M<N>\.<n>\|m<N>\.<n>\|chunk ID\|next unused' AGENTS.md CONTRIBUTING.md .github/PULL_REQUEST_TEMPLATE.md .claude/README.md .claude/skills docs/README.md docs/workflow.md docs/maintainers.md docs/roadmap.md docs/chunks/README.md docs/chunks/_template docs/lessons/README.md` prints only lines marked as history or the mapping table (each listed in the log) |
| 006-R7 | review of `docs/chunks/README.md` |
| 006-R8 | `grep -rnE '\bM1\.([1-6]\|8\|9\|1[0-2])\b' --include='*.md' --include='*.ts' . --exclude-dir=chunks --exclude-dir=target` prints nothing, apart from `CHANGELOG.md` history and lines listed in the log |
| 006-R9 | `cargo xtask check-docs` (in `cargo xtask ci`), which resolves every relative link and anchor |
| 006-R11 | review of `docs/workflow.md` "From issue to chunk" |
| 006-R10 | `gh project item-list` shows Size M on #3 to #8 (stage 4); after the merge, `gh issue list --state open --limit 1000` shows no open issue title matching `^M[0-9]+\.[0-9]+:` |

## 9. Done when

- [x] Folders renamed and the mapping table written: `ls docs/chunks` shows `000-` to `006-`, the six are R100 renames; table in `docs/chunks/README.md`.
- [x] Skills, templates and process documents use the new scheme: the 006-R6 grep prints only history lines (log).
- [x] Forward references use issue numbers: the 006-R8 grep prints only listed lines (log).
- [x] `cargo xtask ci` passes: exit 0 on 1ffe3fa. CI green on the PR: pending.
- [x] The skill trial reports the expected `next` and `resume` results: final trial on c5b58d2 (log), the gate fix after it re-read by review-security round 4.
- [ ] Sizes set (done, log step 5); after the merge, open chunk issues retitled: pending until the merge.

## 10. Open questions

None.
