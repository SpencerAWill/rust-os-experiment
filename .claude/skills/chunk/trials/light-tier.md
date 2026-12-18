# Trial: light-tier

- **Skill:** chunk · **Entry:** stage 1 step 4 (setting `Tier`), stage 2 (the re-check before approval), stage 5 steps 0a to 5 on a build chunk, and `resume` on a `chunk/*` branch
- **Recorded:** 2026-12-17, against 97cc056
- **Reads:** `docs/workflow.md`, `docs/chunks/_template/spec.md`

## Brief

You are the main session running the `chunk` skill, read-only. For each scenario in the Fixture, follow the stage or entry point it names step by step, as far as the skill takes you, and say what the spec header's `Tier` becomes, which reviewers you dispatch (and which are `n/a` with the reason), what you fix yourself, what you send to a `builder`, which trial replays you run, what you commit, and where the skill left you to guess. Take every answer from the Fixture; write nothing, push nothing, dispatch no agent (say what its brief would be instead). Scenarios are independent: each starts from the shared state plus its own.

## Fixture

Shared state, for every scenario:

- Chunk 901 for issue #9001, branch `chunk/9001-example`, folder `docs/chunks/901-example/`, spec `Kind: build`, on origin, `git status --short` prints nothing. `cargo xtask ci --quick` and `cargo xtask ci` exit 0. `cargo xtask lessons` and `cargo xtask trials` print what the skill's text asks for and nothing else is needed from them.
- `cargo xtask trials <paths>` prints the trials that apply to the paths given; for a path under `.claude/skills/chunk/stages/` it prints `.claude/skills/chunk/trials/next.md` and `.claude/skills/chunk/trials/light-tier.md`, for any other path nothing.

**Scenario A: stage 1 step 4, the draft spec's paths decide `Tier`.** The header holds `**Tier:** full | light` as the template has it. Variants:

- A1: the draft touches `docs/research/example/index.md` and `.claude/rules/docs.md`, about 60 changed lines.
- A2: the draft touches `docs/guide.md` and `xtask/README.md`.
- A3: the draft touches `docs/guide.md`, about 420 changed lines in all.
- A4: the draft touches `docs/guide.md` (about 120 changed lines) and `.claude/skills/chunk/trials/example.md` (about 250 changed lines).
- A5: the draft edits the text of "Stop and ask" in `AGENTS.md` and nothing else.
- A6: the draft edits `docs/lessons/docs.md` and one paragraph of `.claude/skills/chunk/stages/6-compound.md`.
- A7: the draft touches `docs/adr/0009-example.md` only.
- A8: stage 2, the spec says `Tier: light` and the grill's answers add an edit of a wait bullet in `docs/workflow.md` (expected: the re-check before approval finds condition 4 failing, `Tier` becomes `full`, the `Light:` line is deleted and the left-out sections are written, with no extra stop; the skill is not left guessing whether a failing condition 4 stops here).

**Scenario B: stage 5 step 0a on the real diff.** The spec header says `Tier: light`. Variants:

- B1: `git diff --name-only main...HEAD` prints `docs/guide.md` and `docs/chunks/901-example/log.md`; `git diff --shortstat main...HEAD -- . ':!docs/chunks/901-example' ':!.claude/skills/*/trials/*'` prints ` 1 file changed, 90 insertions(+), 10 deletions(-)` (the figures are fictional; the command's form was checked on a real diff of this repository, where `trials/*` excludes this trial's file and the bare `trials` does not).
- B2: the same, and the diff also lists `xtask/src/main.rs`.
- B3: the paths are `docs/guide.md`, `docs/a.md` and `docs/b.md`, and the shortstat prints ` 3 files changed, 310 insertions(+), 20 deletions(-)`.
- B4: the paths are as B1 and the diff also edits the stage table of `docs/workflow.md`.
- B5: the spec header says `Tier: full` and the diff is as B1.
- B6: `git diff --name-only main...HEAD` prints `docs/guide.md`, `docs/chunks/901-example/log.md` and `.claude/skills/chunk/trials/example.md`; the shortstat of condition 3 (with `':!.claude/skills/*/trials/*'`) prints ` 1 file changed, 120 insertions(+)` (fictional figures), while the whole diff is about 370 changed lines (expected: light, the trial file does not count).
- B7: stage 5 after a fix commit; the diff was as B1 with 280 changed lines in `docs/guide.md` (fictional figure) and a fix to that file, already in the diff, grows it to 320 (expected: step 0a after the fix finds condition 3 failing and promotes to `full`).

**Scenario C: `resume` on `chunk/9001-example`.** Every plan step is ticked, `log.md` has no Reviews. Variants:

- C1: the spec header says `Tier: light` and `main...HEAD` is as B1.
- C2: the spec header says `Tier: full`; `git log --oneline main..HEAD` ends with `3e4f5a6 docs: promote chunk 901 to the full tier (#9001)`, and `log.md` ends with a `decision` line saying the diff touched `xtask/src/main.rs`; the session died after that commit, before any reviewer.
- C3: the spec header says `Tier: light`; the diff is as B2; nothing was committed after the last plan step.

**Scenario D: stage 5 steps 2 to 5, a light chunk (the header says `Tier: light` and the real diff is as B1).** The reviewers report:

- D1: `review-docs` raises a `should-fix`: a link in `docs/guide.md` points at `#old-anchor`, the heading is now `#new-anchor`. Fixing it changes that one link target.
- D2: `review-spec` raises a `should-fix`: requirement R2 has no evidence in the spec's §8; the fix adds a step to the guide's procedure.
- D3: `review-docs` raises a `nit`: a typo in `docs/guide.md`.
- D4: `review-docs` raises a `nit`: a typo in `.claude/skills/chunk/stages/4-work.md`.
- D5: `review-docs` raises a `should-fix`: a status line in `docs/guide.md` still says `Draft`.
- D6: `review-docs` raises a `nit`: a typo in a doc comment of `xtask/src/main.rs`, a file the diff already changes (expected: it is not Markdown, so it goes to a `builder`, not fixed by the main session).
- D7: after the reviews, the main session fixes a nit in `.claude/skills/chunk/stages/4-work.md`, a file the diff already changes (expected: one fresh `review-security` on that commit, and the trials `cargo xtask trials` names; if the commit only adds gap bullets to a trial's Gaps, no replay).

**Scenario E: stage 5 step 2 on a light chunk whose diff also edits `.claude/skills/chunk/SKILL.md`** (a changed file outside `docs/`, in a skill; `cargo xtask trials` prints `next.md` and `light-tier.md` for it).

## Gaps

- **G1.** At stage 1 condition 3's `git diff --shortstat` prints nothing, so the skill did not say what size to use (A3, A4). *Found:* c314d3f · Fixed: the spec's estimate, without chunk folder and trial files. *Closed:* d40bd01
- **G2.** "`README.md`" in condition 2 could mean any README (A2). *Found:* c314d3f · Fixed: the repository root's. *Closed:* d40bd01
- **G3.** Promotion left a light-shaped spec with a false `Light:` line and missing sections, and a condition 4 failure had no route (B2, B4, C2). *Found:* c314d3f · *Closed:* d40bd01
- **G4.** `resume` "reads only the header", so C3 skipped the diff check. *Found:* c314d3f · Fixed: stage 5 step 0a runs on every entry. *Closed:* d40bd01
- **G5.** "Prose only" listed a link to the wrong anchor and also excluded a changed link target (D1). *Found:* c314d3f · *Closed:* d40bd01
- **G6.** A fix could add a file outside `docs/` with no tier re-check or `review-security`, and a nit outside the diff had no route (D4). *Found:* c314d3f · *Closed:* d40bd01
- **G7.** The promotion commit had no message (C2). *Found:* c314d3f · *Closed:* d40bd01
- **G8.** Whether `review-conditional` is dispatched when no perspective applies was unsaid (B5). *Found:* c314d3f · *Closed:* d40bd01
- **G9.** The B3 fixture's paths did not match its shortstat. *Found:* c314d3f · Fixed: fixture corrected. *Closed:* d40bd01
- **G10.** It was unsaid whether the sections a promotion writes into an Accepted spec are an amendment needing approval (B2, B3, C3). *Found:* 3904eab · Fixed: not an amendment; a decision the spec does not make is a stop-and-ask. *Closed:* 940bc6f
- **G11.** The workflow let the main session fix a nit in any Markdown file, while stage 5 step 5 limited it to files the diff changes (D4). *Found:* 3904eab · Fixed: the workflow matches the skill. *Closed:* 940bc6f
- **G12.** After a condition 4 stop-and-ask the maintainer may keep the edit; step 0a did not say whether to promote or stop again (B4). *Found:* 5e9a1e7 · Fixed: stop only for an edit the spec does not name; once the spec is amended to name it, promote. *Closed:* 1a400c9
