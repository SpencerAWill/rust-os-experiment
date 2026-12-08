# K. Fit

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

Each decision of parts B to J, taken together, is set against ADR 0003's scenarios (S1, kernel lab: two different guest kernels side by side, one crashing without affecting the other; S2, record and replay of one guest; S3, fast server: one guest driving a network card with little core involvement, on several cores; S4, untrusted tenants: hostile guests sharing a machine and one of its devices), its role-2 goals (production use, hostile guests, performance on real multicore hardware, where hardware is heading), and its trusted roles (A, boot code that ran before the core, trusted for the memory map and hardware description it hands over; B, resident code more privileged than the core, such as SMM, EL3 firmware or M-mode SBI firmware, whose running time the core cannot see; C, firmware services the core calls, such as UEFI runtime services, ACPI, PSCI and SBI; D, microcode and other processors) ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)). ADR 0003's rule: a design that **rules out** a role-2 goal or a scenario needs an ADR saying what is given up; one that **hinders** one says why. The verification costs are those of [goals-and-hardware](../goals-and-hardware/5-measuring-and-verifying.md#5-measuring-and-verifying) §5: bounded work per call, no allocation policy in the core, and per-core state, with the fewest core object types and operations. Each part's own fit section (B.7, D.4, E.7, F.9, G.8, H.6, I.8, J.6) has the detail; this part collects it and adds the cost of changing each decision later. *Reasoning* throughout, citing the section that holds the evidence.

## K.1 Against S1 to S4, role 2 and trusted roles A to D

| Decision | S1 | S2 | S3 | S4 | Role 2 | Trusted roles A to D |
|---|---|---|---|---|---|---|
| Physical frame names, with an **address** right (B.2, C.2) | helps | hinders (B.2, the *Physical names* entry's table) | helps: DMA descriptors need them without an IOMMU | hinders, as a policy the granter can reduce by withholding the right; whether timing reveals the address anyway is *unverified* (J.3) | open | A: the addresses are those of the memory map role A hands over (C.4) |
| A domain is one address space with one context per granted core (H3, B.7) | helps | neutral to helps | helps: thread switches stay in the guest | neutral | multicore kept open by per-core contexts (I.1) | none |
| Time grants, carved per core (B.4, C.6) | helps | helps: no admission test, each derive checks its source | helps: a whole core is a grant with budget equal to period | helps: grants on a core never exceed it | open | B: role-B time is charged to whichever grant runs and cannot be accounted (C.6, J.5 question 9) |
| One flat table per domain, slot and generation references (C.1, F.3) | helps | neutral | neutral | helps: a stale reference cannot reach a later capability (F.3) | open: a register-width reference allows a multi-level table later (C.1) | none |
| Delete re-attaches children; revoke over the derivation tree (C.3, E) | helps: a guest keeps what it was given when the giver crashes | helps: step results depend on the table only (E.3) | neutral | helps: forced revocation needs no cooperation, and derives below a revoke are refused (E.4) | the bound per call is open for delete (C.3) | none |
| Boot authority to an initial domain (C.4) | helps | neutral | neutral | the initial domain is in every guest's trusted base | open | A: the hand-out is built from role A's memory map and hardware description; C: UEFI runtime memory stays reserved, and no firmware call is offered to guests (J.4) |
| Kernel memory supplied by the caller (C.5) | helps: a guest's subtree is its memory | neutral | neutral | helps: no shared kernel pool to exhaust | open | none |
| Derive into another domain's table, with an insert window (C.7, F.3) | helps | neutral | neutral | helps: no domain receives inserts it has not asked for | open | none |
| Domain tree, handler any ancestor (H1, D.5, D.6) | helps: a microkernel guest isolates its servers | neutral | hinders for isolated applications only: 2 crossings per call to the guest kernel (D.2) | helps: a child cannot change its own handler without its own capability | open | none above the core; every domain trusts its ancestors (D.4) |
| One system call per architecture, number in a register, six arguments, two results (F.1, F.2) | helps | helps: one record per call at the trap boundary | neutral | neutral | a virtualization-mode guest kind can share the numbers on x86_64 and aarch64; on riscv64 how its core calls are told apart from SBI calls is open (F.2, L.5) | C: a U-mode guest's ECALL is never an SBI call (F.2) |
| No call blocks; long work in re-issued steps (F.5) | helps | helps: no state for a half-done call | neutral | helps: an interrupt waits at most one call's bound | open | none |
| Batch over a list in a frame (F.6) | neutral | helps: the list is copied once | helps: Xen's mapping amortisation (F.6) | helps: each entry validated, the list re-checked | open | none |
| Events as records in a guest ring, upcall with a mask (G) | helps | helps: every event written at one place (G.8) | helps: polling with no crossing | helps: the mask defers only the domain's own upcalls | open | none |
| Shared frames, notify and wait; no message call (H2, H.7) | helps | helps, with shared-frame data recorded as memory (H.6) | neutral to helps; hinders by the delay of a reply from a receiver that has used its budget (H.4) | helps: a notify flood leaves at most one record unread (G.3 item 3) | open | none |
| Per-core naming; *retry* and asynchronous stop not promised away (I) | neutral | neutral: cross-core order is a core-only input (I.2) | helps | neutral to helps: topology lets granters keep tenants off sibling threads (I.1) | all three multicore structures stay open (I.8) | B: on riscv64 shootdown and IPIs go through SBI (I.3, I.4) |
| Devices as register frames and interrupts; driver domains; per-domain interposition settings (J) | helps | helps | helps | neutral: random-number instructions and shared caches stay open where hardware has no control (J.6) | no IOMMU or virtualization feature required (J.6) | D: an unconfined DMA device given to a tenant gives away all memory (J.2) |

No decision rules out a scenario or a role-2 goal. The hindrances, each with its reason in the section named: S2 by physical names (B.2), S3 by the two crossings for an isolated application (D.2) and the receiver's budget delaying a reply (H.4), and S4 by physical names (reduced by the **address** right) and by inputs no core can withdraw (J.5 question 1). Role 2's "where hardware is heading" is hindered by ADR 0004's user-mode guests, not by this interface ([ADR 0004](../../adr/0004-privilege-model.md), Consequences; L.5).

## K.2 The verification costs

| Cost | Where the interface stands | Exceptions and limits |
|---|---|---|
| **Bounded work per call** | Every operation returns (F.5); revoke and destroy do at most *B* units per call (E.3, E.5); batch runs at most a fixed number of entries (F.6); routing walks at most the maximum nesting depth (D.6); a derive's ancestor walk at most the maximum derivation depth (E.4); notify and event delivery do bounded work with no queue of waiters (G.6, H.4), the notify OR at most *N* attempts on guest memory, the core's only read-modify-write there (G.3 items 2 and 3) | **Delete** and a revoke unit cost the number of children while parent links must be rewritten (C.3, open for M3); **set timer**'s ordering, and a destruction unit's removal of the domain's alarms from that structure (E.5), grow with the contexts on a core (G.4, M3's structure); a step that removes mappings waits for other cores' invalidation, on riscv64 through firmware (role B), which the core cannot bound (I.3) |
| **No allocation policy in the core** | Every kernel object is made in a memory range the caller names (C.5); the caller chooses every destination slot (F.3); page-table pages come from the one memory range the domain was created from (C.5); event queues and batch lists are the guest's frames (F.6, G.3); grants are carved, so no admission test (C.6) | How unused space in a range is tracked (C.5), address-space tags (I.5) and the alarm structure (G.4) are the core's own bookkeeping, not policy, and are M3's |
| **Per-core state** | Contexts, event queues, notify words, alarms and time grants are per core, named by a core index (I.1); nothing is global except the index space (I.1) | Capability tables, frames and page tables are per domain and shared by its cores, so each multicore structure needs I.6's ordering for the revoke mark, and unmapping needs shootdown (I.3) |
| **Fewest object types and operations** | Object types: memory range, frame range, device frame range, domain, time grant, interrupt source, port range (C.2) and interrupt control (C.4); no thread, endpoint or message object (B.7, H.5); F.4's operations, two of them with numbers frozen once M3 assigns them (F.8) | Every addition is found by probe (F.8) |

The spike (`spikes/capability-model/`) tested derive, revoke steps and routing on one core with no concurrency, and its delete is bounded by its table length ([spike README](../../../spikes/capability-model/README.md#not-modelled), "Not modelled"); none of the multicore rows is measured (part I's introduction).

## K.3 The cost of changing each decision later

Ordered from costliest to cheapest; *reasoning*, from each section's own statement where it has one.

| Decision | Cost of changing it after guests exist |
|---|---|
| Register convention and the entry instruction per architecture (F.1) | every guest's call stub and batch builder; F.2 keeps the instruction replaceable |
| Physical names (B.2) | guests store addresses in their own structures and descriptors; a move to opaque names breaks every DMA-capable guest |
| A domain is address space plus per-core contexts, threads in the guest (H3) | adding core threads later reverses H3 for every guest's scheduler (H.4) |
| Domain tree and ancestor handlers (H1) | adding a hierarchy later changes domain creation for every guest; lifting the ancestor restriction breaks none (D.5) |
| How a later riscv64 VS-mode guest kind's core calls are told apart from its SBI calls (F.2) | open: the SBI reserves no EID range for it, so no numbering fixed now guarantees it; cheaper before such guests exist (F.2) |
| Reference format, slot and generation (F.3) | every stored reference; the split between index and generation is M3's until M4 |
| Event record and queue frame layout (G.3) | every guest's event loop; leans that M3 may change before M4 |
| Refused derive during a revoke (E.4) | refused to swept turns errors into successes; the reverse breaks guests (E.4) |
| Resuming after an upcall by a call, **return from upcall** (G.5) | adding a no-crossing path later, a set event queue flag by which a guest reserves a register, breaks no guest; removing the operation would break every guest that resumes through it |
| No message call, no time donation (H2) | adding either later breaks no guest; removing one would (H.7) |
| The **address** right, the insert window, per-domain counter setting (C.2, F.3, J.3) | cheap now; adding a right later would leave earlier capabilities holding it implicitly (C.2) |
| Map rights allowed per architecture (F.4) | allowing execute-only later turns an error into a success |
| New operations, flags, event kinds, fault causes | additive: probe (F.8), flag words that refuse unknown bits (F.7), and the record's kind field (G.3) |
