# 007 log: A lesson that recurs becomes a check

- **Status:** Living (2026-12-05)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-05 done Claimed chunk 007 for #33 (Order 1, M1); branch chunk/33-lesson-recurs-becomes-check pushed. Agents are registered in this session, dispatched by name.
- 2026-12-05 decision check-docs enforces the second-recurrence rule: a lesson with 2+ `*Recurred:*` entries needs `*Enforced by:* <existing path>` or `*Not enforced:* <reason>` (maintainer chose the recommended option).
- 2026-12-05 decision Backfilled lessons with 2+ recurrences get `*Not enforced:* not yet; follow-up #N`, one Inbox follow-up issue per lesson (maintainer chose the recommended option). The issues must exist before the backfill commit so the numbers are real.
- 2026-12-05 done lessons: docs/lessons/README.md, docs/lessons/*.md, xtask/src/check_docs/frontmatter.rs, xtask/src/check_docs.rs, xtask/README.md, .claude/skills/chunk/stages/6-compound.md, .claude/skills/lessons-refresh/SKILL.md, docs/workflow.md, docs/chunks/** -> docs-1, docs-2, docs-4, docs-5, specs-4, specs-6, tooling-7, xtask-1, xtask-2, xtask-6
- 2026-12-05 decision (my call) Backfill counts a recurrence only where a lesson's *Why:* names a later chunk making the same mistake again, not a chunk that added a new point: docs-3's M1.7 (005) edit added the web-search sentence, so docs-3 recurred once (003). Result: specs-4 (001, 003, 006), xtask-6 (003, 004), tooling-7 (002, 006) reach two.
- 2026-12-05 done Cold read (spec-reader): 7 questions. Facts: backfill recounted from every lesson with 2+ local From entries (tooling-12 dropped, tooling-4 003 and docs-5 006 added). Main session's calls: Recurred holds local chunks only; From unchanged; markers read only after *From:*; case 9 (not yet needs #n); an existing lesson is a trace target with outcome `recurred: <ID>`. Open for the maintainer: recurrence of an already-enforced lesson.
- 2026-12-05 decision A recurrence of a lesson that already has an enforcement field reopens it every time: fix the enforcement or rewrite the field; for "not yet", re-decide and comment on the follow-up. Stage 6 rule, not checked (maintainer chose the recommended option).
- 2026-12-05 decision Spec accepted by the maintainer.
- 2026-12-05 done Plan written and accepted: 4 steps (check, format and backfill, stage 6 text, stage 6 trial). No new paths beyond the stage 1 lessons list.
- 2026-12-05 done Step 1: `recurrence.rs` checks §4.2 cases 1-9, called from `check_lesson`. Red run: 9 rejecting tests failed on the count assertion, 3 accepting passed; then 328/328 pass, `check-docs` 0 problems, `ci --quick` exit 0 (uncommitted tree on e28322c).
- 2026-12-05 done Mutation: dropping case 8's count condition, and lowering it to `>= 1`, each fail `valid_fields_report_nothing` (the one-recurrence input); case 8's own test cannot catch a mutation that only adds reports.
- 2026-12-05 decision (builder's call) Where §4.2 is silent: a repeated marker is reported once and the first value is checked; one problem per bad entry; entries split on `,`; an `*Enforced by:*` path must be a tracked file, not a directory; case 9 accepts any `#<n>` with n > 0.
- 2026-12-05 lesson? `cargo xtask test` uses nextest's fail-fast, so a mutation run shows only the first failures; run `cargo nextest run -p xtask --no-fail-fast <filter>` to see which test catches it.
- 2026-12-05 done Step 2 follow-ups opened in the Inbox: #53 (specs-4), #54 (xtask-6), #55 (tooling-7), labelled `ai-assisted`.
- 2026-12-05 done Step 2 test first: `*Recurred:* 003, 004` on xtask-6 alone made `check-docs` fail with case 8 (`recurred twice or more`).
- 2026-12-05 done Step 2 on 5605ab0: `cargo xtask check-docs` 0 problems; `git grep 'Recurred:' docs/lessons/` shows §4.4's eight lessons with its entries and the README's format line and definition bullet (2 lines in the README).
- 2026-12-05 done Step 3: stage 6 gets the overlap recurrence, the `recurred: <ID>` trace outcome and a **Recurrences** paragraph (second-recurrence rule, re-recurrence of an enforced or not-enforced lesson); workflow's Traced bullet one clause; lessons-refresh one line. Test first: `git grep 'Recurred' .claude/skills/ docs/workflow.md` printed nothing; after, it finds all three files and `check-docs` passes (the hash is the step 3 commit, the next after ef3fec7).
