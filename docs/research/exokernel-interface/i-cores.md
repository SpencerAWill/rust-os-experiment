# I. Cores and per-core state

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

Sources new in part I, read on 2026-12-07: Nevill, "An Evaluation of Capabilities for a Multikernel" (cited in part E), re-read with `pdftotext` for §2.1, §2.2 and §3.1 (log, "Nevill thesis re-read"); and, from `reference/text/`, `intel-sdm` 325462-093, `arm-arm` DDI 0487 M.d, `riscv-isa-manual` 20261127 and `riscv-sbi` 3.0 (log, "manual passages for part I"). Barrelfish (Baumann et al. 2009) is cited only through the sections cited in B.7, G.8 and H.4, since the SOSP copy could not be fetched again (log, "Barrelfish SOSP 2009 re-read"). The spike has one core and no concurrency, so nothing here is measured. *Multicore structure* in [goals-and-hardware](../goals-and-hardware/4a-multicore-to-interrupts.md#multicore-structure) offers A (one kernel, a big lock), B (one kernel, fine-grained locks), C (a kernel per core, replicated state kept consistent by messages) and D (whole cores per guest, combinable with the others); that entry has M3 build the choice and reasons that an interface that "names cores and keeps per-core state per core" leaves A, B and C open longer than one that assumes global state. This part says what that means for each item earlier parts deferred here.

## I.1 What is named per core

*Reasoning*, collecting what parts B to H already fixed:

| Per-core thing | Named by | Where fixed |
|---|---|---|
| A processor | its **core index**, dense, assigned at boot | B.3 |
| Its features | a per-core feature record in the boot information frame | B.3, C.4 |
| CPU time on it | a **time grant**: core index, budget, period | B.4, C.6 |
| A domain's execution there | the domain's **context** on that core, one per core it holds a grant on | B.7 (H3) |
| Events to that context | its event queue, mask, notify word and alarm | G.1 to G.4, H.3 |
| An interrupt source's target | bind interrupt's core index | G.4 |
| A call aimed at a context | the core index argument of read and write context, resume, stop, set event queue, bind interrupt, set timer, notify, wait's notify target and set handler's optional handler core (the handler's context, checked at set time); each fails with *no grant on that core* if the domain has no context there | F.4, G.3, G.4, G.7, H.3, I.7 |
| The core index in an event | bits 16 to 31 of record word 0 | G.3 |

Nothing in this list is global except the core index space itself. Capability tables, frames and page tables belong to a domain, not a core, and a domain with grants on two cores uses them from both (B.7). Those are the shared objects I.3 to I.5 deal with.

**The feature record** (B.3) also carries topology (*reasoning*): which core indices are hardware threads of one physical core, and which share a cache. Ge et al. treat timing channels between hyperthreads as "inherent" and keep SMT off or within one domain (Ge et al. 2019 §3.1, cited in [goals-and-hardware](../goals-and-hardware/4b-leakage-to-authority.md#leakage-and-interference)); a granting domain can only follow that rule if it can see which indices are siblings. Adding the field later is additive, but a granter written before it would hand siblings to two tenants without knowing.

## I.2 What the interface must not assume about one core

M4 runs on one core ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)), and every guest written for it could come to rely on facts that hold only there. *Reasoning*, the lean: the interface states these now as not promised, so that A, B and C stay open:

1. **A capability operation may return *retry*.** A capability operation is one that takes a capability reference or **self** (F.4). Under C a derive from a capability owned by another core must go through that core: Nevill's design gives every capability an owning core that "is then used as the synchronization point when necessary for all operations on these capabilities" (Nevill §2.1). Under B a call may find a lock held. No call blocks (F.5), so the call returns a transient error the guest re-issues, as it already does with *not finished*. Reserving the error now costs one error code; adding it after guests treat every derive error as fatal breaks them.
2. **Stop of a context on another core has not necessarily taken effect when the call returns.** The target may be running there and has to be interrupted (I.4). Read context already returns *running* for a context that is not stopped (F.4), so a guest that stops a child on another core re-issues read context until it succeeds. On one core the stop is immediate, since the target is not running (*reasoning*).
3. **No total order of calls across cores.** Two cores' calls on the same table are ordered by the structure M3 chooses (a lock under A and B, the owner's message order under C). A recorder (S2) records per-core order and the cross-core order the core imposed, which only the core sees (*reasoning*).
4. **Event timestamps from two cores may be compared only as far as the counters agree.** G.3 makes the timestamp the raw counter. On riscv64 "the real-time clocks of all harts must be synchronized to within one tick" (`riscv-isa-manual` 20261127 Vol. I §4.3); on aarch64 the system counter "must provide a uniform view of system time" (`arm-arm` DDI 0487 M.d §D12.1.2); on x86_64 an invariant TSC "will run at a constant rate in all ACPI P-, C-. and T-states" (`intel-sdm` 325462-093 Vol. 3B §20.17.1), which says nothing about agreement between processors; whether the TSCs of two processors agree is *unverified* (the passage was read; no statement on cross-processor agreement was found in it). The feature record can say whether the core found them synchronised (*reasoning*).
5. **Core indices are not all online.** Cores are started by the core at boot; on riscv64 `sbi_hart_start` asks firmware "to start executing the target hart in supervisor-mode" (`riscv-sbi` 3.0 Chapter 9). Version 0 has no hot-plug, and the boot information lists the indices that exist (*reasoning*).

What the interface does promise across cores (*reasoning*, the lean): **every removal of a mapping, by a call or by the core's own destruction steps, is complete on every core before the frames' memory can be reused, and a call that removes one returns, or resumes the context, only after the removed frames are unreachable from every core** (I.3). D.6's fallback destruction has no caller (E.5, "Who pays"), so the first half is what covers it. The removals: an unmap; a delete of a mapped frame capability, which removes its one mapping (C.1, as E.3's unit does); a revoke step (E.3); a destroy step, called or run by the core for D.6's fallback, which removes the destroyed domain's mappings, all recorded in its own slots (C.1, E.5, D.6); and a batch holding any of these (F.6), which resumes the context instead of returning when it ends in return from upcall; **a destroy step frees page-table pages only after no core can still use them through its TLB or paging-structure caches, and runs no later unit until every stop it made has taken effect** (E.5), so item 2 does not reach destroy; **likewise the core frees an object it keeps (a table, a domain object, a per-queue lock, alarm entries) only after every core has passed a point at which it can hold a reference to it**, as for page-table pages (the mechanism is M3's, J.8); **a notify or event to a context on another core is delivered**, with a wake-up if the target waits and is not stopped (I.4, G.7).

## I.3 The shared address space and TLB invalidation

A domain's address space is shared by its contexts on every core it holds a grant on (B.7). Removing a mapping must reach other cores' TLBs, and each architecture does it differently:

- **x86_64.** Software that changes a paging entry "must account for the fact that there may be entries in the TLBs and paging-structure caches of logical processors other than the one used to modify the paging-structure entry"; this "TLB shootdown" "can be done using memory-based semaphores and/or interprocessor interrupts (IPI)" (`intel-sdm` 325462-093 Vol. 3A §5.10.5). IPIs are sent through the local APIC (Vol. 3A §13.6).
- **aarch64.** A TLB maintenance instruction with the IS qualifier "applies to all TLBs in the Inner Shareable domain" (`arm-arm` DDI 0487 M.d §D8.17.5), so no IPI is needed for the invalidation itself.
- **riscv64.** "SFENCE.VMA orders only the local hart's implicit references to the memory-management data structures", and "other harts must be notified separately" (`riscv-isa-manual` 20261127 Vol. II §4.2.1); the SBI RFENCE extension asks firmware to do it on a set of harts (`riscv-sbi` 3.0 Chapter 8).

**Lean** (*reasoning*):

- **Invalidation is the core's**, never a guest's: [privilege-model](../privilege-model/README.md) finds shootdown on unmap to be the core's work on x86_64 and aarch64, whose guests cannot issue the instructions (§2, §3), and on riscv64 the core must interrupt other harts (§4); the promise in I.2 needs the core to wait for completion.
- **Once per call, not per unit.** F.6 already invalidates a batch's unmaps once at its end; a revoke step (E.3) does the same for its *B* units. The step's time then includes one round of waiting for other cores, on riscv64 a call into firmware (role B), which the core cannot bound. The step's bound *B* bounds the core's own work, not the other cores' answer time; whether that is acceptable for verification (goals-and-hardware §1) is M3's to judge.
- **Which cores.** At least every core on which the domain holds a grant; with address-space tags (I.5) also every core that ran the domain since its tag was last flushed there. Which set the core tracks is M3's and invisible to guests.

This closes F.6's and E.3's deferral: the interface guarantee is I.2's promise; the mechanism is per architecture and M3's.

## I.4 Interrupts between cores: wake-ups, notify, stop

G.8, H.4 and H.6 deferred delivery to a context on another core. A record is written into the target context's queue, which is memory any core can write; what needs the other core is making the target run if it waits, upcalling it if it runs unmasked, and stopping it (I.2 item 2). *Reasoning:* all three are an interrupt between cores, sent by the core, never by a guest:

- **x86_64:** an IPI through the local APIC (`intel-sdm` 325462-093 Vol. 3A §13.6).
- **riscv64:** "Interprocessor interrupts manifest at the receiving harts as the supervisor software interrupts", sent by the SBI IPI extension (`riscv-sbi` 3.0 Chapter 7, §7.1), so through firmware; ADR 0005 already gives the core IPIs through SBI (C.4).
- **aarch64:** a GIC software-generated interrupt. The register that sends it, ICC_SGI1R_EL1, is listed in `arm-arm`'s register index, but its behaviour is the GIC architecture's (`arm-gic`), which is not in `reference/text/`, so the mechanism is *unverified* here.

**What the interface fixes:** nothing new. Notify and bind interrupt already take a core index (F.4, H.3, G.4). The order in which a record, the producer and consumer indices, the notify word, the overflow mark, the pending flag and the mask become visible between the core and a context on another core is G.3's ordering list, whose item 4 gives every step and its fence; the interrupt only wakes or upcalls the target. Under C, a notify to another core is a message between kernels rather than a write into shared memory, which the caller does not see (*reasoning*). The cost the interface exposes is H.4's: a waiting receiver on another core costs an interrupt between cores; a polling one costs none (Barrelfish's URPC, Baumann et al. 2009, §4.6, cited in H.4).

## I.5 Address-space tags (D.2's question)

D.2 asked whether PCID and ASID let a crossing between domains avoid a TLB flush:

- **x86_64:** "A PCID is a 12-bit identifier"; with CR4.PCIDE set the processor "may retain cached information when software switches to a different linear-address space with a different PCID" (`intel-sdm` 325462-093 Vol. 3A §5.10.1).
- **aarch64:** "The ASID size is an IMPLEMENTATION DEFINED choice of 8 bits or 16 bits" (`arm-arm` DDI 0487 M.d §D8.16.3.2), and ASIDs and VMIDs are used "to reduce TLB maintenance requirements" (§D8.16.3, heading).
- **riscv64:** "The number of ASID bits is UNSPECIFIED and may be zero", at most 16 for Sv39 and larger (`riscv-isa-manual` 20261127 Vol. II §4.1.11); "the meaning of an ASID is local to a hart" (§4.2.1).

*Reasoning:* the answer to D.2 is yes where tags exist, and riscv64 may have none, so the interface cannot depend on them. Tags are the core's, assigned per domain and per core, and never appear in a call; a hart-local ASID even lets each core assign its own. How many domains share a tag space, and when a tag is recycled with a flush, is M3's. This closes D.2's deferral with no interface effect.

## I.6 Capability tables across cores (E.7 and F.7)

E.7 asked that a revoke mark set on one core be seen by a derive on another before the derive's walk passes it; F.7 noted that a table changes during a call only on another core. Nevill shows what goes wrong without ordering: "a copy and revoke may be ordered such that the copy occurs between two steps of a revoke, leaving a capability in the system that should have been deleted by the revoke operation" (Nevill §2.1, Figure 2.3), and that "deleting the last copy of a descendant may affect the outcome of the retype check", resolved by marking it "in-delete" (§3.1). E.3 cites the same work's rule that an initiated revoke "must continue to completion" (Nevill §2.4).

How each structure meets E.4's refusal rule (*reasoning*):

| | A, big lock | B, fine-grained locks | C, kernel per core |
|---|---|---|---|
| Mark seen by a derive on another core | the lock orders the mark's write before any later derive's walk | the mark is written and the walk reads it under the same lock, or with release and acquire ordering under each architecture's memory model (`intel-sdm` Vol. 3A §11.2.2; `arm-arm` §B2.3; `riscv-isa-manual` Vol. I §3.1) | the mark lives on the owning core; a derive elsewhere asks the owner (Nevill §2.1) and gets *retry* while its revoke runs |
| Two calls on one table | serialised | one lock per table is not enough, since a derive's ancestor walk (E.4) and a revoke cross tables; a lock per derivation tree, or hand-over-hand locking along the walk; deadlock order is M3's | only the owner changes it; others send messages |
| Read once (F.7) | needed for other domains sharing a frame | needed | needed |
| What a guest sees | nothing | *retry* on contention, if M3 chooses try-locks | *retry* or a delayed result |

**What the interface fixes:** I.2's *retry*, and that a revoke step's "not finished" may be returned without progress if another core holds the tree (*reasoning*: under B and C a step may find nothing it can do; the caller re-issues as before). E.4's rule itself, refused while marked, does not change, but its bound then counts only steps that make progress (E.4). It also fixes that a domain's *being destroyed* mark is set, and every add to that domain's table is made, under the domain's own table serialisation, so no add completes after the mark and before the destruction's sweep (E.5); the lock structure that gives this is M3's (J.8). **Left to M3:** that under B or C a step either makes progress or is fair against derives, so that steps without progress cannot repeat without end; without it E.4's finish is not one the granter can count on across cores (*reasoning*). F.9's two cores acting on one table is this row; the spike is single-threaded and shows none of it (E.7). *Settled by [ADR 0012](../../adr/0012-capability-table-serialisation.md): structure A, one lock, quiescent reclamation, within the bounds of [the interleavings note](../interleavings/README.md); structure C was not modelled.*

## I.7 Routing and other per-domain state (D.4)

D.4 found that routing needs no shared state beyond the parent link. *Reasoning:* the parent link and a domain's handler are read on every routed fault and written only by set handler and destruction; under A and B they are read under the domain's lock or with acquire ordering, under C they live on the domain's owning core. A fault on a core the handler holds no grant on is delivered to the handler's context on some core it does hold one on; which one (the lowest index, or one the handler names) is a parameter set handler can carry, and its default is M3's. A named core is checked at set time (*no grant on that core*, F.4); if the handler later has no context there, the fault goes to one it does have, as without a named core (*reasoning*). Delivery is then I.4's.

## I.8 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** neutral; a guest written for one core runs on many if it handles *retry* and an asynchronous stop.
- **S2, record and replay:** neutral; the core's cross-core ordering (I.2 item 3) is an input only the core sees, so a recorder sits in the core; running a recorded guest on one core (*Interposition* E, J.5 question 6) avoids it.
- **S3, fast server:** helps; per-core contexts, queues and polling across cores keep the data path off shared core state; shootdowns cost the unmapping domain.
- **S4, untrusted tenants:** neutral to helps; the feature record's topology lets a granter keep tenants off sibling hardware threads (I.1); a shootdown one tenant causes interrupts the other cores it ran on, which are its own grants' cores plus any core that still holds its tag (I.3).
- **Role 2:** every promise in I.2 holds under A, B and C; the decision between them stays M3's, as goals-and-hardware's *Multicore structure* entry asks. D is a grant pattern (budget equal to period, B.4), not a structure.
- **Trusted roles A to D:** on riscv64 shootdown and IPIs go through firmware (role B), as goals-and-hardware's entry and ADR 0005 say.

## I.9 Part I in one sentence each

- **Naming:** every per-core thing is named by a domain and a dense core index, and the feature record says which indices share a physical core or cache.
- **Not promised:** that a capability operation completes without *retry*, that a stop on another core is done when it returns, or a total order of calls across cores.
- **Promised:** every removal of a mapping, by a call (unmap, delete, a revoke step, a destroy step, and a batch holding one) or by the core's own destruction steps, is complete on every core before the frames' memory can be reused, and such a call returns, or resumes the context, only after it is; a destroy step frees page-table pages only once no core can use them, and any other object the core keeps (a table, a domain object, a per-queue lock, alarm entries) only once no core can hold a reference to it, and goes on only after its stops have taken effect; and a notify reaches a context on any core.
- **Tags and invalidation:** the core's, per architecture, never in the interface.
