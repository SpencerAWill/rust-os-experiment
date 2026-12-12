# 016 log: Where the shim sits, and which feature comes first

- **Status:** Living (2026-12-11)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-11 done claimed chunk 016 for #7 (research, M1, Order 50, unblocked, no other chunk in flight); branch chunk/7-shim-placement pushed
- 2026-12-11 decision maintainer asked to brainstorm and research first to align on what the chunk should produce, before any spec text is written
- 2026-12-11 surprise "shim" is a poor name: it is an interposition point inside the core (ADR 0004 §5), not a layer below it; the roadmap and open questions already say "interposition"; "shim" also collides with the compatibility adapters of the Later row
- 2026-12-11 decision scope (maintainer, following the recommendation): decide placement (a trait at the trap boundary inside the core; the forwarding variant kept as a later option) and the first feature (fault injection built on a crossing trace); settle only the ADR 0007 deferrals that decide whether the trace is complete (random numbers, when settings may change, multicore recording); the rest stay M5's with a stated default
- 2026-12-11 decision name: the ADR records the name decision (recommended: "interposition"); renaming existing documents is a separate chore after the ADR, because it touches accepted ADRs
- 2026-12-11 decision (my call) note goes in docs/research/interposition/ (README plus parts); the ADR is 0009
- 2026-12-11 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, docs/roadmap.md, reference/** -> docs-1, docs-3, docs-4, docs-5, docs-6, docs-7, interfaces-2, interfaces-5, specs-2, specs-4, specs-6, specs-7 (dispatched as the registered lessons-researcher agent)
- 2026-12-11 decision candidate features widened (maintainer asked for more): capability audit, resource-exhaustion and revocation injection, domain checkpoint and fork, schedule and time perturbation, message tap, call filtering, quotas, differential execution, fuzzing the core, information-flow tracking; added to spec §4.2 part C and §7. These come from general knowledge, unsourced until the note cites prior art
- 2026-12-11 decision the forwarding variant is the same mechanism a compatibility domain would use; ADR 0009 should say interposition and compatibility share it and differ in what they do (supports the rename)
- 2026-12-11 decision grill cold read (7 questions); main session's calls: fix the privilege-model citation (§7.3 is the note's, not ADR 0004's); criterion 2 accepts a per-crossing settings test; crate layout is #8's; placement is a hypothesis and a contradicting result stops and asks; the forwarding variant's missing events are a recorded limit, owner the chunk that adds forwarding. Open for the maintainer: may ADR 0009 add to ADR 0007's interface; then the first feature's scope (injection controls, trace sink); random numbers
- 2026-12-11 decision maintainer: ADR 0009 may add to ADR 0007's interface, additive only (F.8's probe), with one annotation line on ADR 0007; recorded in spec §2, §4.5, R9
- 2026-12-11 decision main session's calls (spec §4.4): injection is switched on by a holder of control through the domain's settings; faults chosen by a seeded schedule; injected faults recorded in the trace; the trace sink is a frame the controlling domain supplies, with the three interfaces-2 answers required in the ADR; random numbers decided by the note among hiding, an additive source and "not replayable"

- 2026-12-11 decision maintainer approved the spec; accepted

- 2026-12-11 done plan written: 6 researcher steps (parts A to G, E before D), then ADR 0009 and the ADR 0007 annotation, then the edits to existing documents; all of R1 to R10 covered; no extra lessons dispatch (the plan's paths are those of the spec)

- 2026-12-11 decision amendment approved by the maintainer after asking about other design considerations: spec §2, §4.2 (parts C, D, G), §4.4, §5 (R11 to R14), §7, §8, §9; plan steps 3, 5, 6, 7 updated. Added: M3 hook and settings-field reservation, observe versus change rights, composition rule and recorded settings writes, QEMU baseline; one-sentence items (trace format, sink exposure, observer effect, hardware trace assists) left to parts C, D and E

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
