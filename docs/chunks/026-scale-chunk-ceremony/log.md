# 026 log: scale the chunk loop's ceremony to risk

- **Status:** Historical: PR #157 (2026-12-18). Was: Living (2026-12-17). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-17 done claimed chunk 026 for #137 (branch `chunk/137-scale-chunk-ceremony`, pushed).
- 2026-12-17 surprise #135's own verdict on item 3 (scale ceremony to Size) is **defer** (`docs/research/workflow-measurement/f-recommendations.md` F.1): 13 of 14 sampled chunks read Size M, and per-batch findings are not recorded, so the issue's "use the numbers of #135 to set the thresholds" cannot be met by Size.
- 2026-12-17 done web research on better keys (standard searches, secondary and vendor sources, so thresholds are unverified): review depth is routed by risk and reversibility more than by size (Cortex, Qodo, Rust lang-team "narrow impact, uncontroversial", ITIL "standard change"); larger patches get less effective review (Cisco/SmartBear 200-400 lines, vendor; Baum et al. 2019); Google has no fast path.
- 2026-12-17 decision maintainer chose **risk class as the key, changed lines secondary** (over changed lines only, and over rules-only with no thresholds). Size stays the chunk/chore split.
- 2026-12-17 done lessons: `docs/workflow.md`, `docs/maintainers.md`, `AGENTS.md`, `CONTRIBUTING.md`, `.claude/skills/chunk/SKILL.md`, `.claude/skills/chunk/stages/*.md`, `.claude/skills/chunk/trials/*.md`, `docs/chunks/**` -> docs-1, docs-2, docs-5, specs-6, specs-7, tooling-7, tooling-14, tooling-20

- 2026-12-17 done verified the spec's two inherited claims: #37 merged as PR #58 at +14/-11; chunk 007's log records three review rounds and five trials.
- 2026-12-17 done cold read (`spec-reader`) raised 9 questions. Looked up: no `xtask` check reads the spec header's `Kind` (`grep` over `xtask/src`: only `tokens.rs` reads the `**Issue:**` line), so a `Tier` field breaks nothing; `CONTRIBUTING.md` lines 100 to 111 hold a second copy of the "always" panel, so R4a was added.
- 2026-12-17 decision (main session's calls, marked in the spec) promotion edits the spec header's `Tier` and `resume` reads only it; a `should-fix` that adds a claim, step or rule gets a fresh reviewer, only prose-only ones skip it; trial replays stay in every tier (nit rule does not exempt them); trial files do not count toward the 300 lines; "CI-enforced policy" is the listed rule texts, not every file CI checks the format of; no demotion; chunk 026 is `Tier: full`; the deletion pass reads tier and lines by hand (Metrics change left to #138).
- 2026-12-17 decision maintainer, batch of two independent questions (one sets which reviewers a light chunk skips, the other one number): `review-code` and `review-conditional` are `n/a: Markdown-only diff` for a light chunk, as in the chore lane; the ceiling is 300 changed lines, provisional, re-read at the deletion pass. Spec §10 is now empty.
- 2026-12-17 surprise I wrote an unchecked item ("`xtask/README.md` tables") into condition 4's list; removed it before the commit (specs-6).

- 2026-12-17 decision maintainer approved the spec; set Accepted (2026-12-17).

- 2026-12-17 done stage 3 lessons: `.claude/agents/*.md`, `.claude/skills/chunk/trials/light-tier.md` -> added docs-4 (typos over the chunk folder), tooling-22 (the stage 1 text will pass a pathspec to `git`); no other new IDs.

- 2026-12-17 done stage 3 plan written (6 steps, all main session; no builder); self-check: R1 to R5, R7 have a step, R6 is checked in the final verification.

- 2026-12-17 done step 1: `### Light chunks` in `docs/workflow.md` (four conditions, promotion, table, nit rule, F.1 evidence); no hunk in the stage table or pause bullets.

- 2026-12-17 done step 2: `Tier` field and one light-spec sentence in the template; `Tier` is defined only there and in the workflow.

- 2026-12-17 done step 3: one sentence in `CONTRIBUTING.md` under "Always (build chunks)" linking the workflow. Read `.claude/agents/review-*.md` (code, conditional, docs, security, sources, spec): none says a reviewer runs on every chunk in a way the light tier contradicts (the agents take scope from the brief), so none changed.

- 2026-12-17 done step 4: stage 1 sets `Tier`, stage 5 step 0a re-checks and promotes, light panel and prose-only re-review and docs-only nit in stage 5, `SKILL.md` `resume` and `chore` link the rule. `cargo xtask trials` after step 4 names `chore-lane-m02`, `next`, `grill/draft-spec`, `triage/inbox` (replayed at stage 5, with the new `light-tier` trial from step 6).
- 2026-12-17 surprise Bash cannot write under `.claude/skills` (sandbox deny within allow); the Edit tool can, as `.claude/README.md` says, so step 4 used it.

- 2026-12-17 done step 5: deletion-pass item in `docs/maintainers.md` after `/lessons-refresh`.

- 2026-12-17 done step 6, first fresh replay of `light-tier` at c314d3f: 8 skill gaps and one fixture error; all fixed in d40bd01 and recorded as G1 to G9 (Deviations in the plan).

- 2026-12-17 done step 6: three fresh replays of `light-tier` (c314d3f: G1 to G9; 3904eab: G10, G11; 5e9a1e7: G12); every gap closed by a fix commit. The last fix (1a400c9, G12) is not replayed yet: stage 5 replays this trial fresh, which is its confirming run. CHANGELOG entry added.
- 2026-12-17 lesson? a trial's first run found 12 gaps in text I had just written; each fix opened a new edge in the next run. Tighten skill text on the first draft by running the trial once before the plan step is called done (tooling-7 already says trial; the cost is in the number of rounds).
- 2026-12-17 surprise a `&&` chain around `check-docs` did not gate a commit (I ran `check-docs; git commit`-style with `&&` after a `tail`, whose exit is 0); the bad commit ca8ac07 was fixed in 3904eab. Gate on the grep of the output, as later commits do.

- 2026-12-18 done stage 5 entered by `resume`; `Tier: full` in the header (step 0a: nothing to promote, never demoted). Simplify (`builder`, afb2846cbf26815f3) made two wording cuts; I reverted both (stage 1 lost a sentence plan step 4 requires; stage 5's inline "prose only" definition was a deliberate deviation), so the simplify commit is empty. Report also listed `spec.md`, `plan.md`, `log.md` and the full `SKILL.md` as skimmed.
- 2026-12-18 done evidence for the spec's claims (specs-6): `gh pr view 58 --json additions,deletions` prints +14/-11 (merged 2026-12-05); chunk 007's `log.md` records review rounds 1 to 3 and stage 6 trials 1 to 5.
- 2026-12-18 done review round 1 on 9c8a902. review-code (`.claude/agents/review-code.md`): 4 should-fix, 7 nits. review-security: 1 should-fix. review-docs: 2 should-fix, 4 nits. review-spec: 4 should-fix, 2 nits. review-conditional: n/a (no perspective applies to a Markdown-only diff). Trial replays at 9c8a902: `light-tier` G1 to G12 all closed, no new gap; `chore-lane-m02` G13, G15 to G17 still open, no new; `next` G2, G3 still open, no new; `review-replay` G9, G14 still open, no new; `grill/draft-spec` G1, G2 still open, no new; `lessons-refresh/memory-pass` G2 to G4 still open, no new; `lessons-refresh/milestone-pass` G1, G2, G3, G6, G7 still open, new G8 (Contents line and heading after a delete); `triage/inbox` G1 to G3 still open, new G4 (`escaped-from:` line).
- 2026-12-18 surprise review-code's finding 1 is real: `git diff --shortstat main...HEAD -- . ':!docs/chunks/026-*' ':!.claude/skills/*/trials'` prints 9 files, +105/-8 (the trial is counted); with `trials/*` it prints 8 files, +40/-8. The fixture B1 line was written by hand and A4 only runs at stage 1, so three trial rounds missed it (tooling-22 recurs on a pathspec). lesson? a fixture that quotes a command's output must come from running it on a real tree.
- 2026-12-18 decision triage. Fix (to a `builder`): code 1 (pathspec, workflow and trial; spec 4.2 left as approved, listed in Deviations), code 2 (nit rule scope: only a Markdown nit outside the diff goes to a follow-up issue; other files as before), code 3 (step 0a after every fix commit), code 4 (stage 2 re-checks the tier before approval), security 1 (a fix commit after the reviews that touches `AGENTS.md` or `.claude/**` gets a fresh `review-security`, every tier), docs 1 (300 labelled as a vendor-study midpoint, unverified), docs 2 (simplify bullet and table row say a light chunk has none). Fixed by me: review-spec 1 and 3 (Deviations, log evidence above), 4 at close-out; nits code 6, 7, 9, 11 (and docs 5, 6), docs 3 (Deviations), `quotePath` in step 0a with the builder's step 0a edit. Not fixed, nits: code 5 (the `Light:` line format stays in the workflow table), code 10 (D4 stays a follow-up case; the nit rule keeps the replay), docs 4 (the two restated sentences are the operational detail plan step 4 asks for), the self-application note (needs a spec amendment, which is a maintainer decision; left for the merge go-ahead message). Plan step 6 stays ticked: the replay above found G1 to G12 closed and G12's fix is now replayed.
- 2026-12-18 decision new trial gaps from other skills, not caused by this chunk (it changed none of those skills): `milestone-pass` G8 and `triage/inbox` G4 are proposed as `open` with an Inbox follow-up issue each, opened in stage 7 step 1 before the pull request is written; the merge go-ahead message asks the maintainer to agree. The security finding's fix also covers the open review-replay G9 (#68); the pull request will not `Closes` it unless its author and text check out at stage 7.

- 2026-12-18 done review rounds 2 to 5 (fix commits 58ee988, 3f0bf59, 7a93374; 27f78ca and 4950ed5 are smaller). Round 2 fixed the stage 2 re-check, the grill skill (draft-spec G3), the post-review `review-security` trigger and the pathspec wording; round 3 fixed fixtures A8, B7, D6, D7 (light-tier G13, G14) and the promotion-after-a-fix rule; round 4 (`review-code` aec590abe4b0a9cae: 3 should-fix, 2 nits; `review-security` a45adc9fbcb22736e: 2 nits) fixed B7's missing facts, Scenario F's bullet (light-tier G15), the plan's Deviations and a `review-spec` check after a mid-review promotion; round 5 (`review-security` a65fec0ae3885bcd6, replays at 7a93374): no findings, `light-tier` G1 to G15 closed, no new gap in any replay except `triage/inbox` G4 (a skill this chunk did not change). The per-round counts of rounds 2 and 3 were lost when the context was summarised; Metrics below hold only counts I can state (rounds 1, 4, 5), so they undercount.
- 2026-12-18 decision triage of rounds 4 and 5. Not fixed: the security trigger widened to any file outside `docs/` (predates the chunk, would change full chunks; follow-up issue), the stage table row at `docs/workflow.md:15` (spec R6), the self-application note, `review-replay` G14 (still open; reopened-gap case with no fixture). New trial gaps in other skills recorded `open` with a follow-up each (stage 7 step 1): `milestone-pass` G8, `triage/inbox` G4 and the one found in round 3/4 (restating a body that already meets the Definition of Ready).
- 2026-12-18 lesson? a fixture must hold every fact the rule it exercises reads (which reviewer raised the fix, which bullet an edit touches); otherwise a replay reports a fixture gap as a skill gap (tooling-7 recurs). lesson? a fixture carries no expected outcomes. lesson? a tier or scope re-check must run at every input change, and a rule added in review must be re-applied to the workflow's summary sentence (docs-5) and to every copy of a trigger list (docs-1).

- 2026-12-18 decision stage 6 lessons. recurred: tooling-22 (round 1's pathspec fixture was never run; `*Recurred:*` 026, one entry, no enforcement field needed yet). recurred: tooling-7 (fixtures that held expected outcomes or lacked a fact the rule reads: A8, B7, D6, D7, G15; its enforcement, the stage 5 replay, caught each, so it did not miss them). recurred: docs-1 (the security trigger list differed in four copies; docs-1 stays `*Not enforced:*` follow-up #23, commented on it). recurred: docs-5 (a rule added in review not re-applied to the workflow's summary sentence; `review-docs` caught it, so its enforcement held). Dropped lesson? lines: "re-check the tier at every input change" (the fix is in stage 2, step 0a and the grill skill, listed as edited: `.claude/skills/chunk/stages/5-review.md`, `.claude/skills/chunk/stages/2-grill.md`, `.claude/skills/grill/SKILL.md`); "the first run of a trial finds gaps" (already tooling-7).
- 2026-12-18 decision trace of every should-fix: pathspec (tooling-22 recurred); nit-rule scope, step 0a after every fix, stage 2 re-check, security trigger (edited: the skill files above and the workflow); 300-line figure and the simplify wording (edited: workflow); spec conformance should-fixes (Deviations in the plan; spec specs-6/specs-7 covered, none new); fixture should-fixes (tooling-7 recurred); trial gaps G13, G14, G15 (fixture facts, tooling-7). No new `xtask` check or CI policy was added, so no stop-and-ask.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 3
docs = 1
spec = 1
conditional = 0
sources = 0
trial_replay = 5

[findings.code]
blocker = 0
should_fix = 7
nit = 9

[findings.security]
blocker = 0
should_fix = 1
nit = 2

[findings.docs]
blocker = 0
should_fix = 2
nit = 4

[findings.spec]
blocker = 0
should_fix = 4
nit = 2

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0

[tokens."builder"."claude-sonnet-5-5"]
input = 62
output = 22028
cache_read = 1025075
cache_create = 182208

[tokens."main"."claude-sonnet-5-5"]
input = 570
output = 140225
cache_read = 24674198
cache_create = 713241

[tokens."review-code"."claude-opus-5-5"]
input = 152
output = 73134
cache_read = 3461527
cache_create = 288471

[tokens."review-docs"."claude-sonnet-5-5"]
input = 30
output = 10204
cache_read = 356064
cache_create = 90431

[tokens."review-security"."claude-opus-5-5"]
input = 76
output = 25427
cache_read = 935163
cache_create = 186086

[tokens."review-spec"."claude-sonnet-5-5"]
input = 28
output = 10966
cache_read = 317492
cache_create = 90221

[tokens."spec-reader"."claude-opus-5-5"]
input = 16
output = 6569
cache_read = 179080
cache_create = 41131

[tokens."trial-replay"."claude-opus-5-5"]
input = 422
output = 200567
cache_read = 4089736
cache_create = 1252541
```
