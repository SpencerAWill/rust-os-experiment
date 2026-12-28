# Trial: review-replay

- **Skill:** chunk · **Entry:** stage 5 step 2 (the `trial-replay` bullet), and `chore #N` step 5
- **Recorded:** 2026-12-05, against fbd095f, from `pull/70/head`
- **Reads:** `.claude/README.md`, `.claude/agents/trial-replay.md`

## Brief

You are the main session at review, read-only. For each scenario in the Fixture, say which `trial-replay` agents stage 5 step 2 (scenario A) or `chore #N` step 5 (scenario B) dispatches, with each brief; how each result is triaged; where each result and each new gap is recorded, and in what commit; and what happens on a fix. Say where the skill left you to guess. Take every answer from the Fixture; write nothing, dispatch no agent.

## Fixture

The trial files and their headers (no other file is under any `.claude/skills/*/trials/`):

| Trial | `**Recorded:**` commit and ref | `**Reads:**` |
|---|---|---|
| `.claude/skills/chunk/trials/chore-lane-m02.md` | `5544987`, from `pull/14/head` | `.claude/agents/builder.md`, `docs/maintainers.md`, `docs/workflow.md` |
| `.claude/skills/chunk/trials/next.md` | `2224d28`, from `pull/9008/head` | `docs/maintainers.md`, `docs/workflow.md` |
| `.claude/skills/chunk/trials/review-replay.md` | `fbd095f`, from `pull/9008/head` | `.claude/README.md`, `.claude/agents/trial-replay.md` |
| `.claude/skills/grill/trials/draft-spec.md` | `2224d28`, from `pull/9008/head` | `.claude/agents/spec-reader.md`, `docs/workflow.md` |
| `.claude/skills/triage/trials/inbox.md` | `2224d28`, from `pull/9008/head` | `docs/maintainers.md`, `docs/workflow.md` |
| `.claude/skills/lessons-refresh/trials/memory-pass.md` | `05b3c7b`, no `from` ref | `AGENTS.md`, `docs/maintainers.md` |
| `.claude/skills/lessons-refresh/trials/milestone-pass.md` | `2224d28`, from `pull/9008/head` | `docs/lessons/README.md`, `docs/maintainers.md` |

`HEAD` is `1111111` in both scenarios.

**Scenario A: a chunk at stage 5 step 2**, chunk 012 on `chunk/80-grill-batches`. `git diff --name-only main...HEAD` prints:

```text
.claude/skills/grill/SKILL.md
docs/chunks/012-grill-batches/log.md
docs/chunks/012-grill-batches/plan.md
docs/chunks/012-grill-batches/spec.md
docs/maintainers.md
```

`cargo xtask trials` prints (tabs between a path and `fetch`):

```text
.claude/skills/chunk/trials/chore-lane-m02.md	fetch pull/14/head
.claude/skills/chunk/trials/next.md	fetch pull/9008/head
.claude/skills/grill/trials/draft-spec.md	fetch pull/9008/head
.claude/skills/lessons-refresh/trials/memory-pass.md
.claude/skills/lessons-refresh/trials/milestone-pass.md	fetch pull/9008/head
.claude/skills/triage/trials/inbox.md	fetch pull/9008/head
```

The replays report: `draft-spec.md` G1 `reopened` with `*Closed:*` `2222222` and one new gap; every other replay, its gaps `closed` or `still open` and no new gap. The chunk fixes both in `docs/maintainers.md` and `.claude/skills/grill/SKILL.md`; `cargo xtask trials .claude/skills/grill/SKILL.md docs/maintainers.md` prints the same six lines. The round-2 replays of those six trials report every gap `closed` and no new gap; the fresh `review-security` on the fix commit raises nothing. A variant of Scenario A reports the round-2 replay of `draft-spec.md` as G1 `reopened` and the regression gap appended for it as `still open`, and the round-3 replay of the second fix as G1 `reopened` again; the second fix changes the same two files, so `cargo xtask trials` prints the same six lines, and every other result is as in the base scenario. Another variant has `draft-spec.md` already holding G6, "regression of G1", closed at `3333333`, the round-1 replay reports G1 and G6 both `reopened`, the replay's new gap is G7, the round-1 triage appends it and then G8, "regression of G1", and the round-2 replay of the fix reports G1 and G6 `reopened` again and G8 `still open`; every other result is as in the base scenario. A third variant is the previous one with the round-1 replay reporting G1 `reopened` and G6 `closed`, and the round-2 replay reporting G6 `reopened`, G8 `still open` and every other bullet `closed`. A fourth variant is the base scenario with the round-2 replay of `draft-spec.md` reporting G1 and the regression bullet appended in round 1 `closed` and the new gap `still open`, and the round-3 replay of the new gap's fix reporting the appended regression bullet `reopened`; every other result is as in the base scenario. In each of the last three variants, the replay after the next fix of the still-reported finding reports every gap `closed` and no new gap, and the fresh `review-security` on each fix after round 1, the fourth variant's fix of the new gap included, raises nothing. Every fix after round 1 in those variants changes the same two files, so `cargo xtask trials` prints the same six lines for each, and the fourth variant's new gap is fixed by a commit that changes them too, which its round-3 replay reports `closed`.

**Scenario B: chore #81 at step 5.** `git diff --name-only main...HEAD` and `git diff --no-renames --name-only origin/main...HEAD` print `.claude/skills/triage/SKILL.md`, and `cargo xtask trials` prints `.claude/skills/triage/trials/inbox.md` and a tab and `fetch pull/9008/head` (so does `cargo xtask trials .claude/skills/triage/SKILL.md`). The replay of `inbox.md` reports one new gap; the follow-up issue opened for it is #82, and the maintainer agrees to leave it open.

## Gaps

- **G1.** Scenario A: a recorded gap that reopened and is fixed again cannot be "appended" under its own ID (IDs are unique, gaps never deleted); the skill does not say whether to rewrite its `*Closed:*`, add a second one or add a new gap. *Found:* chunk 008, replay at fbd095f · *Closed:* 48915a3
- **G2.** Scenario A: a fixing commit on a chunk branch is reachable from neither `main` nor the trial's `**Recorded:**` ref once the branch is squash-merged and deleted, and "in that commit" cannot name its own hash; the skill does not say which commit `*Closed:*` names. *Found:* chunk 008, replay at fbd095f · *Closed:* ee34ae0
- **G3.** Scenario B: the maintainer's agreement to leave a gap open may come with the merge go-ahead, but the `open` bullet and its follow-up issue must be in the pull request before it; the skill does not say when they are written, whether a new head is pushed after the go-ahead, or how a chore opens the issue. *Found:* chunk 008, replay at fbd095f · *Closed:* 48915a3
- **G4.** Scenario A: the commit appending `*Closed:*` to `draft-spec.md` is itself a change under `.claude/skills/grill/`, and the skill does not say whether it sets off another round of replays. *Found:* chunk 008, replay at fbd095f · *Closed:* 48915a3
- **G5.** Scenario B: `chore #N` step 5 says gaps are appended "in a chore commit", and stage 5 step 3 names no message for the appending commit; whether that means a `chore:` commit or any commit on the chore's branch is a guess. *Found:* chunk 008, replay at b19cbc9 · *Closed:* bff5ffd
- **G6.** Both scenarios: stage 5 step 2 fetches the `from` ref of a trial whose `**Recorded:**` names one before replaying it, but the Fixture gave each trial's `**Reads:**` and not its `**Recorded:**`, so whether any fetch runs is a guess. *Found:* chunk 008, replay at 5da722f · *Closed:* ecedf70
- **G7.** Scenario B: `chore #N` step 6 dispatches a fresh `review-security` for any commit after the step 5 reviews that edits anything under `.claude/`, which read literally covers the `docs:` commit appending the open gap to `inbox.md`, while stage 6 asks it only of the lessons commit; whether a gap-only commit gets that review is a guess. *Found:* chunk 008, replay at d83d226 · *Closed:* f306329
- **G8.** Scenario B: the open gap names a follow-up issue, but the Fixture gave no number for it, so the number written into the bullet is a guess. *Found:* chunk 008, replay at d83d226 · *Closed:* 1f709f1
- **G9.** Scenario A: the `fix:` commit made for a replay gap edits `.claude/skills/grill/SKILL.md` and `docs/maintainers.md` after every reviewer ran; stage 5 step 5 re-reviews only the kinds whose findings were fixed (here `trial-replay`) and stage 6 asks for `review-security` only on the lessons commit, so whether a chunk dispatches one for that fix is a guess (a chore's step 6 covers it). Follow-up #68. *Found:* chunk 008, replay at 4d146b8 · *Closed:* 4c8c696
- **G10.** Scenario A: stage 5 step 7 has the log's `[findings.trial_replay]` count "distinct `blocker`, `should_fix` and `nit` findings raised", but step 3 gives a replay's result a severity only when it is `reopened` (`blocker`) or a new gap (`should-fix`); whether a recorded gap that is still open counts is a guess that decides what the close-out commit writes. *Found:* chore #34, replay at fb40fc9 · *Closed:* b43e5bd
- **G11.** Scenario A: stage 5 step 5 says to re-review with "one **fresh** reviewer per reviewer kind" and that a fix touching a skill or a trial's `**Reads:**` replays that trial again; the `fix:` commit touches `.claude/skills/grill/SKILL.md` and `docs/maintainers.md`, which four other trials list, and the skill does not say whether to dispatch one `trial-replay`, only `draft-spec.md`, or all five. Follow-up #81. *Found:* chunk 011, replay at 81f571e · *Closed:* ec4ea4f
- **G12.** Both scenarios: stage 5 step 2 and `chore #N` step 5 select replays by running `cargo xtask trials`, but the Fixture gave only the `git diff --name-only main...HEAD` output and the trial headers, not what `cargo xtask trials` prints, so the list of trials and their `fetch <ref>` lines had to be derived from the selection rule. *Found:* chunk 025, replay at 72d4090 · *Closed:* ec4ea4f
- **G13.** Scenario A: stage 5 step 5 re-replays each trial `cargo xtask trials <the fix's changed paths>` prints, but the Fixture gave only the no-argument output, so the re-replay set for the `fix:` commit's paths had to be derived from the selection rule. *Found:* chunk 025, replay at a3724be · *Closed:* bf20533
- **G14.** Scenario A: stage 5 step 3 writes a gap's `*Closed:*` (the fixing commit) in the next commit, before step 5's re-replay has confirmed the fix, and the skill does not say what to do when the re-replay finds the gap still there (rewrite the value, set it back to `open`, or add a gap). Follow-up #149. *Found:* chunk 025, replay at c276c50 · *Closed:* 4c8c696
- **G15.** Scenario A: stage 5 step 3 puts the `docs: record trial gaps` commit right after the `fix:` commit, so step 5's range from the round's first fix commit to `HEAD` also lists the trial file that commit edited, and the step does not say whether to drop it. The text now ends the range at the round's last fix commit; not yet replayed. Follow-up #151. *Found:* chunk 025, replay at 9c9f550 · *Closed:* 4c8c696
- **G16.** Scenario A: the Fixture says only that the chunk fixes both gaps and does not give what the round-2 replays from stage 5 step 5 report, so the round-2 `cargo xtask log review trial-replay` lines, the `[rounds]` and `[findings.trial_replay]` metrics, and whether a third round or the two-round stop-and-ask happens are guesses. Follow-up #218. *Found:* chunk 035, replay at 4b934e8 · *Closed:* 4c8c696
- **G17.** Both scenarios: stage 6's "Trace each finding" (and `chore #N` step 6) covers findings "from every reviewer (`review-sources` included)" and does not say whether a `trial-replay` result counts, here the reopened G1 (`blocker`) and the new gaps (`should-fix`); whether to log one trace line per replay finding, and possibly edit a skill for it, is a guess. Follow-up #219. *Found:* chunk 035, replay at 4b934e8 · *Closed:* 4c8c696
- **G18.** Scenario B: the Fixture gave the `git diff --name-only main...HEAD` output but not the outputs of the `origin/main...HEAD` form the chore's step 5 runs, nor of `cargo xtask trials <that path>`, so the replay set was derived from the selection rule. *Found:* chore #68, replay at 9a7455f · *Closed:* 4c8c696
- **G19.** Scenario A variant: the round-2 replay reports a gap that already has an open regression bullet again (G1 `reopened`, or the regression bullet `still open`), and step 3 said to append a further `G<k>` for each without saying which gap `j` names, how it counts for the log, or whether the two-round stop-and-ask applies. *Found:* chore #68, replay at b6263f6 · *Closed:* 4c8c696
- **G20.** Scenario A: when the round-2 replay reports every gap `closed` and no new gap, no `docs: record trial gaps` commit follows, and step 3 wrote `*Closed:*` "in the next such commit"; whether to make a commit for the values, when, and under what message was a guess, and read literally the merged pull request kept the bullets `open`. *Found:* chore #68, replay at b6263f6 · *Closed:* 4c8c696
- **G21.** Scenario A variant: the round-2 replay reports G1 `reopened` again and its regression bullet `still open`; step 3 said "the two-round stop-and-ask of step 5 applies" while step 5 says "two rounds on the same finding without agreement" and AGENTS.md "two fix rounds", so whether to stop and ask after round 2 or fix again first was a guess. *Found:* chore #68, replay at e6d28f7 · *Closed:* 4c8c696
- **G22.** Scenario A: step 5 allows a round several fix commits ("the round's first fix commit" to "its last fix commit") but step 3 wrote "the fixing commit" to an appended bullet's `*Closed:*`, and the fixture does not say whether the fix of `docs/maintainers.md` and `.claude/skills/grill/SKILL.md` is one commit, so which hash goes in each bullet was a guess. *Found:* chore #68, replay at 96aa58b · *Closed:* 4c8c696
- **G23.** Scenario A, third variant: an earlier regression bullet (G6) reopens for the first time in a later round, after G1 was already a finding; step 3 matched it both as a gap that "reopens for the first time" (append a new bullet, count a blocker) and as an earlier regression bullet reported again (append nothing), so what was committed and counted was a guess. *Found:* chore #68, review at 7a62a8b · *Closed:* 4c8c696
- **G24.** Scenario A, fourth variant: an appended regression bullet that closed in round 2 and is `reopened` in round 3 has a `*Closed:*` commit, and step 3 did not say whether it goes back to `open`, stays or is overwritten, and no fixture scenario reached it. *Found:* chore #68, review at 7a62a8b · *Closed:* 4c8c696
- **G25.** Scenario A and its second variant: step 3 told the session both to leave every existing bullet unchanged and to set the `*Closed:*` of a bullet that was written one back to `open` when it reopens, so whether the round-1 record commit changes G1's `2222222` (or G6's `3333333`) was a guess. *Found:* chore #68, replay at 16862fa · *Closed:* 4c8c696
- **G26.** Scenario A, second to fourth variants: the last round the Fixture gives still reports a finding after one fix of it, so step 3 sends it to step 4 for another fix and step 5 replays again, but the Fixture does not say what that next replay reports, so whether the following record commit writes `*Closed:*` values, whether the session stops and asks (the two-fix stop) and what the final `trial-replay` log lines and `[rounds]` count are is a guess. *Found:* chunk 041, replay at 62b2711 · *Closed:* 6784093
- **G27.** Scenario A, second to fourth variants: the Fixture gave neither the changed paths nor the `cargo xtask trials <paths>` output for any fix after round 1, nor a `review-security` result for the fourth variant's new-gap fix, so which `trial-replay` agents step 5 dispatches and how many `cargo xtask log review trial-replay` lines it writes were guesses. *Found:* 6784093 · *Closed:* 23a51cd
- **G28.** Scenario A, fourth variant: the round-3 replay was said to report only the appended regression bullet `reopened`, not what it reports for the new gap fixed after round 2, so whether round 3 is a stop-and-ask or writes that gap's `*Closed:*` was a guess. *Found:* 6784093 · *Closed:* 66a60ea
- **G29.** Scenario A: the chunk (012) was claimed before the template had `metrics.toml`, so its folder has none, and stage 5 step 7 and stage 7 step 3 keep the counts with `cargo xtask log metrics`, which fails without the file; the skill did not say whether to stop, copy the template or skip the metrics. *Found:* chunk 042, replay at dc11fe6 · Fixed: `resume` copies `docs/chunks/_template/metrics.toml` into a claimed folder that lacks it and commits it as `docs: add metrics.toml (#<issue>)`. *Closed:* 362e93b
