# 024 plan: Measure the workflow over chunks 010 to 023

- **Status:** Historical: executed in PR #144 (2026-12-15); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

Keep it short: a plan records the decisions a builder cannot make alone (files, names, signatures, the tests that prove each step). It does not restate the spec.

## 1. Approach

A research chunk with a logged evidence pass first, then the note. Steps 1 to 3 are `researcher` steps that only run commands and append each command, the commit it ran on and its output to `log.md` as a `RESULT` entry (docs-3, specs-2, specs-4); they write no note. Steps 4 to 7 write the note's parts from those entries, each claim citing its entry. Step 8 is the main session's `docs/workflow.md` edit. Step 9 writes the recommendations. The note is `docs/research/workflow-measurement/`: `README.md` (index and provenance), `a-sample-and-method.md`, `b-reviews-and-findings.md`, `c-tokens-and-size.md`, `d-context-and-waits.md`, `e-ci-time-and-escapes.md`, `f-recommendations.md`.

Session logs hold private content: commands for steps 2 and 3 output counts, sizes and timestamps only, and a step MUST NOT paste log text, prompts or user paths into `log.md` or the note (R6). Reading `~/.claude/projects/<checkout>/*.jsonl` uses `jq` with an explicit field list. Where the sandbox blocks a command (`git fetch`, reading the logs), the step stops and says which restriction it hit.

## 2. Steps

### Step 1: evidence from `metrics`, `tokens` and merged commits (R2, R3)

- [x] **Who:** researcher
- **Files:** `log.md` only
- **Test first:** `log.md` holds no `RESULT` entry for `cargo xtask metrics --fetch`; the check is `grep -c RESULT docs/chunks/024-measure-workflow/log.toml` before and after.
- **Change:** log, each with command, `git rev-parse HEAD` and output: `cargo xtask metrics --fetch` (full table and its `notes:` block); `cargo xtask tokens 013` (or why it fails: logs gone, no Metrics block); for each of chunks 010 to 023, the merged commit's `git show --shortstat` (find the commit from the pull request number in `log.md`'s Historical status or `git log --grep`), total changed lines; each chunk's Kind and the issue's Size field read from the spec header and the Project item. Why 016 shows 0 rounds, from its `log.md`, with how that is known (specs-5).
- **Verify:** every chunk 010 to 023 has either its figures or a stated reason; `grep -c RESULT` grew; `typos docs/chunks/024-measure-workflow` clean (docs-4).
- **Commit:** `docs(chunk): log the metrics, tokens and size evidence for 024 (#135)`

### Step 2: evidence from the session logs, context growth (R6)

- [x] **Who:** researcher
- **Files:** `log.md` only
- **Test first:** no entry holds per-chunk context sizes; the check is the missing `RESULT` entry.
- **Change:** select each chunk's main sessions by `gitBranch` as `xtask/src/tokens.rs` does (read it first, cite it); for each request in order, context size = input + cache read + cache create tokens; log per chunk the number of requests, first, median and maximum context, the context at each commit timestamp that marks a stage boundary or a pause (from `git log --format=%H %ct`), and the places where context drops sharply (compaction or `/clear`). Counts and sizes only; the jq program is logged; chunks whose logs are gone are listed.
- **Verify:** `grep -n -E '/Users/|\.jsonl|"content"' docs/chunks/024-measure-workflow/log.toml` prints only the command lines that name the log directory pattern, no log text; each logged figure has its command.
- **Commit:** `docs(chunk): log the context-growth evidence for 024 (#135)`

### Step 3: evidence from waits, `ci` time and escapes (R7, R8, R11)

- [x] **Who:** researcher
- **Files:** `log.md` only
- **Test first:** no `RESULT` entries for waits, `ci` time or escapes.
- **Change:** log (a) the waits: `metrics --fetch` columns where present; elsewhere the timestamp gaps around each wait from the session logs (assistant's last message to the next user message, timestamps only), per chunk and wait; (b) one full `cargo xtask ci`, timed (`/usr/bin/time -p`), output to the scratchpad, then the total and each step's time from its own output, or each step's command timed separately if it prints none; machine, `rustc -V` and commit; (c) the escapes: `git log --grep '^fix' --oneline` after chunk 010's merge and the fix issues (`gh issue list --state all --search 'fix in:title' --limit 1000`, plain form), each attributed only where its body names a chunk or pull request, the rest listed as unattributed.
- **Verify:** every wait has a figure or "not recorded: <how known>"; `ci` exit status logged; each escape row has the sentence naming its chunk or is marked unattributed.
- **Commit:** `docs(chunk): log the waits, ci time and escapes evidence for 024 (#135)`

### Step 4: the note's index, sample and method, reviews and findings (R1, R3, R4, R10)

- [x] **Who:** researcher
- **Files:** `docs/research/workflow-measurement/README.md` (status line, provenance, table from part label to file), `a-sample-and-method.md`, `b-reviews-and-findings.md`; `docs/research/README.md` (list the folder; `check-docs` fails without it)
- **Test first:** `ls docs/research/workflow-measurement` fails.
- **Change:** part A: the 14 chunks by Kind (8 build, 6 research; 019 to 023 kernel-adjacent), sources and commands, limits, outliers (014, 016) and how they are handled (median and range, mean with and without 014). Part B: per chunk rounds and findings by severity, per reviewer kind counts, `lesson_covered`, simplify size; whether findings unique to a reviewer kind are derivable (R4) and what was not recorded; each figure cites its `log.md` entry.
- **Verify:** every figure matches its logged entry (spot-check all rows against the table); `git grep -n workflow-measurement -- docs/research/README.md` after staging (specs-8); typos and `cargo xtask check-docs` pass.
- **Commit:** `docs(research): sample, method, reviews and findings of the workflow (#135)`

### Step 5: tokens, size and the headline metric (R5)

- [x] **Who:** researcher
- **Files:** `c-tokens-and-size.md`
- **Test first:** no section names the headline metric; the check is R5's empty answer.
- **Change:** tokens per role and chunk with `metrics`' definition; the headline (tokens per chunk, split by Kind) with reasons and the per-line column for build chunks; actual changed lines against Size; the cache-read-inclusive ordering from step 2 where it differs.
- **Verify:** as step 4; the headline totals recomputed by a logged command (sum of `tok-main` and `tok-agents`).
- **Commit:** `docs(research): tokens, size and the headline metric (#135)`

### Step 6: context growth and the maintainer's waits (R6, R8)

- [x] **Who:** researcher
- **Files:** `d-context-and-waits.md`
- **Test first:** no section answers how large context gets before each pause.
- **Change:** from step 2 and the waits of step 3: context at the plan pause and the review pause, what a fresh start would save in tokens, what the logs cannot show (quality), chunks missing; waits per wait where recorded, "not recorded" elsewhere, and a proposed field for the next chunk.
- **Verify:** as step 4; the privacy grep of the spec's §8 over `docs/research/workflow-measurement/` finds nothing.
- **Commit:** `docs(research): context growth and the maintainer's waits (#135)`

### Step 7: `ci` time and escapes (R7, R11)

- [x] **Who:** researcher
- **Files:** `e-ci-time-and-escapes.md`
- **Test first:** no section gives `ci` total and per-step time.
- **Change:** from step 3: total, slowest steps, the single-run and machine limits; the escape count by search (none by construction) and the retrospective, with the unattributed rows.
- **Verify:** as step 4.
- **Commit:** `docs(research): ci time and escapes (#135)`

### Step 8: define `escaped-from` in `docs/workflow.md` (R11, R12)

- [x] **Who:** main session
- **Files:** `docs/workflow.md`; any copy of the rule the grep below finds
- **Test first:** `git grep -n 'escaped-from' -- docs/workflow.md` prints nothing.
- **Change:** the short paragraph of spec §4.7 in the issue-tracking part, with the search command, tried once in its plain form before it is written; no issue form.
- **Verify:** after staging, `git grep -n 'escaped-from' -- docs AGENTS.md CONTRIBUTING.md .claude` lists only the paragraph and spec, plan, log and note mentions (docs-1); `cargo xtask check-docs` passes.
- **Commit:** `docs(workflow): define escaped-from on fix issues (#135)`

### Step 9: the recommendations, limits and follow-ups (R9, R10, R12)

- [x] **Who:** researcher
- **Files:** `f-recommendations.md`, `README.md` (index row)
- **Test first:** no section gives a verdict on #71 item 3, 5 or 10.
- **Change:** one do, defer or decline per item with its figures (item 3 from cost, findings and size by Kind; item 5 from step 6, defer if fewer than 6 chunks' logs remain; item 10 defer, marked as a proxy, the replay named as the follow-up), the limits, and each follow-up issue worded as a definition.
- **Verify:** each verdict cites a figure from parts B to E; `git diff --name-only main...HEAD` lists only paths under `docs/` (R12); typos and `check-docs`.
- **Commit:** `docs(research): recommendations on items 3, 5 and 10 (#135)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist; `typos` over the chunk folder and the note first (docs-4).

## 4. Lessons

- docs-1: followed (step 8 greps every copy of the rule).
- docs-2: followed (the plan's counts are rechecked after any fix).
- docs-3: followed (each measured claim cites a `log.md` entry holding the command's output).
- docs-4: followed (typos before `ci`; commits cited by full hash in `log.md`).
- docs-5: followed (counts over 010 to 023 are recomputed and grepped in step 4 and 5).
- specs-1: followed (the privacy grep names its paths).
- specs-2: followed (steps 1 to 3 are the evidence steps).
- specs-4: followed (each entry names its commit).
- specs-5: followed (step 1 says how the cause of 016's 0 rounds is known).
- specs-6: followed (the sample claim was corrected in the grill).
- specs-8: followed (greps run after staging).

## 5. Deviations

- Step 1: `cargo xtask metrics --fetch` could not fetch PR heads (the sandbox proxy refuses github.com). The maintainer fetched `refs/pull/*/head` outside the sandbox and `metrics` was re-run offline (log addendum); that table is the source for stage times and waits, so step 3's session-log fallback is only for chunks still showing `-` (014, 016, and the pause columns of 013).
- Steps 4 and 5, corrected after the maintainer's question: `metrics`' "rounds" column is a sum of per-kind reviewer runs, not review batches. Parts A to C now say "reviewer runs" and add an estimated-batches column (highest per-kind count, `trial_replay` left out). `cargo xtask tokens 010` was run (spec §4.1 allows it), so build n is 8. The accepted spec still says "014: 37 rounds" and "tokens recorded for 011 to 023"; it is left as written and the note's wording governs.
