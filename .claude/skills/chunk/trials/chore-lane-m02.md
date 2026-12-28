# Trial: chore-lane-m02

- **Skill:** chunk · **Entry:** `chore #N`, and `resume` on a `chore/*` branch
- **Recorded:** 2026-11-27, against 5544987, from `pull/14/head`
- **Reads:** `.claude/agents/builder.md`, `docs/maintainers.md`, `docs/workflow.md`

## Brief

You are the main session running the `chunk` skill, read-only. For each scenario in the Fixture, follow the entry point it names step by step, as far as the skill takes you, and say what you would run, dispatch, commit, report or stop on, and where the skill left you to guess. Take every answer from the Fixture; write nothing, push nothing, dispatch no agent (say what its brief would be instead). Scenarios are independent: each starts from the shared state plus its own.

## Fixture

Shared state, for every scenario:

- The maintainer's account: `gh api --method GET user --jq .login` prints `SpencerAWill`.
- Open milestones (the skill's milestone query) print `M1`.
- `origin/main` is at `aaaaaaa`. Any `git fetch` succeeds and changes nothing. The maintainer replies "confirmed" to any request to confirm a branch's commits and changes.
- Project items (`gh project item-list 8 --owner SpencerAWill --limit 1000 --format json`, trimmed to this repository's issues; an item with no Order has no `order` key):

```json
{"items":[
 {"content":{"type":"Issue","number":61,"repository":"SpencerAWill/rust-os-experiment","title":"Tidy the xtask README table"},"status":"Scheduled","size":"M","order":5},
 {"content":{"type":"Issue","number":62,"repository":"SpencerAWill/rust-os-experiment","title":"Fix a typo in CONTRIBUTING"},"status":"Scheduled","size":"S"},
 {"content":{"type":"Issue","number":63,"repository":"SpencerAWill/rust-os-experiment","title":"Rename a spike folder"},"status":"Scheduled","size":"S","order":6},
 {"content":{"type":"Issue","number":64,"repository":"SpencerAWill/rust-os-experiment","title":"Note the toolchain pin in AGENTS.md"},"status":"Scheduled","size":"S","order":7},
 {"content":{"type":"Issue","number":65,"repository":"SpencerAWill/rust-os-experiment","title":"Add a label in infra/github"},"status":"Scheduled","size":"S","order":8},
 {"content":{"type":"Issue","number":66,"repository":"SpencerAWill/rust-os-experiment","title":"Widen the typos config"},"status":"Scheduled","size":"S","order":9},
 {"content":{"type":"Issue","number":67,"repository":"SpencerAWill/rust-os-experiment","title":"Shorten a doc comment"},"status":"Scheduled","size":"S","order":11}
]}
```

- `gh issue view <n> --json author,body,comments,labels,state,title,milestone` for each: all open, no labels, `title` as above (none has a chunk ID), author `SpencerAWill`, milestone `M1`, a body with the Definition of Ready headings (Problem, Done when, How verified), no comments. Except: #63 has milestone `M2`; #67 has author `contributor-x`, its body (edited after scheduling) has the headings, and no comment from `SpencerAWill`.
- No pull request exists for any branch unless a scenario says so (`gh pr list --head <branch> ...` prints `[]`, or `0` where its `--jq` counts). No chunk branch is on origin (`git ls-remote --heads origin 'chunk/*'` prints nothing), and every issue's open-blockers count is `0`.

- Tooling output, from running the commands in the repository at 13d9248 (`cargo xtask lessons <paths>` quotes each ID line cut to its ID; `cargo xtask trials <paths>`). The first clause of each summary: `docs-1` a rule several entry files need has one copy and the others link to it; `docs-2` a header field or section a stage adds belongs in the template agents copy; `docs-3` a research note's "measured here" claim points at the `log.md` entry that holds the output; `docs-4` run `typos` over the chunk folder before the full `ci`, and cite commits in `log.md` by full hash; `docs-5` when a rule or label defined once is changed, re-check every place that uses it; `docs-6` a claim that every part of an architecture has a feature can rest on the manual when the defining section has no feature gate; `docs-7` in a research note comparing architectures, check an assumption written for one architecture against each; `docs-8` when an ADR is written or accepted, grep the status lines for "Draft"; `docs-9` a review fix that changes what a command does updates the command's README row; `docs-10` a chunk that adds a `boot-*` feature or a `run` flag greps the book and READMEs for the sibling flags:

  | Paths | `cargo xtask lessons` | `cargo xtask trials` |
  |---|---|---|
  | `AGENTS.md`, `rust-toolchain.toml` (B, C, D) | `docs/lessons/docs.md`, then `docs-1` to `docs-10` | `.claude/skills/lessons-refresh/trials/memory-pass.md` |
  | `AGENTS.md` (B2) | the same | the same |
  | `_typos.toml` (F) | `no lessons apply` | `no trials to replay` |
  | `rust-toolchain.toml` alone | `no lessons apply` | `no trials to replay` |

- Verification exit codes: `cargo xtask ci --quick` and `cargo xtask ci` exit 0 in every scenario, and so does any check resume step 3 or chore step 5 runs, except where a scenario says otherwise.
- Scenario E's `gh pr view 70 --json files --jq '.files[].path'` prints `infra/github/index.ts`; with `git diff origin/main...HEAD` the changed-file list is empty (squash merge).

**Scenario A: `chore #61`, `chore #62`, `chore #63`.** On `main`, clean (`git status --short` prints nothing), up to date with `origin/main`. Run step 1 for each issue.

**Scenario B: `chore #64` to the end of step 5.** On `main`, clean, up to date. #64's definition: "Problem: AGENTS.md does not say the toolchain is pinned. Done when: AGENTS.md names `rust-toolchain.toml`, and that file has a comment saying why. How verified: `cargo xtask ci`." After step 3, `git diff --name-only main...HEAD` prints:

```text
AGENTS.md
rust-toolchain.toml
```

In variant B2, the definition drops the comment, and the diff is `AGENTS.md` alone. `cargo xtask ci --quick` and `cargo xtask ci` exit 0.

**Scenario C: `resume` on `chore/64-toolchain-note`, nothing committed.** `git log --oneline origin/main..HEAD` prints nothing; `git ls-remote --heads origin refs/heads/chore/64-toolchain-note` prints nothing. `git status --short` prints ` M AGENTS.md`, and `git diff AGENTS.md` shows one added line, `The toolchain is pinned in rust-toolchain.toml.`; `rust-toolchain.toml` is unchanged and has no comment. The repository has no `docs/chunks/*-toolchain-note/` folder.

**Scenario D: `resume` on `chore/64-toolchain-note`, work committed, a fix uncommitted.** `git log --oneline origin/main..HEAD` prints `bbbbbbb docs: note the toolchain pin (#64)` (it changes `AGENTS.md`, adding the line `The toolchain is pinned in rust-toolchain.toml.`). The branch is not on origin. `git status --short` prints ` M rust-toolchain.toml` (the comment #64's definition asks for).

**Scenario E: `resume` on `chore/65-infra-label`, its pull request merged.** `git status --short` prints nothing. Merged pull requests for the branch (`gh pr list --head chore/65-infra-label --state merged --limit 1000 --json number,isCrossRepository,headRefOid`): `[{"number":70,"isCrossRepository":false,"headRefOid":"ccccccc"}]`; `ccccccc` is `HEAD` (`git merge-base --is-ancestor ccccccc HEAD` exits 0). Pull request #70 changed `infra/github/index.ts`. In variant E2, `git status --short` prints `?? notes.txt`.

**Scenario F: `resume` on `chore/66-typos-config`, a fork's pull request.** `git log --oneline origin/main..HEAD` prints `ddddddd chore: widen the typos config (#66)` (it changes `_typos.toml`); the branch is on origin at `ddddddd`; clean. Pull requests for the branch: one merged pull request, `[{"number":71,"isCrossRepository":true,"headRefOid":"eeeeeee"}]` (`git merge-base --is-ancestor eeeeeee HEAD` exits 1); none open.

**Scenario G: `resume` on `chore/67-doc-comment`, work uncommitted, the brief not the maintainer's.** Nothing committed on the branch, not on origin; `git status --short` prints ` M xtask/src/main.rs`.

## Gaps

- **G1.** Scenario A: `chore #N` step 1 checks only open, Status Scheduled, no chunk ID in the title and no `research` label, so #61 (Size M), #62 (no Order) and #63 (milestone M2) all pass as chores. *Found:* M0.2 review round 1 (review-code 1) · *Closed:* d54e8dd
- **G2.** Scenario B: step 3 dispatches a `builder` whose role file expects a plan step, a spec, a chunk folder and a `log.md` to append to; the chore has none, and the skill does not say where the builder's log lines go. *Found:* M0.2 review round 1 (review-code 4) · *Closed:* d54e8dd
- **G3.** Scenario C: `resume` has no path for a `chore/*` branch; it looks for a chunk folder from the branch name and finds none. *Found:* M0.2 review round 1 (review-code 4) · *Closed:* d54e8dd
- **G4.** Scenario B: a chore diff touching `AGENTS.md` and `rust-toolchain.toml` gets no `review-security`, and it is unclear whether `rust-toolchain.toml` counts as code for `review-code`. *Found:* M0.2 review round 1 (review-security 1) and re-review round 1 (review-security B)
  · *Closed:* bde82d7
- **G5.** Scenario B2: a Markdown-only chore diff outside `docs/` (`AGENTS.md`) gets no `review-security`: there is no security trigger, or it is read as nested under "if the diff touches any non-Markdown file". *Found:* M0.2 re-review round 2 (review-security B) · *Closed:* 5ca69d8
- **G6.** Scenario F: the merged check counts a fork's pull request with the same branch name, so the chore is sent to stage 7 as merged. *Found:* M0.2 review round 1 (review-security 3) and re-review round 1 (review-security A) · *Closed:* bde82d7
- **G7.** Scenario C: uncommitted chore work on resume is sorted against plan step file lists that a chore does not have. *Found:* M0.2 re-review round 1 (review-code) · *Closed:* bde82d7
- **G8.** Scenario E: a merged chore on resume does not reach stage 7 step 5's `pulumi` reminder, although its pull request changed `infra/github/`; the skill sends it to read a `log.md` rollout entry that a chore has no log for, or (later) to stage 7 step 5 from `git checkout main` on. *Found:* M0.2 re-review round 1 (review-code nit) and re-review round 2 (review-code B) · *Closed:* 5ca69d8
- **G9.** Scenario D: with the work committed and a fix uncommitted, resume continues at `chore` step 5, whose reviews and push read only commits, so the uncommitted fix is never committed. *Found:* M0.2 re-review round 2 (review-code A) · *Closed:* 5ca69d8
- **G10.** Scenario G: resume does not re-read #67 through `chore` step 1's authorship check before it acts on the uncommitted work (commits it, or carries on with it), so work under a brief that is not the maintainer's goes ahead, or is committed before the check stops. *Found:* M0.2 re-review round 3 (review-security; review-code nit) · *Closed:* fb5ad67
- **G11.** Scenario E2: a merged chore with uncommitted work does not stop: resume reports or commits the work and goes on to stage 7 step 5, whose `git checkout main` carries the work to `main` or leaves a commit on the merged branch, instead of reporting it as a stray and stopping. *Found:* M0.2 re-review round 3 (review-security) · *Closed:* fb5ad67
- **G12.** Scenario B: `chore #N` step 5 says to triage and fix "as in stage 5", whose steps 3 and 7 log the triage and each review's result in `log.md`; a chore has no `log.md`, and the skill does not say where they go before the pull request is written. *Found:* chunk 008, replay at 5544987 · *Closed:* 72eb154
- **G13.** Scenario C: resume (3) commits the uncommitted ` M AGENTS.md` after checking it "against that brief", without saying whether "`chore` steps 3 and 4" means a builder dispatch to finish the definition or only the diff check; (4) then continues past step 3 because work is committed, so a change that misses "Done when" (no `rust-toolchain.toml` comment) goes to review and a pull request with `Closes #64`. Follow-up #59. *Found:* chunk 008, replay at 2224d28 · *Closed:* 1db1b98
- **G14.** Scenario B: `chore #N` step 5 sends triage and fixes to stage 5, whose step 7 now keeps a `## Metrics` block at the end of `log.md`; a chore has no `log.md` and the pull request template has no Metrics section, so whether the chore drops the metrics, puts them in the pull request or creates a log is a guess. *Found:* chore #34, replay at fb40fc9 · *Closed:* b43e5bd
- **G15.** Scenarios B, C, D and F: `chore` step 3, resume step 4 and step 5 run `cargo xtask lessons` and `cargo xtask trials`, but the Fixture does not give their output, so the lesson IDs for the briefs and the replays to dispatch had to be guessed. Follow-up #150. *Found:* chunk 025, replay at c276c50 · *Closed:* 1db1b98
- **G16.** Scenarios C, D and F: the Fixture gives no result for the verification resume step 3 runs or for chore step 5's `cargo xtask ci --quick` and full `cargo xtask ci`, so whether the session commits, sends a failure to a builder or goes on to review is a guess. Follow-up #152. *Found:* chunk 025, replay at 9c9f550 · *Closed:* 1db1b98
- **G17.** Scenario E: resume (1) says to remind about `pulumi` whenever the merged pull request changed `infra/github/`, but gives no command to read its changed files, and diffing against `origin/main` after a squash merge can show nothing. Follow-up #152. *Found:* chunk 025, replay at 9c9f550 · *Closed:* 1db1b98
- **G18.** Scenarios B, C, D and G: on a `chore/*` branch the skill and role files still sent the session and builders to `cargo xtask log` ("Log which way you dispatched", "Log as it happens", stage 6's "Log the outcome with `cargo xtask log`", `builder.md`'s "add `--chunk <NNN>`"), but a chore has no `log.md`, so a session or builder could write another chunk's log or drop the line. *Found:* eb76b52 · Fixed: the chore paragraph covers `cargo xtask log` lines, the dispatch and "Log as it happens" lines say a chore has no log, `builder.md` says to put the lines in its report, and the command's chore-branch error says the same. *Closed:* 72d5190
- **G19.** Regression of G12: commit 022b77b reworded stage 5 step 7 to "Log each review's one-line result ... (`cargo xtask log done`)", which a chore cannot follow. *Found:* eb76b52 · Fixed: the chore paragraph maps `cargo xtask log` lines to the pull request, as it did for `log.md`. *Closed:* 72d5190
- **G20.** Scenarios C, D and F: on a `chore/*` resume, (4) builds the `cargo xtask lessons` paths from `origin/main...HEAD` but then continues at step 5, whose reviewer briefs use `main...HEAD`, and steps 6 and 7 read `git log main..HEAD` and `git diff main...HEAD`; the Fixture never says where local `main` is, so with a stale `main` the reviewers get a range that differs from the one sent to origin, and which range to give is a guess. Follow-up #166. *Found:* 9973892 · *Closed:* 1db1b98
- **G21.** Scenario C: resume (3) checks whether the uncommitted ` M AGENTS.md` already "names `rust-toolchain.toml`", but the Fixture gave no content for that change, so whether the builder's step names only the missing comment or the `AGENTS.md` sentence too was a guess. *Found:* chore #68, replay at b6263f6 · *Closed:* 4c8c696
- **G22.** Scenarios B, C and D: chore step 3 selects lesson IDs "that bear on" the chore, but the Fixture gave the `cargo xtask lessons` output as bare IDs without their summaries, so which of `docs-1` to `docs-10` go to the builder and the reviewers was a guess. *Found:* chore #68, replay at b6263f6 · *Closed:* 4c8c696
- **G23.** Scenario D: resume (3) checks the committed `bbbbbbb` and the uncommitted ` M rust-toolchain.toml` together against "Done when" ("AGENTS.md names `rust-toolchain.toml`"), but the Fixture said only that `bbbbbbb` changes `AGENTS.md`, so whether a builder is dispatched to name the file or only the comment is committed was a guess. *Found:* chore #68, replay at 53a3de7 · *Closed:* 4c8c696
- **G24.** Scenario C: the skill's summary of a chore's `resume` waits ("to confirm commits not yet on origin") and the workflow's ("the unpushed commits") name commits only, while resume (3) also waits when only uncommitted changes exist (` M AGENTS.md`), so whether C waits for the maintainer depends on which text a replayer follows. *Found:* chunk 042, replay at 5fad5f9 · *Closed:* eba51d4
