# D. The first feature

Status: Reference: not a decision. A part of [the interposition note](README.md).

The question: which feature comes first and why, what it does not do, and the rules it needs (controls, the trace sink, composition, format, exposure, rights, timing). Parts A to C and E are the evidence ([`a-what-crosses.md`](a-what-crosses.md), [`b-placement.md`](b-placement.md), [`c-candidates.md`](c-candidates.md), [`e-completeness.md`](e-completeness.md)); [ADR 0007](../../adr/0007-exokernel-interface.md) and the [exokernel-interface](../exokernel-interface/README.md) note are cited by section label. No source is new to this part. Everything below that is not cited is *reasoning*; every interface item it proposes is checked against F.8's probe in D.10 by naming what stays unchanged.

## D.1 The candidates against the criteria

The criteria are those of part B's B.6, in order: (1) loses none of [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)'s goals or scenarios S1 to S4; (2) a domain that does not use the feature pays no more than a register write per switch and one settings test per crossing, and a feature not built compiles to nothing; (3) testable under QEMU or on the host with [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md)'s tools; (4) its first useful result does not wait on an unsolved item (random numbers, several cores); (5) later features stay additive. The candidates are the four R4 names, with the cases part C folded into them (C.7), and the two strongest of the rest. *Reasoning* in every cell, from the part cited.

| Candidate | (1) Goals | (2) Cost when off | (3) Testable | (4) Unsolved items | (5) Additive |
|---|---|---|---|---|---|
| **Trace of crossings** | Helps S1 and S2; S3 neutral; S4 needs care, since the sink holds the traced domain's data (D.7) (C.2) | Meets it: B.3's bound, and nothing when not built | Host tests of the record encoding; QEMU boots comparing a test guest's known call sequence with its trace (C.2) | None: crossing-completeness needs no random-number or multicore answer; per-context order suffices (E.1, E.4) | Every later feature reads it: audit filters it, fuzzing uses it as the reproducer, replay extends it (C.2, C.3) |
| **Fault injection** (with resource-exhaustion and revocation injection) | Helps S1 (a lab kernel's error paths) and S2 once faults are recorded; S3 neutral; S4 neutral, since only a holder of **control** turns it on (C.2) | Meets it (C.2) | The schedule is architecture-independent logic, so host tests; QEMU boots of a guest that checks it saw the injected error (C.2) | None, if the schedule counts per context (E.4) | Needs no other feature; without a trace, an injected fault in a rerun cannot be explained (J.5 question 7) |
| **Record and replay** | S2 is its purpose; hinders S3 if a server is recorded (SMP-ReVirt figures, C.2) | Meets it: a register write per switch (C.2) | A replay of a recorded guest under QEMU (C.2) | **Fails:** random numbers on x86_64 and aarch64 cannot be withdrawn, only hidden; cross-core order needs one core or page-ownership tracking; DMA needs a mediated path (E.2, E.4, A.2) | Needs a trace first; it is the trace plus withdrawn or recorded inputs (C.2) |
| **Capability firewall** | Adds nothing: mappings are checked at bind time and revocation is the only withdrawal (J.5 question 8; C.2) | none | Already the core's own tests (C.2) | None | Trivially, since it adds nothing |
| **Capability audit** | Helps S4 and S1 (C.2) | Meets it (C.2) | As the trace (C.2) | None | It is the trace filtered to capability operations; provenance beyond it needs an additive **inspect** selector (C.2) |
| **Message tap** | Helps S1; hinders S4 without a mediated channel (C.2) | none | Not before M4 (C.2) | Needs M4's typed message, which does not exist (C.2) | Needs a mediated channel or forwarding (H.2, H.3) |

**The choice: a trace of crossings, with fault injection recorded in it.** The trace comes first, because it alone meets all five criteria and every other candidate either reads it (audit, fuzzing, injection's explanation) or extends it (replay); injection comes with it, because it meets the same criteria, gives S1 something the trace alone does not (exercising a guest's error paths on purpose), and its faults are only explainable if they are recorded beside the crossings they changed (J.5 question 7). Built in that order, the trace is useful on its own and injection adds a schedule and one record kind to it. This confirms the spec's hypothesis ("fault injection built on a trace of crossings"), with the trace as the part built first. Record and replay is the target the trace is built toward (criterion 4 fails on all three of E's items, and no guest is required to be replayable, E introduction); the firewall adds nothing; audit is a later filter over the trace; the tap waits for M4.

## D.2 What the first feature does not do

- **It makes no input-completeness claim** unless every withdrawable input was withdrawn, and it lists per run which were (E.1, E.6). It never records what a guest drew from RDRAND, RDSEED, RNDR or RNDRRS, nor whether the draw succeeded (E.2).
- **It does not order crossings across cores.** Each record carries its core index and a per-context sequence number; nothing else is claimed between cores (E.4).
- **It sees no memory access between crossings**: shared frames, polled rings, DMA, exclusive-pair and LR/SC outcomes (A.2), nor control flow, which only hardware trace assists record (C.5).
- **It does not replay**, checkpoint, or emulate a withdrawn read, which appears as a fault (A.1); it does not see message payloads, only the **notify** (C.2, H.2).
- **It does not see the core itself** or inject hardware corruption; QEMU stays the harness for the core's own bugs (C.4).
- **It does not forge events:** revocation injection is a real revoke at a chosen moment (C.2).
- **It does not make a rerun repeat.** A seeded schedule repeats its *decisions* for the same per-context sequence of crossings; if inputs the trace cannot hold differ, the crossings differ and so do the faults chosen (E.4; D.3).
- **It does not record a context that has no sink bound** (D.4), so a domain given time on a new core is not traced there until its controller binds a sink for that context.

## D.3 The controls (spec §4.4, checked)

- **Who turns it on: confirmed, with one sharpening.** A holder of **control** over the domain, through an operation that writes its interposition settings (E.6 item 1), as ADR 0007 already says settings are written (J.5 question 2). The operation must refuse **self**, unlike map, set event queue and the other operations that accept it (ADR 0007, "Operations"), so a domain cannot turn its own recording or injection off by naming itself. A domain that holds a copy of its own domain capability with **control** can still do so; *reasoning:* that is its parent's grant, as with every other use of **control** (decision 6).
- **How faults are chosen: confirmed, with E's correction.** A seeded schedule held in the settings, whose format is M5's; a schedule that counts crossings (fail the *n*th call, as Linux's `fail-nth` "makes N-th call in the task fail", C.2) counts **per context**, since only per-context order repeats across runs (E.4). The generator the seed drives is the core's own code and draws no hardware random number (*reasoning*: otherwise the schedule would depend on the input E.2 cannot record).
- **Which calls and events may be failed: M5's, within these bounds.** A call may be failed only with an error F.4 documents for it, decided before the call runs, so the call does nothing, as the real error would (*reasoning*, from F.7's "checks its arguments before it acts" order, cited in G.7). *retry*, reserved for every capability operation ([`i-cores.md`](../exokernel-interface/i-cores.md) I.2 item 1), is an obvious first error to inject. Interface version, probe operation and yield return no error (ADR 0007, "Operations"), so they are never failed. An event may be dropped only into the overflow path with the state G.6 keeps, so a dropped interrupt record leaves the source masked and reported pending, as a real drop does (ADR 0007, decision 9; G.6). Delaying an event is a later case (C.2, schedule perturbation).
- **Injected faults are recorded: confirmed.** Each injection writes an *injected* record beside the record of the crossing it changed (D.5).
- **Random numbers:** E.2's proposal stands; the first feature needs none of its options (criterion 4).

## D.4 The trace sink: where a record lives, who owns it, what ends it

The spec's hypothesis was a frame the controlling domain supplies and holds a capability to. *Reasoning:* that is right about the supply and the ownership, but if the binding were recorded in the controller's slot it would break ADR 0007's rule that "Every record about a domain (a mapping, a queue binding, an interrupt binding) is kept in that domain's own table" (decision 9; C.1), and destroying the traced domain would then have to find and clear a record in another domain's table, which is the case C.1 rejected because it needs a generation that outlives the freed domain object. So the sink is bound the way an event queue is (G.3, set event queue), through a copy in the traced domain's table:

1. **Supply.** The controller derives, from a frame range in its **own** table that holds **read** and **write**, a copy into the traced domain's table (derive with **control** or **insert**, F.4), so the traced domain's slot is a child of the controller's capability in the derivation tree (C.3). *Rule* (*reasoning*): the core writes records only into memory the controller itself holds **write** on, checked at bind time (step 2), so a controller cannot have the core write into a frame it could not write itself. *Lean,* for the traced domain's copy only (the controller's own capability keeps **read** and **write**): with no rights, so the traced domain can neither map it (every map right combination includes read, and write or execute without read is refused, ADR 0007 "Operations") nor have the core write into it on its behalf (read context needs **write** on the frame it writes to; batch and set event queue need **read** and **write**), nor derive it further. Whether a derive may produce an empty rights set is not stated in F.4, whose only rights error is *rights exceed source*, so it is M3's to allow (*unverified*: no text says either way). If M3 does not allow it, a **read**-only copy is the fallback: the domain can then read its own trace but still cannot write it.
2. **Bind.** The settings operation, with the domain's **control** capability, names a core index, the controller's own frame range of step 1 (in the caller's table, with **read** and **write**, not a device frame range), the traced domain's slot and an offset, as set event queue names its frame and offset. It checks that the slot holds a copy derived from that frame range (its parent in the derivation tree, C.3), so the copy's empty rights do not matter to the check: the rights checked are the controller's. Its needs and errors are in D.10's row. *Reasoning:* reading a slot's parent is the parent link whose form ADR 0007 leaves to M3 ("Values and designs left to M3", a fixed bound on delete "with parent links"), so this check depends on M3 keeping one. One sink per context, because event queues are per context and E.4 claims only per-context order, so no recorded crossing takes a lock shared across cores. The binding is recorded **in the frame capability's slot**, one per slot, as a mapping and a queue are (C.1, C.3, G.3); a slot that holds a queue or a sink refuses the other with *already bound*.
3. **Write.** At each crossing of a context with a bound sink, the hook writes records into the frame through the core's own mapping, under a per-sink serialisation like G.3 item 2's, so it never faults (G.3) and never blocks: if the sink is full, the record is dropped, a dropped count in the sink's header is incremented, and the gap in per-context sequence numbers shows where, as G.3 does for events (ADR 0007, "Event record and batch"; G.6). The traced domain is never stopped or slowed to wait for its reader.

**The three answers** (interfaces-2):

| Question | Answer |
|---|---|
| **Where a record lives** | Only in the sink frame. The core keeps no copy: its state is the binding in the traced domain's slot, the per-context sequence number and the settings generation (E.3), all in the traced domain's own table and object |
| **Who owns it** | The holder of the frame range the controller supplied: the memory is the controller's (it was derived from the controller's capability, and is charged to whatever memory range it was retyped from, C.5). Anyone holding a readable copy of that frame can read the records (D.6, D.7) |
| **Delete, revoke, destroy** | *Delete* of the traced domain's copy (by the traced domain, which may delete any slot it holds, F.4), or a *revoke* or *destroy* unit that removes it (E.3, E.5), unbinds the sink under the per-sink serialisation, so no record is written after the unit and before the memory can be retyped, as for a queue (G.3). Before unbinding, the unit writes one *end* record giving the reason (deleted, revoked, destroyed, replaced); the frame is still the controller's at that point, so the record is readable by any remaining holder. *Delete of the controller's own capability*: if it is the frame range retyped from a memory range, the delete is refused with *has children* while the traced domain's copy exists (ADR 0007, "Operations", delete), so the controller revokes it first, which unbinds the sink by the rule above; if it is itself a derived copy, the delete re-attaches the traced domain's copy to its parent (C.3), so recording goes on into memory the controller no longer holds, whose new parent holds at least **read** and **write** on it, since a derive cannot exceed its source's rights (*rights exceed source*, F.4). *Destroying the traced domain* empties its table slot by slot before its objects are freed (C.1, E.5), so every sink is unbound by the rule above; the records already written survive in the controller's frame. *Destroying the controller* revokes its memory ranges before they are deleted (E.5), which reaches the traced domain's copy if the frame came from them |

**Consequences** (*reasoning*):

- **Tamper-evident, not tamper-proof.** The traced domain can end its own trace by deleting the slot, but the end record says so, and the delete call itself is recorded at entry (D.5) before it runs. Neither it nor a holder of its copy can forge records under the lean of step 1.
- **The spec's "reports the loss as an event" is corrected.** Loss is reported in the sink (the dropped count, sequence gaps, the end record), not as an event: an event to the traced domain would tell it that it is traced and losing records, and the controller has no queue the core knows to be the reader's. How a reader learns there is something to read (polling, or a **notify** to a domain capability named in the settings, H.3, which reuses an existing mechanism) is M5's; a new event kind would also be additive (ADR 0007, Consequences: "new operations, flag bits and event kinds, which are additive").
- **The hook-reader protocol** is a shared layout on guest-writable memory, so M5 writes it as numbered steps per side, as G.3 item 4 does, and treats the reader's values as untrusted (interfaces-1; F.7).

## D.5 The composition rule

**On one domain**, at a crossing of one of its contexts (*reasoning*, the spec's hypothesis, confirmed and made precise):

1. **Record the call as made**: the operation number, the six arguments and the core's copies (F.2, F.7), at entry, before anything acts on it. An event is recorded as the core would deliver it.
2. **Apply the schedule.** If it injects, the call does not run (or the event is dropped into the overflow path), and an *injected* record naming the record of step 1 by its sequence number follows it.
3. **Act**: run the call, or forward it to the handler under the forward-all flag (F.8), or deliver the event. An injected call is not forwarded.
4. **Record the result the guest sees**: status and value (decision 8), injected or real, naming step 1's record.

One schedule per domain in the first feature, so there is no precedence between injectors. *Reasoning:* a later feature that changes crossings joins step 2 with a fixed precedence written into the ADR that adds it; seccomp's rule for several filters, "the highest precedent value" wins (C.3), is the prior art. Observers stay at steps 1 and 4, so every observer sees the guest's call and the guest's result, whatever changed it in between.

**Across domains.** A domain's settings apply to its own crossings only. A forwarded shim domain *S* handling a child *Y* created with forward-all: *Y*'s call is *Y*'s crossing, in *Y*'s trace if *Y*'s controller turned recording on; the **child call** event it becomes is a crossing of *S*, in *S*'s trace if *S*'s controller turned recording on (F.8; L.4). So a shim domain's own shim sees the shim domain's crossings, not its child's; the spec's hypothesis is confirmed. *Y*'s injection runs before forwarding (step 2 before 3), so *S* never sees a call *Y*'s schedule failed.

**Settings writes are recorded twice** (*reasoning*, from E.3):

- In the **writer's** trace, as the writer's own call (steps 1 to 4).
- In the **traced domain's** trace, as a *settings applied* record written by the hook in each context's sink at that context's first crossing under the new generation, which is where the write takes effect on that core (E.3). Writing there keeps the settings operation a fixed amount of work with no write into another core's sink, and places the change exactly in each context's order. Every record carries the generation it was made under (E.6 item 3). A write that binds a new sink to a context makes the new sink's first record a run header (D.6) and the old sink's last an *end* record (D.4).

## D.6 The record format and its versioning

*Lean*, the shape only; bit positions, word counts and kind numbers are M5's, which interfaces-4 then requires it to state:

- **A sink header** with the format version (a major and a minor number, packed as interface version is, ADR 0007 decision 8), the producer and consumer indices, the dropped count and the end mark.
- **Each record** starts with its kind, its length and the core index, then the per-context sequence number, the settings generation and a timestamp (the raw counter, as event records carry, ADR 0007 "Event record and batch"); then a payload by kind. Little-endian, as every shared layout is (decision 9).
- **Kinds:** *run header* (architecture, format version, the contexts traced, the counter frequency the timestamps are in, which the boot information gives (ADR 0007, "Event record and batch"), and which inputs of A.2 were withdrawn for the run: the counter setting, CPUID hiding where adopted and, on riscv64, whether `seed` traps; E.6 item 3); *call* (step 1); *result* (step 4); *event* (the G.3 record as delivered); *injected* (step 2); *settings applied* (D.5); *end* (D.4).
- **Versioning.** Self-describing: the length lets a reader skip a kind it does not know, and a kind's fields are only ever added at its end, so a reader of an older minor version reads the prefix it knows. A change that moves or removes a field is a major version. *Reasoning:* host tools read the format, so it needs the rule F.8 gives the interface; like interface version 0, format major version 0 carries no compatibility promise until M5's first release says so (F.8).

## D.7 What the sink exposes to its reader

- **The traced domain's data.** A call record holds the six argument words and the core's copies: a register block for **return from upcall**, a batch list (F.7; A.1). An event record holds fault addresses and syndromes (G.3). So a reader of the sink sees the traced domain's registers at those points, its memory layout and the capabilities it names.
- **Who that is.** The controller, which already holds **control** and so can stop the domain, read its context and map into it (F.4; decision 6), learns nothing it could not take. Anyone else learns only if the controller gives it a readable copy of the frame (D.4).
- **For S4.** *Reasoning:* an auditor given a tenant's trace reads the tenant's data, so a trace for auditing should carry less than a trace for debugging. A setting that leaves out the copied memory, or records only capability operations (the audit filter of C.2), is an additive setting bit, left to M5; the first feature records everything, which suits S1 and S2, where the reader is the domain's own parent.
- **For the traced domain.** Under the lean of D.4 it cannot read its trace; with the read-only fallback it can, and then learns that it is traced and, from *injected* records, its schedule.

## D.8 The rights: observing and changing

**Checked against the defining table** (interfaces-5): ADR 0007's rights are **read**, **write**, **execute**, **address**, **derive**, **control**, **insert**, **notify** and **use**; they are "encoded per kind, at most five per kind, in the 8 bits of inspect's word; the domain kind has" **control**, **insert**, **notify** and **derive** (ADR 0007, "Operations"; C.2's table). So the domain kind has room for one more right.

**Decision proposed: no new right.** Observing and changing are already separate, by two existing capabilities:

- **Changing** a domain's settings (recording, sink binding, schedule) needs its domain capability with **control** (D.3); binding a sink also needs the controller's own frame range with **read** and **write** (D.4).
- **Observing** a trace needs a readable copy of the sink frame: **read**, a frame right that exists (C.2). A controller gives an auditor a **read**-only copy, and the auditor can read the trace but not change the settings or inject, which is what S4 asks.

This is the spec's fallback branch ("the sink's capability carries the read right and the domain's **control** the write"), chosen not for lack of room but because it needs no change to any rights table. *Reasoning:* a finer split, a right to turn recording on without being able to inject or stop the domain, would be the domain kind's fifth right; it is not needed while injection is no stronger than **control**, which can already stop and destroy (C.2, fault-injection row), and it is left to M5. Adding a right is cheaper before the first release with a compatibility promise (F.8): C.2 added the **address** right early because, later, "every capability created before it existed would hold it implicitly".

## D.9 What an observed run cannot claim about timing

*Reasoning,* from B.3, C.6 of the exokernel-interface note and E.4:

- **Tracing changes the timing it records.** The hook's work at each recorded crossing is core work in the caller's slice, which C.6 charges to the caller's running grant, so a traced domain runs fewer of its own instructions per slice than an untraced one, and its preemption points move. A race that appears only at the untraced timing can vanish when traced, the effect rr's authors report from their own recorder, which "can fail to reproduce bugs that manifest outside RR" (rr §8, via C.2).
- **A timestamp is when the hook wrote the record**, not when the guest's instruction ran, and it is the raw counter, as in event records (G.3).
- **Across cores**, two timestamps compare only as far as the counters agree, which is *unverified* on x86_64 (E.4; I.2 item 4).
- **A domain may notice it is traced** by its own timing; withdrawing counter reads (A.2) does not hide event timestamps (A.4).

## D.10 The interface items, each checked against F.8's probe

The exokernel-interface note judges a later call additive by F.8's probe ("Adding either is additive under F.8's probe", J.5 question 4), and ADR 0007 counts new operations, flag bits and event kinds as additive (Consequences); spec §4.5 puts it as: no existing operation, event, field or number changes. For each item, what it adds and what stays unchanged (*reasoning*):

| Item | Extends | Adds | Stays unchanged |
|---|---|---|---|
| 1. **Settings operation** (E.6 item 1): writes a domain's interposition settings, needs the domain capability with **control**, refuses **self** (D.3); its needs and errors are the row below | ADR 0007 "Operations"; decision 12; J.5 question 2 | One operation, a new number found by probe (F.8); fixed work, so batchable (F.6) | Every existing operation's number, arguments, results and errors; the rights table; the forward-all flag |
| 2. **Settings generation** (E.6 item 2) | J.5 question 2 (settings held in the domain) | A counter in the settings field M3 reserves (part G) | The counter setting's meaning and default (J.3); no guest-visible layout, since the settings live in the core's domain object |
| 3. **Recording on or off, per context, and the sink binding** (D.4) | C.1 and C.3 (what a slot records); G.3 (binding pattern) | A sink binding in a frame slot of the traced domain's table, one per slot, bound only when the slot is a copy derived from a frame range the caller holds with **read** and **write** (D.4 steps 1 and 2), unbound by delete, revoke and destroy units with an end record | Set event queue, map and every other operation's checks for slots that hold no sink; decision 9's rule (the record stays in the traced domain's table); the delete, revoke and destroy units' existing work for slots with no sink; a sink slot adds one *end* record write under the per-sink serialisation. *Already bound* gains a case only for a slot bound by item 1, which no existing call can make |
| 4. **Injection schedule** (D.3) | J.5 question 7 | A seeded, per-context schedule in the settings; its format M5's | Every error code and its documented meaning (F.4); G.6's overflow state, which an injected drop keeps |
| 5. **Trace format** (E.6 item 3; D.6) | new, not in ADR 0007 | The sink header and record kinds, versioned on their own | The event record, queue frame and batch entry layouts ("Event record and batch") |

**The settings operation's row**, in the shape of ADR 0007's operations table ("Operations"; *lean*, its argument layout M5's):

| Operation | Needs | Errors beyond the common ones |
|---|---|---|
| set interposition settings | the domain with **control** (never **self**); the settings words; to bind a sink, a core index, a frame range in the caller's own table with **read** and **write**, a slot of the domain's table holding a copy derived from that frame range (D.4 step 1), and a byte offset | **self** refused (with which common error is M5's); *no grant on that core*; *outside source* (the sink header and a record do not fit in the frame range at that offset); *wrong kind* (a device frame range, or a slot that is not a frame range); *invalid argument* (the slot is not a copy derived from the named frame range, or a settings bit of a feature not built, G.1); *already bound* (the slot holds an event queue or another context's sink; bound again for the same context through the same slot, it replaces, as set event queue does); *being destroyed* (the domain) |

*Reasoning:* the binding is a record added to a slot of the traced domain's table, so it is made under that domain's table serialisation, with the *being destroyed* check, like every other add. So two lists gain an entry: the adds that exokernel-interface E.5 and ADR 0007 decision 7 name (derive into it, map, set event queue, bind interrupt, retype, create domain), and the calls that fail with *being destroyed* (E.5). Both lists are of what the core checks, not of guest-visible fields, and no existing call's checks or errors change, so the entries are additive. **A bind racing the destroy sweep is harmless:** the mark and the bind are ordered by that serialisation, so either the bind completes first and the sweep later deletes the slot, which unbinds the sink with an *end* record (D.4), or the mark comes first and the bind fails with *being destroyed*; a slot the sweep has already deleted is a *stale reference*. In neither order is a sink left bound in a freed table.

**Not added:** a domain right (D.8); an event kind for loss (D.4); a random-number call or page, a hiding setting and a total-order sequence number (E.6, left to M5's record-and-replay chunk); a settings-read operation, which the first feature does not need, since the writer knows what it wrote.

No item changes an existing operation, event, field or number, so none stops the chunk under spec §4.5.

## D.11 What it leaves M5 free to add

Each additive by D.10's reasoning: replay on the same format (E.6); audit and provenance (C.2); a filter for S4 readers (D.7); injection on events (C.2); reader wake-up (D.4); a fifth domain right (D.8); the forwarding variant's missing events (L.4); hardware trace assists as a record kind (C.5).

## D.12 Part D in one sentence each

- **Choice:** a crossing trace first, with fault injection recorded in it (D.1).
- **Controls:** **control**, never **self**, writes the settings; a seeded schedule counted per context fails calls only with documented errors (D.3).
- **Sink:** a frame range the controller holds with **read** and **write**, bound through a rightless copy derived from it into the traced domain's table, one per context, never blocking, ended with an end record (D.4).
- **Composition:** record as made, inject, act, record the result; settings writes are recorded where they take effect (D.5).
- **Rights:** no new right; **control** changes, a **read** copy of the sink observes (D.8).
- **Additive:** five items, none changing an existing operation, event, field or number (D.10).
