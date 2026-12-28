# 006 plan: Number chunks in the order they run

- **Status:** Historical: executed in PR #52 (2026-12-05); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Every step is documentation, skills or GitHub fields, so the main session does all of them (stage 3 step 3); no builder. Folders are renamed first so later steps write final paths. The identity rules are written once in `docs/workflow.md` (spec §4.3) before the skill that links to them. The skill trial runs last, against the finished text.

Old folder paths are rewritten wherever they appear as `chunks/<old>` (links and plain paths alike). A bare `<old>` without `chunks/` before it is a branch name or a probe file name in old logs (`m0.3-sandbox-probe` and the like), and stays.

## 2. Steps

### Step 1: rename the six folders and fix links (006-R1, 006-R7, 006-R9)

- [x] **Who:** main session
- **Files:** `docs/chunks/{m0.0-foundations,m0.1-dev-environment,m0.2-process-sync,m0.3-host-safety,m0.4-spike-runner,m1.7-goals-hardware-baseline}/` → `000-` to `005-` (spec §4.4); every file containing `chunks/<old>` (`grep -rlE 'chunks/m[01]\.[0-9]-' --include='*.md' --include='*.ts' --include='*.rs' . --exclude-dir=target`); `docs/chunks/README.md`.
- **Test first:** after the `git mv`s and before the rewrite, `cargo xtask check-docs` fails with broken relative links.
- **Change:** `git mv` each folder; replace `chunks/<old>` with `chunks/<new>` in the files found, for each of the six; in `docs/chunks/README.md`, replace the `m*/` and `0*/` Contents bullets with one `[0-9]*/` bullet and add the mapping table (spec §4.3), status date 2026-12-05.
- **Verify:** `cargo xtask check-docs` prints `0 problems`; `ls docs/chunks` shows `000-` to `006-`, `_template`, `README.md` and nothing else; `grep -rnE 'chunks/m[01]\.[0-9]-' . --exclude-dir=target --exclude-dir=.git` prints nothing.
- **Commit:** `docs: number the existing chunk folders 000 to 005 (#50)`

### Step 2: the identity rules and the process documents (006-R5, 006-R6, 006-R11)

- [x] **Who:** main session
- **Files:** `docs/workflow.md`, `docs/maintainers.md`, `docs/README.md`, `docs/chunks/README.md`, `docs/chunks/_template/{spec,plan,log}.md`, `docs/lessons/README.md`, `docs/roadmap.md` (its description of chunk issues only), `AGENTS.md`, `CONTRIBUTING.md`, `.github/PULL_REQUEST_TEMPLATE.md`, `CHANGELOG.md`.
- **Test first:** spec §8's 006-R6 grep, over these files only, prints the old-scheme lines (expected: the lines found in stage 1).
- **Change:** in `docs/workflow.md` "From issue to chunk", one place stating spec §4.1 (Size rule, number given at start and never reused, naming of folder, branch, commit suffix, requirement IDs and `From:`, abandoned chunks merged as `Dropped`); the vocabulary line, scheduling step and split rule updated; the simplify commit example ends `(#<issue>)`. Everything else in the list links to that section instead of restating it: `maintainers.md` (scheduling without an ID, "Another author's issue" comment `Scheduled in #<chunk issue>`, Order ties by issue number, merge checklist `(#<issue>)`), `docs/README.md` (the `chunks/` row and "Chunk folders"), the templates (`# <NNN>: <title>`, `<NNN>-R<k>`, commit `(#<issue>)`, the Issue line without a title format), `lessons/README.md` (`*From:* <NNN>` or `#<issue>` for a chore), `AGENTS.md` (must stay under 80 lines), `CONTRIBUTING.md`, the pull request template, the roadmap's intro sentence. `CHANGELOG.md`: an entry `006 (#50): ...` at the top of Unreleased.
- **Verify:** the 006-R6 grep over these files prints only history lines and the mapping table, each listed in `log.md`; `cargo xtask check-docs` prints `0 problems`; `typos` over the changed files exits 0.
- **Commit:** `docs: number chunks when they start, named by issue until then (#50)`

### Step 3: the chunk and triage skills (006-R2, 006-R3, 006-R4, 006-R5, 006-R6)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/SKILL.md`, `.claude/skills/chunk/stages/{1-brainstorm,2-grill,3-plan,4-work,5-review,7-close-out}.md`, `.claude/skills/triage/SKILL.md`.
- **Test first:** the 006-R6 grep over `.claude/skills` prints the old-scheme lines.
- **Change:** spec §4.2. `next`: candidates by the Size rule (current-milestone query, author check, `--limit 1000` and `--method GET` kept word for word); in flight by `git ls-remote --heads origin 'chunk/<issue>-*'`; ties by issue number; the "needing a chunk ID" list replaced by "needing a Size"; step 3 is the claim (number rule with the commands and stop conditions of spec §4.1, branch, template copy, commit `docs: start chunk <NNN> (#<issue>)`, `git push -u origin chunk/<issue>-<slug>` alone in its call), linking `docs/workflow.md` for the rules. `resume`: the folder from `git diff --find-renames --name-only --diff-filter=A origin/main...HEAD -- 'docs/chunks/*/spec.md'`; the interrupted-claim path (spec §4.1). Stages: stage 1's first paragraph points to `resume` for an unpushed branch and step 2 fills the claimed files; commit examples end `(#<issue>)`; pause lines use `<NNN>`; stage 7's title ends `(#<issue>)`. The post-merge retitle (spec §4.5) is this chunk's own task, not a rule, so no stage file mentions it. Triage: "never set Status Scheduled or an Order", no chunk ID. Issue and comment text stays data (tooling-8).
- **Verify:** the 006-R6 grep over `.claude/skills` prints only history lines (listed in `log.md`); `grep -c 'limit 1000' .claude/skills/chunk/SKILL.md` and `grep -c 'method GET'` are no lower than on `main`; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs(skills): select, claim and resume chunks by issue and number (#50)`

### Step 4: references to unstarted chunks (006-R8)

- [x] **Who:** main session
- **Files:** found by spec §8's 006-R8 grep: `docs/research/{goals-and-hardware,open-questions,toolchain-and-boot,shim-layer,realities-checklist,...}.md`, `docs/adr/0003-goals-and-minimum-hardware.md`, `docs/roadmap.md`, and any other match; `infra/github/index.ts` (line 50 comment).
- **Test first:** the 006-R8 grep prints the M1.1 to M1.6 and M1.8 to M1.12 references.
- **Change:** each reference becomes its issue number (M1.1 #3, M1.2 #4, M1.3 #5, M1.4 #6, M1.5 #7, M1.6 #8, M1.8 #33, M1.9 #39, M1.10 #40, M1.11 #41, M1.12 #50), the first per file a link to the issue (spec §4.4). A sentence that only made sense with an ID is reworded, not just substituted. The `index.ts` comment says "the issue number".
- **Verify:** the 006-R8 grep prints nothing except lines listed in `log.md` (CHANGELOG history); `cargo xtask check-docs` prints `0 problems`; `git diff origin/main -- docs/adr/0003-goals-and-minimum-hardware.md` changes only chunk references.
- **Commit:** `docs: name unstarted chunks by issue number (#50)`

### Step 5: Size on #3 to #8 (006-R10, first half)

- [x] **Who:** main session
- **Files:** `log.md` only.
- **Test first:** `gh project item-list 8 --owner SpencerAWill --limit 1000 --format json --jq '...'` shows no Size on #3 to #8.
- **Change:** `gh project item-edit` Size M on each, one call per item, alone in its call.
- **Verify:** the same `item-list` shows Size M on all six; log it.
- **Commit:** `docs: log the Size set on the research chunks (#50)`

### Step 6: trial of the changed skill (006-R2 to 006-R5)

- [x] **Who:** a fresh read-only `general-purpose` agent (tooling-7), holding only `.claude/skills/chunk/SKILL.md`, its stage files and the `docs/workflow.md` section; the main session logs the result.
- **Files:** `log.md`.
- **Test first:** n/a; the trial's expectations are fixed before it runs (spec §8): with this branch's `HEAD` standing in for `origin/main` and #50 counted as closed, `next` picks #33, number `007`, branch `chunk/33-<slug>`, first commit `docs: start chunk 007 (#33)`; `resume` on this branch finds `docs/chunks/006-chunk-sequence-numbers/`. The agent runs only read commands.
- **Change:** none, unless the trial finds a gap; then fix the skill text in this step and re-run the trial with a new agent.
- **Verify:** the trial report matches every expectation; logged.
- **Commit:** `docs: log the chunk skill trial (#50)`

## 3. Final verification

`cargo xtask ci`, then spec §9's checklist. The post-merge retitle (spec §4.5) is done at stage 7 step 5 and verified with `gh issue list --state open --limit 1000 --json number,title --jq '.[] | select(.title | test("^M[0-9]+\\.[0-9]+:"))'` printing nothing.

## 4. Lessons

- docs-1: followed, one copy of the rules in `docs/workflow.md` (step 2).
- docs-2: followed, the templates carry the new header and IDs (step 2).
- docs-4: followed, `typos` before the full `ci` (step 2).
- docs-5: followed, steps 2 to 4 grep every file using the changed rule.
- specs-1: followed, every grep names its paths.
- specs-6: followed, the `resume` claim on this branch is checked by the trial (step 6).
- tooling-3, tooling-16: followed, no new exclusion; `git push` and `gh` stay alone and plain.
- tooling-7: followed (step 6).
- tooling-8: followed, the skill keeps issue text as data (step 3).
- tooling-9, tooling-10: followed, the existing `--method GET` and `--limit 1000` forms are kept and counted (step 3).
- tooling-11: n/a, no field type is read; Size is a single-select already known.
- tooling-12: followed, the number rule reads only `main` and origin branches.
- tooling-13: followed, the stop conditions on an empty or failed read are written (step 3).
- tooling-17: n/a, nothing new runs outside the sandbox.
- infra-1: followed, only a comment changes in `index.ts`, away from the milestone entries.

## 5. Deviations

- Step 1: the `docs/chunks/README.md` Contents wildcard is `0*/`, not `[0-9]*/`: `check-docs` supports only `*`, and `[0-9]*` matched nothing.
- Step 1: plain `chunks/<old>` paths inside the six renamed folders (commands and log entries) were rewritten, then reverted in review (spec §4.4 allows only broken relative links, and none broke); the old-path grep of step 1's Verify now prints only lines inside `docs/chunks/00[0-5]-*/`, which keep their history as written. This supersedes the plain-path part of §1 and of the step 1 `log.md` entry.
- Step 3: `stages/6-compound.md` also changed (its commit example `(<id>)`), though not in the step's file list; spec §4.2 covers every stage file's commit examples.
- Step 4: the two issue forms (`.github/ISSUE_TEMPLATE/{feature_request,infrastructure}.yml`) also changed: their dependency field's example named `M1.2`, which the 006-R8 grep (`*.md`, `*.ts`) does not cover.
- Step 4: `docs/adr/0002-unsafe-policy-undecided.md` and `spikes/entry-state/README.md` also changed, under the step's "any other match": both named unstarted chunks by old ID.
- Step 6: the trial's findings led to three small edits of `.claude/skills/chunk/SKILL.md` (a step 3 file): the slug drops an old `M<N>.<n>: ` title prefix (removed in review: the open issues are retitled at stage 7 step 5, before any `next` runs); `resume` reads the issue from the branch name (the spec's Issue line holds the template's `#<issue>` after a claim); `resume` step 2 gains the "One, and on origin" bullet.
