# 008 plan: Replayable skill trials

- **Status:** Historical: executed in PR #70 (2026-12-05); the spec and the code are authoritative.
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The format and the role come first, so the trials are written to them. Then come the trials: the M0.2 chore-lane trial and its 008-R6 replays first, the other initial trials after. The process text (stage 5, chore step 5, stage 3) follows, with its own trial. The `check-docs` check lands after every skill has a trial, so CI never fails between commits. The tooling-7 edit is last, because its `*Enforced by:*` path must already be tracked.

The main session writes every file under `.claude/skills/` with the Write and Edit tools, since sandboxed Bash cannot write there ([log.toml](log.toml)). `trial-replay` is a new agent file, so it is not registered in the session that writes it. Until the next session starts, a replay is a general-purpose agent on Opus with the prompt "Read `.claude/agents/trial-replay.md` and follow its body", then the brief. Each dispatch is logged with how it was made.

A replay brief is the trial path and the revision, with nothing of the main session's reasoning. Before a replay at an old revision, the main session runs `git fetch origin <ref>` for the trial's `from` ref.

## 2. Steps

### Step 1: Trial format and the trial-replay role (R1, R2)

- [x] **Who:** main session
- **Files:** `.claude/README.md` (Contents: `skills/<skill>/trials/` and `agents/` mention `trial-replay`; a new "Skill trials" section with §4.1's format, template block and rules), `.claude/agents/trial-replay.md` (new), `docs/workflow.md` (Roles table row: `trial-replay.md`, Opus, no).
- **Test first:** `git grep -n 'trial-replay' .claude docs/workflow.md` prints nothing.
- **Change:** §4.1 and §4.2. The agent file uses `spec-reader.md`'s frontmatter shape (`model: opus`, `effort: medium`, `tools: Read, Grep, Glob, Bash`) and its wording for "never change the working tree". Its report format is one line per recorded gap (`G<k>: closed|reopened|still open: <evidence>`), then new gaps as ready-to-append `G` bullets, under 600 words.
- **Verify:** the grep finds all three files; `cargo xtask check-docs` passes.
- **Commit:** `docs: add the skill trial format and the trial-replay role (#39)`

### Step 2: The M0.2 chore-lane trial (R5)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/trials/chore-lane-m02.md` (new).
- **Test first:** n/a; step 3 is its test.
- **Change:** read [002's log](../002-process-sync/log.toml) review entries (rounds 1 to 4, the lines on chores and `resume` on a `chore/*` branch), and `git show 5544987:.claude/skills/chunk/SKILL.md`. Write one gap per chore-lane finding: `*Found:*` the round (`M0.2 review round <n>`), and `*Closed:*` the fixing commit among `d54e8dd`, `bde82d7`, `5ca69d8`, `fb5ad67` and `c82c1de`. Check each with `git show <commit> -- .claude/skills/chunk/SKILL.md docs/maintainers.md`. Set `**Recorded:** 2026-11-27, against 5544987, from \`pull/14/head\`` and `**Reads:**` with `docs/maintainers.md` and `.claude/agents/builder.md`. Each fixture answers the commands the old skill's chore step 1 and `resume` run, and is built to trigger one or more gaps: a Scheduled issue of Size M; one with no Order; a chore diff with a non-Markdown file outside `docs/`; uncommitted work on a `chore/*` branch; a merged chore pull request; a fork pull request on the same branch name. Only gaps in the chore lane and its resume path are included; the grill and infra findings are not.
- **Verify:** `cargo xtask check-docs` passes (no trial check yet); `log.md` lists the gap IDs against their finding lines in 002's log.
- **Commit:** `docs: add the M0.2 chore-lane trial (#39)`

### Step 3: Replay the M0.2 trial at both revisions (R6)

- [x] **Who:** main session dispatches two fresh replays (general-purpose on Opus with the agent file, as in §1)
- **Files:** `log.md`, plus `.claude/skills/chunk/trials/chore-lane-m02.md` if a gap or fixture is made more precise.
- **Test first:** n/a; the replays are the evidence.
- **Change:** `git fetch origin pull/14/head`, then one replay at `5544987` and one at `HEAD`, run in parallel. Where a result differs from spec 008-R6 (any gap not `reopened` at `5544987`, or not `closed` at `HEAD`), make the gap or fixture more precise and run both again, fresh. After two such rounds, ask the maintainer.
- **Verify:** `log.md` has each run's per-gap results, with the revision and the trial file's commit. The final pair meets 008-R6.
- **Commit:** `docs: log the M0.2 trial replays (#39)` (plus `fix:` commits for any trial edits)

### Step 4: The other initial trials (R5)

- [x] **Who:** main session, with one replay per trial
- **Files:** `.claude/skills/chunk/trials/next.md`, `.claude/skills/grill/trials/draft-spec.md`, `.claude/skills/triage/trials/inbox.md`, `.claude/skills/lessons-refresh/trials/milestone-pass.md` (all new), `log.md`.
- **Test first:** n/a.
- **Change:** write each as §4.5 says, recorded against the commit they are written on. `next.md` carries M0.2's empty-milestone gap (002 log, step 9 trial; `*Closed:*` the commit that fixed it, found with `git log -S` on `pull/14/head`), and its fixture also has a state with a chore, an in-flight chunk and a blocked chunk. `grill` runs on this chunk's draft spec at `4d00dfc`. `triage` uses Inbox issues #45 to #47 as trimmed JSON. `lessons-refresh` uses `docs/lessons/` at the trial's commit. Run one fresh replay per trial at `HEAD` and append its new gaps as `open`. For each open gap, open an Inbox follow-up issue with the Definition of Ready headings and the `ai-assisted` label, and link it from the gap bullet (§4.5). Do this unless the maintainer agrees to fix it here; that question goes in the merge go-ahead message, not as a new wait.
- **Verify:** each replay's result is in `log.md` with its commit; each `open` gap names an issue that `gh issue view` shows open; `cargo xtask check-docs` passes.
- **Commit:** `docs: add the next, grill, triage and lessons-refresh trials (#39)`

### Step 5: Replay steps in the loop (R3)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/stages/5-review.md` (step 2 bullet, step 3 triage line, step 5 re-replay, step 7 recording), `.claude/skills/chunk/SKILL.md` (`chore` step 5, and the chore `resume` paragraph: a resumed chore replays afresh), `.claude/skills/chunk/stages/3-plan.md` (step 3: the trial step after a new lane or entry point), `CONTRIBUTING.md` ("Reviews before a pull request": one line linking to stage 5).
- **Test first:** `git grep -n 'trial-replay' .claude/skills CONTRIBUTING.md` prints nothing.
- **Change:** §4.3. The rule lives in stage 5. Chore step 5 and CONTRIBUTING link to it and add only what differs for them (docs-1). Chore step 5 adds the override: results go in the PR's Reviews section, gaps in a chore commit.
- **Verify:** the grep finds all four files; `cargo xtask check-docs` passes.
- **Commit:** `docs: replay a changed skill's trials in review (#39)`

### Step 6: Trial the replay step (R3, R5)

- [x] **Who:** main session, with one replay
- **Files:** `.claude/skills/chunk/trials/review-replay.md` (new), `log.md`, and step 5's files for any gap fixed.
- **Test first:** n/a.
- **Change:** a trial whose fixture is a `git diff --name-only main...HEAD` list that touches `.claude/skills/grill/` and `docs/maintainers.md` but not `.claude/skills/triage/`, plus the trial files' headers. Its brief asks which replays stage 5 step 2 and chore step 5 dispatch, and how results are recorded in each lane. Replay it at `HEAD`. Fix the gaps in step 5's files and close them in the trial; re-run fresh after the fixes (tooling-7).
- **Verify:** the last replay reports no `reopened` and no new gap that changes what is dispatched, and `log.md` has it with its commit.
- **Commit:** `docs: add the review-replay trial (#39)` (plus `fix:` commits for gaps)

### Step 7: The trial check (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/trials.rs` (new), `xtask/src/check_docs.rs` (`mod trials;`, one call in `check`, and the module doc's list), `xtask/README.md` (`check-docs` row: "skill trials").
- **Signature:** `pub(super) fn check(files: &BTreeSet<String>, texts: &BTreeMap<String, String>) -> Vec<Problem>`. Globs in `**Reads:**` reuse `glob::validate` and `glob::matches`.
- **Test first:** in `trials.rs`'s `mod tests`, an accepting fixture with two skills, one trial having `**Reads:**`, a `from` ref, a multi-line gap and a `None.` trial. Then one rejecting test per §4.4 case 1 to 8, each broken in that case only and asserting exactly one problem and its fragment (xtask-6). Include `G01`, a `*Closed:*` of `fixed`, a 6-character hash, a `**Reads:**` glob that matches nothing, and a `trials/` directory with no `SKILL.md`. Add a CRLF copy of the accepting fixture (xtask-2). With `check` returning an empty `Vec`, every rejecting test fails on its count assertion.
- **Change:** implement §4.4 with messages in the existing style (`<what>; <fix>`).
- **Verify:** `cargo xtask test` passes. `cargo xtask check-docs` passes on the tree from steps 2 to 6. Check one test against one mutation (accept `G0`-prefixed IDs) with `cargo nextest run -p xtask <filter>`, and log the result.
- **Commit:** `feat(xtask): check skill trials (#39)`

### Step 8: Enforce tooling-7 (R7, R8)

- [x] **Who:** main session
- **Files:** `docs/lessons/tooling.md` (tooling-7 only), `log.md`.
- **Test first:** `git grep -n 'follow-up #55' docs/lessons/tooling.md` prints tooling-7's line.
- **Change:** §4.6: add the sentence, and replace `*Not enforced:* not yet; follow-up #55` with `*Enforced by:* \`xtask/src/check_docs/trials.rs\`, \`.claude/skills/chunk/stages/5-review.md\``. Then run the §4.7 grep, `git grep -n -i 'trial' -- docs .claude AGENTS.md CONTRIBUTING.md` (docs-5), and fix any description that contradicts the new rule. Log the output with its commit.
- **Verify:** the first grep prints nothing; `cargo xtask check-docs` passes.
- **Commit:** `docs: enforce lesson tooling-7 with saved trials (#39)`

## 3. Final verification

`typos` over the chunk folder (docs-4), then `cargo xtask ci` on the last commit, logged with its hash (specs-4). The PR description says `Closes #39` and `Closes #55`. The spec's §9 checklist. Stage 5 replays every chunk trial at the final commit, since the diff touches `.claude/skills/chunk/`; that run covers 008-R6's `HEAD` half (logged at 4d146b8, the last replay after a change to the chunk skill).

## 4. Lessons

- **tooling-7:** followed: steps 3, 4 and 6 are trials, and step 6 re-runs after fixes.
- **tooling-14:** followed: the chore lane's override of stage 5's `log.md` is in step 5, including its resume path.
- **tooling-20:** followed: stage 3's trial rule is added in stage 3's own file (step 5).
- **docs-1:** followed: the format lives in `.claude/README.md` and the replay rule in stage 5; other files link to them.
- **docs-2:** followed: the template block is in the same README section that tells agents to write trials.
- **docs-3:** followed: every claim in a trial or the log about M0.2 cites 002's log lines or a commit.
- **docs-4:** followed: `typos` over the chunk folder before the full `ci`; no short hash in `log.md` was flagged.
- **docs-5:** followed: step 8's `git grep`.
- **xtask-1:** n/a, because no new command reads the root; `check-docs` already does.
- **xtask-2:** followed: a CRLF test in step 7.
- **xtask-6:** followed: one input per case, inputs a naive parse accepts, and a mutation check.
- **specs-1:** followed: each "prints nothing" grep names its paths.
- **specs-2:** followed: 008-R6's evidence is step 3 on its own.
- **specs-3:** followed: step 7 has one test per §4.4 case.
- **specs-4:** followed: every logged run names its commit.
- **specs-6:** followed: step 2 checks each `*Closed:*` commit with `git show` before writing it.

## 5. Deviations

- **Step 1 to step 2:** the `.claude/README.md` Contents entry for trial directories moves to step 2, as the wildcard `skills/*/trials/`: `check-docs` rejects a Contents entry that matches no tracked path, and none exists until step 2.
- **Step 2:** the trial's `**Reads:**` adds `docs/workflow.md` to the plan's two paths, since it holds the Size rule that makes an issue a chore.
- **Step 3, 008-R6:** "each gap" is read as the M0.2 findings G1 to G11 and the closed G12; G13, found in round 1 at 2224d28, is `open` by definition and reported `still open` at both revisions (log, step 3 round 1 decision). The final-commit half ran in stage 5 at 106eca9, again at 5da722f and last at 4d146b8 (after `f306329`, the last change to the chunk skill's text; later commits touch only trial gaps and `log.md`): G1 to G12 closed, G13 still open each time.
- **Step 4:** committed as `docs: add trials for next, grill, triage and lessons-refresh (#39)`, not the planned message.
- **Step 5:** the verify "the grep finds all four files" found three; `stages/3-plan.md` says "runs its trial", not the agent name, and was checked by reading.
- **Step 6, beyond §4.3:** the review-replay trial's gaps made the stage 5 text more specific than §4.3: a fixed gap is recorded in the next commit, `docs: record trial gaps (#<issue>)`, not "the same commit as the fix or the next one" (G2, G5; for a chore, a `docs:` commit on its branch); a reopened gap fixed again gets a new `G<k>` "regression of G<j>" (G1); and a commit that only adds gap bullets or `*Closed:*` values does not replay, although §4.3 replays any trial-only change (G4).
- **Stage 5 review, beyond §4.1 and §4.7:** a trial recorded on a chunk's or chore's branch names `from pull/<n>/head` once its pull request exists (a chunk in its close-out commit; a chore in a `docs:` commit pushed after its pull request opens), and its ref is fetched before any replay of it, not only at an old revision; a commit that only adds that ref does not replay, a further narrowing of §4.3; `AGENTS.md`'s `check-docs` line and the pull request template's Reviews lists name skill trials.
