# 043 log: log.toml

- **Status:** Living (2026-12-28)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-28T21:06Z decision scope: maintainer chose to convert all 45 existing logs with one-off scripts (manual only where a script cannot), so one format remains
- 2026-12-28T21:06Z decision my call: time is a string (date or date+HH:MMZ, as today); review entries carry agent and findings fields; show prints the old line form so its output stays the same
- 2026-12-28T21:06Z done lessons: xtask/src/{log,chunk_status,pr_body,close_out,metrics}.rs, xtask/src/check_docs/**, xtask/fixtures/*, xtask/tests/*, docs/chunks/**, docs/workflow.md, AGENTS.md, xtask/README.md, .claude/skills/**, .claude/agents/* -> docs-2, docs-4, specs-1, specs-2, specs-6, specs-11, tooling-7, tooling-22, tooling-23, xtask-2, xtask-18, xtask-20, xtask-26
- 2026-12-28T21:06Z decision tier: full, condition fails: touches xtask code
