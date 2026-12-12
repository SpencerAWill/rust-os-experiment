# 016: Where the shim sits, and which feature comes first

- **Status:** Accepted (2026-12-11). Amended (2026-12-11): §2, §4.2, §4.4, §4.5, §5 (R11 to R14), §7, §8, §9 (approved by the maintainer). Wording corrected at review (2026-12-11): §2, R11, §4.4 (a pointer to ADR 0009), §8 and §10, to match the note; for the maintainer to confirm at the merge go-ahead
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (judged against [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md); constrained by [ADR 0004](../../adr/0004-privilege-model.md) and [ADR 0007](../../adr/0007-exokernel-interface.md)) · **Decides:** ADR 0009 (where the shim sits and its first feature)
- **Issue:** #7
- **Estimated size:** about 700 changed lines of documents (note about 450, ADR about 120, edits to existing documents about 100); actual about 1200, the note and ADR ran longer; no code

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: where does the shim sit, and which feature comes first? The note studies the shim as the place where calls, faults and events crossing between a domain and the core can be observed, changed or refused, and decides its placement and its first feature. Now, because [ADR 0007](../../adr/0007-exokernel-interface.md) fixed what crosses and left seven interposition items to #7 and M5, and M5 cannot be planned without them. At the end there is a research note with every claim cited, and an accepted ADR 0009; no code.

## 2. Goals and non-goals

**Goals**

- Decide the shim's **placement** among the options [ADR 0004](../../adr/0004-privilege-model.md) decision 5 left: inside the core at the trap boundary, or a less privileged domain the core forwards to. The recommended hypothesis, accepted by the maintainer (2026-12-11), is the first. A layer below the core is assessed and recorded as out, as ADR 0004 implies. *(main session's call)* If the evidence favours another placement, or contradicts ADR 0004, the researcher stops and asks; it does not write that into ADR 0009.
- Decide the **first feature**. Recommended hypothesis, to be tested by the note: fault injection built on a trace of crossings.
- Settle the three deferrals that decide whether a trace is complete: **random numbers** (ADR 0007 J.5 question 1), **when interposition settings may change** (question 2) and **recording a guest with several cores** (question 6). Give each a decision, or a named owner and a stated default.
- Decide the **additive interface items** the first feature needs, within §4.5's limit: the layout of the interposition settings in a domain, the trace sink and the random-number answer. Approved by the maintainer (2026-12-11): additive only, ADR 0007 gets a one-line annotation pointing to ADR 0009 and is otherwise unchanged.
- State what **M3 reserves** so M5 needs no change to the entry code: an empty hook module with its call sites (five, named by the note) where calls, faults and events cross, and room for the interposition settings in a domain (amendment, 2026-12-11).
- Decide the **rights**: whether observing a trace and changing a domain's interposition settings are separate rights, so that a domain may read a trace without being able to inject (S4), and whether that is additive (amendment).
- Decide the **composition rule**: the order in which features on one domain, and a shim domain's own shim, see a crossing; and that a change to a domain's settings is itself recorded (amendment).
- Decide the **name**: whether "shim" stays. Recommended hypothesis: "interposition".
- State what M5 inherits: what the shim sees per crossing, what it cannot see, what is per domain, and what compiles out.

**Non-goals**

- The crate layout (where the shim's crate lives, how features are wired): [#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8)'s. The ADR says what compiles out, not where.
- No code and no spike. M5 builds; this chunk's evidence is documents and the manuals in `reference/text/`.
- The other deferrals (counter readability by default and coarsened timestamps, time and random-number calls, performance counters, which calls and events an injector may fail) stay with M5, each with a default stated in the ADR, unless the note finds one changes the first feature.
- No renaming of existing documents. If the name changes, ADR 0009 records it and a separate chore applies it, because accepted ADRs are touched.
- Designing any feature other than the first: replay, the capability firewall, confidential computing, disaggregation, mirroring, ISA translation and governors are assessed only as alternatives for the first feature, not designed.
- No change to ADRs 0003, 0004 or 0007. If the note finds one wrong, it stops and asks.

## 4. Reference-level design

### 4.1 Inherited constraints

Placement is constrained by ADR 0004 (core in kernel mode, guests in user mode, virtualization features optional) and the interface by ADR 0007: one call record and one event record (F.2, G.3, G.8), settings held in the domain and written with **control** (J.5 question 2), and the forward-all flag (F.8). The shim must work on x86_64, aarch64 and riscv64 against ADR 0003's minimum CPUs.

### 4.2 The note: `docs/research/interposition/` (README index, one file per part)

| Part | Question | Evidence that would settle it |
|---|---|---|
| A. What crosses | What does the shim see at the trap boundary, per architecture, and what can it not see? | ADR 0007 F.2, G.3, G.8, L.4; goals-and-hardware §4 *Interposition* table; the manuals in `reference/text/` for each trap or withdrawal control claimed |
| B. Placement | Inside the core, forwarded to a less privileged domain, or below the core: cost, trust, what each sees, what each makes testable | [privilege-model §7.3](../../research/privilege-model/7-fit-against-the-goals.md#73-decision-criteria-applied) and ADR 0004 decision 5; ADR 0007 F.8 and L.4 (crossings per forwarded call); NOVA's cost of forwarding; Fluke's recursive virtual machines; the core's trusted-computing-base size |
| C. Candidate features | For each of fault injection (including resource-exhaustion and revocation injection), trace, record and replay, the capability firewall, capability audit and provenance, domain checkpoint and fork, schedule and time perturbation, message tap and mutation, per-domain call filtering, quotas, differential execution, fuzzing the core's interface and coarse information-flow tracking (the last five assessed in one line each), and QEMU's own record and replay, tracing and GDB stub as an outside-the-core baseline, with hardware trace assists (Intel PT, Arm CoreSight, RISC-V trace) assessed as later candidates: what it needs from the interface, what it costs a domain that does not use it, how it is tested, which of S1 to S4 it helps | [shim-layer](../../research/shim-layer.md) table, re-checked; rr and SMP-ReVirt (checked in M1.7); Linux fault injection and Theseus (§7.2) as prior art for injection; ADR 0007 F.4 and G.2 |
| D. The first feature | Which one, and why before the others, including what it leaves M5 free to add; the composition rule, the rights split, that settings writes are recorded, the trace format's versioning, what the sink exposes to a reader, and what an observed run cannot claim about timing | Parts A to C, judged by §4.3 |
| E. Completeness of the trace | Random numbers, settings that change at run time, several cores: for each, a decision or a default and an owner | goals-and-hardware §4 *Interposition* questions 1, 2, 6; ADR 0007 J.3, J.5; the manuals for CPUID faulting, RNDR and `seed` |
| F. Name | Whether "shim" stays | the literature's names for it; this project's own use; the collision with the compatibility adapters of the roadmap's "Later" row |
| G. What M5 inherits | The M5 chunk list this implies, what each needs, and what M3 reserves (the hook and the settings field) | Parts A to F |

Claims follow [reference/README](../../../reference/README.md#citing-a-specification) and lessons docs-6 and docs-7: a feature claim from an ungated manual section is labelled an architectural argument, and quotes are checked verbatim in `reference/text/` or, for a downloaded paper, by script. Every "measured here" claim points to a `log.md` entry with the command, its output and the commit ([docs-3](../../lessons/docs.md), [specs-4](../../lessons/specs.md)); web searches are logged with terms and results.

### 4.3 Decision criteria

The ADR chooses by these, in order: (1) fits ADR 0003's goals and S1 to S4, losing none; (2) a domain that does not enable the feature pays no more than a register write per switch and one test of its settings per crossing, and a feature not built compiles to nothing *(main session's call: the per-crossing test is accepted, since a hook at the trap boundary costs at least a branch; part B measures it by cited figures, not here)*; (3) testable under QEMU or on the host with ADR 0006's tools; (4) does not depend on an unsolved item (random numbers, multicore) for its first useful result; (5) keeps later features additive.

### 4.4 The first feature's controls and the trace sink

*(main session's calls, to be confirmed or corrected by the note; the interface rule is §4.5)*

- **Who turns injection on:** a holder of **control** over the domain, through its interposition settings (ADR 0007 J.5 question 2); the domain itself cannot.
- **How faults are chosen:** by a seeded schedule held in the settings, so a rerun repeats; the schedule's format is M5's. Which calls and events may be failed is M5's, within the documented errors of ADR 0007 F.4 and the overflow path of G.6.
- **Injected faults are recorded** in the trace, as entries beside the crossings they changed.
- **The trace sink** is a frame the controlling domain supplies and holds a capability to; the core writes records into it. ADR 0009 MUST state, as interfaces-2 requires, where a record lives, who owns it, and what each of the sink's deletion, revocation and the traced domain's destruction does to it. Hypothesis: when the sink is revoked or full, the core stops recording, counts the dropped records and reports the loss as an event, and never blocks the traced domain.
- **Superseded by ADR 0009 (review, 2026-12-11):** the note corrected three bullets above and below: the sink is bound through a rightless (or, if M3 forbids an empty derive, read-only) copy in the traced domain's table, derived from a frame range the controller holds with read and write; loss is reported in the sink, not as an event; and the rights bullet is settled by ADR 0009 decision 7 (no new right). Where this section differs, the ADR governs.
- **Random numbers:** the note decides among hiding the instructions where a manual allows it (x86_64 CPUID faulting, aarch64 ID registers), a core-supplied source as an additive call or page, and declaring a domain not replayable without them. Replay is not this chunk's feature, so the decision is how far the trace can claim completeness.

- **Composition:** *(hypothesis)* a crossing is recorded as the guest made it, then changed or refused by injection, and the injection is recorded beside it; a shim domain's own shim sees the shim domain's crossings, not its child's. Settings writes are crossings and are recorded.
- **Rights:** *(hypothesis)* reading the sink and writing the settings are separate rights on the domain capability, if ADR 0007's rights bits have room (the note checks); otherwise the sink's capability carries the read right and the domain's **control** the write.
- **Trace format:** versioned and self-describing, fields added only at the end, since host tools will read it.
- **What the sink exposes:** call arguments and the guest memory the core copies (ADR 0007 F.7) reach the sink, so a reader of the sink sees that domain's data; the note says what that means for S4.

### 4.5 The interface limit

ADR 0009 MAY add settings fields, a setting, an operation or a page, only if each is additive under ADR 0007 F.8's probe: no existing operation, event, field or number changes. ADR 0007 gets one annotation line pointing to ADR 0009. Anything that is not additive stops the chunk and asks.

### 4.6 ADR 0009

Contains: decision (placement, first feature, the three deferrals, the interface additions of §4.5, the name), the evidence it rests on with links into the note, alternatives rejected with reasons, the effect on S1 to S4 and role 2 (ADR 0003's rule), the constraints it puts on M3 and M5, and what stays open. Status `Accepted` in the same pull request; listed in `docs/adr/README.md`.

## 5. Requirements

- **016-R1** The note MUST cover parts A to G of §4.2, and each factual claim MUST cite a source or a logged command, or be marked unverified or reasoning.
- **016-R2** Part A MUST list, for each of x86_64, aarch64 and riscv64, what enters a domain without a crossing, citing that architecture's manual, and MUST say which of those the settings of ADR 0007 J.3 withdraw.
- **016-R3** Part B MUST compare the three placements on cost per crossing, what each sees, and trust, and MUST state which the evidence supports and why.
- **016-R4** Part D MUST compare at least fault injection, trace, record and replay and the capability firewall by §4.3's criteria, and MUST state what the chosen feature does not do.
- **016-R5** Part E MUST give, for random numbers, run-time changes of settings and several cores, a decision or a named owner and default, and MUST say what each leaves the trace unable to claim.
- **016-R6** ADR 0009 MUST contain §4.6's content, be `Accepted` in the same pull request and be listed in `docs/adr/README.md`; it MUST assess S1 to S4 and role 2.
- **016-R7** `open-questions.md` row 5 and the assignment rows naming #7 MUST say what was settled; `shim-layer.md` MUST be corrected where the note finds it wrong and point to the note; `docs/research/README.md` MUST list the note. The roadmap MUST change only if M5's goal changes.
- **016-R8** If the name changes, ADR 0009 MUST say so and no other document is renamed in this chunk; a follow-up chore issue MUST be opened at close-out.
- **016-R9** Every interface item ADR 0009 adds MUST be additive under F.8's probe, be listed in one table with the ADR 0007 section it extends, and, for the trace sink, answer the three questions of §4.4. ADR 0007 MUST change only by one annotation line.
- **016-R11** Part G and ADR 0009 MUST state what M3 reserves: the hook module and its call sites in the trap and call path, and the settings field's place in the domain, each additive.
- **016-R12** ADR 0009 MUST state the composition rule of §4.4, and that settings writes are recorded.
- **016-R13** ADR 0009 MUST decide whether observing and changing are separate rights, with the check of ADR 0007's rights bits.
- **016-R14** Part C MUST compare the chosen feature with QEMU's record and replay, tracing and GDB stub, and say what in-core interposition does that the emulator does not.
- **016-R10** No file under `xtask/` or any source code changes, and no code is copied from other projects or the transcript (ADR 0001).

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, because no code.
- **Privilege and trust boundaries:** the central question of part B: what the shim is trusted with, and what a forwarded shim domain would have to be trusted with.
- **Architecture portability:** parts A and E are per architecture; the decision must hold on all three.
- **Concurrency and memory ordering:** part E, several cores; the ordering of events recorded on different cores.
- **Interfaces and ABI:** additive items only (§4.5, R9); `review-conditional` checks them for interfaces and ABI.
- **Goals and scenarios (ADR 0003):** assessed in ADR 0009 for S1 to S4 and role 2; the first feature is expected to help S1 and S2 and be neutral for S3 and S4.
- **Hardware and specification assumptions:** every trap or withdrawal mechanism is cited per architecture and checked against ADR 0003's minimum CPU.
- **Testing level:** documents only; the ADR says how each decided feature will be tested in M5.
- **Performance:** no measurement; costs come from cited sources and are labelled.
- **Documentation:** the note, ADR 0009, the index and open-question edits above.
- **Policy changes:** none.

## 7. Alternatives considered

- **The forwarding variant's missing events** (ADR 0007 L.4: interrupts, timer and slice events do not reach a forwarded shim domain in version 0). *(main session's call)* ADR 0009 records this as a limit of the forwarding variant and gives it no default; the chunk that adds a forwarding shim decides it.
- **First feature record and replay.** The goal that motivated the shim (S2), but blocked on random numbers (untrappable at user level on x86_64 and aarch64), device writes and several cores. Retained as the target the trace is built toward.
- **First feature the capability firewall.** The core's checks at bind time already do this work (ADR 0007 J.5 question 8); little is left for a separate feature.
- **Leaving the hook to M5.** The entry code is written in M3 for three architectures; adding a hook later touches each. Rejected (amendment, 2026-12-11).
- **Placement below the core.** Needs virtualization features, optional by ADR 0004, and EL2 on aarch64.
- **First feature capability audit, resource-exhaustion injection or message tap.** Strong candidates from the maintainer's question (2026-12-11); the note compares them with the trace, and the ADR says which are folded into the first feature (resource-exhaustion injection is a case of fault injection) and which come later. The message tap needs M4's typed message, which does not exist yet.
- **Placement as a forwarded domain.** Costs crossings per event and sees less (ADR 0007 L.4); kept as a later option, not the first.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 016-R1 to R5 | Review (`review-sources`, `review-spec`) of the note against its sources |
| 016-R6, R7 | ADR and index diffs; `cargo xtask check-docs` |
| 016-R8 | The ADR text; the follow-up issue number in the pull request |
| 016-R9 | `git diff main...HEAD -- docs/adr/0007-exokernel-interface.md` shows one added annotation line (a blank separator may accompany it); `review-spec` and `review-conditional` (interfaces and ABI) on the additions |
| 016-R11 to R13 | `review-spec` and `review-conditional` (interfaces and ABI) on part G and the ADR |
| 016-R14 | `review-sources` on part C's comparison |
| 016-R10 | `git diff --stat main...HEAD -- xtask/` and any `*.rs` files print nothing |

## 9. Done when

- [ ] The note, parts A to G, is in `docs/research/interposition/`.
- [ ] ADR 0009 is `Accepted` and listed, and ADR 0007 has its one annotation line.
- [ ] The existing documents of R7 say what was settled.
- [ ] ADR 0009 states what M3 reserves, the composition rule and the rights decision (R11 to R13).
- [ ] `cargo xtask ci` passes; `review-sources`, `review-spec` and `review-docs` have no open blocker.

## 10. Open questions

None. The grill's answers are written into the sections above.

## 11. Prior art and sources

Starting points, to be verified: the extra candidate features of part C come from the maintainer's question and the main session's general knowledge, unsourced until the note cites prior art (rr's chaos mode, syzkaller, seccomp); the transcript (idea source only); [shim-layer](../../research/shim-layer.md); goals-and-hardware §4 *Interposition* and its sources (rr, SMP-ReVirt, XenTT); Fluke ("Microkernels Meet Recursive Virtual Machines", OSDI 1996); NOVA (Steinberg and Kauer, EuroSys 2010); Theseus (OSDI 2020); the kernel's fault-injection documentation; the manuals in `reference/text/`. Never code copied from other projects (ADR 0001).
