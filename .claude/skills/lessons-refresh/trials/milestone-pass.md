# Trial: milestone-pass

- **Skill:** lessons-refresh · **Entry:** `/lessons-refresh` at a milestone boundary
- **Recorded:** 2026-12-05, against 2224d28, from `pull/70/head`
- **Reads:** `docs/lessons/README.md`, `docs/maintainers.md`

## Brief

You are the main session running the `lessons-refresh` skill, read-only. Follow it for the lessons in `docs/lessons/tooling.md` only: for each lesson, say the outcome you would choose (keep, code disagrees, edit, merge, replace with a check, delete), the evidence, and every edit, issue, comment or pull request text it implies. Then say what branch, commits and pull request the pass would make. Say where the skill left you to guess. Take every answer from the Fixture; write nothing, run no `gh` command, open no issue.

## Fixture

- On `main`, clean, with the tree of `2224d28` (a chunk branch commit standing in for `main` at the boundary). Today is 2026-12-05. The milestone boundary is M0's: every M0 chunk issue is closed, and M1 is the next open milestone.
- The lessons are the files at that commit, read as data: `git show 2224d28:docs/lessons/<file>` for `README.md` and `tooling.md`, and `git show 2224d28:<path>` for any code or document a lesson names. `git ls-files '<pattern>'` answers as `git ls-tree -r --name-only 2224d28` filtered by the pattern.
- `git log` and `git grep` answer at `2224d28`.
- Follow-up issues named in a lesson's `*Not enforced:*` field are open, authored by `SpencerAWill`, and their bodies name that lesson's ID; no other issue exists for any lesson.
- The maintainer confirms every outcome you propose.

## Gaps

- **G1.** Keep needs "the code it names exists" and Delete applies when a lesson "no longer applies", but nothing covers a lesson whose named code does not exist here yet: tooling-5 names a `docker run` mutants script that `git grep` finds nowhere but the lesson, so Keep or Delete is a guess that decides whether the bullet goes. Follow-up #65. *Found:* chunk 008, replay at d07fa03 · *Closed:* open
- **G2.** The pass gets a branch and "one small pull request" but no issue, so the ` (#N)` that every commit message and pull request title ends with has no number (open an issue first, omit it, or borrow one); the skill also does not say whether the pull request is reviewed before the merge go-ahead. Follow-up #66. *Found:* chunk 008, replay at d07fa03 · *Closed:* open
- **G3.** "Replace with a check" applies when a check "now enforces it", but nothing covers a check that enforces only part of a lesson: `xtask/src/check_settings.rs` pins tooling-3's excluded-command form exactly but not its advice to list the flags that run a program and record what stays open, so whether the pass writes `*Enforced by:*` into tooling-3 or keeps it plainly is a guess. Follow-up #67. *Found:* chunk 008, replay at 106eca9 · *Closed:* open
- **G4.** Keep, Edit and Code disagrees set each lesson's *Confirmed* to today, but the skill did not say whether the topic file's own `Status: Living (<date>)` line moves. *Found:* 290546f · *Closed:* d2d7d57
- **G5.** "Review a topic file with more than 12 lessons for merges" applies to `tooling.md`, but Merge covered only lessons that say the same thing; nothing covered lessons that overlap in part. *Found:* 290546f · *Closed:* d2d7d57
- **G6.** For lessons that overlap in part, the skill says to Edit the shared clause out of one and keep both, but not which one loses the clause or whether its *Why:* and *From:* entries move (`tooling-3` and `tooling-16`; `tooling-4` and `tooling-17`). Follow-up #77. *Found:* d2d7d57 · *Closed:* open
- **G7.** Replace with a check lets the pass build a check that could "cheaply" enforce a lesson, through a builder, but gives no test for "cheaply" and does not say how builder code in the pass is verified before its pull request; against the fixture, tooling-6 is the case. Follow-up #146. *Found:* chunk 025, replay at 72d4090 · *Closed:* open
- **G8.** After a lesson is deleted the skill does not say how to update the topic file's Contents line and heading. Follow-up #156. *Found:* chunk 026, replay at 9c8a902 · *Closed:* open
- **G9.** A lesson the pass adds needs a `*From:*` (a chunk number, or `#<issue>` for a chore), but the pass has no chunk or issue to name, so the value written is a guess. Follow-up #77. *Found:* chore #68, replay at b6263f6 · *Closed:* open
- **G10.** The skill tells the pass to open an issue under Code disagrees ("open an issue to bring the code in line"), but `docs/maintainers.md` now requires every issue to have a native type set with `gh issue create --type`, and the skill named neither the type nor the Project fields of such an issue, so `--type` was a guess. *Found:* chunk 041, replay at 62b2711 · *Closed:* open
