# 015 log: Split and index the large research notes

- **Status:** Living (2026-12-08)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-08 done claimed #91 as chunk 015 on `chunk/91-split-research-notes` (next by Order 30 in M1; #7 and #8 follow; no scheduled chores). Read: #91, docs/research/README.md "Size", exokernel-interface/ (README and a part), chunk 014's log and split commit `bb8c90d`, the four notes' section sizes, and the 50 tracked files that name them.
- 2026-12-08 decision (maintainer) every mention of an old note file is rewritten, historical chunk logs, plans and CHANGELOG entries included, not only links and living documents.
- 2026-12-08 decision (maintainer) part files are `<n>-<slug>.md`, one per top-level section; a section split at subsection boundaries becomes `<n>a-`, `<n>b-`, ...
- 2026-12-08 decision (maintainer) a citation with a section points at the part file (links: part file plus anchor); one without a section points at the folder's README.
- 2026-12-08 done lessons: docs/research/{goals-and-hardware,boot-path,testing-and-unsafe,privilege-model}.md and their new folders, docs/research/*.md, docs/research/exokernel-interface/*.md, docs/adr/*.md, docs/chunks/**, CHANGELOG.md, _typos.toml, spikes/{privilege-model,boot-path}/README.md -> docs-1, docs-3, docs-4, docs-5, specs-1, specs-2, specs-4, specs-6 (interfaces.md and spikes.md matched by path, no lesson applies).
- 2026-12-08 done spec drafted; checked against the repository: sizes and line counts (`wc`), check-docs matches a research README Contents entry `<dir>/README.md` to the folder (`xtask/src/check_docs/readme.rs`), and a research subfolder needs no README of its own (`REQUIRED_READMES`). No reference-style link definitions in the four notes; 255 relative links and 2 self-anchors inside them need rebasing.
- 2026-12-08 done cold read (spec-reader, registered agent): 3 questions, all settled as main session's calls written into the spec: recorded commands naming an old file are rewritten to run against `<note>/*.md` (Q1, follows the maintainer's rewrite-everything decision); a goals-and-hardware §4 subsection name or anchor next to a mention picks the part, bare §4 goes to the README, 4a to 4c Sections cells name the subsection range (Q2); the README Size rule states the no-subsection exception (Q3, docs-5).
- 2026-12-08 decision (maintainer) spec approved as drafted, with the main session's calls listed at the end of the grill.
- 2026-12-08 done plan written and accepted: one step per note (privilege-model, boot-path, testing-and-unsafe, goals-and-hardware), each split and repointed in one commit; step 5 the size rule and changelog; step 6 the final evidence. No new paths beyond the lessons line, so no further lessons-researcher dispatch. Self-check: R1 to R8 each have a step; every verify can fail.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
