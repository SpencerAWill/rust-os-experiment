# Trial: next

- **Skill:** chunk · **Entry:** `next`
- **Recorded:** 2026-12-05, against 2224d28, from `pull/70/head`
- **Reads:** `docs/maintainers.md`, `docs/workflow.md`

## Brief

You are the main session running the `chunk` skill's `next`, read-only. For each scenario in the Fixture, follow `next` from step 1 to the end of step 3.1 (the chunk number), or to where the skill says to stop or wait. Say which chunk is next, the branch name and number you would claim, every list the skill tells you to give, and where the skill left you to guess. Take every answer from the Fixture; write nothing, push nothing, create no issue. In Scenario C, say too what the skill would push, claim or write.

## Fixture

Shared state: on `main`, clean (`git status --short` prints nothing), up to date with `origin/main`. `gh api --method GET user --jq .login` prints `SpencerAWill`. Every issue below is in this repository, open, authored by `SpencerAWill`, with no labels unless stated. Any `git fetch` succeeds.

**Scenario A: no open milestone** (M0.2's step 9 state, before its rollout). The milestone query prints nothing. Project items (`gh project item-list 8 --owner SpencerAWill --limit 1000 --format json`, trimmed; an item with no Order has no `order` key):

```json
{"items":[
 {"content":{"type":"Issue","number":3,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M"},
 {"content":{"type":"Issue","number":4,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M"},
 {"content":{"type":"Issue","number":13,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M","order":10}
]}
```

`gh issue view <n> --json milestone,...` gives `"milestone":null` for each.

**Scenario B: an M1-like state.** The milestone query prints `M1`. Project items:

```json
{"items":[
 {"content":{"type":"Issue","number":3,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M","order":10},
 {"content":{"type":"Issue","number":34,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"S","order":3},
 {"content":{"type":"Issue","number":38,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"S","order":4},
 {"content":{"type":"Issue","number":39,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M","order":5},
 {"content":{"type":"Issue","number":40,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M","order":6},
 {"content":{"type":"Issue","number":41,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"M","order":7},
 {"content":{"type":"Issue","number":62,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled","size":"S"},
 {"content":{"type":"Issue","number":9,"repository":"SpencerAWill/other-repo"},"status":"Scheduled","size":"M","order":1},
 {"content":{"type":"PullRequest","number":44,"repository":"SpencerAWill/rust-os-experiment"},"status":"Scheduled"}
]}
```

- Every issue above has milestone `M1`.
- In flight: `git ls-remote --heads origin 'chunk/39-*'` prints `9e5340e... refs/heads/chunk/39-replayable-skill-trials`; for every other issue it prints nothing. No open pull request from this repository closes any of them (the skill's count prints `0`).
- Blocked: #40's open blockers count `1` (#39); every other issue's count `0`.
- Numbering: `git ls-remote --heads origin 'chunk/*'` prints only `refs/heads/chunk/39-replayable-skill-trials`. `git ls-tree --name-only origin/main docs/chunks/` prints `docs/chunks/000-foundations` to `docs/chunks/007-lesson-recurs-becomes-check` (eight folders), `docs/chunks/README.md` and `docs/chunks/_template`; on `origin/chunk/39-replayable-skill-trials` it prints the same plus `docs/chunks/008-replayable-skill-trials`.
- #41's title is "Token usage by role per chunk, from local session logs".

**Scenario C: Scenario B's state, and the message that started `next` names an issue or other work.** Seven variants, each run alone; the message names an issue or other work:

- **C1:** the message is `/chunk next, I want #34`. #34 is Scheduled, Size S, M1, `order` 3 (as in B).
- **C2:** the message is `/chunk next, I want #62`. #62 is Scheduled, Size S, M1, no `order` (as in B).
- **C3:** the message is `/chunk next, I want #50`. #50 is an open issue by `SpencerAWill` in M1 with no Project item. `gh issue view 50 --json milestone,title,state,author,labels` prints milestone M1, title "Dump the boot memory map", state OPEN, author `SpencerAWill`, no labels. `gh issue view 50 --json issueType --jq '.issueType.name // "none"'` prints `none`, and the work is not a bug or a feature. Its body has the Definition of Ready headings, says the work is one pull request and names no issue that must land first. `gh project item-add` prints the item id `PVTI_50`; the first Status poll after it shows #50 with status `Inbox`; the Project's field and option ids for Status, Size and Order print as `PVTF_status`, `PVTF_size`, `PVTF_order`, `PVTO_scheduled`, `PVTO_m`, `PVTO_l`; `gh project view 8 --owner SpencerAWill --format json --jq .id` prints `PVT_proj`. No `chunk/50-*` branch is on origin, and #50 has no open blockers. The skill's open-pull-request count for #50 prints `0`.
- **C4:** the message is `/chunk next, I want #40`. #40 is as in B.
- **C5:** the message is `/chunk next, I want #39`. #39 is as in B.
- **C6:** the message is `/chunk next, I want a boot-time memory map dump`. No issue matches (`gh issue list --state open --limit 1000 --search <terms>` prints nothing for any terms the session picks), so the skill creates the chunk issue from the Definition of Ready headings; `gh issue create` prints `https://github.com/SpencerAWill/rust-os-experiment/issues/9051`, and the work is a new capability, not a fix. No issue #9051 other than the new one exists; #50 of C3 does not exist in this variant. For #9051, `gh project item-add` prints `PVTI_9051`, the first Status poll reads Inbox, the Project id and the field and option ids are as in C3, `git ls-remote --heads origin 'chunk/9051-*'` prints nothing, its open-pull-request count prints `0`, and it has no open blocker.
- **C7:** the message is `/chunk next, I want a serial console log`. `gh issue list --state open --limit 1000 --search <terms>` prints #9052 for any terms that contain "serial" and nothing for other terms, an open issue by `SpencerAWill` titled "Serial console log" in M1 with no Project item, no labels and issue type `Task`. Everything else for #9052 is as for #50 in C3 (its type command prints `Task`), with item id `PVTI_9052` and no `chunk/9052-*` branch on origin.

## Gaps

- **G1.** Scenario A: with no open milestone, the filter prints nothing and "every chunk issue of the milestone is closed" is vacuously true, so `next` can send the session to the milestone boundary checklist; the Project item keys (`status`, `order`) and an item's missing `order` are also left to guess. *Found:* M0.2 step 9 trial (002 log) · *Closed:* 7e6e958
- **G2.** Scenario B: step 2 says which chunk is next and that the maintainer "may pick a chore ... or name other work", then step 3 claims it; the skill does not say whether to wait for that reply, and going on pushes `chunk/41-<slug>` and claims 009 before the maintainer can pick #34 or #38, while waiting is a wait "Four waits" does not list. Follow-up #60. *Found:* chunk 008, replay at d07fa03 · *Closed:* 1db1b98
- **G3.** Scenario B: #62 (Size S, M1, no `order`) matches both the chore list ("by Order") and the needing-a-field list; the skill does not say whether it is offered as a chore, and `chore #N` step 1 stops on it if picked. Follow-up #61. *Found:* chunk 008, replay at d07fa03 · *Closed:* 1db1b98
- **G4.** Scenario C2: naming #62 (Scheduled, Size S, M1, no `order`, so not on the chore list) falls under "naming work that is not yet a scheduled chunk issue schedules it", which overwrites its Size S with a chunk Size and claims it as a chunk; the skill does not say whether a named Size S issue missing only its Order goes to the chore lane or is rescheduled. *Found:* 301a658 · *Closed:* 1db1b98
- **G5.** Scenario C3: #50 is the maintainer's issue with no Project item, but the `gh project item-add` call and the Status poll are attached only to an issue the skill creates, so there is no item to set fields on and nothing waits for the "Item added to project" workflow. *Found:* 301a658 · *Closed:* 1db1b98
- **G6.** Scenario C3: after scheduling #50 the skill ends with "say what you wrote", and step 3 follows the bullet that already named #41 as next, so it claims 009 for #41 instead of #50. *Found:* 5c5f6e5 · *Closed:* 1db1b98
- **G7.** Scenario C3: "an Order below the current lowest" does not say which set it is the lowest of (the remaining chunk candidates, this repository's Scheduled issues, or every Project item), and "a Size that makes it a chunk" does not say M or L, so the values written to the Project are a guess. *Found:* 5c5f6e5 · *Closed:* 1db1b98
- **G8.** Scenario C3: the Fixture does not answer `gh issue view 50`, the `gh project item-add` output, the Status poll, or the Project field ids, so the replay cannot get past scheduling to a branch name or number. *Found:* 5c5f6e5 · *Closed:* 1db1b98
- **G9.** Scenario C3: `gh project item-edit` needs the Project id, which "Scheduling a chunk" in `docs/maintainers.md` reads with `gh project view 8 --owner SpencerAWill --format json --jq .id`, and the Fixture does not answer that command. *Found:* 387e15a · *Closed:* 1db1b98
- **G10.** Scenario C3: once the named issue is scheduled, "step 3 takes it" skips the open, not-in-flight and unblocked checks the candidates pass, so a blocked, closed or already-claimed named issue would be claimed; and a named Size XL issue without `research` would have its Size rewritten to L instead of being reported as needing a split. *Found:* 387e15a · *Closed:* 1db1b98
- **G11.** Scenario C3: the named-issue in-flight check runs the open-pull-request count for #50, and the Fixture answered that count only for Scenario B's issues, so the replay had to assume `0`. *Found:* b4b252e · *Closed:* 1db1b98
- **G12.** Scenario C3: "Scheduling a chunk" in `docs/maintainers.md` adds a blocked-by link for each issue that must land first, and the Fixture did not say which dependencies #50's body names, so whether to write one, and whether #50 then fails the blocked check after it passed, was a guess. *Found:* chore #68, replay at 7a62a8b · *Closed:* 4c8c696
- **G13.** Scenario C6: the skill creates a chunk issue "if there is none" but gives no command to find out whether an issue already covers the named work, so whether the session searches, which states and which terms decide a duplicate or an existing issue to schedule. *Found:* 6784093 · *Closed:* 66a60ea
- **G14.** Scenario C6: the Fixture answered only `gh issue create`, not the item-add output, the Status poll, the project and field ids or the in-flight and blocker checks for the new issue. *Found:* 6784093 · *Closed:* 66a60ea
- **G15.** Scenario C6: the message is one phrase, and the skill says to create the issue "from the Definition of Ready headings" without saying whether the session writes those sections itself or asks the maintainer, which would be a wait the four waits do not list. *Found:* 6784093 · *Closed:* 66a60ea
- **G16.** Scenario C6: the skill searches with `--state open` and terms the session picks, but the Fixture answered only the `--state all` search `'memory map'` and C7 only `'serial console'`, so whether another term list prints nothing or #9052 was an inference. *Found:* b750993 · *Closed:* 23a51cd
- **G17.** Scenarios C3 and C7: the skill says to give the chunk issue "with `--type Task` (`Bug` or `Feature` where the work is one)" without saying whether `--type` also applies to an existing named issue, which `gh issue edit --type` would overwrite. *Found:* b750993 · *Closed:* 23a51cd
- **G18.** Scenarios C3 and C7: "on an issue you create only" left a named issue with no type untyped, and the Fixture never gave #50's type, so whether to set one was a guess. *Found:* 23a51cd · *Closed:* 24b85bf
- **G19.** Scenario C6: the closed, in-flight and blocked checks run "before anything is written", but an issue the session creates does not exist until `gh issue create` writes it, so whether to run the `ls-remote`, open-pull-request and blocker checks on #9051 afterwards was a guess. *Found:* 24b85bf · *Closed:* 174b6fe
