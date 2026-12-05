# 006 log: Number chunks in the order they run

- **Status:** Living (2026-12-05)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-05 decision The maintainer asked for chunks numbered 001, 002, ... in the order they run, because `docs/chunks/` jumps (m0.4 to m1.7, with M1.8 to M1.11 to run before M1.1 to M1.6). Opened as #50 under the old scheme (title `M1.12: ...`, Order 0, Size M, milestone M1), scheduled before M1.8 (#33), which is now blocked by #50 (comment on #33 says why). Branch `m1.12-chunk-sequence-numbers` keeps the old form: it was created before the scheme changed.
- 2026-12-05 decision This chunk's folder is `006-chunk-sequence-numbers`: the existing six folders become 000 to 005 in merge order (m0.0 PR #1, m0.1 #11, m0.2 #14, m0.3 #17, m0.4 #19, m1.7 #42), which matches their old IDs' order.
- 2026-12-05 surprise No code parses chunk IDs or chunk folder names (`xtask/`, workflows and `infra/` checked by grep); the scheme lives only in docs, templates and the `chunk` and `triage` skills. Lesson `From:` lines are not parsed either (`xtask/src/check_docs/frontmatter.rs` checks only that the field exists).
- 2026-12-05 surprise Research notes, ADR 0003 and the roadmap name unstarted chunks M1.1 to M1.6 (about 10 files): under the new scheme those chunks have no number until they run, so the references need another identity.
- 2026-12-05 decision Chunk versus chore stays the existing Size rule (Size M or larger, or labelled `research`, is a chunk); no `chunk` label. The maintainer asked which is more correct: chunk-ness is derived from Size and kind, so a label would store it twice and could disagree. #3 to #8 get a Size.
- 2026-12-05 decision Branches are `chunk/<issue>-<slug>` and commits and pull request titles end with `(#<issue>)`, as chores' do; the sequence number is in the folder name only (maintainer).
- 2026-12-05 decision References to chunks that have not run become issue numbers (#3 to #8); references to chunks that ran stay as written and a mapping table in `docs/chunks/README.md` resolves them (maintainer).
- 2026-12-05 decision Requirement IDs become `<NNN>-R<k>`, for example `006-R1` (maintainer).
- 2026-12-05 done lessons: .claude/skills/{chunk,triage,grill}/**, .claude/README.md, docs/chunks/**, docs/{README,workflow,maintainers,roadmap}.md, docs/research/*.md, docs/adr/0003-*.md, AGENTS.md, CONTRIBUTING.md, CHANGELOG.md, .github/PULL_REQUEST_TEMPLATE.md, infra/github/index.ts -> docs-1, docs-2, docs-4, docs-5, specs-1, specs-6, tooling-3, tooling-7, tooling-8, tooling-9, tooling-10, tooling-11, tooling-12, tooling-13, tooling-16, tooling-17, infra-1 (none covers relative links after folder renames)
- 2026-12-05 decision Grill, cold read (spec-reader, 7 questions). Main session calls: start order, not merge order, with an earlier number missing on `main` until it merges (goal 1); branches read with `git ls-remote`, and `next` stops when the fetch fails or `main` has no numbered folder (tooling-13); numbers never reused; an interrupted claim is finished by `resume`, renumbering if needed; `resume` pins `--find-renames` (specs-6); one copy of the identity rules in `docs/workflow.md` "From issue to chunk" (docs-1); `docs/lessons/README.md` and the split rule added to scope. Open for the maintainer: what an abandoned chunk does with its number.
- 2026-12-05 decision An abandoned chunk merges its folder with the spec `Dropped (reason, date)`, so numbers have no gaps and are never reused (maintainer). Main session calls: that pull request says `Refs #<issue>`, not `Closes`, and merges only the chunk folder.
- 2026-12-05 decision Spec accepted by the maintainer.
- 2026-12-05 done Plan written, 6 steps, all main session (docs, skills, GitHub fields) plus a trial agent; no new paths beyond the lessons line.
- 2026-12-05 surprise `check-docs` Contents wildcards support only `*`: `[0-9]*/` matched nothing, so the entry is `0*/` (plan deviation).
- 2026-12-05 done step 1: six folders `git mv`ed to 000 to 005; `chunks/<old>` rewritten in 19 files (links and plain paths, including grep lines in old plans and logs); mapping table in `docs/chunks/README.md`. `check-docs` failed with 33 problems after the moves, then 0 problems; old-path grep prints nothing.
