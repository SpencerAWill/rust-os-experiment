# 008: Replayable skill trials

- **Status:** Implemented (PR #70, 2026-12-05).
- **Kind:** build · **Milestone:** M1 (research and architecture decisions; this chunk is process work scheduled in it) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #39 (also closes #55, the follow-up that enforces lesson tooling-7)
- **Estimated size:** about 450 changed lines, excluding tests

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

Skill trials (lesson tooling-7) are run by hand, logged as a line and then thrown away, so a later edit to a skill can reopen a gap that an earlier trial or review found, and nothing would notice. This chunk saves each trial as a file beside its skill, adds a read-only `trial-replay` role that replays a skill's trials whenever a diff changes that skill, and makes `cargo xtask check-docs` fail when a skill has no trial or a trial is malformed. At the end, the M0.2 chore-lane trial, replayed against the skill as it was before M0.2's review fixes (`5544987`), finds those gaps again, and replayed against `HEAD` reports them closed.

## 2. Goals and non-goals

Goals:

- A trial file format (§4.1) and trials for `chunk` (its `next` and `chore` lanes), `grill`, `triage` and `lessons-refresh` (§4.5).
- A `trial-replay` agent role (§4.2), and replay steps in stage 5 and in the chore lane's step 5 (§4.3).
- A `check-docs` check that every skill has a trial and every trial has the format (§4.4).
- Lesson tooling-7 enforced by that check and the replay step, closing #55 (§4.6).

Non-goals:

- Automated grading, or running trials in CI: replays are model calls, dispatched by the main session.
- `claude plugin eval`: it is documented for plugins only, not a bare `.claude/skills/` (<https://code.claude.com/docs/en/plugin-evals.md>, per #39), and each run makes model calls.
- Fixing gaps that the new trials find in today's skills, beyond recording them (§4.5).
- Replaying against live GitHub state.

## 3. Guide-level explanation

A chunk edits the chore lane in `.claude/skills/chunk/SKILL.md`. In stage 5, alongside the reviewers, the main session sees that `.claude/skills/chunk/` changed and dispatches one fresh `trial-replay` per file in `.claude/skills/chunk/trials/`. Each replayer reads its trial, follows the named entry point of the skill at `HEAD`, using only the trial's fixture for GitHub and repository state, and reports for each recorded gap whether the skill now handles it (`closed`) or not (`reopened`, a regression), plus any new place it had to guess. The main session triages these like review findings. A new gap that the chunk fixes is appended to the trial, so the next change replays it too.

## 4. Reference-level design

### 4.1 Trial files

A trial is a Markdown file at `.claude/skills/<skill>/trials/<name>.md`, where `<skill>` is a directory holding a `SKILL.md` and `<name>` is kebab case. Its format, with a copyable template, is described once, in a new "Skill trials" section of [`.claude/README.md`](../../../.claude/README.md) (lesson docs-1; *main session's call: the README rather than a separate template file, since `.claude/skills/` holds only skills*):

```markdown
# Trial: <name>

- **Skill:** <skill> · **Entry:** <entry point, e.g. `next`, `chore #N`, `resume` on a `chore/*` branch>
- **Recorded:** <date>, against <commit>[, from `<ref>`]
- **Reads:** `<path or glob>`, ... (optional)

## Brief

<What the replayer is asked to do, in the words a fresh agent would be given: the entry point, its argument, and that it works read-only.>

## Fixture

<The state the entry point inspects: the output each `gh` or `git` command would print (trimmed JSON or text, in fenced blocks, under the command line), and the content of any file it inspects as data (a draft spec, a `log.md`, uncommitted work). A command the skill runs that the fixture does not answer is a gap.>

## Gaps

- **G1.** <What the skill left the agent to guess, or got wrong, against this fixture.> *Found:* <commit or chunk> · *Closed:* <commit>, or `open`
```

- **Recorded** names the commit whose skill text the trial first ran against, as a hex hash of 7 to 40 characters.
- **Fixture** is frozen: the replayer MUST NOT run `gh`, fetch anything or read the network, and reads repository files only as `git show <rev>:<path>` at the replay revision (maintainer's decision).
- **Fixture** holds the state the entry point inspects, not the instructions it follows. The skill, and every repository file it follows as instructions (`docs/workflow.md`, `docs/maintainers.md`, `.claude/agents/*.md`, templates), are read at the replay revision, so a fix made outside the skill (M0.2's Status poll was fixed in `SKILL.md` and `docs/maintainers.md`, [002 log](../002-process-sync/log.toml)) counts at that revision *(main session's call, cold read)*.
- **Recorded** names, after `from`, a ref that holds the commit when no branch on origin does: M0.2's commits survive only in `refs/pull/14/head` (its branch is deleted, `main` has the squash `7e6e958`), so its trial says `from \`pull/14/head\``. Before dispatching a replay at an old revision, the main session runs `git fetch origin <ref>` *(main session's call, cold read)*.
- **Reads** (optional) lists, as backticked paths or globs separated by `, `, files outside `.claude/skills/<skill>/` that the entry point follows as instructions and whose change replays this trial (maintainer's decision: a fix made outside the skill, like M0.2's in `docs/maintainers.md`, is otherwise not regression-tested). Globs use the syntax of lesson `applies_to` patterns *(main session's call)*.
- **Gaps** holds one bullet per gap, IDs `G<k>` unique within the file and never reused, or the single line `None.` A gap is never deleted: a fixed gap gets `*Closed:*`, which is what makes it a regression test. A bullet MAY continue on following lines indented by two or more spaces; `*Found:*` and `*Closed:*` may sit on any of its lines. `*Closed:*` is `open` or a commit (7 to 40 lowercase hex), naming a commit reachable from `main`, from the `**Recorded:**` ref, or from `pull/<n>/head` of the pull request that made it (a squash merge deletes the branch; GitHub keeps that ref) *(main session's call, cold read; the `pull/<n>/head` case the maintainer's, 2026-12-05)*.

### 4.2 The `trial-replay` role

A new agent file `.claude/agents/trial-replay.md` (maintainer's decision), read-only (`tools: Read, Grep, Glob, Bash`), model `opus`, effort `medium` *(main session's call: the same model as `spec-reader`, whose job is also finding where a reader must guess)*. Its brief is the trial path and the skill revision, `HEAD` by default. It:

1. Reads the trial, then the skill's files at the revision (`git show <rev>:.claude/skills/<skill>/...`), the whole skill and not only the entry point's section (tooling-7: the skill's own rules and nothing narrower).
2. Follows the entry point step by step against the fixture only (§4.1), never running `gh`, a write, or a command the skill would run against live state; it reads the fixture's answer instead.
3. Reports, for each recorded gap: `closed` (quote the skill text that now handles it), `reopened` (the gap appears again; for a gap whose `*Closed:*` is a commit, a regression) or `still open` (a gap recorded as `open`). Then any new gap, worded as a `G` bullet ready to append. It never edits files and never changes the working tree, index or branch (the `spec-reader` wording).

It gets no reasoning from the main session or the builder, like a reviewer.

### 4.3 When trials replay

- **Stage 5** (`.claude/skills/chunk/stages/5-review.md`), step 2 gains a bullet: one fresh `trial-replay` at `HEAD` for each trial file such that `git diff --name-only main...HEAD` lists a path under its skill's `.claude/skills/<skill>/` or matching its `**Reads:**`. Its findings are triaged in step 3 like a reviewer's: a `reopened` gap whose `*Closed:*` is a commit is a `blocker`; a new gap is `should-fix` by default. Re-review (step 5) replays a trial again, fresh, whenever a fix touches its skill or its `**Reads:**` (tooling-7's last sentence). Step 7 records each replay's result in `log.md` for the Reviews section.
- **Chore lane** (`.claude/skills/chunk/SKILL.md`, `chore` step 5): the same rule and triage, overriding stage 5's `log.md` (tooling-14): each replay's one-line result goes in the pull request's Reviews section, and gaps are appended to the trial file in a chore commit, which is what a dead session keeps. A resumed chore replays afresh, as it already reviews afresh *(main session's call, cold read)*.
- **Recording.** A gap that the chunk or chore fixes is appended to its trial file, with `*Closed:*` the fixing commit, in the same commit as the fix or the next one. A new gap left unfixed with the maintainer's agreement is appended as `open` and gets an Inbox follow-up issue, as §4.5's open gaps do *(main session's call)*. A new lane or entry point added to a skill gets a new trial file in the work stage, written from the trial tooling-7 already requires. Stage 3's step 3 (`.claude/skills/chunk/stages/3-plan.md`, which today says only that skills are main-session steps) gains that rule: a plan step that adds a lane or entry point to a skill is followed by a main-session step that runs its trial and saves it as a trial file (lesson tooling-20: the stage that does it says so).
- Trial files themselves are under `.claude/skills/<skill>/`, so a diff that only adds or edits a trial also replays that skill's trials (*main session's call: it keeps the rule a plain path match, and a changed trial needs its own replay to be checked*).

### 4.4 The check

A new `check_docs` submodule `trials.rs`, called from `check` in `xtask/src/check_docs.rs`. A skill is a directory `.claude/skills/<skill>/` with a tracked `SKILL.md`. It reports one problem, with the path, the line when there is one, and a fix in the message (the existing message style), for each of:

1. A skill with no tracked `.claude/skills/<skill>/trials/*.md`.
2. A file under `.claude/skills/*/trials/` that is not `*.md`, or whose `<name>` is not kebab case, or that sits in a `trials/` directory of a directory with no `SKILL.md`.
3. A first line that is not `# Trial: <name>`, with `<name>` equal to the file stem.
4. No `**Skill:**` field, or its value not equal to `<skill>`; no non-empty `**Entry:**` field.
5. A `**Reads:**` field that is empty, holds an entry that is not one backticked path or glob, or an entry that matches no tracked file.
6. No `**Recorded:**` field, or its value not `YYYY-MM-DD, against <commit>`, optionally followed by `, from` and one backticked ref, with `<commit>` 7 to 40 lowercase hex.
7. The level-2 headings are not exactly `Brief`, `Fixture`, `Gaps`, in that order; or `Brief` or `Fixture` has no non-blank line.
8. `Gaps` neither consists of the single line `None.` nor holds only bullets that each start `- **G<k>.**` (positive decimal `<k>`, no leading zero), with continuation lines indented two or more spaces, and carry `*Found:*` with a non-empty value and `*Closed:*` with `open` or a 7 to 40 character lowercase hex commit; or a `G<k>` repeated in the file.

The check reads the tracked files and texts `check` already has. It runs offline, so it does not check that a commit exists (as chunk 007's check does not look up issues). `xtask/README.md`'s `check-docs` row adds "skill trials".

### 4.5 The initial trials

Written in this chunk, each run once by a `trial-replay` at the chunk's `HEAD` and its result logged:

| File | Entry | Fixture | Gaps |
|---|---|---|---|
| `chunk/trials/chore-lane-m02.md` | `chore #N`, and `resume` on a `chore/*` branch | Built to trigger the M0.2 chore-lane review findings ([002 log](../002-process-sync/log.toml), round 1 to round 4 entries): a Size M or Order-less Scheduled issue, a builder brief with no chunk folder, a chore diff outside `docs/`, uncommitted work on resume, a merged chore pull request | One gap per finding, each `*Found:*` the M0.2 review round, `*Closed:*` the M0.2 fix commit, `**Recorded:**` against `5544987` |
| `chunk/trials/next.md` | `next` | The empty-milestone state that M0.2's trial found (002 log, step 9) and an M1-like state with a chore, an in-flight chunk and a blocked chunk | The empty-milestone gap, closed; any new ones |
| `chunk/trials/review-replay.md` | stage 5 step 2 and `chore` step 5, the replay rule | A diff's `--name-only` list touching one skill and not another, and that skill's trial files | Whatever the first run finds (*main session's call, cold read: §4.3's rule applies to this chunk's own new step*) |
| `grill/trials/<name>.md` | `/grill` on a draft spec | A draft spec at a named commit | Whatever the first run finds |
| `triage/trials/<name>.md` | `/triage` | Inbox issues and Project fields as JSON | Whatever the first run finds |
| `lessons-refresh/trials/<name>.md` | `/lessons-refresh` | `docs/lessons/` at a named commit | Whatever the first run finds |

Gaps the first runs find in today's skills are recorded as `open`, each listed in the pull request, and each opened as an Inbox follow-up issue unless the maintainer agrees to fix it here *(main session's call: fixing them here would make the chunk's size depend on what the trials find)*.

### 4.6 tooling-7

Lesson tooling-7 in `docs/lessons/tooling.md` gains one sentence: save the trial as a trial file ([`.claude/README.md`](../../../.claude/README.md), "Skill trials"), and append each gap it finds. Its `*Not enforced:* not yet; follow-up #55` becomes `*Enforced by:* \`xtask/src/check_docs/trials.rs\`, \`.claude/skills/chunk/stages/5-review.md\``, and the pull request says `Closes #55`.

### 4.7 Documentation

- `.claude/README.md`: Contents lists `skills/<skill>/trials/` and the new agent; the "Skill trials" section (§4.1).
- `docs/workflow.md`, Roles table: a `trial-replay` row (Opus, no edits). CONTRIBUTING.md, "Reviews before a pull request": one line that a diff changing a skill also gets its trials replayed, linking to stage 5 rather than copying it (docs-1).
- After the change, `git grep -n` for "trial" over `docs/`, `.claude/` and `AGENTS.md` shows no description that contradicts the new rule (lesson docs-5).

## 5. Requirements

- **008-R1** The trial format and template MUST be described once, in `.claude/README.md`, as in §4.1.
- **008-R2** `.claude/agents/trial-replay.md` MUST exist with the behaviour of §4.2, and MUST forbid running `gh`, network access and any write.
- **008-R3** Stage 5 and the chore lane's step 5 MUST replay the trials of each changed skill, and triage and record them, as in §4.3.
- **008-R4** `check-docs` MUST report each of the eight cases of §4.4, and MUST accept a well-formed tree.
- **008-R5** The trials of §4.5 MUST exist and pass `check-docs`.
- **008-R6** Replaying `chunk/trials/chore-lane-m02.md` against `5544987` MUST report each of its gaps `reopened`, and against the final commit MUST report each `closed`. A replay is a model run: where one result differs, the gap or fixture is made more precise (a fixture with no answer for a command the old skill runs gets one) and both replays run again, fresh; after two such rounds, the main session asks the maintainer *(main session's call, cold read)*.
- **008-R7** tooling-7 MUST carry the sentence and `*Enforced by:*` field of §4.6.
- **008-R8** The documents of §4.7 MUST be updated, linking and not copying.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, because the change is an `xtask` text check and documents.
- **Privilege and trust boundaries:** the replayer reads trial files from the agent-writable tree and is read-only; it runs no `gh` and reaches no network (§4.2), so a fixture cannot make it act on GitHub. `check-docs` reads tracked files only.
- **Architecture portability:** n/a, because no kernel code changes.
- **Concurrency and memory ordering:** n/a, because the code is single-threaded host code.
- **Interfaces and ABI:** the trial format is read by agents and `check-docs` only. It is not frozen.
- **Goals and scenarios (ADR 0003):** no effect, because this is process tooling.
- **Hardware and specification assumptions:** n/a.
- **Testing level:** host unit tests in `xtask` (lessons xtask-2 and xtask-6); replays by agents for §4.5 and 008-R6.
- **Performance:** each replay is one Opus agent run per trial of a changed skill; not measured.
- **Documentation:** §4.7.
- **Policy changes:** a new CI-enforced rule on `.claude/skills/`, which this spec names. Sandboxed Bash cannot write under `.claude/skills/` (`log.md`), so trial files are written with the Write and Edit tools.

## 7. Alternatives considered

- **Live GitHub state in trials.** Rejected by the maintainer: results drift and old gaps stop reproducing.
- **A general-purpose agent with inline instructions.** Rejected by the maintainer: the instructions would be copied into stage 5 and the chore lane.
- **Replay every trial on any skill change.** Rejected by the maintainer: several times the cost for cross-skill effects not yet seen.
- **Check existence only.** Rejected by the maintainer: a stub file passes.
- **`claude plugin eval`.** See §2.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 008-R1 | Review of `.claude/README.md` against §4.1 |
| 008-R2 | Review of the agent file against §4.2 |
| 008-R3 | Review of the stage 5 and `SKILL.md` diff; a fresh agent trial of the changed stage 5 and chore step 5, read-only (tooling-7), with its findings logged and saved per §4.3 |
| 008-R4 | `check-docs` unit tests: one rejecting fixture per case 1 to 8 of §4.4, each reaching only that case (xtask-6, checked against a mutation with `cargo nextest` on the filter); one accepting fixture; the same fixtures with CRLF endings (xtask-2) |
| 008-R5 | `cargo xtask check-docs` on the final commit; each first run's result in `log.md` with its commit (specs-4) |
| 008-R6 | Two `trial-replay` runs, revision `5544987` and the final commit, each logged with the per-gap results (specs-2: its own plan step) |
| 008-R7 | `git grep -n 'tooling-7' docs/lessons/tooling.md` shows the field; `check-docs` passes |
| 008-R8 | Review of the diff; the §4.7 `git grep` output in `log.md` |

## 9. Done when

- [ ] The format, role, replay steps, check and its tests, initial trials and tooling-7 edit are merged. Pending the merge; all are on the PR branch (`cargo xtask ci` green on d4346bf).
- [x] 008-R6's two replays are logged with the expected results (`log.md`, replays at 106eca9 and 4d146b8).
- [ ] `cargo xtask ci` passes on the final commit. Passed locally on d4346bf (373 tests, check-docs 0 problems); PR checks pending.

## 10. Open questions

None.
