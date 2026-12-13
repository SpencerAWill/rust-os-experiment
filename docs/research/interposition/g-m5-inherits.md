# G. What M5 inherits, and what M3 reserves

Status: Reference: not a decision. A part of [the interposition note](README.md).

The question: given parts A to F, what does M5 start from, which chunks does it need and what does each need, and what must M3 leave in place so that M5 changes no entry code? The [roadmap](../../roadmap.md) gives M5 the goal "The first interposition features at the trap boundary, enabled per domain"; no issue exists yet in milestone M3 or M5 (measured here, log "part F GitHub state"). No source is new to this part; everything not cited is *reasoning* from the parts named. "Hook" below means a call site in the core's code that does nothing until a feature is built; "shim" is used as the rest of this note uses it, pending part F's proposal.

## G.1 What M5 inherits

| | What | Where argued |
|---|---|---|
| **Placement** | Inside the core at the trap boundary; forwarding kept as a later option, below the core out | [`b-placement.md`](b-placement.md) B.6 |
| **What the interposition point sees per crossing** | Every call as F.2's record with the core's copies (a register block, a batch list), each batch entry as a call; the call's status and value on return; every event as one G.3 record; every withdrawn read as a fault | [`a-what-crosses.md`](a-what-crosses.md) A.1 |
| **What it cannot see** | Memory accesses between crossings (shared frames, polled rings, DMA), random-number instructions on x86_64 and aarch64, counter reads unless withdrawn, cross-core order, exclusive-pair and LR/SC outcomes, control flow | A.2; [`e-completeness.md`](e-completeness.md) E.2, E.4; [`d-first-feature.md`](d-first-feature.md) D.2 |
| **What the trace claims** | Crossing-complete, in per-context order, each record tagged with core index, per-context sequence number and settings generation; input-complete only for a run that withdrew every withdrawable input, and it says which were | E.1, E.5 |
| **First feature** | A crossing trace, with fault injection recorded in it; the trace is built first | D.1 |
| **Per domain** | The interposition settings: the counter setting (version 0), the settings generation, recording on or off per context, the injection schedule; written by a holder of **control**, never through **self**; applied on each core at the domain's next crossing there | D.3, D.10; E.3 |
| **Rules** | The sink is a frame range the controller holds with **read** and **write**, bound through a copy derived from it into the traced domain's table, one per context, never blocking, ended by an *end* record; composition is record as made, inject, act, record the result; settings writes are recorded where they take effect; no new right | D.4, D.5, D.8 |
| **Interface items** | Five, each additive under F.8's probe: the settings operation, the generation, recording and the sink binding (item 3), the schedule, the trace format | D.10 |
| **Name** | Proposed: interposition | [`f-name.md`](f-name.md) F.5 |

**What compiles out.** *Reasoning:* the counter setting is part of version 0 (ADR 0007, decision 12), and its write is the settings operation (E.6 item 1), so the settings field, the generation, the operation and the reload of trap controls are in every build. Recording, the sink binding, the record writer and the injection schedule are features: when one is not built its hooks are empty and compile to nothing, and the settings operation refuses the settings bits it would use with *invalid argument*, as ADR 0007's flag words "refuse unknown bits" (Consequences), so a guest learns a feature is absent from the refusal rather than from silence. Where each feature's code lives and how it is switched on at build time is [#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8)'s.

## G.2 What M3 reserves

ADR 0007 leaves M5 to add interposition after M3 has written the entry code on three architectures; adding a hook then would touch each architecture's entry path (spec alternative "Leaving the hook to M5", rejected by the maintainer, recorded in ADR 0009). So M3 writes these places with empty hooks. The spec's §2 speaks of "an empty hook at the one place calls and events are recorded"; that place is one path in the core's own code, the trap and call path, and a crossing passes it at the five points below, so the hook is one module with five call sites (*reasoning*). Each is in the core's own code or memory, so none adds an operation, event, field or number to ADR 0007, which is what F.8's probe asks of an addition.

**The hook's place in the trap and call path.** Numbered by where a crossing passes them:

1. **Call, as made.** In the architecture-independent code, after the architecture-specific entry has read the operation number and F.1's six arguments from the saved registers and the core has made F.7's copy of any register block or batch list, and before the call's arguments are checked or anything acts on it (D.5 steps 1 and 2). Every call passes here, including those the forward-all flag sends to the handler (F.8), so an injected call is never forwarded (D.5). Batch runs the same hook for each entry (A.1, "each batch entry as a call").
2. **Call result.** After the status and value are set and before the registers are restored to the domain (D.5 step 4). A call that does not return to its caller (return from upcall on success, ADR 0007 "Operations") and a stepped call that returns *not finished* still pass it; each re-issue of a stepped call is its own crossing.
3. **Event, as written.** At the one place the core writes an event record (G.8; A.1), before it publishes the record, and at the drop to the overflow path (G.6), so an injected drop keeps G.6's state (D.3). Child call and child fault records, and faults raised by a withdrawn read, pass here like every other kind.
4. **Return to the domain.** Where the core is about to run a domain's context on a core, after a call, an event delivery, a preemption or a resume: compare the generation the context last applied with the domain's and, if they differ, reload the trap controls and write the *settings applied* record (E.3; D.5). This is the one settings test per crossing B.3 bounds, and the reload is the register write per switch.
5. **Asynchronous entry.** Where an interrupt or the slice timer enters the core while the domain runs. Version 0 records such a crossing only as the event it produces (A.1); an interrupt for another domain, or a preemption that produces no event for this one, writes no record. *Reasoning:* the hook is reserved so that M5, or the record-and-replay chunk that needs where an asynchronous crossing landed (A.1, last bullet), can record it without touching the entry code.

Hooks 1, 2, 3 and 5 are architecture-independent code; hook 4 calls an architecture-specific function to load the controls (CR4.TSD, CNTKCTL_EL1, `scounteren`, A.2), which M3 writes anyway for the counter setting's default (J.3).

**The settings field's place in the domain.**

- **Per domain, in the domain object.** The domain object is made in the memory range *M* that create domain names ([`c-capabilities.md`](../exokernel-interface/c-capabilities.md) C.5), in core memory no guest maps, so the field has no guest-visible layout (D.10 item 2). It holds the counter setting (J.3), the settings generation (E.6 item 2), the recording and injection bits, and the schedule or a reference to it (D.10 item 4). The schedule's format and size are M5's; if it does not fit a fixed field, M5 takes its space from memory the controller supplies, as the core takes all kernel memory (C.5).
- **Per context, beside the event-queue binding.** A domain has one context per core it holds time on (ADR 0007, decision 2), and E.4 claims only per-context order, so each context holds the generation it last applied (hook 4), its trace sequence number (E.4) and a reference to the slot its sink is bound through (D.4 step 2), as it already holds its event queue's binding (G.3).
- **In a frame slot's record.** A slot records at most one mapping and, for a frame range, at most one queue binding, which may coexist (decision 9; C.1); M3 gives that record room for the sink binding (D.4 step 2; D.10 item 3), which excludes both, so a sink slot holds no mapping or queue (D.4 step 2).

**Why these are additive.** *Reasoning:* the probe of F.8 is about what a guest sees: operation numbers, arguments, results, events, layouts. A hook is code with no effect until a feature is built; the settings field, the per-context state and the slot kind are core memory. The one guest-visible effect is size: a larger domain object needs more of *M*, which decides when create domain fails with *no memory* (F.4). Reserving the field in M3, while sizes may still change in M3's spec (ADR 0007, "Version 0"), fixes that size before any guest depends on it, and keeping the field in every build keeps a parent's sizing of *M* the same whichever features are built.

## G.3 The M5 chunks the decisions imply

In order, each a build chunk; none needs M4, since the first feature uses only domains, capabilities, events and the entry code that M3 builds (*reasoning*; the forwarding variant, which needs the handler path M4 shows, is not among them, B.5).

| Chunk | Builds | Needs | How it is tested |
|---|---|---|---|
| **1. Settings write** | The settings operation (D.10 item 1): **control**, never **self**, a new number found by probe (F.8); the generation and hook 4's reload; J.3's counter setting becomes writable | G.2's field and hook 4; an operation number (M3's, F.8) | Host tests of the generation rule; QEMU boots on all three architectures in which a parent withdraws a child's counter reads and the child's next read after a crossing faults (A.2's controls), and a write through **self** is refused |
| **2. Trace** | Sink binding through a copy in the traced domain's table (D.4), per context; hooks 1 to 4 write the record kinds of D.6; the sink header with format version and dropped count; *end* records from the delete, revoke and destroy units; a host reader of the format | Chunk 1; G.2's slot kind and per-context state; M3's answer on whether derive may give an empty rights set (D.4 step 1, *unverified*), else the read-only fallback; a per-sink serialisation like the per-queue one (G.3) | Host round-trip tests of the encoding, including a reader skipping an unknown kind (D.6); QEMU boots in which a test guest makes a known sequence of calls and the trace is compared with it (C.2); a full sink shows the dropped count and sequence gaps; a delete of the traced domain's copy and a revoke that reaches it leave an *end* record, while a controller's destruction that does not reach it leaves the sink bound (D.4); the cost of hooks 1 to 4 for a domain with recording off, against B.3's bound (#94) |
| **3. Fault injection** | The seeded schedule counted per context (D.3; E.4); failing a call with an error F.4 documents for it, before it acts; dropping an event into the overflow path; the *injected* record (D.5) | Chunks 1 and 2; M5's list of which calls and events may be failed, within D.3's bounds | Host tests that a schedule makes the same decisions for the same per-context sequence; QEMU boots in which a test guest checks it saw the injected error and its trace holds the *injected* and *result* records; a dropped interrupt record leaves the source masked and pending (G.6) |

**After the first feature**, each with an owner and additive under D.10's reasoning, none scheduled by these decisions (D.11; E.5):

| Item | Owner | Needs |
|---|---|---|
| Record and replay | M5's record-and-replay chunk, or the first that needs input-completeness | Hiding or a random-number call (E.2); a total order of recorded crossings or page-ownership tracking (E.4); a branch count for asynchronous events (A.1); hook 5 |
| Reader filters for S4 and capability audit | M5 | A setting bit that leaves out copied memory or keeps only capability operations (D.7; C.2); for provenance, an additive **inspect** selector (C.2) |
| Injection on events beyond drops, schedule perturbation | M5 | Delay or reorder at hook 3 (C.2) |
| Reader wake-up | M5 | Polling, or a **notify** named in the settings, or a new event kind (D.4) |
| A fifth domain right | M5, before the first release with a compatibility promise | A right to turn recording on without injection (D.8) |
| The forwarding variant's missing events | The chunk that adds a forwarding interposition point | Interrupt, timer and slice events for a forwarded handler (L.4) |
| Hardware trace assists | Later, optional | A record kind; per-domain switching of the unit (C.5) |

## G.4 What M3 must answer for M5

- **Derive with an empty rights set** (D.4 step 1): F.4 states only *rights exceed source*, so M3 decides; if it refuses, chunk 2 uses a **read**-only copy.
- **The bind's parent check** (D.4 step 2): binding a sink reads the slot's parent link, so M3's parent links (C.3) must let one slot name its parent in fixed work.
- **The delete bound's inputs:** a delete, revoke or destroy unit that reaches a sink slot writes one *end* record under the per-sink serialisation before unbinding (D.4; D.10 item 3), so that write is one of the inputs of the fixed bound on delete that ADR 0007 leaves to M3 ("Values and designs left to M3").
- **The hook's cost on this core**, which B.6 left until a core exists to measure; with ADR 0007's other accepted costs it is #94's.
- **The entry-path check on all three architectures** that #95 carries into M3's first chunk ("Give ADR 0007's open items to chunks, and carry the entry-path check into M3", log "part F GitHub state"): the five hook places of G.2 belong in that check, so that M3's first entry code is written with them.

## G.5 Part G in one sentence each

- **Inherits:** an in-core trace of crossings with fault injection recorded in it, per-context order, five additive interface items, and the name interposition (ADR 0009) (G.1).
- **Compiles out:** recording, the sink and injection; the settings field, generation, operation and trap-control reload stay in every build for the counter setting (G.1).
- **M3 reserves:** empty hooks at the call as made, the call result, the event write, the return to the domain and the asynchronous entry, and the settings field in the domain object, per-context state beside the queue binding and a slot kind for the sink, all core-internal and so additive (G.2).
- **M5 chunks:** settings write, then the trace, then fault injection; record and replay and the rest come later, each with an owner (G.3).
- **M3 answers first:** derive with no rights, a parent link the bind can read, the *end* record write in the delete bound, the hook's measured cost, and the hook places in the entry-path check (G.4).
