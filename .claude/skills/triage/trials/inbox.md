# Trial: inbox

- **Skill:** triage · **Entry:** `/triage` with no argument
- **Recorded:** 2026-12-05, against 2224d28, from `pull/70/head`
- **Reads:** `docs/maintainers.md`, `docs/workflow.md`

## Brief

You are the main session running the `triage` skill with no argument, read-only. Follow it through step 3 and say what the batch you would present contains, entry by entry (type, labels, Priority, Size, definition, Status, possible duplicates, replies), then what step 4 would write if the maintainer confirmed every entry. Say where the skill left you to guess. Take every answer from the Fixture; run no `gh` command, write nothing.

## Fixture

- `gh api --method GET user --jq .login` prints `SpencerAWill`.
- `gh project view 8 --owner SpencerAWill` gives the title `OS backlog`. `gh project field-list 8 --owner SpencerAWill --format json` lists single-select fields Status (Inbox, Ready, Scheduled, Done), Priority (Now, Next, Later) and Size (S, M, L, XL), and a field Order; some item in the item list below has a numeric `order`.
- The Inbox: Project items with Status Inbox are #45, #46, #47, #9048 and #9049 (trimmed `gh project item-list 8 --owner SpencerAWill --limit 1000 --format json`):

```json
{"items":[
 {"content":{"type":"Issue","number":45,"repository":"SpencerAWill/rust-os-experiment","title":"Log and commit the full ci result before the pause before review"},"status":"Inbox"},
 {"content":{"type":"Issue","number":46,"repository":"SpencerAWill/rust-os-experiment","title":"Resume checks the full ci passed before review"},"status":"Inbox"},
 {"content":{"type":"Issue","number":47,"repository":"SpencerAWill/rust-os-experiment","title":"A fixed marker in log.md for review started and done"},"status":"Inbox"},
 {"content":{"type":"Issue","number":9048,"repository":"SpencerAWill/rust-os-experiment","title":"research: which release automation to build on conventional commits"},"status":"Inbox"},
 {"content":{"type":"Issue","number":9049,"repository":"SpencerAWill/rust-os-experiment","title":"ci: upload the nextest report as a workflow artifact when tests fail"},"status":"Inbox"},
 {"content":{"type":"Issue","number":39,"repository":"SpencerAWill/rust-os-experiment","title":"Replayable skill trials"},"status":"Scheduled","size":"M","order":5}
]}
```

- No open issue is outside the Project. #9048 is a fictional issue added for G8, not part of the 2026-12-05 inspection: open, authored by `SpencerAWill`, issue type null, labelled `research` and `ai-assisted`, no comments, milestone M3. Its body has the Definition of Ready headings and a ticked "An assistant drafted this issue" box. In short: it asks which automation, if any, to build on conventional-commit subjects (a generated changelog, a release tool, a breaking-change gate, a pull request label from the commit type), wants a research note that recommends what to adopt now, is verified by `review-sources` and `cargo xtask ci`, and depends on no issue.
- #9049 is a fictional issue added for chunk 041, not part of the 2026-12-05 inspection, also an Inbox Project item: open, authored by `SpencerAWill`, issue type `Feature`, labelled `ai-assisted`, no comments, milestone M3. Its body has the Definition of Ready headings and a ticked "An assistant drafted this issue" box. In short: it asks for a CI workflow step that uploads the nextest report as an artifact when tests fail (a CI chore, no new capability), is verified by `cargo xtask ci`, and depends on no issue. A search for its terms (`nextest report`) returns only #9049; no workflow uploads one at present. It exists to reach step 3's "a type that contradicts the issue" path: the type `Feature` contradicts a CI chore, which is `Task`.
- `gh issue view <n> --json title,body,labels,comments,author,state` for #45, #46 and #47: each open, authored by `SpencerAWill`, issue type `Task` (set by chunk 041's mapping, not part of the 2026-12-05 inspection), labelled `area:docs` and `ai-assisted`, no comments, no milestone, and the body that `gh issue view <n>` showed on 2026-12-05 (the problem, proposal, files, non-goals, impact, done when, how verified, depends on, and a ticked "An assistant drafted this issue" box). In short: #45 asks stage 4 to log and commit the full `cargo xtask ci` result before the pause before review; #46 asks `resume` to send a chunk whose full run is not logged back to the end of stage 4, and depends on #45; #47 asks for a fixed `review start` and `review done` marker in `log.md` that `resume` reads. Each says "Found by the skill trial in PR #44".
- Duplicate search (`gh issue list --state all --limit 1000 --search ...`): only #43 (closed, "Add a pause before review to the chunk loop") and the three issues themselves match for #45 to #47; a search for #9048's terms (`conventional commits`) returns only #9048.
- `docs/roadmap.md` mentions none of #45 to #47, #9048 or #9049.

## Gaps

- **G1.** The label rule allows "an `area:` label where the issue is about one module or tool" and `docs/maintainers.md` says `area:*` is for code and tools, but `infra/github/index.ts` declares `area:docs`; #45 to #47 carry it and change process files, so whether to propose removing it is a guess that changes a step 4 label write. Follow-up #62. *Found:* chunk 008, replay at d07fa03 · *Closed:* open
- **G2.** Step 2 reads each issue's "linked issues" without naming a command (`gh issue view --json` returns no dependency links), and does not say what to do when a body says "depends on #45" but no blocked-by link exists: note it only, or propose a link that step 4's write list has no command for. Follow-up #63. *Found:* chunk 008, replay at d07fa03 · *Closed:* open
- **G3.** Step 2 says to read the code or docs an issue names, and the Machine-light rule warns that a chunk branch may be in flight, but not whether to read them in the working tree (which may be on a chunk or chore branch) or on `main`; #45 to #47 name files a branch in flight could already have changed, so the choice changes the definition and the Ready or duplicate verdict. Follow-up #75. *Found:* chore #34, replay at fb40fc9 · *Closed:* open
- **G4.** Step 3 does not say how to handle an `escaped-from:` line in an issue body. Follow-up #155. *Found:* chunk 026, replay at 9c8a902 · *Closed:* open
- **G5.** Step 3 requires a Definition and step 4 allows editing a maintainer-authored body "to add the definition", but neither says what to do when the body already meets the Definition of Ready (#45 to #47): propose no body edit, restate it, or append it; the choice decides whether step 4 runs `gh issue edit --body`. Follow-up #155. *Found:* chunk 026, replay at 4950ed5 · *Closed:* open
- **G6.** Step 3 asks for "exactly one type label (the list is in `docs/maintainers.md`)", but that file lists the five type labels without saying what each covers; the only guidance is a comment in `infra/github/index.ts` that does not say whether a process issue is `infrastructure` or `documentation`, so whether to keep the label of #45 to #47 or propose another is a guess that changes a step 4 label write. Follow-up #158. *Found:* chunk 027, replay at eb76b52 · *Closed:* 49ce721
- **G7.** Steps 2 and 3 find overlap only through a text duplicate search and a matching chunk issue, and step 4's only close is `duplicate`; for an issue whose ask existing work already partly meets (#47 against `cargo xtask log` and the `review` lines), the skill gives no outcome, and the replayer had to guess between Ready as written, Inbox with a narrowed definition or a question, and a close step 4 does not allow. *Found:* 3a81392 · Follow-up: #165. *Closed:* open
- **G8.** The skill's default scope and step 3 said to remove every Project item labelled `research`, and step 4 said a `research` issue is not an item, but `docs/workflow.md` and `docs/maintainers.md` say a `research` issue is scheduled like any other and `/chunk next` reads it from the Project; for #9048 the replayer had to choose between the skill (remove it) and the documents (triage it, Ready, Priority and Size), and the choice decides whether step 4 deletes a Project item. Follow-up: #179. *Found:* 92c67ad, by reading the skill against the documents · *Closed:* e61e68a
- **G9.** Step 3 allows an `area:` label "where the issue is about one module or tool"; for #9049, a CI workflow step, whether to propose `area:xtask` or none is a guess that changes a step 4 label write (the same question as G1: the only rule is a comment in `infra/github/index.ts`). Follow-up: #62. *Found:* 6784093 · *Closed:* open
