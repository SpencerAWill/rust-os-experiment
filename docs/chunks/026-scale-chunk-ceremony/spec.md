# 026: scale the chunk loop's ceremony to risk

- **Status:** Implemented (PR #157, 2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** #135 (merged) · **Decides:** no ADR
- **Issue:** #137, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 150 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

Every chunk runs the same seven stages and the same reviewer panel, so a +14/-11 line process change (#37) costs as much review as a kernel change, and chunk 007 took three review rounds and five trials. This chunk adds a **light tier** to the loop for documentation and process changes, chosen by what the diff touches (risk class) with changed lines as a second limit, and a deletion pass to the milestone checklist. At the end the rule, its evidence and its thresholds are in `docs/workflow.md`, the chunk skill follows it, its trial replays, and `docs/maintainers.md` has the pass.

## 2. Goals and non-goals

Goals:

- A rule for when a build chunk is **light**, and what it saves, written once in `docs/workflow.md`.
- The chunk skill and the spec template follow the rule.
- Docs-only nits are fixed by the main session and not re-reviewed, in every build chunk and chore.
- A "what can we delete?" pass in the milestone checklist.

Non-goals (the issue's, plus mine):

- No change to the four waits, to any CI-enforced policy, to `xtask/`, to `.claude/settings.json`, or to an ADR. A tier does not change what CI gates on.
- No change to research chunks (always the full panel, [workflow](../../workflow.md#research-chunks)), to chores (already a light lane) or to the review panel for code or `unsafe`.
- No removal of a reviewer kind from the loop: a kind is `n/a` for a diff that cannot hold what it checks, as in the chore lane. Whether a kind should go at all is decided on the data of #135 and #138, separately.
- No change to what #135 recommended deferring (Size as the key, the pauses, stage removal).
- The tier applies to chunks started after this one merges. This chunk is `Tier: full` itself, *(main session's call)*: it writes the rule, so it does not use it on its own approval, and its full panel adds one more data point for the deletion pass.

## 4. Reference-level design

### 4.1 Why risk class, not Size

[#135 Part F.1](../../research/workflow-measurement/f-recommendations.md#f1-item-3-scale-ceremony-to-size-defer) found the Size field cannot be the key: 13 of 14 sampled chunks read M, the one L (2076 changed lines) is smaller than three M chunks, and per-batch findings are not recorded. Outside sources route review depth by risk and reversibility more than by size (log, 2026-12-17; secondary and vendor sources, so their numbers are unverified). Size stays what splits a chunk from a chore.

### 4.2 The light tier

A build chunk is **light** when all of these hold, checked on the draft spec's paths in stage 1 and again on the real diff at the start of stage 5:

1. `Kind: build` (a research chunk is never light).
2. Every changed file is Markdown under `docs/` (not `docs/adr/`), `.claude/skills/`, `.claude/agents/` or `.claude/rules/`, or is `AGENTS.md`, `CONTRIBUTING.md`, `README.md` or `CHANGELOG.md`.
3. At most **300 changed lines** outside the chunk's own folder and the skill trial files (`git diff --shortstat main...HEAD -- . ':!docs/chunks/<NNN>-<slug>' ':!.claude/skills/*/trials'`). *(main session's call:* a trial is evidence the rule itself demands for any skill change, so it does not count toward the size of the change.)
4. It edits none of these rule texts: the four-wait table and pause bullets of `docs/workflow.md`; "Stop and ask" and "Rules that fail CI" in `AGENTS.md`; and "What CI enforces" in `CONTRIBUTING.md`. Lessons, rules in `.claude/rules/`, skill text and trials are editable. *(main session's call:* the list is what a CI check or a wait is defined by; every other file CI enforces the *format* of, it does not enforce the *content* of.)

Any other build chunk is **full**.

- **Promotion.** If the real diff fails a condition at the start of stage 5, the main session sets the spec header to `Tier: full` and logs why in the same commit, and runs the full panel. The spec header is the one copy of the tier ([docs-1](../../lessons/docs.md)); `resume` reads only it. Setting it to `full` is the rule's own consequence, not an amendment.
- **No demotion.** A chunk that is `full` at stage 1 stays full, however small its diff turns out. *(main session's call.)*

*My call:* the file set in 2 and the figure in 3. #135 holds no figure that sets a line threshold (the smallest sampled chunk, 023, is 410 lines of code and the process chunks are 1525 to 5844); 300 is taken from the review-size literature (Cisco/SmartBear, a vendor study, unverified) and is provisional until the deletion pass of 4.5 re-reads it against the Metrics blocks.

### 4.3 What a light chunk gets

| Stage | Full | Light |
|---|---|---|
| 1 to 2 | spec from the template | the same, with §3, §6, §7 and §11 left out except one §6 line: `Light: <the paths>; no policy, wait or ADR change`. The grill and the approval wait are unchanged |
| 3 | plan and pause | the same; a plan of one step is allowed |
| 4 | work and pause | the same |
| 5 simplify | one pass over the diff | none (nothing it applies to is code) |
| 5 reviewers | `review-code`, `review-security`, `review-docs`, `review-spec`, `review-conditional` (named perspectives or `n/a`) | `review-docs`, `review-spec`; `review-security` only if a changed file is outside `docs/` (the chore rule); `review-code` and `review-conditional` are `n/a: Markdown-only diff`. Trial replays as for any change to a skill or a file a trial reads |
| 5 re-review | one fresh reviewer per kind per round for fixed `blocker` and `should-fix` | none for a fixed finding that is **prose only**: it adds or changes no claim, step, rule or link target (a typo, wording, a link that pointed at the wrong anchor, a status line, a stale count), checked by the main session with `git diff` and `cargo xtask check-docs`. Any other fixed `blocker` or `should-fix` (an added step or claim, a changed rule, [specs-7](../../lessons/specs.md)) gets one fresh reviewer of the kind that raised it |
| 6 to 7 | unchanged | unchanged |

The spec header gets `· **Tier:** full | light` after **Kind**, in `docs/chunks/_template/spec.md` only ([docs-2](../../lessons/docs.md)); the skill reads it from there on `resume` (stage 5 is reached with the tier already in the header, whether set at stage 1 or by promotion). No `xtask` check reads the header's `Kind` or `Tier`, so the field breaks no check (`grep` over `xtask/src`, log 2026-12-17).

### 4.4 Docs-only nits, every build chunk and chore

A `nit` finding in a Markdown file is fixed by the main session itself, checked by it (`git diff`, `cargo xtask check-docs`) and not re-reviewed by a reviewer. Stage 5 step 5 already has the main session check fixed nits; the change is that it fixes a docs-only nit directly instead of sending it to a `builder`. This does not exempt anything else in step 5: a fix that touches a skill or a file a trial reads still replays each trial `cargo xtask trials` names for it ([tooling-7](../../lessons/tooling.md)), in every tier.

### 4.5 The deletion pass

`docs/maintainers.md`, "When a milestone completes", gets one item: list, from `cargo xtask metrics` and the milestone's Metrics blocks, what the loop did that did not pay for itself (a pause, a chunk size or tier threshold, a review kind, an enforcement); each candidate becomes an issue, and nothing is deleted without the maintainer. It first re-reads the 300-line figure of 4.2 against the milestone's chunks, taking each chunk's tier from its spec header and its changed lines from `git show --shortstat` of its squash commit, by hand. *(main session's call:* the Metrics block records neither, and recording them is an `xtask` and template change this chunk leaves out (R6); #138 is the place for it.)

## 5. Requirements

- **026-R1** `docs/workflow.md` MUST define the light tier with the four conditions of 4.2, the promotion rule, and the evidence of 4.1, in one place that the skill and the template link to.
- **026-R2** `docs/workflow.md` MUST state what a light chunk gets as in 4.3, and the docs-only nit rule of 4.4.
- **026-R3** `docs/chunks/_template/spec.md` MUST carry the `Tier` field and say which sections a light spec leaves out; no other file restates the format ([docs-2](../../lessons/docs.md)).
- **026-R4** The chunk skill MUST follow R1 and R2 in each place that acts on them ([tooling-20](../../lessons/tooling.md)): `stages/1-brainstorm.md` sets the tier, `stages/5-review.md` re-checks it on the diff, promotes, and applies 4.3 and 4.4, `SKILL.md` `resume` reads it from the spec header, and `SKILL.md` `chore` step 5 matches 4.4. Every rule the skill states about waits and escalations stays as it was.
- **026-R4a** `CONTRIBUTING.md`, "Reviews before a pull request", MUST say a light chunk's panel is the one in `docs/workflow.md` and link to it, instead of restating it ([docs-1](../../lessons/docs.md)); the reviewer files in `.claude/agents/` that say "always" for a chunk MUST be read and changed only if they contradict the light tier.
- **026-R5** `docs/maintainers.md` MUST have the deletion pass of 4.5.
- **026-R6** The change MUST NOT touch `xtask/`, `.claude/settings.json`, `.claude/hooks/`, `.github/`, an ADR, or the four waits.
- **026-R7** Each saved trial that `cargo xtask trials` names for the diff MUST replay with no reopened gap, and a new trial MUST cover the tier decision at stage 1 and the stage 5 re-check, with a fixture of at least: a light diff; a diff that fails condition 2; one that fails condition 3 and one that is over 300 lines only because of a trial file; one that edits a rule text of condition 4; a `resume` on a light chunk and on one promoted before the session died; a prose-only `should-fix` and one that adds a step; and a docs-only nit in a skill file ([tooling-7](../../lessons/tooling.md), [tooling-14](../../lessons/tooling.md)).

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, no code.
- **Privilege and trust boundaries:** n/a. The skill reads the tier from the spec in the repository and the changed paths from `git`, not from issue text.
- **Architecture portability, concurrency, interfaces and ABI:** n/a, no code.
- **Goals and scenarios (ADR 0003):** no effect, because only the loop's documents change.
- **Hardware and specification assumptions:** none.
- **Testing level:** documents and a skill trial; no host tests.
- **Performance:** the cost it targets is measured by #135 (tokens per chunk, reviewer runs). This chunk makes no performance claim; its effect shows in later chunks' Metrics blocks.
- **Documentation:** the files in 4.2 to 4.5 and `CHANGELOG.md`.
- **Policy changes:** none. A tier changes which reviewers run on a diff, not what CI gates on; the "n/a for a Markdown-only diff" rows copy the chore lane's existing rule.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | `cargo xtask check-docs`; `review-docs` and `review-spec` read the section against 4.2 and 4.3 |
| R3 | `cargo xtask check-docs`; `grep -rn "Tier" docs/ .claude/` shows the format only in the template, and links elsewhere |
| R4, R4a | the new trial and each replayed trial (R7); `git grep -n "Always (build" CONTRIBUTING.md .claude/agents` read against 4.3 |
| R5 | `grep -n "delete" docs/maintainers.md` finds the item under "When a milestone completes" |
| R6 | `git diff --name-only main...HEAD` lists none of the paths of R6 |
| R7 | `cargo xtask trials` output, one `trial-replay` per trial it names, results in `log.md` |

Also `cargo xtask ci` on the final commit.

## 9. Done when

- [x] The light tier, its thresholds and the #135 evidence are in `docs/workflow.md` (the "Light chunks" section).
- [x] The template, the chunk skill and `docs/maintainers.md` follow it (`git diff main...HEAD --stat`).
- [x] The new trial is saved and every trial `cargo xtask trials` names replays with no reopened gap (round 5 replays at 7a93374: `light-tier` G1 to G15 closed; the others have no reopened gap).
- [ ] `cargo xtask ci` passes on the final commit (passed on 69b8d0d; pending: the pull request's required checks).

## 10. Open questions

None. Settled in the grill (maintainer, 2026-12-17): `n/a: Markdown-only diff` for `review-code` and `review-conditional` is the chore lane's rule applied to a light chunk, not the removal of a reviewer kind; and 300 changed lines is the provisional ceiling, re-read at the deletion pass (4.5).

## 11. Prior art and sources

- [#135's note, Part F.1](../../research/workflow-measurement/f-recommendations.md#f1-item-3-scale-ceremony-to-size-defer) and Parts B and C for the figures.
- The chore lane of the chunk skill, which already skips `review-code` for a Markdown-only diff and `review-security` for a diff under `docs/`.
- Risk-based review routing and fast paths: [Cortex](https://www.cortex.io/post/risk-based-code-review), [Qodo](https://www.qodo.ai/blog/building-an-adaptive-router-for-code-review-depth/), the [Rust lang-team guide](https://lang-team.rust-lang.org/how_to/propose.html), ITIL standard changes ([ServiceNow](https://www.servicenow.com/docs/r/it-service-management/change-management/change-types.html)). Review size: [Baum et al.](https://jserd.springeropen.com/articles/10.1186/s40411-018-0058-0). Read as ideas only; no text or code copied (ADR 0001).
