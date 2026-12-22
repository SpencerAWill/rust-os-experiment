# J. Devices, DMA, leakage and interposition

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

This part says, for each item, what the interface fixes now because it is costly to add later, and who decides the rest. The full mechanisms are not this chunk's. No chunk is yet scheduled in M3, M4 or M5 (log, "no M3, M4 or M5 chunk issue"), so deferrals name a milestone, or #7 (the interposition point) and #8 (the crate layout). The options and their sources are in [goals-and-hardware](../goals-and-hardware/README.md) and are not repeated; the design may not assume an IOMMU ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md), as in B.2).

## J.1 Device sharing: the unit and its name

*Device sharing* offers A (the device shares itself: SR-IOV functions or queues with an IOMMU, Arrakis), B (a device or its queues dedicated to one guest), C (the core multiplexes) and D (a driver guest serves the others) ([goals-and-hardware](../goals-and-hardware/4b-leakage-to-authority.md#device-sharing)).

**Fixed now** (*reasoning*, the lean):

- **The unit is what the hardware separates**: a device frame range for its registers (B.1) and the interrupt sources it raises (B.1, G.4). A whole device and one SR-IOV function or queue are the same kind of grant if the hardware gives the function its own register range and interrupts; the core has no device object and no device class. This is what lets A and B use the interface unchanged.
- **The mediated path beside the direct one** is D: a driver domain holds the device and serves others over shared frames and notify (H2). It needs no core operation, so offering it beside the direct path costs the interface nothing; room for a mediated path is already there.
- **C is not in the core.** Checking device operations in the core grows the trusted base with each device class (same entry, "What is costly to add later"); the exokernel's packet filters are the precedent, and `RegisterPacketFilter` was dropped in A.2 for this reason.

**Deferred:** whether a device's functions are granted to guests directly (A) or through a driver domain (D), per device, to **M3 or M4**, whichever gives a guest its first device (same entry); whether hardware isolation holds on real devices, to the hardware checks after M4, which no chunk schedules yet ([open-questions](../open-questions.md)).

## J.2 DMA and the IOMMU

*DMA and the IOMMU* offers A (IOMMU-confined), B (the guest is trusted with all memory), C (a trusted driver checks addresses) and D (IOPMP, a draft) ([goals-and-hardware](../goals-and-hardware/4a-multicore-to-interrupts.md#dma-and-the-iommu)).

**Fixed now** (*reasoning*, the lean):

- **Physical names** (B.2, A) let B and C work without an IOMMU: a guest or driver writes physical addresses into descriptors.
- **Every mapping, CPU or IOMMU, is held by a capability**, in the table of the domain it serves (C.1), so revoke and destruction reach it. C.1's one mapping per frame capability extends to an IOMMU mapping as a second kind; seL4 keeps a page in a VSpace or an IOSpace, not both (manual §8.2.3, cited in the same entry). Adding IOMMU mappings later is then a new map target, not a new revocation rule.
- **Granting an unconfined DMA-capable device is granting all memory** (option B). The feature record (B.3) or the boot information says which devices an IOMMU covers, so a granter knows when it is making that grant. Hiding it would let a granter give a hostile tenant a device that defeats S4 without knowing.
- **Cache attributes** for non-coherent DMA (same entry, "Coherence") need a map flag later; F.7 refuses unknown flag bits, so adding one breaks no guest. Such a flag must not apply to a frame used as an event queue or a batch list, whose ordering assumes Normal coherent memory (G.3); enforcing that is M3's.

**Deferred:** IOMMU drivers and which devices they cover to **M3 or later**, on hardware (same entry); whether firmware leaves the IOMMU on to #4, settled by [ADR 0005](../../adr/0005-boot-path-and-toolchain.md); DMA in flight when a frame is revoked, an open problem in prior work (same entry), to **M3 or M4**, whichever first gives a guest a DMA-capable device.

## J.3 Leakage and interference

*Leakage and interference* offers A (named, not defended), B (flush and pad), C (cache colouring), D (time partition) and E (core and bandwidth partition) ([goals-and-hardware](../goals-and-hardware/4b-leakage-to-authority.md#leakage-and-interference)). The items earlier parts sent here:

- **Physical names and colouring.** C needs the frame allocator to know physical address bits (same entry); B.2's lean A exposes them, and C.5 puts a domain's kernel objects in memory its granter gave it, which is where per-domain kernel data for colouring would go (Ge et al. §3.3, in the same entry, *reasoning*). Colouring "rules out sharing of physical frames between domains" (Ge et al. §3.2, in the same entry), which H2's shared frames need; *reasoning:* this is a policy of the granting domain, which chooses whether two tenants share any frame. **Fixed now:** nothing more. **Deferred:** whether the core's own allocator colours, to **M3** (frame allocator).
- **The address right (C.2).** Whether withholding a frame's physical address hides anything a tenant could learn by timing stays *unverified*: no source on inferring physical address bits by timing was looked for in this chunk. **Fixed now:** the right exists, on frame ranges and on the memory ranges they are retyped from (C.2), which is the costly-later part. **Deferred:** the question, to measurement after M4, which no chunk schedules; the decision that would use it (whether S4 granters withhold the right by default) to **M4**.
- **Readable counters (G.3, G.8).** Each architecture lets the core withdraw a guest's counter reads per context: CR4.TSD on x86_64 (`intel-sdm` Vol. 3A §2.5, cited in G.3), `CNTKCTL_EL1` on aarch64 (`arm-arm` §D24.10.15), `scounteren` on riscv64 (`riscv-isa-manual` Vol. II §4.1.5), the last only if firmware's `mcounteren` allows the read at all (G.3; whether OpenSBI sets its TM bit is still *unverified*). **Fixed now** (*reasoning*): whether a domain may read the counter is a **per-domain setting held in the domain**, set by a holder of **control**, defaulting to readable; event timestamps (G.3) reveal the counter at event times whatever the setting, so withholding the instruction alone hides less than it seems. **Deferred:** the default and whether timestamps are coarsened, to **#7** and **M5** (interposition uses the same control, J.5).
- **Interrupt charging (C.6).** An interrupt is charged to the domain running when it arrives. *Reasoning:* moving the charge afterwards to the domain the source is bound to (G.4) needs only the core's accounting, not a call. **Deferred** to **M4** (scheduling between domains).
- **Speculative reads beyond a table (F.7).** Whether the processor reads past the capability table before the index check resolves is a property of the core's code, not the interface. aarch64 has a barrier against data-value and flag predictions, CSDB (`arm-arm` DDI 0487 M.d §B2.6.4); a matching x86_64 and riscv64 mechanism for bounds checks was not found in the passages searched (*unverified*). **Fixed now:** nothing. **Deferred:** to **M3** (the capability table).
- **Flushing on a domain switch (B) and SMT siblings.** The switch path and its padding are **M4**'s (scheduling); sibling topology is in the feature record (I.1).

## J.4 Firmware services after boot (C.4)

C.4 left whether the initial domain may ask the core to make firmware calls for it (ACPI methods, UEFI runtime services). *Reasoning,* the lean: version 0 has no such operation. The core makes the firmware calls it needs itself (timer, IPIs, remote fences and hart start through SBI; I.3, I.4), and UEFI runtime memory stays reserved (C.4). A later operation is found by F.8's probe, so adding one breaks no guest. **Deferred** to **M3**, whose boot hand-out decides what the initial domain receives (C.4).

## J.5 The nine interposition questions

The questions are those of *Interposition* in [goals-and-hardware](../goals-and-hardware/4c-failure-to-conflicts.md#interposition); the per-architecture trap table is there. Placement of the interposition point and its first feature are **#7**'s; **M5** builds them (roadmap). For each question, what the interface fixes now (*reasoning* unless cited):

1. **Inputs reached without a core entry, and withdrawal per guest.** Device registers, DMA and shared frames are reached only through capabilities, so revoke withdraws them for one guest. Counters are a per-domain setting (J.3). Random-number instructions cannot be withdrawn this way: RDRAND runs at all privilege levels and can only be hidden by CPUID faulting on x86_64, and RNDR traps only to EL3 on aarch64 (same entry's table). **Fixed now:** every withdrawable input is withdrawable per domain. **Deferred:** what to do about random numbers, to **#7**.
2. **A domain property, fixed at creation or changeable.** **Fixed now:** interposition settings live in the domain (as J.3's counter setting), written by a holder of **control**; whether they may change while the domain runs, or only while it is stopped, is **#7**'s.
3. **A mediated path beside the direct one per device class.** Answered by J.1: a driver domain over frames and notify needs no core operation, and the direct path is the same grant of device frames and interrupts. **Fixed now.**
4. **Time and random numbers as core calls or a page.** The counter frequency is in the boot information and the counter in every record (G.3); there is no time call and no random-number call in version 0. Adding either is additive under F.8's probe. **Deferred** to **#7** (whether cooperating guests need them) and **M5**.
5. **Performance counters.** Version 0 gives guests none: on x86_64 RDPMC at user level needs CR4.PCE set (`intel-sdm` 325462-093 Vol. 2B, RDPMC), which the core leaves clear; the aarch64 and riscv64 controls were not checked (*unverified*). Exposing them later is additive; withdrawing them after guests use them is not (same entry). **Deferred** to **#7** and **M5**.
6. **A recorded guest with several cores.** Option E is a grant pattern: grants on one core only (B.4). Option F needs the core to change a recorded guest's mappings; page-table pages are kernel memory that only the core writes (C.5) and guests map by call (F.4), so F stays possible. **Fixed now:** that guests never write page tables directly. **Deferred** to **#7** and **M5**.
7. **Fault injection.** Every call has documented errors (F.4) and every event passes one place (G.2), so an injector at the core boundary can fail a call with an error the guest must already handle, or drop an event into the overflow path (G.6). **Fixed now:** nothing more. **Deferred:** which calls and events, and recording them, to **#7** and **M5**.
8. **Bind-time checks for work that bypasses the core.** Yes for every path in this interface: a mapping is checked when it is made (C.1, F.7) and withdrawn by revoke; device filters and rate limits (Arrakis §3.4, §4.7, cited in the same entry) are hardware the core would configure. **Fixed now:** the check is at bind time and revocation is the only withdrawal. **Deferred:** device filters, to **M3 or M4** for the first device and to the hardware checks after M4 (unscheduled).
9. **Time in role B.** No trap sees it; a grant's budget is measured by the core's timer, so role-B time is charged to whichever grant is running (C.6). **Fixed now:** nothing; the interface says it cannot account for it. **Deferred:** measuring it, to **M4** (scheduling).

## J.6 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; devices as frames and interrupts let a guest write its own driver, and a driver domain is ordinary guest code.
- **S2, record and replay:** helps; a recorded guest can be given only mediated devices, no counter and one core, each per domain (J.5 questions 1, 3, 6), without changing other guests.
- **S3, fast server:** helps; the direct path is the default, and per-domain settings cost a register write per switch (same entry, "Cost per guest").
- **S4, untrusted tenants:** neutral; withdrawal is per domain, but random-number instructions and timing through shared caches stay open where hardware allows no defence (J.3, J.5 question 1), and an unconfined DMA device given to a tenant gives away all memory (J.2).
- **Role 2:** no IOMMU or virtualization feature is required; each hardware-dependent defence is optional.
- **Trusted roles A to D:** no change from C.4; role-B time stays unaccounted (J.5 question 9).

## J.7 Part J in one sentence each

- **Devices:** a device or a queue is granted as its register frames and interrupt sources, with no device object, and a driver domain is the mediated path.
- **DMA:** every CPU or IOMMU mapping is held by a capability, and the boot information says which devices an IOMMU covers.
- **Leakage:** the address right and a per-domain counter setting are fixed now; colouring, flushing and interrupt charging are M3's and M4's.
- **Interposition:** every input that can be withdrawn is withdrawn per domain through capabilities or domain settings, and the rest is #7's and M5's.

## J.8 For ADR 0007: what is left open, and where

**An assumption, accepted by the maintainer (2026-12-08):** a riscv64 target has the A extension, since G.3 item 3 needs an atomic swap and OR (Zaamo); ADR 0003's riscv64 minimum names no atomics, and adding one is a change to that ADR, not made here, so until it is made (#99) that minimum and this assumption disagree (G.3 item 3). *(Annotation, 2026-12-08: [ADR 0008](../../adr/0008-riscv64-atomics.md) has since added the A extension to ADR 0003's riscv64 minimum, so the two no longer disagree.)*

**Values and designs left to M3** (section where stated): the Rust spelling of names (A.1); Rust result types (A.2); how unused space in a memory range is tracked (C.5); the maximum nesting depth (D.6); the revoke step budget *B* (E.3); how a delete and a revoke unit keep a fixed bound with parent links (C.3); the maximum derivation depth (E.4); operation numbers, the two of F.8 frozen once assigned (F.8); the badge, budget and inspect field widths, and the unit of a time grant's budget and period (F.4); that a revoke step under multicore structure B or C makes progress or is fair against derives (I.6); on x86_64, the canonical checks on the program counter, the FS base and the GS base of a register block loaded by write context or return from upcall, with, for write context's program counter alone, a return through IRET, never SYSRET, as the alternative (F.7; return from upcall already leaves through IRET or ERETU, G.5); the fixed-size user state the register block holds beyond the general-purpose registers, program counter, stack pointer, flags and thread-pointer registers, per architecture (F.1); a mask applied to the flags and status bits loaded from a register block, per architecture, which also keeps a version-0 guest in the 64-bit state (F.7), e.g. on x86_64 IOPL, NT and VM (an IRET with NT set in IA-32e mode "causes a general protection exception", `intel-sdm` 325462-093 Vol. 2A, IRET, Description), on aarch64 the SPSR mode bits M[4:0], which select the execution state and exception level ERET returns to (`arm-arm` DDI 0487 M.d §C5.2.21); a later operation, found by probe, for floating-point and vector state (F.1); which fault causes are reported after the instruction, per architecture (G.3); the index and generation split of a reference (F.3); the maximum entries per batch call (F.6), and whether a batched map or unmap has a page-count cap and create domain a table-size cap that would admit it (F.6); the number *N* of attempts at the notify OR (G.3 item 3); whether the core sets CR4.FSGSBASE on x86_64 processors that have it, so guests write their FS and GS bases without a crossing (F.1); the core's own mapping of physical memory (F.7); queue frame and record sizes, which may change before M4 (G.3); the alarm ordering structure (G.4); the fast path for notify and wait (H.4, H.7); the multicore structure A, B or C, the cores a shootdown targets, the tag assignment and the lock order (I.3, I.5, I.6) (settled by ADR 0012 for A; C not modelled); the serialisation that orders a domain's *being destroyed* mark with every add to its table (E.5, I.6); the mechanism by which the core frees a table, domain object, per-queue lock or alarm entries only after no core can hold a reference to it (I.2); the default handler core for routed faults (I.7); whether the allocator colours (J.3); speculation hardening of the table lookup (J.3); firmware calls for the initial domain (J.4); IOMMU drivers, on hardware (J.2); keeping a later cache-attribute flag off a frame used as an event queue or a batch list (G.3, J.2).

**Left to M3 or M4, whichever gives a guest its first device:** device grants direct or through a driver domain (J.1); DMA in flight at revocation (J.2); device filters (J.5 question 8).

**Left to #8:** the ABI crate's name and the workspace layout (A.2).

**Left to M4:** carving a grant with a different period (C.6); measuring a reply delayed by the receiver's budget and the copy before validation (H.7); the default for the address right towards tenants (J.3); interrupt charging and the switch-path flush (J.3); role-B time (J.5 question 9).

**Left to #7 and M5:** counter readability by default and coarsened timestamps (J.3); random numbers (J.5 question 1); when interposition settings may change (question 2); time and random-number calls (question 4); performance counters (question 5); multicore recording (question 6); fault injection (question 7).

**Left to measurement after M4, each in a follow-up issue opened at the chunk's close-out, since no chunk schedules it:** whether withholding the address right hides anything from timing (J.3, #87); hardware isolation of shared devices (J.1, #88) and device filters (J.5 question 8, #89).

**Left to a follow-up issue opened at the chunk's close-out, for the later chunk that adds ADR 0004's option B, which the roadmap does not yet schedule:** a virtualization-mode guest kind beyond its call path (L.5, item 32, #90).

**Tracked beyond the open items, in issues opened at the chunk's close-out:** the check of destroy, revoke and the G.3 protocol under interleavings (#93, before M3's first build chunk, since the lock structure of I.6 depends on it; settled by [ADR 0012](../../adr/0012-capability-table-serialisation.md), within the bounds of [the interleavings note](../interleavings/README.md)); the measurement of the accepted costs (#94); the mapping of this list to chunks, with the entry-path check in M3's first chunk (#95).

**Still *unverified* in parts I, J and L:** whether two x86_64 processors' TSCs agree (I.2); the aarch64 IPI mechanism (I.4); whether OpenSBI sets `mcounteren.TM` (G.3, J.3); an x86_64 and riscv64 bounds-check speculation barrier (J.3); the aarch64 and riscv64 performance-counter controls (J.5); whether the aarch64 and riscv64 Linux system-call conventions match F.1's registers (L.5).

**Deferrals to parts I and J closed here:** B.7's per-core state (I.1, I.3); D.2's tags (I.5); D.4's routing (I.7); E.3's and F.6's remote invalidation (I.3); E.7's and F.7's cross-core table changes and F.9's two cores on one table (I.6); G.8's, H.4's and H.6's cross-core delivery (I.4); A.2's packet filter (J.1); C.4's firmware calls (J.4); C.6's interrupt charging, F.7's speculative read, G.3's and G.8's counter, and B.2's and C.2's address right (J.3). Closed in D.6 and G.5 rather than parts I and J: a fault whose handler is being destroyed is routed to the next ancestor that accepts, since a handler being destroyed counts as not accepting (D.6, G.5 item 4).
