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
- 2026-12-28T21:08Z decision grill calls (main session): show prints every entry and the whole text, differences from old output listed; new entries stay one line (encoder still handles newlines); links to chunk logs rewritten everywhere incl. 2 ADR links, research notes, entry.rs comment; prose and git show fixtures stay; template written by hand; continuation lines keep indentation; CR dropped on read
- 2026-12-28T23:05Z decision Maintainer approved the spec (2026-12-28) without answering the comprehension questions; no answers recorded
- 2026-12-28T23:06Z done plan written: 9 steps (before output, logfile module, conversion dry run, wiring plus conversion, check-docs rules, comparison, documents, skills, replays); lessons followed: docs-2, docs-4, specs-1, specs-2, specs-6, specs-11, tooling-7, tooling-22, tooling-23, xtask-2, xtask-18, xtask-20, xtask-24, xtask-26
- 2026-12-28T23:07Z done step 1: saved log show --full for chunks 000-043 and metrics to scratchpad before/ at f3a57c9; 45 files, none empty
- 2026-12-28T23:13Z done step 2: xtask/src/logfile.rs with parse, append, set_status, show, review_lines; 63 unit tests (LF and CRLF round trips, wrapping, refusals, parse rejections); xtask test and ci --quick pass
- 2026-12-28T23:13Z surprise the toml crate keeps the CR of a CRLF line end inside a multi-line string, so parse first turns raw CRLF into LF; an escaped CR is unaffected
- 2026-12-28T23:13Z decision builder did not follow test-first (tests and code in one pass); substituted a mutation of the wrap guard, which the first wrap test survived and the revised one kills
- 2026-12-28T23:13Z lesson? a wrap test needs a double space at the column where the line would break; a mid-line double space survived the mutation that removes the single-space guard
