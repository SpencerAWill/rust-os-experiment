# 034: Chunk summary, glossary and comprehension check

- **Status:** Draft (2026-12-24)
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

A chunk's folder holds `spec.md`, `plan.md`, `log.md` and `summary.md`. The main session copies `docs/chunks/_template/summary.md` in stage 1, fills it in beside the draft spec, and keeps it in step with the spec through the grill. At the end of the grill, before asking for approval, it explains the change in a few paragraphs, asks 2 or 3 questions (at least one an application question, "what breaks if X?"), and the maintainer answers in the same reply as the approval. At the merge go-ahead it does the same for the code as built. Each exchange is one `decision` line in `log.md`. The close-out commit updates the summary to what was built.

## 4. Reference-level design

### 4.1 `docs/chunks/_template/summary.md`

Level-1 title `# <NNN>: <title> (summary)`, then these level-2 headings, exactly and in this order: `What we are building`, `Why`, `Diagram`, `What changes for a reader of the code`, `What the maintainer needs to decide or understand`. HTML comments under each say what goes there. A line tells authors to link a term to [the glossary](../../glossary.md) on first use. (Your call: a status line is not required, since the summary is rewritten with the spec and its state is the spec's.)

### 4.2 `docs/glossary.md`

One entry per term, alphabetical, each a bullet `**Term:** definition in one or two sentences, link to the defining document`. Initial terms are those the project's documents already define (chunk, chore, tier, stage, wait, lesson, ADR, capability, exokernel, shim and the like); each definition is checked in the grill against the document it links (specs-6). Listed in the `docs/README.md` contents.

### 4.3 `check-docs` rule

New submodule `xtask/src/check_docs/summary.rs`, called from `check`. For each tracked path `docs/chunks/<NNN>-<slug>/spec.md` whose `<NNN>` (three digits, read as decimal) is at least 34, unless the spec's status line starts `Dropped`:

1. `docs/chunks/<NNN>-<slug>/summary.md` is tracked, else a problem on the spec.
2. Its level-2 headings are exactly the five of §4.1, in order.
3. Its word count is at most 300: whitespace-separated tokens of the text outside fenced code blocks and HTML comments, headings included.
4. It has at least one fenced code block whose info string is `mermaid`.

The folder's `_template` is not numbered, so it is not checked as a chunk. The cutoff is a named constant.

### 4.4 Loop and docs text

- `docs/workflow.md`: the loop section describes the summary and the comprehension check; the stage table and pause bullets are unchanged in meaning (they are CI-enforced rule texts, so this chunk names the edit; the check is added to the two waits' text only).
- `.claude/skills/chunk/SKILL.md` and `stages/1-brainstorm.md` (draft the summary), `stages/2-grill.md` (explain and ask before approval), `stages/7-close-out.md` (update the summary; explain and ask at the go-ahead).
- `docs/chunks/README.md` and `docs/README.md`: contents.
- `xtask/README.md`: the `check-docs` row mentions the rule.
- A skill trial for the changed `chunk` entry points is replayed as stage 5 requires; gaps found are fixed.

### 4.5 The check, in the log

Question and answer text are logged as `cargo xtask log decision "comprehension (spec approval): Q1 ... A1 ..."`, one line of at most 1000 bytes; a longer exchange is attached with `--attach`.

## 5. Requirements

- **034-R1** `docs/chunks/_template/summary.md` MUST have the §4.1 headings, and the template MUST pass the §4.3 checks except the cap-exempt comments.
- **034-R2** `check-docs` MUST fail for a chunk numbered 034 or more, not Dropped, with no `summary.md`; with headings not exactly the five in order; with more than 300 words outside code fences and comments; or with no `mermaid` fence.
- **034-R3** `check-docs` MUST NOT check chunks 000 to 033, nor a Dropped chunk, nor `_template`.
- **034-R4** `docs/glossary.md` MUST exist with definitions linked to their sources, and `docs/README.md` MUST list it.
- **034-R5** Stages 1, 2 and 7 MUST tell the main session when to write the summary and when to explain and ask; the questions MUST include at least one application question and MUST be logged with their answers.
- **034-R6** The comprehension check MUST NOT add a wait or block approval or the merge.
- **034-R7** A summary for chunk 033 MUST exist, and this chunk's log MUST record whether the trial helped.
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
- **Policy changes:** `check-docs` gains a rule (xtask-8's closed-set habit does not apply: the rule has a constant cutoff); `docs/workflow.md` loop text gains the summary and comprehension check; no ADR is touched.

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
| R3 | Unit tests with chunk 033, a Dropped spec 034 and `_template` and no summary: no problems |
| R4 | `cargo xtask check-docs` links; `grep -r glossary docs/README.md` after the file is staged (specs-8) |
| R5 | Read of the edited stage files; a trial replay of `next` and any trial `cargo xtask trials` names |
| R6 | Read of workflow.md: the table and pause bullets still list four waits |
| R7 | `docs/chunks/033-frame-allocator-x86-page-tables/summary.md` exists; a `decision` line in this log with the verdict, plan step named (specs-11) |
| R8 | `cargo xtask check-docs` on this branch |

## 9. Done when

- [ ] `cargo xtask ci` passes
- [ ] Template, glossary, check, loop text and READMEs are in place
- [ ] The 033 summary exists and the log records the trial's verdict
- [ ] Each trial `cargo xtask trials` names is replayed and its gaps closed

## 10. Open questions

None.

## 11. Prior art and sources

Comprehension debt evidence is in the tracking issue linked from #207; not re-read here.
