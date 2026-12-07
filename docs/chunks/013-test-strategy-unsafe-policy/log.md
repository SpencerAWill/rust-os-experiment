# 013 log: Test strategy and the `unsafe` policy

- **Status:** Living (2026-12-06). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-06 decision Scope (maintainer, brainstorm): research note, ADR superseding ADR 0002, and a small spike under `spikes/`; no `xtask/` change.
- 2026-12-06 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, AGENTS.md, CONTRIBUTING.md, spikes/** -> docs-1, docs-3, docs-4, docs-5, spikes-1, spikes-2, spikes-3, spikes-4, specs-4, specs-6, specs-7

- 2026-12-06 decision `unsafe` policy (maintainer, brainstorm): confined and checked: named modules, SAFETY comments, `forbid(unsafe_code)` elsewhere, Miri and Kani on host-runnable code; no mandatory safe-wrapper crate.
- 2026-12-06 decision Nightly (maintainer, brainstorm): allowed for host-side checking tools only (Miri); the core stays on stable (ADR 0005).
- 2026-12-06 decision QEMU in CI (maintainer, brainstorm): ADR commits to headless TCG boot tests on all three architectures with serial output and a pass/fail exit, bounded by a timeout; HVF a local extra; record/replay and plugins recorded as options.
- 2026-12-06 note `gh` fails inside compound shell commands (sandbox cannot read its config); run each alone.

- 2026-12-06 done grill cold read (`spec-reader`): 7 questions, all settled without the maintainer. Facts checked: the runner returns only whether the marker was seen (`xtask/src/qemu.rs`, `wait_for_marker`); a spike needs exactly one `bin`; Miri, Kani and `loom` are in dev-environment §4 (spec said §5, fixed); `reference/text/` has no PSCI document.
- 2026-12-06 decision Main session's calls from the cold read, all in the spec: failure run omits the marker, QEMU exit status unverified and left to M2's tooling chunk; aarch64 has no failure code without semihosting, ADR decides; riscv64 runs `-bios none` (finisher) and `-bios default` (SBI SRST); host crate is a `lib` beside the `bin`; Kani tried only if it installs, nightly allowance covers its own toolchain; ADR states the exact lint shape (`deny` plus `allow`, or per-crate `forbid`); spikes exempt from the new rules but repointed at ADR 0006.
- 2026-12-06 decision Spec approved by the maintainer; status Accepted (2026-12-06). ADR 0006 is accepted with it.
- 2026-12-06 done plan written: 9 steps (2 spike by builder, 5 note sections by researcher, ADR and policy text by main session). No new lesson paths: the spec's paths are inside the stage 1 list.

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
