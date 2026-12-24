# 034: Chunk summary, glossary and comprehension check

- **Status:** Implemented (PR #215, 2026-12-24)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (the milestone goal in [roadmap](../../roadmap.md)) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #207, the chunk issue
- **Estimated size:** about 330 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

Chunk documents are written for agents; nothing in the loop gives the maintainer something to read in five minutes, and the two approval waits do not check understanding. This chunk adds a capped `summary.md` per chunk with a diagram, a glossary, a comprehension check at spec approval and at the merge go-ahead, and a `check-docs` rule that enforces the summary for chunks from 034 on. It is trialled on chunk 033 (a retroactive summary), and the log says whether it helped.

## 2. Goals and non-goals

Goals: the maintainer can state what a chunk builds after reading one short page; the rule is mechanical where it can be (presence, headings, cap, diagram) and procedural elsewhere.

Non-goals:
- No new wait and no gate: the comprehension check is recorded, not scored (decided by the maintainer).
- No check that glossary terms are linked, and no summaries for chunks 000 to 033 beyond the 033 trial.
- No change to `spec.md` or `plan.md` format. The summary does not replace spec §1.
- No wiki or explainers (#208, #209).

## 3. Guide-level explanation

A chunk's folder holds `spec.md`, `plan.md`, `log.md` and `summary.md`. The main session copies `docs/chunks/_template/summary.md` in stage 1, fills it in beside the draft spec, and keeps it in step with the spec through the grill. At the end of the grill, before asking for approval, it explains the change in a few paragraphs, asks 2 or 3 questions (at least one an application question, "what breaks if X?"), and the maintainer answers in the same reply as the approval. The close-out commit updates the summary to what was built. At the merge wait (stage 7 step 4) the main session explains the change as built and asks 2 or 3 questions in the same message that waits for the go-ahead; the maintainer answers first, the answers are committed to `log.md` and CI runs on that head, and only then is the go-ahead given, so the merge turn needs no new commit. Each exchange is one `decision` line in `log.md`. Covered: every chunk (build or research, full or light). Not covered: chores (no spec, no summary) and spec amendments, which update the summary but get no new questions. *(Scope and go-ahead timing: the maintainer's decisions.)*

## 4. Reference-level design

### 4.1 `docs/chunks/_template/summary.md`

Level-1 title `# <NNN>: <title> (summary)`, then these level-2 headings, exactly and in this order: `What we are building`, `Why`, `Diagram`, `What changes for a reader of the code`, `What the maintainer needs to decide or understand`. HTML comments under each say what goes there. A line tells authors to link a term to `docs/glossary.md` on first use. (Your call: a status line is not required, since the summary is rewritten with the spec and its state is the spec's.)

### 4.2 `docs/glossary.md`

One entry per term, alphabetical, each a bullet `**Term:** definition in one or two sentences, link to the defining document`. Initial terms are those the project's documents already define (chunk, chore, tier, stage, wait, lesson, ADR, capability, exokernel, shim and the like); each definition is checked in the grill against the document it links (specs-6). Listed in the `docs/README.md` contents.

### 4.3 `check-docs` rule

New submodule `xtask/src/check_docs/summary.rs`, called from `check`. For each tracked path `docs/chunks/<NNN>-<slug>/spec.md` whose `<NNN>` (three digits, read as decimal) is at least 34, unless the spec's status value (the text after `- **Status:** `) starts `Dropped` or `Superseded` *(main session's call)*:

1. `docs/chunks/<NNN>-<slug>/summary.md` is tracked, else a problem on the spec.
2. Its level-2 headings are exactly the five of §4.1, in order.
3. Its word count is at most 300: whitespace-separated tokens of the text outside fenced code blocks and HTML comments, headings included.
4. It has at least one fenced code block whose info string is `mermaid`.

The folder `_template` is not numbered, so it is not checked as a chunk; the template summary holds a placeholder `mermaid` fence and so passes checks 2 to 4 when copied under a chunk path *(main session's call)*. A research chunk writes the §4.1 headings with the research note as the subject of "What changes for a reader of the code". The cutoff is a named constant.

### 4.4 Loop and docs text

- `docs/workflow.md`: a new bullet in the loop section describes the summary and the comprehension check. The stage table, the pause bullets, the `AGENTS.md` wait line and the `SKILL.md` wait list are not edited: the check adds no wait and the waits' wording does not change (docs-1). Condition 4 of the light-tier list (the table and pause bullets) is untouched; the new bullet is outside it.
- `.claude/skills/chunk/stages/1-brainstorm.md` (draft the summary; `.claude/skills/chunk/SKILL.md` is not edited, see the plan's Deviations), `stages/2-grill.md` and `.claude/skills/grill/SKILL.md` step 5, which is where approval is asked (explain and ask first, for a chunk spec only), `stages/7-close-out.md` (update the summary; explain and ask at the go-ahead).
- `docs/chunks/README.md` and `docs/README.md`: contents.
- `xtask/README.md`: the `check-docs` row mentions the rule.
- A skill trial for the changed `chunk` entry points is replayed as stage 5 requires; gaps found are fixed.

### 4.5 The check, in the log

Question and answer text are logged as `cargo xtask log decision 'comprehension (spec approval): Q1 ... A1 ...'`, single-quoted with each `'` in the text written as `'\''` (the text holds backticks and the maintainer's words, which double quotes would run), one line of at most 1000 bytes; a longer exchange goes in a file passed with `--attach`, beside a short single-quoted text.

## 5. Requirements

- **034-R1** `docs/chunks/_template/summary.md` MUST have the §4.1 headings, a placeholder `mermaid` fence and at most 300 words; the checker run on its text under a chunk path MUST report no problem.
- **034-R2** `check-docs` MUST fail for a chunk numbered 034 or more, not Dropped, with no `summary.md`; with headings not exactly the five in order; with more than 300 words outside code fences and comments; or with no `mermaid` fence.
- **034-R3** `check-docs` MUST NOT check chunks 000 to 033, nor a chunk whose status value starts `Dropped` or `Superseded`, nor `_template`.
- **034-R4** `docs/glossary.md` MUST exist with definitions linked to their sources, and `docs/README.md` MUST list it.
- **034-R5** Stages 1, 2 and 7 MUST tell the main session when to write the summary and when to explain and ask; the questions MUST include at least one application question and MUST be logged with their answers. The merge-wait questions MUST be asked in the stage 7 step 4 message and their answers committed before the go-ahead is requested to be given.
- **034-R6** The comprehension check MUST NOT add a wait or block approval or the merge.
- **034-R7** A summary for chunk 033 MUST exist, and this chunk's log MUST record the maintainer's verdict on whether it helped, given at this spec's approval.
- **034-R8** This chunk's own `summary.md` MUST pass the rule.

## 6. Cross-cutting concerns

- **`unsafe`:** none.
- **Privilege and trust boundaries:** the check reads tracked Markdown only; a spec status line and summary text are data.
- **Architecture portability:** n/a, host tooling.
- **Concurrency and memory ordering:** n/a.
- **Interfaces and ABI:** `check-docs` output format unchanged; the rule adds problems only.
- **Goals and scenarios (ADR 0003):** no effect; it serves goal role 1 (the maintainer can explain the system).
- **Hardware and specification assumptions:** none.
- **Testing level:** host unit tests, with fixture trees as `check-docs` tests use.
- **Performance:** negligible.
- **Documentation:** §4.4.
- **Policy changes:** `check-docs` gains a rule (a constant cutoff, so xtask-8's closed-set habit does not apply); `docs/workflow.md` gains one loop bullet; no wait text, `AGENTS.md` line or ADR is touched.

## 7. Alternatives considered

- **Summary only at close-out:** rejected; the maintainer approves the spec without it.
- **Gate on correct answers:** rejected; makes an agent the judge of the maintainer (maintainer's decision).
- **Check glossary links:** rejected; needs a term-matching rule and risks false positives.
- **A new `comprehension` log tag:** rejected; changes `xtask log` for no gain over a prefix on a `decision` line.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | A unit test runs the checker on the template's text under a numbered chunk path |
| R2 | One unit test per failing case (missing file, wrong headings, over cap, no mermaid), each written first and seen failing; plus one passing case (xtask-6) |
| R3 | Unit tests with chunk 033, a Dropped spec, a Superseded spec and `_template`, none with a summary: no problems; a test where the status line `- **Status:** Draft` and a naive `starts_with("Dropped")` on the whole line disagree (xtask-6) |
| R4 | `cargo xtask check-docs` links; `grep -r glossary docs/README.md` after the file is staged (specs-8) |
| R5 | Read of the edited stage files; a trial replay of `next` and any trial `cargo xtask trials` names |
| R6 | Read of workflow.md, `AGENTS.md` and SKILL.md: the wait lists are unchanged and still four |
| R7 | `docs/chunks/033-frame-allocator-x86-page-tables/summary.md` exists (its own plan step, done before the grill ends); the verdict is a `decision` line written at spec approval (specs-11) |
| R8 | `cargo xtask check-docs` on this branch |

## 9. Done when

- [x] `cargo xtask ci` passes (exit 0 locally on db94723; the pull request's CI is pending until it runs)
- [x] Template, glossary, check, loop text and READMEs are in place (`cargo xtask check-docs`: 0 problems; `check_docs::summary` 15 tests pass)
- [x] The 033 summary exists and the log records the trial's verdict (the verdict is a bare "yes"; review-spec noted the weak evidence)
- [ ] Each trial `cargo xtask trials` names is replayed and its gaps closed. Replayed twice (6 trials, no regressions, no reopened gap); not closed: the gaps each trial already recorded as open, and the new draft-spec G4 (follow-up #213, recorded in `skill-edits-3.patch`)

## 10. Open questions

None.

## 11. Prior art and sources

Comprehension debt evidence is in the tracking issue linked from #207; not re-read here.
