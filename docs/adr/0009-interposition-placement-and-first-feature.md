# ADR 0009: Where the interposition point sits, and its first feature

Status: Accepted (2026-12-11), in [chunk 016](../chunks/016-shim-placement/spec.md) ([#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7)). Evidence: [interposition/](../research/interposition/README.md) ("the note" below, parts A to G, one file per part). Adds to [ADR 0007](0007-exokernel-interface.md)'s interface, additively only; changes no other ADR.

Annotation (2026-12-13): the rename this ADR decides (decision 9) was applied in [chunk 017](../chunks/017-crate-workspace-layout/spec.md) (#8, #107): the term changed in the living documents and in ADRs 0003, 0004, 0006, 0007 and this one, and this ADR's file and `docs/research/interposition-seed.md` were renamed. Only the term changed in each; no decision did. Decision 9 and the consequences below keep the old word where they describe the rename. The hook module and the interposition features are placed in `kernel` by [ADR 0010](0010-crate-and-workspace-layout.md); no decision here changes.

## In plain words

Calls, faults and events cross between a domain and the core. This ADR puts the code that can watch, change or refuse them inside the core, at the point where they cross. The first thing built on it is a trace of crossings, with fault injection recorded in it. The project calls this **interposition**, not "shim".

## Context

[ADR 0004](0004-privilege-model.md) decision 5 left the placement open: inside the core, or a less privileged domain the core forwards to. [ADR 0007](0007-exokernel-interface.md) fixed what crosses and left seven interposition items to #7 and M5 (J.5). M3 writes the entry code on three architectures, so a hook there costs least now and most later.

## Decision

1. **Placement: inside the core, at the trap boundary** ([B.6](../research/interposition/b-placement.md#b6-which-the-evidence-supports)). It is the only placement that sees every crossing, as records whose header and kinds are identical on all three architectures (the register-block copies and fault syndromes are per architecture, keyed by the run header's architecture field), and it needs no optional hardware. A domain with interposition off pays one settings test per crossing and, if the settings hold trap controls, a register write per switch.
   - **Forwarding to a less privileged domain** stays a later option. It sees fewer inputs (no interrupt, timer or slice events in version 0, [L.4](../research/exokernel-interface/l-end-to-end.md)) and costs a watched call at least two crossings. This is a recorded limit of that variant, with no default; the chunk that adds forwarding decides it. It is the mechanism a compatibility domain would use, so the two share it and differ in purpose ([F.4](../research/interposition/f-name.md#f4-forwarding-and-compatibility-share-a-mechanism)).
   - **Below the core** is out: it needs virtualization features ADR 0004 made optional, cannot be tested on x86_64 here, costs every domain, and does not see domain calls directly (x86_64 from the VM-exit lists of `intel-sdm` Vol. 3C §28.1.2 and §28.1.3; aarch64 with HCR_EL2.TGE 0, whether a core can run with it set unverified; on riscv64 it can, at a trap to HS-mode per call; [B.2](../research/interposition/b-placement.md#b2-what-each-sees)).
2. **First feature: a trace of crossings, with fault injection recorded in it** ([D.1](../research/interposition/d-first-feature.md#d1-the-candidates-against-the-criteria)). The trace is built first; injection adds a seeded schedule and one record kind. Record and replay is the target the trace is built toward. The capability firewall adds nothing to the core's bind-time checks; audit, message tap, checkpoint and the rest come later, each reading or extending the trace. What the feature does not do is in [D.2](../research/interposition/d-first-feature.md#d2-what-the-first-feature-does-not-do).
3. **The three deferrals** ([E.5](../research/interposition/e-completeness.md#e5-the-three-items-in-one-table)). The trace claims crossing-completeness, in per-context order, and states per run which inputs were withdrawn.

   | Item | Decision | Owner of the rest | Default | The trace cannot claim |
   |---|---|---|---|---|
   | Random numbers | Not withdrawable on x86_64 and aarch64; the trace never claims what a guest drew | M5's record-and-replay chunk | Version 0: no random-number operation, no hiding; on riscv64 under OpenSBI a `seed` access is a fault event | On x86_64 and aarch64, whether and what a guest drew between crossings |
   | Settings changed while running | Written at any time by a holder of **control**; a settings generation; each core applies a write at the domain's next crossing there | M3 reserves the generation; M5 gives the write its form | Creation defaults until written: counter readable, recording and injection off | The instruction at which a write took effect on a running core |
   | Several cores | Core index and per-context sequence number on each record; no cross-core order; a schedule counts per context | M5's record-and-replay chunk | Per-context order; multicore domains traced | Cross-core order of crossings and memory accesses, exclusive and LR/SC outcomes |

4. **The controls** ([D.3](../research/interposition/d-first-feature.md#d3-the-controls-spec-44-checked)). A holder of **control** writes a domain's interposition settings; the operation refuses **self**. Faults come from a seeded schedule held in the settings, counted per context; a call fails only with an error [F.4](../research/exokernel-interface/f2-operations.md) documents for it, decided before it acts, and an event is dropped only into the overflow path. Injected faults are recorded beside the crossing they changed.
5. **The trace sink** ([D.4](../research/interposition/d-first-feature.md#d4-the-trace-sink-where-a-record-lives-who-owns-it-what-ends-it)). The controller passes a frame range in its own table with **read** and **write**; the traced domain's slot holds a copy derived from it, with no rights (the no-rights lean applies to that copy only), and the settings operation binds that slot per context, as an event queue is bound, after checking that the slot is a child of the controller's frame range and holds no right but **read** (else *rights not allowed*), so the traced domain cannot write the sink or derive from it; under the **read**-only fallback it can still read it through return from upcall or write context ([D.7](../research/interposition/d-first-feature.md#d7-what-the-sink-exposes-to-its-reader)). A sink slot holds no mapping or queue, and a slot holding either refuses the bind; a mapping and a queue may still share a slot, as ADR 0007's C.1 allows. Binding it in the controller's slot would break ADR 0007 decision 9.

   | Question | Answer |
   |---|---|
   | Where a record lives | Only in the sink frame. The core keeps the binding in the traced domain's slot, a per-context sequence number and the generation |
   | Who owns it | The holder of the frame range the controller supplied, or, after a delete that re-attaches the traced domain's copy, the ancestor it re-attaches to, which holds **read** and **write**; anyone with a readable copy reads it |
   | Delete, revoke, destroy | A delete of the traced domain's copy, a revoke that reaches it (of the range the frame came from, including by the controller's destruction) and the traced domain's destruction each unbind the sink under a per-sink serialisation after one *end* record naming the reason (*deleted*, *revoked*, *destroyed*; *replaced* for a rebind), and set the sink header's end mark with the same reason. A delete of a controller's capability above the copy re-attaches the copy to its parent (C.3): the sink stays bound and no *end* record is written, so a controller that wants an end mark revokes first. The core never blocks on a full sink: it drops the record and counts it in the sink header |

   Loss is reported in the sink (dropped count, sequence gaps, the end record), not as an event, since the core knows no queue belonging to the reader (the sink slot is visible to the traced domain anyway, through inspect). The traced domain can end its own trace by deleting its slot; the record shows it, and the design cannot prevent it.
6. **Composition** ([D.5](../research/interposition/d-first-feature.md#d5-the-composition-rule)). At a crossing: record the call as made, apply the schedule, act, record the result the guest sees. Observers see the guest's call and result whatever changed them between. A domain's settings apply to its own crossings only: a forwarding domain's own interposition sees that domain's crossings, not its child's. Settings writes are recorded in the writer's trace as a call and in the traced domain's trace as a *settings applied* record where they take effect.
7. **Rights** ([D.8](../research/interposition/d-first-feature.md#d8-the-rights-observing-and-changing)). **No new right.** The domain kind has four of the at most five rights a kind may have, so there is room, but observing and changing are already separate: **control** on the domain changes the settings, and a **read** copy of the sink frame observes. A fifth right, to record without injecting, is left to M5, before the first release with a compatibility promise.
8. **Trace format** ([D.6](../research/interposition/d-first-feature.md#d6-the-record-format-and-its-versioning)). Versioned on its own and self-describing: records carry their length, fields are added only at a kind's end, a change that moves a field is a major version. Bit positions are M5's.
9. **Name.** **Interposition**, with **interposition point**, **interposition settings** (ADR 0007's term) and **interposition features**. "Shim" is retired ([F.5](../research/interposition/f-name.md#f5-proposed-for-adr-0009)). No document is renamed here; a follow-up chore does that, before #8 names crates.

### Additions to ADR 0007's interface

Each is additive under F.8's probe: no existing operation, event, field or number changes ([D.10](../research/interposition/d-first-feature.md#d10-the-interface-items-each-checked-against-f8s-probe)). ADR 0007 gets one annotation line pointing here.

| Item | Extends | Adds | Stays unchanged |
|---|---|---|---|
| Settings operation | "Operations"; decision 12; J.5 question 2 | One operation, a number found by probe; needs **control**, refuses **self**; to bind a sink, the caller's own frame range with **read** and **write**, a slot derived from it and an offset into that slot's own range, so one frame range can be carved into one sink per context; errors and their causes as in D.10's row (the offset is aligned to at least 8, a rule set by riscv64 alone, where a misaligned access may trap and may not be single-copy atomic for the reader); a bind writes the format version and zeroes the indices, dropped count and end mark before the run header, and where a same-slot replace's new header overlaps the old it overwrites it (D.6); the bind may need its own operation form or settings words read from a frame, M5 decides; a new slot for a context that already has a sink replaces it, with an *end* record giving *replaced* ([D.10](../research/interposition/d-first-feature.md#d10-the-interface-items-each-checked-against-f8s-probe)); a binding is an add under the domain's table serialisation, so decision 7's list of adds and the calls failing with *being destroyed* each gain it | Every existing operation's number, arguments, results and errors; the rights table |
| Settings generation | J.5 question 2 | A counter in the settings field in the domain object | The counter setting's meaning and default; no guest-visible layout |
| Recording and the sink binding | C.1, C.3, G.3 | Recording on or off per context; a sink binding in a frame slot's record, only for a copy derived from a frame range the binder holds with **read** and **write**, holding no right but **read** (else *rights not allowed*); every core write to the sink frame (records, dropped count, the bind's header and run header, *end* records and end marks) under the per-sink serialisation after checking the binding, as decision 9 for queue writes; a slot holding a mapping or a queue refuses the bind with *already bound*, set event queue refuses a sink slot with *already bound* and map with *already mapped*; a mapping and a queue may still share a slot (C.1) | Set event queue, map and the slot checks, unchanged for every slot that holds no sink; decision 9; the delete, revoke and destroy units' existing work for slots with no sink; a sink slot adds one *end* record write under the per-sink serialisation; *already bound* and *already mapped* each gain a case only for a sink slot, which no existing call can make |
| Injection schedule | J.5 question 7 | A seeded per-context schedule; its format is M5's | Every error code and meaning; G.6's overflow state |
| Trace format | new | Sink header and record kinds | The event record, queue frame and batch entry layouts |

Not added: a right, an event kind, a random-number call or page, a hiding setting, a total-order number, a settings-read operation.

## Evidence

- Placement and costs: [B.2 to B.6](../research/interposition/b-placement.md), from the manuals by section, NOVA, Fluke and rr. All costs are other systems' figures; none was measured here.
- Inputs that bypass the point, per architecture: [A.2, A.3](../research/interposition/a-what-crosses.md), checked against OpenSBI at a pinned commit.
- Candidates and the QEMU baseline (record and replay, tracing, GDB stub): [C.2, C.4](../research/interposition/c-candidates.md). In-core interposition runs on hardware and under any accelerator, per domain, in the interface's own records (C.4 items 1 to 3); QEMU sees the core itself and stays the harness for the core's own bugs.
- Random numbers, settings, cores: [E.2 to E.4](../research/interposition/e-completeness.md).

## Alternatives rejected

- **Leaving the hook to M5:** a hook added later touches the entry path of each architecture.
- **Record and replay first:** it is S2's purpose but fails on random numbers, several cores and DMA ([D.1](../research/interposition/d-first-feature.md#d1-the-candidates-against-the-criteria), criterion 4).
- **Capability firewall first:** the core's bind-time checks and revoke already do this work.
- **A new right now:** not needed while injection is no stronger than **control**.
- **A loss event for the sink:** the core knows no queue belonging to the reader.

## Effect on ADR 0003

- **S1** (kernel lab): helped. A parent can fail a guest's calls on purpose and has the trace to explain it.
- **S2** (record and replay): helped. The trace is the record half; replay needs the inputs it cannot hold (E), which are named, owned and left open.
- **S3** (fast server): neutral. A domain with interposition off pays the bound in decision 1.
- **S4** (untrusted tenants): neutral, with care. Only a holder of **control** turns it on, and a sink holds the traced domain's data ([D.7](../research/interposition/d-first-feature.md#d7-what-the-sink-exposes-to-its-reader)); a reader filter for auditing is a later additive setting.
- **Role 2** (the experiment platform): nothing is closed off. Forwarding, replay, audit and a fifth right all stay additive.

## Constraints on M3 and M5

**M3 reserves** ([G.2](../research/interposition/g-m5-inherits.md#g2-what-m3-reserves)), with empty hooks and no guest-visible change:

- one hook module with five call sites in the trap and call path: the call as made, the call result, an event as written (and the drop to the overflow path), the return to the domain (where the generation is compared and the trap controls reloaded), and the asynchronous entry;
- a settings field in the domain object, holding the counter setting, the generation, the recording and injection bits and the schedule;
- per-context state beside the event-queue binding, and room in a frame slot's record for the sink binding, which excludes a mapping and a queue there.

M3 also decides whether derive may produce an empty rights set (F.4 is silent); if not, the sink copy is **read**-only. Its parent links must let the bind read a slot's parent, and its fixed bound on delete includes a sink slot's *end* record write ([G.4](../research/interposition/g-m5-inherits.md#g4-what-m3-must-answer-for-m5)). The five hook places go into the entry-path check #95 carries into M3's first chunk.

**M5** builds, in order, the settings write, the trace and fault injection ([G.3](../research/interposition/g-m5-inherits.md#g3-the-m5-chunks-the-decisions-imply)). The sink's reader protocol is a shared layout on guest-writable memory: write it as numbered steps per side and treat the reader's values as untrusted. M5 states the sink header's and each record kind's byte offsets and bit positions (D.6).

## What stays open

Random-number hiding or a call; a total order across cores; replay; injection beyond drops and schedule perturbation (delay or reorder at hook 3); which calls and events an injector may fail, within decision 4's bounds; the injection schedule's format; the settings write's form; capability audit, provenance and reader filters, and a wake-up for the sink reader (the rows of [G.3](../research/interposition/g-m5-inherits.md#g3-the-m5-chunks-the-decisions-imply)'s "After the first feature" table and [D.11](../research/interposition/d-first-feature.md#d11-what-it-leaves-m5-free-to-add)); a fifth right; the forwarding variant's missing events; hardware trace assists; the hook's measured cost, which needs a core to measure; and whether an HS-mode or EL2 placement below the core ever matters (unverified in B).

ADR 0007's other deferrals to #7 and M5 ([J.3, J.5](../research/exokernel-interface/j-devices.md#j5-the-nine-interposition-questions)) stay with M5, which decides each; their version-0 defaults are ADR 0007's: the counter readable (J.3), timestamps the raw counter with no coarsening ("Event record and batch"), no time or random-number call and no performance-counter operation, RDPMC left withdrawn by CR4.PCE (decision 12; J.5 questions 4 and 5).

## Consequences

- ADR 0007 gains one annotation line and no other change. The roadmap's M5 goal is unchanged.
- The rename from "shim" touches 44 lines outside the note, chunk folders and the transcript at commit `50d987c`, six of them in accepted ADRs, plus the note's own uses ([F.5](../research/interposition/f-name.md#f5-proposed-for-adr-0009)); it is a separate chore, after which only this ADR's file name keeps the old word.
- If M3 or M5 finds that a decision here cannot hold, a new ADR supersedes this one.
