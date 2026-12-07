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
- 2026-12-06 done step 1 sources read (researcher): seL4 Reference Manual 17.0.0 (https://sel4.systems/Info/Docs/seL4-manual-latest.pdf: §2.2-2.4, §6.1.1-6.1.10, §6.3, §7, §8.2.2), Baumann et al. SOSP 2009 (https://www.sigops.org/s/conferences/sosp/2009/papers/baumann-sosp09.pdf: §4.3-4.8, Table 1), Anderson et al. TOCS 1992 (https://homes.cs.washington.edu/~tom/pubs/sched_act.pdf: §3, Tables I, II, IV, §5.2), Kaashoek et al. SOSP 1997 (https://pdos.csail.mit.edu/papers/exo-sosp97/exo-sosp97.html: §5.1, §5.2.1, §6.1, §9.1, §9.3), Engler et al. SOSP 1995 (https://pdos.csail.mit.edu/6.828/2008/readings/engler95exokernel.pdf: p. 7); PDFs downloaded with curl and read with `pdftotext` (`-layout` for tables); reference/text: intel-sdm Vol. 1 §20.3.1, §20.5, arm-arm §B2.10.2, riscv-isa-manual Vol. II §3.6.1, devicetree §2.4.
- 2026-12-06 done Xok paper has no threads: `grep -c -i thread` over the `pdftotext`/HTML-to-text of exo-sosp97 printed `0` (`grep -c -i environment` printed `8`).
- 2026-12-06 done note parts A and B written in docs/research/exokernel-interface.md, index line added to docs/research/README.md.
- 2026-12-06 decision (researcher) names: core, guest and domain kept from the ADRs and roadmap; slot, frame, device frame, port range, interrupt source, core index, time grant, execution context, core call, operation, event, upcall, event queue, notify; transcript's AllocFrame, RegisterPacketFilter, the fixed event array and the workspace layout dropped.
- 2026-12-06 decision (researcher) part B leans: frames named by physical address (Physical names A), readable through the capability; cores named by a dense core index with a per-core feature record; time granted as a capability for a budget and period on one core, no admission test.
- 2026-12-06 decision (researcher) H3 verdict: supported over seL4 VSpace/TCB and Barrelfish dispatchers (fewest object types, same app-to-kernel crossings, no crossing for voluntary thread switches); limits recorded: blocking needs an upcall or non-blocking core calls (parts F, G), POSIX fork slow without shared page tables (ExOS §6.1; part D).
- 2026-12-06 surprise WebFetch cannot read PDFs; papers and the seL4 manual had to be downloaded and run through `pdftotext`, and the OCR text of the scheduler activations paper breaks some phrases (quotes were checked against the `-layout` text).
- 2026-12-06 done seL4 manual 17.0.0 introduces the capability derivation tree in §2.4.1 (as goals-and-hardware cites) and describes it in full at §3.1.5; part C can cite either.
- 2026-12-06 lesson? A research step that reads papers needs a PDF-to-text path (curl plus `pdftotext`) planned up front; WebFetch alone returns nothing useful for PDFs.
- 2026-12-06 decision (main session) step 1 checked: `cargo xtask check-docs` 0 problems and `typos` clean, re-run by the main session. H3 verdict: supported. Spec §4.2 stop rule not triggered: no H3 option rules out a role-2 goal, a scenario or an M4 demonstration, and the supported option changes none of the maintainer's fixed decisions. Limits carried to parts D, F and G: a blocking thread needs an upcall (or core calls never block); fork cost without shared page tables.
- 2026-12-06 done step 2 sources read (researcher): seL4 manual 17.0.0 (§2.4, §2.4.1, Ch. 3, §3.1.1-3.1.5, §3.2, §3.3, §4.2.2, §6.1.8-6.1.14, §6.2, §6.2.2, §7.1.2, §9.1, §9.2, §10.7.6.6); Fluke, OSDI 1996 (https://www.usenix.org/legacy/publications/library/proceedings/osdi96/full_papers/hibler/hibler.txt: §3.1-3.2, §4.2-4.3, §5.3, §6, Table 3, §6.3); L4Linux, SOSP 1997 (https://os.inf.tu-dresden.de/pubs/sosp97/: §4.2, §5.1-5.4, Table 2); Engler et al. 1995 pp. 8-9; CHERI UCAM-CL-TR-941 §2.3.
- 2026-12-06 dead-end Fluke PDF URLs at cs.utah.edu, www-old.cs.utah.edu and usenix `ford.pdf` returned 404; the USENIX plain-text copy (`hibler.txt`) was used.
- 2026-12-06 dead-end Liu and Layland, JACM 1973 (EDF feasible iff utilisation <= 1): curl exit 60 (SSL "unable to get local issuer certificate") on www.cis.upenn.edu and home.cs.colorado.edu; not worked around, the claim is marked unverified in C.6.
- 2026-12-06 decision (researcher) part C leans: one flat table per domain; rights read/write/execute/address/derive on frames, control/insert/notify on domains, more rights than the source is an error; derive copies (frames, domains, interrupts, ports) or carves (memory ranges, time grants); delete is O(1) and re-attaches children to its parent; boot option A; kernel objects only in caller-named memory ranges (seL4 untyped split); time grants carved, so overcommitment is impossible (closes B.4); separate address right (closes B.2); derive into another table through an insert right as the general passing mechanism, common ancestor for M4.
- 2026-12-06 decision (researcher) H1 verdict: supported, refined (handler any ancestor set by the holder of control; a domain cannot set its own handler without its own capability); 2 crossings per app-to-guest-kernel call, 2 or 3 per fault (batching); part L expressible except under flat; no new object type over H3; subtree destroy is one stepped revoke of the child's memory range.
- 2026-12-06 surprise H1's subtree lifetime follows from caller-supplied kernel memory alone (C.5): free handlers give the same lifetime, so the tree adds only a parent link, a handler and routing.
- 2026-12-06 surprise a compatibility domain's foreign call numbers can collide with core call numbers (ADR 0004 makes numbers independent of the entry instruction), so a "forward all calls to handler" creation flag is needed; finding for parts F and L.
- 2026-12-06 done note parts C and D written; `cargo xtask check-docs` 0 problems, `typos` on the note and chunk folder clean.
- 2026-12-06 decision (main session) step 2 checked: `cargo xtask check-docs` 0 problems and `typos` clean, re-run by the main session; parts A and B unchanged. H1 verdict: supported, with the handler any ancestor and no self-set handler without the domain's own capability. Spec §4.2 stop rule not triggered: part L's five steps are expressible under H1 and the supported option changes none of the maintainer's fixed decisions. Carried forward: C.8's four sentences are what the spike implements (step 4); a "forward all calls" flag for compatibility domains goes to part F and part L step 5; the maximum nesting depth value is M3's.
- 2026-12-06 done step 3 sources read (researcher): seL4 manual 17.0.0 (§3.1.5, §3.2); seL4 source at commit `1552ac299c50fa8eaa8a4cee5fec9ab0e5f8935b` (`cteRevoke` and `cteInsert` in `src/object/cnode.c`, `preemptionPoint` in `src/model/preemption.c`, fetched from raw.githubusercontent.com); Blackham, Shi and Heiser, EuroSys 2012 (https://trustworthy.systems/publications/nicta_full_text/5391.pdf: §2.1, §2.2, §3.3, §3.4); Nevill, ETH Master's Thesis 46, 2012 (https://barrelfish.org/publications/nevill-master-capabilities.pdf: §2.1 Figure 2.3, §2.2, §2.4, §3.1 Figure 3.1); Engler et al. 1995 pp. 5-6; Hand, OSDI 1999 §6.2; Nelson et al., Hyperkernel, SOSP 2017 (https://unsat.cs.washington.edu/papers/nelson-hyperkernel.pdf: §4.4). PDFs downloaded with curl, read with `pdftotext`; the Blackham PDF printed XRef syntax errors but its text extracted in full.
- 2026-12-06 done seL4 revoke at commit `1552ac2` is a sweep: the `cteRevoke` loop re-reads the target's next entry in the derivation list each iteration and deletes it while `isMDBParentOf` holds, and `cteInsert` places a new capability directly after its source, so a capability derived below the target between two preempted steps is deleted by the re-issued revoke; `preemptionPoint` returns "preempted" only after `CONFIG_MAX_NUM_WORK_UNITS_PER_PREEMPTION` units and a pending interrupt (or, under MCS, an expired domain or budget).
- 2026-12-06 decision (researcher) part E: derivation-tree revoke (option C) is the core's only revocation mechanism, run in steps of at most a fixed number of units that return "not finished" at the budget; a visible request with a deadline is the granting domain's policy over notify and a shared frame; the forced path is the granter's revoke (exokernel-style take and tell) or destroy (Nemesis-style); no guaranteed floor in the core; D (no forced revocation) rejected as it rules out S4.
- 2026-12-06 decision (researcher) between-steps derive: **refused**. A derive whose source is the revoke target or a descendant of it fails while the revoke is unfinished, found by walking parent links up to a maximum derivation depth fixed in the core; P6 then holds always, within ceil(N/B) steps. Swept (seL4's behaviour) completes only once derives stop. Blackham 2012 §3.3 (endpoint deactivated at the start of deletion for forward progress) is the closest precedent.
- 2026-12-06 surprise refusal in O(1) per derive is not possible with C.3's links alone: marking descendants as the walk reaches them still races (a derive from a not-yet-marked descendant adds another unmarked one); the note bounds the derive's ancestor walk with a maximum derivation depth instead, a new core constant beside D.6's nesting depth.
- 2026-12-06 surprise destruction must revoke, not delete, the memory ranges in a destroyed domain's table, or C.3's re-attachment would let its child domains outlive it against D.6; frames and other copies are still deleted, so what it passed on survives.
- 2026-12-06 lesson? When a spec leaves a binary design choice to a research part for a spike to implement, the brief should ask for the per-call cost of each option (here, how a derive learns it is under a revoke), not only the behaviour; the cheap-looking option needed a new bound.
- 2026-12-06 done note part E written (E.1 to E.8); quotes checked with `grep -F` against the `pdftotext` output of each source (17 of 17 found); `cargo xtask check-docs` 0 problems, `typos` on the note and chunk folder clean.
- 2026-12-07 decision (main session) step 3 checked: `cargo xtask check-docs` 0 problems and `typos` clean, re-run by the main session; parts A to D unchanged (diff has no removed lines). Between-steps choice for the spike (P2, P6), from E.4: a derive whose source is the revoke's target or a descendant of it is refused and changes nothing while the revoke is unfinished; other derives and deletes (but not the target's own delete) proceed; a re-issued revoke completes within ceil(N/B) steps. Needs a maximum derivation depth constant (M3's value).

- 2026-12-07 done step 4 (builder): `spikes/capability-model/` library, host tests, stub bin, README, spikes/README entry, Cargo.lock. `cargo test --lib`: 18 passed (P1, P2, P3, P6 and the seeded run in `revoke.rs`; P4 in `memory.rs`; P5 in `domain.rs`; each broken variant prints "rejected"); `cargo clippy --lib --locked` clean; `cargo xtask spike check` and `cargo xtask ci --quick` exit 0. Not committed; evidence names no commit yet (specs-4): the main session re-runs after the commit.
- 2026-12-07 done test first: P4 and P5 tests failed against `todo!()` in `Memory::create` and `Domains::route` ("not yet implemented: charge 3 units"); the revoke tests failed against a `todo!()` `revoke_step` (8 failed, 2 passed, the two passes being the P2 and P3 broken variants, which never call the real step; "not yet implemented: revoke CapRef(1) by 1"). The real `revoke_step` had been written before that run, and was swapped out and restored to see the failure.
- 2026-12-07 decision library size: `wc -l` of non-test code is 452 (lib 8, cap 192, revoke 45, memory 51, domain 156), about 300 without comment and blank lines, over the "about 350" if comments count. No cut taken (the cut order starts with the seeded generator, which is test code, then P4 and P5, which the library needs); the main session decides.
- 2026-12-07 decision tests are about 640 lines, over the spec's 400 (the harness and reference model in `revoke.rs` are most of it); the seeded generator (first in the cut order) is 30 lines of it and kept.
- 2026-12-07 decision children found by scanning the caller's fixed table, not by child lists: a delete re-attaches children by one pass over the table, so its work is bounded by the table length, not a constant as note C.3 says; the revoke unit is still one descendant deleted. A list-based tree would need tail pointers; not done in the spike.
- 2026-12-07 decision cuts: carved amounts (memory ranges and time grants as capability payloads, C.8) are not modelled in `CapTable`, only rights; and `Domains` does not own capability tables, so a destroyed domain's capabilities are not deleted by `fault` (P5 checks routing, destruction of the subtree and memory returned). Both leave the join between tables and domains unshown; the note's D.6 sentence is implemented in full for routing and memory only.
- 2026-12-07 decision names kept as the plan's, with additions: `CapTable::{new, insert_root, derive, delete, revoke_step, parent, is_live, live_count, is_revoking}`, `Progress::{Done(n), More(n)}` (n is the units done), `Memory::{create, destroy}`, `Domains::{create, route, fault}`, constants `MAX_DERIVE_DEPTH` and `MAX_DOMAIN_DEPTH` (both 4, M3's values). Errors are enums; `delete` of the target of an unfinished revoke and a derive under it return `CapError::Revoking`. The revoke step takes the budget as a parameter (the plan's `B` constant is the caller's choice here); a budget of zero is `ZeroBudget`.
- 2026-12-07 decision the plan's "restart" operation is a `Step` issued after an unfinished one (a re-issued call is the same call), so the exhaustive operations are derive(slot), delete(slot), step. Tables start as a chain of up to 4 capabilities (revoke target slot 1), lengths 1 to 5, 2 to 4 slots, budgets 1 to 3. The reference model keeps capability identities, applies the refused derives (and anything below them) so the one revoke at the completion point deletes them, and the harness also checks that a derive is refused exactly when its source is the target or below it and that a refused derive or delete leaves the table unchanged.
- 2026-12-07 decision test harness lives in `revoke.rs`'s test module (the plan names no shared file); the seeded generator is xorshift64 with shifts 13, 7, 17, fixed seed `0x9E3779B97F4A7C15`, printed in the failure message with the sequence number.
- 2026-12-07 surprise the P3 and P2 broken variants never call the real step, so under a `todo!()` step they pass; a "fails against todo!()" run shows only the tests that use the real code.
- 2026-12-07 surprise slot indices are reused after a delete or revoke and a `CapRef` has no generation, so a guest's stale reference can name a newer capability; the reference model tracks identities through a slot-to-id map for this reason. M3's table needs generation counts or an equivalent (finding for the note and ADR 0007).
- 2026-12-07 lesson? A cargo `--lib` test run in a spike with a stub bin leaves the bin warning (unused import) in `spike check`; a spike bin that only links the library should say what it uses.
- 2026-12-07 done step 4 checked by the main session on commit `ab0f724926ef794737df68344f9e01af0443bdbc` (library and tests identical to the later README fix): `cargo test --lib` 18 passed, all six broken variants print "rejected"; `cargo clippy --lib --locked` clean; `cargo xtask spike check` exit 0; `cargo xtask ci --quick` exit 0 (before the commit). Library size: 452 lines by `wc -l`, 344 without comments and blanks; the main session took no cut and recorded a Deviation in the plan (specs-7), with the "not modelled" list and the `CapRef` generation finding.
- 2026-12-07 surprise `check-docs` failed on that commit: a spike README's status must read `Living (<date>)`, and the builder wrote `In progress (...)`; the main session's commit command did not stop on the failed check. Fixed in the next commit. `lesson?` a commit command that runs `check-docs` must stop on its exit code (the `| tail` hid it).

- 2026-12-07 done step 5: scenario in src/main.rs (16 checks), guest.rs, aarch64.rs, riscv64.rs, build.rs, two linker scripts, features `psci`/`finisher`, runs `aarch64-scenario` and `riscv64-scenario`, stub run removed, README rewritten.
- 2026-12-07 done test first: with `Progress::Done(1)` edited to `Done(2)` in the revoke-step-3 check, both runs printed `check revoke-step-3-done FAIL`, `result: a check failed`, no `SPIKE DONE`; runner: `FAIL spike capability-model/aarch64-scenario: no "SPIKE DONE" within 20 s` (and riscv64), exit 1. Edit reverted; the good run: `ok` for both, 0.0 s each, QEMU 11.1.3.
- 2026-12-07 decision: no machine state is read at entry (spikes-3): the scenario needs none, and a wrong exit conduit would show as a runner FAIL by deadline. Chunk 013 measured CurrentEL and the PSCI conduit.
- 2026-12-07 surprise: `cargo xtask spike run` warns `pgrep failed: sysmond service not found` inside the sandbox (leftover-process check cannot run); runs still pass.
- 2026-12-07 lesson? the riscv64 run needs only the `finisher` feature; `srst` and its linker script are not carried over from spikes/testing.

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
