# 014 log: What is the exokernel interface?

- **Status:** Living (2026-12-06)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-06 done claimed #6 as chunk 014 on `chunk/6-exokernel-interface`; context read: issue #6, open-questions row 4 and the assignments table, goals-and-hardware §4 to §6, privilege-model §7.3, ADRs 0003 to 0006, roadmap M3 to M5, and the original transcript `docs/research/sources/gemini-architecture-conversation.txt` (its interface sketch at lines 476-596 is an idea source only, ADR 0001).
- 2026-12-06 decision (maintainer) scope: the note covers every item assigned to #6; ADR 0007 decides what M3/M4 build against (resources, capability model and derivation, kernel-memory accounting, revocation, call/event/fault ABI, physical names, authority at boot) and, for devices, DMA, leakage and interposition, fixes only what is costly to add later and names the chunk that decides the rest. One chunk.
- 2026-12-06 decision (maintainer) "consider the architecture": read as the whole stack of the transcript (core, shim at the trap boundary, microkernel and library-OS guests, their applications, the initial domain, later compatibility domains). The note tests the interface end to end against it: boot hand-out to two guests, a microkernel guest running its own servers and apps, the M4 typed message, the shim seeing each crossing as an abstract event (#7), a later compatibility or option-B guest on the same ABI. CPU architectures are already per-architecture columns.
- 2026-12-06 decision (maintainer) guest applications: domain tree. A guest creates child domains from a subset of its capabilities through the same interface; each domain names a handler for its faults and unrecognised calls (its parent by default), so a microkernel's apps are hardware-isolated children whose calls reach it as events. M4 needs one level; deeper nesting is designed for. Prior work to check: Fluke (recursive virtual machines), L4Linux, seL4 fault endpoints; cost: two core crossings per app-to-guest-kernel call.
- 2026-12-06 decision (maintainer) names: the note and ADR use readable, self-explanatory names of their own, not the transcript's (`ExoCall`, `ExoSharedPage`, `CapId`, "Domain 0", ...); the note maps each transcript name to the chosen one once.
- 2026-12-06 decision (maintainer) spike: host model only, plain Rust without `unsafe`, run as host tests, kept in `spikes/`: capability table and derivation tree, revoke with a per-step work budget checked by property tests against an unbounded revoke, caller-supplied kernel memory, fault and call routing up a domain tree. About 400 lines. No QEMU spike.
- 2026-12-06 decision (maintainer) ABI detail: ADR 0007 fixes the register convention per architecture (call number, argument and result registers and their count), the error return, how a batched call passes its list, the event record layout, and the operation set with semantics and errors; exact numbers and Rust types are left to M3's first chunk; marked version 0, may change until M4 is shown.
- 2026-12-06 decision (maintainer) stance: strict exokernel by default. The core multiplexes, protects and notifies; what a guest can build safely from granted resources stays out (messages over shared frames plus a notify event, scheduling within a slice). A core abstraction is admitted only where the note shows guests cannot do it safely or at all. M4's typed message is built by the guests.
- 2026-12-06 surprise `cargo xtask spike check` refuses a spike without a QEMU run and a binary target (`xtask/src/spike/metadata.rs`, "a spike needs at least one run"), so a host-only spike does not fit the runner as it is.
- 2026-12-06 decision (maintainer) spike shape: as `spikes/testing/`, a `no_std` library without an allocator (tables in fixed storage the caller supplies) tested on the host with `cargo test --lib`, plus a small binary that runs one scenario of it on aarch64 and riscv64 under QEMU; no xtask change.
- 2026-12-06 decision (maintainer) no dependencies in the spike: exhaustive checks over small cases plus a small seeded generator written here; no proptest.
- 2026-12-06 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, spikes/capability-model/**, spikes/README.md -> docs-1, docs-2, docs-3, docs-4, docs-5, docs-6, docs-7, specs-1, specs-3, specs-4, specs-6, specs-7, spikes-1, spikes-2, spikes-3, spikes-4, spikes-5, spikes-6 (lessons-researcher, registered agent).
- 2026-12-06 done cold read (spec-reader, registered agent): 7 questions. Main session's calls written into the spec: cores and time added to part B (Q6); P2's oracle is a reference model doing the revoke as one unbounded step at the completion point, the between-steps derive is part E's decision, P6 (completion) added, a design failing P2 is a stop-and-ask (Q3); size split into library 350, binary 250, tests about 400, library over 350 triggers a cut (Q4); broken variants are `#[cfg(test)]` code, and the binary's confinement is not a lint-policy trial (Q5); ADR 0007's decisions change only by a superseding ADR, its version-0 details may change in M3 or M4 specs (Q7). Q1 (address spaces and contexts) and Q2 (evidence against the brainstorm decisions) go to the maintainer.
- 2026-12-06 decision (maintainer, grill) domain shape: a domain is one address space with one execution context per granted core; threads are the domain's own, scheduled within its slice by events; isolation for a guest's apps only through child domains; map, unmap, their rights and batching are in scope. Evidence rule: a finding against a maintainer decision that only hinders a scenario is recorded as a limit and the decision stands; one that would rule out a role-2 goal, a scenario or an M4 demonstration stops the chunk to ask.
- 2026-12-06 decision (maintainer, grill) evidence decides: at the maintainer's request to stay data-driven, the domain tree, the strict stance and the domain shape become hypotheses H1 to H3, each weighed against named alternatives (flat, free handlers, Fluke; core message call, core threads; seL4 VSpace/TCB, Barrelfish dispatchers) on named measures; ADR 0007 takes what the evidence supports. Supersedes the earlier domain-shape decision and the evidence rule. Main session's calls: stops only when every option rules out a goal, scenario or M4 demonstration, or the winner changes a fixed decision or ADRs 0003 to 0006; verdicts reported at the review pause; criterion (4) becomes crossings per common operation; the spike's fault routing follows part D, drafted first.
- 2026-12-06 done spec accepted by the maintainer.
- 2026-12-06 decision (main session) gaps found while planning, added as sub-questions within existing parts (no amendment): capability passing between non-parent domains (C); ABI version discovery and validation of guest-supplied arguments and batched lists (F); guest console output (L, step 1).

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
