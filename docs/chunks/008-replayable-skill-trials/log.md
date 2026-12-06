# 008 log: Replayable skill trials

- **Status:** Living (2026-12-05).

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-05 done Claimed chunk 008 for #39 (branch chunk/39-replayable-skill-trials, pushed). Next: M1, lowest Order chunk (5); chores #34 (3) and #38 (4) listed.
- 2026-12-05 done Read: #39, #55 (enforce tooling-7, overlaps), tooling-7, stage 5, `.claude/README.md`, `check_docs.rs`, chunk 002's log. M0.2's pre-review skill is `5544987` (simplify commit before review round 1), reachable from `pull/14/head`; its chore-lane gaps are in 002's log lines 40 to 52.
- 2026-12-05 surprise Sandboxed Bash cannot write under `.claude/skills/` (sandbox denyWithinAllow); the Write and Edit tools can. Trial files must be written with those tools.
- 2026-12-05 decision Maintainer: a trial runs against a frozen fixture recorded in the trial file (GitHub responses, a commit to read the repository at), not live GitHub.
- 2026-12-05 decision Maintainer: a new read-only role `.claude/agents/trial-replay.md` replays every trial of each skill whose files the diff touches; it reports each recorded gap as closed or reopened, plus new gaps, triaged like review findings.
- 2026-12-05 decision Maintainer: this chunk also closes #55; tooling-7 gets `*Enforced by:*` (the check and the replay step).
- 2026-12-05 decision Maintainer: check-docs checks that each skill has at least one trial and that each trial has the required sections, with at least one gap or an explicit "none".
- 2026-12-05 done lessons: .claude/skills/*/trials/*.md, .claude/skills/chunk/SKILL.md, .claude/skills/chunk/stages/{4-work,5-review}.md, .claude/agents/trial-replay.md, .claude/README.md, xtask/src/check_docs.rs, xtask/src/check_docs/*.rs, xtask/README.md, docs/lessons/{tooling,README}.md, docs/workflow.md, CONTRIBUTING.md, docs/chunks/** -> tooling-7, tooling-14, tooling-20, docs-1, docs-2, docs-3, docs-4, docs-5, xtask-1, xtask-2, xtask-6, specs-1, specs-2, specs-3, specs-4, specs-6 (lessons-researcher, dispatched by agent name)
