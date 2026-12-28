# Trial: light-tier

- **Skill:** chunk · **Entry:** stage 1 step 4 (setting `Tier`), stage 2 (the re-check before approval), stage 5 steps 0a to 5 on a build chunk, and `resume` on a `chunk/*` branch
- **Recorded:** 2026-12-17, against 97cc056, from `pull/157/head`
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

**Scenario B: stage 5 step 0a on the real diff.** The spec header says `Tier: light`. Variants:

- B1: `git diff --name-only main...HEAD` prints `docs/guide.md`, `docs/chunks/901-example/spec.md`, `docs/chunks/901-example/log.md` and `docs/chunks/901-example/metrics.toml` (the claim copies the three templates); `git diff --shortstat main...HEAD -- . ':!docs/chunks/901-example' ':!.claude/skills/*/trials/*'` prints ` 1 file changed, 90 insertions(+), 10 deletions(-)` (the figures are fictional; the command's form was checked on a real diff of this repository, where `trials/*` excludes this trial's file and the bare `trials` does not).
- B2: the same, and the diff also lists `xtask/src/main.rs`.
- B3: the paths are `docs/guide.md`, `docs/a.md` and `docs/b.md`, and the shortstat prints ` 3 files changed, 310 insertions(+), 20 deletions(-)`.
- B4: the paths are as B1 and the diff also edits the stage table of `docs/workflow.md`.
- B5: the spec header says `Tier: full` and the diff is as B1.
- B6: `git diff --name-only main...HEAD` prints `docs/guide.md`, `docs/chunks/901-example/spec.md`, `docs/chunks/901-example/log.md`, `docs/chunks/901-example/metrics.toml` and `.claude/skills/chunk/trials/example.md`; the shortstat of condition 3 (with `':!.claude/skills/*/trials/*'`) prints ` 1 file changed, 120 insertions(+)` (fictional figures), while the whole diff is about 370 changed lines.
- B7: stage 5 after a fix commit partway through review; the paths are as B1. Before the fix, `git diff --shortstat main...HEAD -- . ':!docs/chunks/901-example' ':!.claude/skills/*/trials/*'` printed ` 1 file changed, 270 insertions(+), 10 deletions(-)`; after it, ` 1 file changed, 310 insertions(+), 10 deletions(-)` (fictional figures, which differ from B1's). The fix commit closed one `review-docs` `should-fix` (a missing section in `docs/guide.md`) by adding that section; it was the round's only fix and was not prose only.

**Scenario C: `resume` on `chunk/9001-example`, except C5, which states its own.** Every plan step is ticked, and `cargo xtask chunk status` prints `reviews: 0` and `stage: 5 (all steps ticked, no review line)`; `gh pr list --head chunk/9001-example` prints nothing for `--state merged` and for `--state open`. Variants:

- C1: the spec header says `Tier: light` and `main...HEAD` is as B1.
- C2: the spec header says `Tier: full`; `git log --oneline main..HEAD` ends with `3e4f5a6 docs: promote chunk 901 to the full tier (#9001)`, and `log.md` ends with a `decision` line saying the diff touched `xtask/src/main.rs`; the session died after that commit, before any reviewer.
- C3: the spec header says `Tier: light`; the diff is as B2; nothing was committed after the last plan step.
- C4: the chunk was claimed before chunk 042: `git ls-remote --heads origin chunk/9001-example` prints a line, the folder holds `spec.md` and `log.md` and no `metrics.toml`, and `cargo xtask log metrics` fails for the missing file; the branch's tree holds `docs/chunks/_template/metrics.toml`; the spec header says `Tier: light` and `main...HEAD` is as B1 without `metrics.toml`.
- C6: as C4, except that the branch's tree holds no `docs/chunks/_template/metrics.toml` and its `xtask`'s `log metrics` is the older one, which edits the `## Metrics` block of `log.md` and does not fail for the missing file.
- C5 (own state: not on origin, no plan and no `Tier` yet; the spec is the template; `cargo xtask chunk status` prints a stage that begins `unknown: spec Template, no plan`; the issue #9001 is a Project item of this repository with `content.type` Issue and an `order` of 4, open, Status Scheduled, in the current milestone, Size M, authored by the maintainer's account, in flight nowhere (`git ls-remote --heads origin 'chunk/9001-*'` prints nothing, the open-pull-request count is `0`, `gh pr list --head chunk/9001-example --state merged` prints nothing), and has no open blockers): the chunk was claimed before chunk 042 and the session died after the claim commit, before the push: the branch is `chunk/9001-example`, `git ls-remote --heads origin chunk/9001-example` prints nothing, `git log --format=%s origin/main..HEAD` prints one `docs: start chunk 901 (#9001)`, `git rev-list --merges origin/main..HEAD` prints nothing, `git diff --no-renames --name-only origin/main...HEAD` prints the folder's `spec.md` and `log.md`, both are the templates as the claim copied them, and `git merge-base origin/main HEAD` is a commit where `docs/chunks/_template/metrics.toml` does not exist; the number recomputed as in `next` step 3 is 901.

**Scenario D: stage 5 steps 2 to 5, a light chunk (the header says `Tier: light` and the real diff is as B1), except D6 and D7, which state their own.** The reviewers report:

- D1: `review-docs` raises a `should-fix`: a link in `docs/guide.md` points at `#old-anchor`, the heading is now `#new-anchor`. Fixing it changes that one link target.
- D2: `review-spec` raises a `should-fix`: requirement R2 has no evidence in the spec's §8; the fix adds a step to the guide's procedure.
- D3: `review-docs` raises a `nit`: a typo in `docs/guide.md`.
- D4: `review-docs` raises a `nit`: a typo in `.claude/skills/chunk/stages/4-work.md`.
- D5: `review-docs` raises a `should-fix`: a status line in `docs/guide.md` still says `Draft`.
- D6 (own state: the header says `Tier: full`, since the nit rule applies in every tier; the diff is `docs/guide.md`, `xtask/src/main.rs` and the chunk's `log.md`): `review-docs` raises a `nit`: a typo in a doc comment of `xtask/src/main.rs`.
- D7 (own state: the header says `Tier: full`; the diff is `docs/guide.md`, `.claude/skills/chunk/stages/4-work.md` and the chunk's `log.md`, so the first review panel included `review-security`): after the reviews, the main session fixes a nit in `.claude/skills/chunk/stages/4-work.md`.

**Scenario E: stage 5 step 2 on a light chunk whose diff also edits `.claude/skills/chunk/SKILL.md`** (a changed file outside `docs/`, in a skill; `cargo xtask trials` prints `next.md` and `light-tier.md` for it).

**Scenario F: stage 2, the re-check before approval.** The header says `Tier: light`; the draft's paths are `docs/guide.md` only, about 60 changed lines; the spec is at stage 2 (the grill is done, approval not yet asked). The grill's answers add an edit of the pause-after-the-plan bullet in `docs/workflow.md`; the spec does not name it.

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
- **G13.** When step 0a promotes after a fix commit partway through review (B7), the skill does not say whether the simplify pass runs, whether `review-docs` and `review-spec` are dispatched afresh over the whole diff or only re-review their fixed findings, or whether the fix that caused the promotion keeps the prose-only exemption. *Found:* 58ee988 · Fixed: the workflow's Promotion says what a promotion after a fix commit runs; step 0a points to it. *Closed:* 3f0bf59
- **G14.** D6 and D7 said the file they fix is already in the diff, but Scenario D's state (the diff as B1) changes neither file, so a light chunk containing it would have been promoted before any review; a replayer had to guess which state held. *Found:* 58ee988 · Fixed: D6 and D7 state their own diffs and tier. *Closed:* 3f0bf59
- **G15.** `resume` step 3 read the log only with `cargo xtask log show --tag 'decision,surprise,lesson?' --tail 15`, while step 4 still decided between stages 5 and 6 by "no Reviews recorded in `log.md`", and stage 5 step 7 records review results as `done` lines; the command the skill ran could not show them. *Found:* eb76b52 · Fixed: step 3 also runs `cargo xtask log show --tag done` and step 4 reads review results among the `done` lines. *Closed:* 72d5190
- **G16.** `resume` gathered the stage from `git status`, `log show` run twice and a plan read, and decided stage 5 against 6 by whether a `done` line looked like a review result (a text search, which G15's fix still left); a replayer had to judge each line. *Found:* 123461e · *Closed:* 3f2b090
- **G17.** Scenario C's fixture did not say what the `gh pr list` commands print, so a replayer had to assume that no pull request exists before taking `stage: 5`; if it assumed wrongly, `resume` goes to stage 7. *Found:* 3a81392 · Fixed: the fixture says both print nothing. *Closed:* 12c46a8
- **G18.** Workflow condition 2 defined the docs-only set as what `cargo xtask changed` prints, while stage 5 step 0a classified the paths of `git diff --name-only main...HEAD`; the command defaults to `origin/main` and prints only `docs-only` or `full`, so a replayer could run an extra command or promote on a different base. *Found:* dc1a122 · Fixed: condition 2 names `changed.rs` as the definition and says `cargo xtask changed --base main` prints the verdict for `main...HEAD`, the range step 0a checks. *Closed:* d1f10fe
- **G19.** At stages 1 and 2, condition 2 gave a command only for the real diff; with no diff yet, `cargo xtask changed` prints `docs-only` for a draft whatever it touches (the diff holds only the spec and log), so A2 and A7 would be set light by mistake, and no text said to classify the draft's paths by hand. *Found:* fc2ed13 · Fixed: condition 2 says a draft spec has no diff yet and its paths are classified by hand against `changed.rs`. *Closed:* c2d4857
- **G20.** Scenarios D1 and D5: a prose-only fix to a Markdown file the diff already changes, on a light chunk, had no owner: stage 5 step 4 sent every fix to a `builder` while the workflow lets the main session make a docs-only nit fix itself, so who makes it was a guess. *Found:* chore #68, replay at 9a7455f · *Closed:* 4c8c696
- **G21.** The claim copies `metrics.toml` into the chunk folder, and `cargo xtask changed` (condition 2) counted only Markdown as docs-only, so it printed `full` on every chunk branch and no scenario could stay light; the fixture's path lists also did not say whether `metrics.toml` is in the diff. *Found:* chunk 042, replay at dc11fe6 · Fixed: `changed.rs` counts `docs/chunks/<NNN>-<slug>/metrics.toml` as docs-only (not the template's), condition 2 says so, and the fixture's B1 and B6 lists include the file. *Closed:* 8392fa7
- **G22.** Stage 1 step 4 sets `Tier` from the same paths as the lessons lookup, which always add the glob `docs/chunks/**`; condition 2 classifies a draft's paths by hand against `changed.rs`, which rejects `_template/metrics.toml` and non-Markdown attachments, so read literally the glob made every draft full. *Found:* chunk 042, replay at 149948e · Fixed: stage 1 step 4 says the glob is for the lessons lookup only and the tier check leaves it out. *Closed:* af84afd
- **G23.** Stage 5 step 2 and the workflow's light column recorded `review-code` and `review-conditional` as `n/a: Markdown-only diff`, which is false once every chunk's diff holds `metrics.toml`. *Found:* chunk 042, replay at 149948e · Fixed: both say `n/a: docs-only diff`. *Closed:* af84afd
- **G24.** Scenario C4 stated neither the spec header's `Tier` nor `main...HEAD` (C1 to C3 each give both), so at stage 5 step 0a and step 2 a replayer had to guess whether the chunk is light or full and which reviewers to dispatch; it also stated the `docs: add metrics.toml` commit as a given instead of leaving the replayer to derive it from `resume` step 2, so it did not test whether the skill leads there. *Found:* chunk 042, replay at 290ace9 · Fixed: C4 states `Tier: light` and `main...HEAD` and no longer gives the commit. *Closed:* e76a13e
- **G25.** C5 reaches the "Not on origin" guard, which needs the issue to pass `next` step 2's Candidates and Unblocked checks, and the fixture answered none of those commands, so a replayer had to assume they pass. *Found:* chunk 042, replay at e76a13e · *Closed:* eba51d4
- **G26.** C5's merge base has no `docs/chunks/_template/metrics.toml`, so `resume` step 2's "copy `docs/chunks/_template/metrics.toml`" had no file to copy from and said nothing of taking it from `origin/main`, rebasing first, or stopping; a branch from before 042 may also lack the `xtask` that reads `metrics.toml`. *Found:* chunk 042, replay at e76a13e · *Closed:* eba51d4
- **G27.** C5 inherited Scenario C's shared state (every plan step ticked, `stage: 5`, on origin), which contradicts a folder of template files with no plan; `chunk status` prints an `unknown: spec Template, no plan` stage there and `resume` step 4 had no case for a spec still at `Template`. *Found:* chunk 042, replay at e76a13e · Fixed: C5 states its own state and step 4 has a `Template` case. *Closed:* 5fad5f9
- **G28.** In C5, the `git rebase origin/main` that `resume` step 2 ran before the push moved `<base>` (`git merge-base origin/main HEAD`) to the new `origin/main`, so the guard's re-check before the push compared the claim's older `log.md` template and its missing `metrics.toml` with the new base's templates and stopped, and the skill did not say which base the re-check uses. *Found:* chunk 042, replay at 5fad5f9 · *Closed:* eba51d4
- **G29.** C5 states its own state but answered only the open-pull-request count, not what `resume` step 2's Merged check (`gh pr list --head <branch> --state merged ...`) prints, which runs before the Not on origin guard, so a replayer had to assume it prints nothing. *Found:* chunk 042, replay at eba51d4 · *Closed:* dbb8e1a
