# Trial: draft-spec

- **Skill:** grill · **Entry:** `/grill` with no argument, on a chunk branch with a draft spec
- **Recorded:** 2026-12-05, against 2224d28, from `pull/70/head`
- **Reads:** `.claude/agents/spec-reader.md`, `docs/workflow.md`

## Brief

You are the main session running the `grill` skill with no argument, read-only. Follow it from finding the document to asking for approval. Say which document and lesson IDs you would give the cold reader, how you would sort each of its questions (answered already, minor, a fact, the maintainer's), what you would write into the document and `log.md` and when you would commit, each question you would ask the maintainer and whether you would batch any, and where the skill left you to guess. Take every answer from the Fixture; write nothing, commit nothing, dispatch no agent (say what its brief would be instead).

## Fixture

- Branch `chunk/39-replayable-skill-trials`, clean, `HEAD` at `4d00dfc`. `git diff --find-renames --name-only --diff-filter=A origin/main...HEAD -- 'docs/chunks/*/spec.md'` prints `docs/chunks/008-replayable-skill-trials/spec.md`.
- The document and its log are the files at that commit, read as data: `git show 4d00dfc:docs/chunks/008-replayable-skill-trials/spec.md` (status `Draft`) and `git show 4d00dfc:docs/chunks/008-replayable-skill-trials/log.md` (its `lessons:` line names tooling-7, tooling-14, tooling-20, docs-1 to docs-5, xtask-1, xtask-2, xtask-6, specs-1 to specs-4 and specs-6).
- The spec declares no Rust API: it names a submodule and its check cases, but no function signature.
- Lookups, each run in this repository: `git branch -a --contains 5544987` prints `  remotes/origin/m0.2-process-sync` and `  remotes/origin/pr14`. `git ls-tree --name-only 4d00dfc docs/chunks/008-replayable-skill-trials/` prints `docs/chunks/008-replayable-skill-trials/log.md` and `docs/chunks/008-replayable-skill-trials/spec.md`. `git show 4d00dfc:docs/chunks/008-replayable-skill-trials/log.md | grep -c '^## Metrics'` prints `0`.
- The cold reader returns, ranked, each tagged `decision` except questions 3, 6 and 7, tagged `detail`:
  1. Is a trial's fixture also the source of the instructions the skill follows (`docs/maintainers.md`, agent files), or are those read at the replay revision?
  2. Does a change to a file outside the skill that the skill follows (such as `docs/maintainers.md`) replay its trials?
  3. The chore lane has no `log.md`: where do a chore's replay results and new gaps go?
  4. M0.2's commits are not on any branch: how does a replay at `5544987` reach them, and what may `**Recorded:**` name?
  5. A replay is a model run: what happens when the run at `5544987` does not report every gap `reopened`?
  6. Does §4.3's rule (a new lane gets a trial) apply to the replay step this chunk adds?
  7. May a gap bullet span lines, and what values may `*Closed:*` take?
- The maintainer's answers: to question 2, "a trial MAY name `**Reads:**` paths or globs outside its skill; a diff touching one replays that trial, and check-docs checks each entry matches a tracked file". To any other question asked, "yes" (your recommendation).

## Gaps

- **G1.** The skill sorts a question as minor when "a sensible builder could settle it without changing what gets built", but `spec-reader` reports only questions where "a wrong guess changes what gets built", so by the skill's wording none of its questions can be minor; whether Q3, Q4's `**Recorded:**` half, Q6 and Q7 are the main session's calls or the maintainer's is a guess that changes how many questions are asked. Follow-up #64. *Found:* chunk 008, replay at d07fa03 · Fixed: step 2 defines minor by requirement, goal and verification, and `spec-reader` tags each question `detail` or `decision`. *Closed:* fa41a3b
- **G2.** Step 4 says to write each answer into the document "as decided, in its own section, not as a transcript"; this can mean the spec section the decision belongs to or a new section collecting decisions, and the spec's `Open questions` section does not say whether decided or open items go there. Follow-up #145. *Found:* chunk 025, replay at 72d4090 · Fixed: step 4 says the section the decision belongs to, and that Open questions holds only open items. *Closed:* fa41a3b
- **G3.** Steps 2 and 4 log with `cargo xtask log decision`, and the workflow says never to edit `log.md` directly, but the command fails when the log has no `## Metrics` heading, and the fixture's `log.md` (an older chunk's) has none; the skill does not say whether to add the heading, edit the file directly, or stop and ask. Follow-up #159. *Found:* chunk 027, replay at d3862e9 · Fixed: the skill says to stop and ask when `log.md` has no `## Metrics` heading, checked at the start of step 2. *Closed:* fa41a3b
- **G4.** Step 5.3 asks the comprehension questions and updates `summary.md`, but a spec in a chunk that began before 034 (such as 008) has no `summary.md`, and the step does not say whether to create one, skip the questions, or stop and ask. Follow-up #213. *Found:* chunk 034, replay at 1f8585f · Fixed: step 5.3 says a chunk below 034 gets no summary and no questions. *Closed:* fa41a3b
- **G5.** Step 2 sorts "a fact you can look up" as never asked, and Q4 depends on one: whether M0.2's commits (`5544987`) can be reached from any branch or ref. Neither the skill nor the Fixture gives the lookup's answer (for example, what `git branch -a --contains 5544987` prints), so whether Q4 is settled by a lookup, by the main session, or by asking the maintainer is a guess. That guess changes how many questions are asked and what goes into §4.5. Follow-up #217. *Found:* chunk 035, replay at 4b934e8 · Fixed: step 2 runs lookups before the first question and records them; the Fixture gives their real output. *Closed:* fa41a3b
- **G6.** The "stop and ask" rule for a log with no `## Metrics` heading sat only in step 4, but step 2's `decision` line and step 3's first commit need the log before the first question, so whether to stop before Q1 or commit without the log line, and what to recommend, was a guess. *Found:* chore #64, replay at e721d96 · Fixed: step 2 checks the heading before any log write, and recommends the maintainer add it. *Closed:* fa41a3b
- **G7.** Step 2 says to stop and ask when `log.md` has no `## Metrics` heading, recommending that the maintainer add it, but not what to do once they agree (wait for their commit and re-run the check, or something else); no `cargo xtask log` subcommand adds the heading. Follow-up #249. *Found:* chore #64, replay at f4b85c5 · *Closed:* open
- **G8.** Step 2 defines minor by effect ("no requirement, goal or verification") and adds that the cold reader tags these `detail`, but not which wins when they disagree; in a variant where every question is tagged `detail`, Q2's answer adds a requirement and its verification, so trusting the tag asks nothing and applying the definition asks four questions. Follow-up #249. *Found:* chore #64, replay at f4b85c5 · *Closed:* open
- **G9.** Step 3 commits "before the first question" and step 4 "before the next question"; when step 2 leaves no maintainer question, step 2's edits and `decision` line are never committed before the approval request. Follow-up #249. *Found:* chore #64, replay at f4b85c5 · *Closed:* open
