# 018 log: Whether kernel crates may depend on external crates

- **Status:** Living (2026-12-14)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-14 done claimed chunk 018 for #109; branch chunk/109-kernel-external-crates pushed
- 2026-12-14 decision candidate survey is narrow: `limine`, `bitflags`, `spin`, plus what M2 chunks #111 to #115 (boot, serial, panic handler, boot tests) need; M3 candidates are checked against the rule when they arise (maintainer)
- 2026-12-14 decision rule shape: default no external crate in core or guest crates; a standing allowlist where each admitted crate is one table row in ADR 0011 (evidence) plus a `deny.toml` line, added by the chunk that needs it, no ADR amendment; enforced by `cargo deny` bans (maintainer, my recommendation)
- 2026-12-14 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, deny.toml, Cargo.toml, docs/lessons/** -> docs-1, docs-3, docs-4, docs-5, docs-6, docs-7, docs-8, specs-1, specs-4, specs-6, specs-7, specs-8, interfaces-6, spikes-5, xtask-7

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
