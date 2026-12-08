# Goals and hardware baseline: 4. Decisions expensive to reverse, Leakage and interference to Authority at boot

Status: Draft (2026-11-29). Reference: not a decision. A part of [the goals and hardware baseline note](README.md).

### Leakage and interference

**Options.**

- **A. Named, not defended.** Isolation covers memory and authority only; timing channels and performance interference are out of scope.
- **B. Flush on-core state at each switch between domains, padded to its worst-case time** (Ge et al. §3.2, Requirements 1 and 4). The L1 caches usually cannot be coloured, so they "must be flushed on a domain switch" (§2.3).
- **C. Partition shared caches**: by page colouring in the frame allocator (Ge et al. §2.3), which "rules out sharing of physical frames between domains" (§3.2) and extends to the kernel's own data through a per-domain kernel clone (§3.3); or by hardware allocation, which here is single-vendor on x86_64 (AMD L3, §3.2) and fails (a) on riscv64 (Ssqosid, §3.4).
- **D. Partition time**: a time-triggered domain schedule (seL4 manual §6.3), or guarantees with admission control (Nemesis §4, §6.2).
- **E. Partition cores and device bandwidth**: dedicated cores (IX §3) and hardware rate limits per interface (Arrakis §4.7).

Limits stated in the source: timing channels between hyperthreads are "inherent", so SMT is off or within one domain (Ge et al. §3.1); "No support for bandwidth partitioning exists on contemporary mainstream hardware" (§2.3, as of 2019). QEMU shows none of this (§3.5).

**What is costly to add later.** *Reasoning:* C needs a frame allocator that knows colours and refuses to share frames across domains, and kernel data placed per domain; retrofitting it changes frame allocation and every shared kernel structure. An interface that offers frames shared between guests (zero-copy rings) conflicts with C. B needs a switch path whose time can be padded.

**Who decides.** #6 (which resources are multiplexed, and whether a frame carries a colour); M3 (the frame allocator); M4 (scheduling between domains). Measurement needs hardware (§3.5); no chunk is scheduled for it. *Reasoning, where the evidence leans:* the source defends on-core and cache state only; SMT and the interconnect stay open, so against a hostile tenant (S4) present hardware allows a partial defence at best.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. not defended | neutral: crashes are contained by other means | neutral: timing differences are not recorded anyway | helps: no flushing or partitioning cost | hinders: tenants can measure and slow each other |
| B. flush and pad | neutral | helps: on-core state starts the same at each switch | hinders: every switch pays the padded flush | helps for on-core state, not shared caches or SMT |
| C. partition caches | neutral | helps: less cross-guest cache state perturbs a run | hinders: less cache per guest, no shared frames for zero-copy | helps for shared caches; needs B as well |
| D. partition time | hinders: a fixed schedule wastes slots a crashed guest leaves | helps: a fixed schedule is repeatable | hinders: slots add latency to packet handling | helps against timing through scheduling |
| E. cores and rate limits | helps: a guest's load stays on its cores | helps: less interference | helps: the IX and Arrakis structure | helps against bandwidth crosstalk, not against shared-cache channels |

### Alike cores and memory, and newer protection features

**Options for cores.**

- **A. Every core alike**: the core uses only features common to all cores. Client parts mix core types: Intel P- and E-cores (§3.2); RK3588, MT8195 and M1 (§3.3).
- **B. A feature set per core**, read at boot on each core and used in placement.

**Options for memory.**

- **C. Uniform memory**: no placement by distance.
- **D. Distance-aware placement**, from ACPI's SRAT, SLIT and HMAT (`acpi` 6.6 §5.2.16, §5.2.17, §5.2.29; from the table of contents, contents not read) or the devicetree. Coherence of device memory is in *DMA and the IOMMU*.

**Options for newer protection features** (PKU and CET on x86_64, §3.2; MTE, PAuth, BTI and GCS on aarch64, §3.3; Zicfiss, Zicfilp and Ssnpm on riscv64, §3.4).

- **E. The core uses none, but saves and restores each guest's state for them**, so guests may. MTE keeps a 4-bit Allocation Tag in memory for each 16-byte granule (`arm-arm` DDI 0487 M.d §D10.2; log "MTE tags"), so *reasoning:* a frame passed between guests carries tags the core must clear or the guest must expect.
- **F. The core hardens itself with whichever optional features are present.** Several have no product source (§3.3, §3.4).
- **G. An interface native to capability hardware (CHERI).** Speculative: not ratified or buyable as of the sources (§2).

Confidential computing (SEV-SNP, TDX, RME) is not an option on the evidence here: SEV-SNP is absent from the AMD client dumps, TDX on client parts is unverified (§3.2), no product with RME was found (§3.3), and no riscv64 mechanism was found (§3.4). *Reasoning:* it would protect a guest from the core, which conflicts with S2 and with *interposition*.

**What is costly to add later.** *Reasoning:* assuming alike cores puts feature checks in one place; moving to B later makes every check per core and adds placement to the scheduler. Per-guest state for E grows the saved context of every domain; adding a feature after the context layout is fixed changes it. D needs frames to carry a node from the first allocator.

**Who decides.** #3 (the mode the core runs in, which decides what state it must save); #6 (whether cores and frames are named with their type or node); #4 (how the hardware is described at boot: ACPI or devicetree). Which features to use is for later ADRs.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. alike cores | neutral | helps: one feature set to replay against | hinders: on hybrid parts, the fast cores' features go unused | neutral |
| B. per-core features | neutral | hinders: a run replayed on another core type can differ | helps: work goes to the cores that suit it | neutral |
| C. uniform memory | neutral | neutral | hinders: remote memory on multi-node machines adds latency | neutral |
| D. distance-aware | neutral | hinders: placement depends on load, so it must be recorded | helps: memory near the NIC's cores | helps: tenants can be kept to their own nodes |
| E. guests use features | helps: guest kernels can use MTE or CET to find their own bugs | hinders: more per-guest state to record | neutral: a save and restore cost per switch | hinders: feature state left uncleared leaks between guests |
| F. core hardens itself | helps: a core bug is harder to exploit | neutral | hinders: small per-entry costs | helps: a smaller attack surface in the core |
| G. capability hardware | neutral: no hardware to run on | neutral: as S1 | neutral: as S1 | neutral: as S1 |

### Accounting of kernel memory and CPU time

**Options for kernel memory.**

- **A. The caller supplies it.** Kernel objects are made only by retyping untyped memory the caller holds, so there are "no arbitrary resource limits in the kernel apart from those dictated by the hardware" (seL4 manual §2.4); scheduling contexts are made the same way (§6.1.10).
- **B. A kernel heap, with every use charged to an owner and capped.** The exokernel associates "all resource consumption" with an environment (1995, p. 7); no system in §2 documents a capped kernel heap, so the cap has no prior-work citation here.
- **C. Guarantees reserved up front, with admission control**, as Nemesis does for frames: the sum of guarantees must fit in memory (§6.2).
- **D. A global kernel heap, not charged to anyone.** No system in §2 is cited for it; it is listed because it is what the others are measured against.

**Options for CPU time.**

- **a. Budget and period per scheduling context** (seL4 manual §6.1.8), with no admission test in the kernel; a call to a passive server lends the caller's scheduling context and the reply returns it (§6.1.11).
- **b. Time slices with an excess-time penalty**: a slice overrun is paid for by forfeiting a later slice, and past a threshold "the environment is destroyed" (exokernel 1995, p. 7); a protected control transfer donates the slice (p. 8).
- **c. A fixed time-triggered schedule of domains** (seL4 manual §6.3).
- **d. Guarantees with admission control** (Nemesis §4, §6.2).

**Work the core does for a guest.** Xen takes buffers from the guest so that buffer management is "accounted to the appropriate domain" (Xen §3.2), and its round-robin packet and disk schedulers share the work between domains (§3.3.5, §3.3.6). *Reasoning:* interrupt handling, revocation (*Revocation*) and TLB shootdown (*Multicore structure*) are also work done for someone; whether each is charged to the guest that caused it, to the guest that was running, or to no one is part of the choice. Time in role B (SMM, M-mode) is invisible to the core on x86_64 and, without Sstc, on riscv64 (§1), so no option can charge it.

**What is costly to add later.** *Reasoning:* A changes the interface of every call that creates kernel state, since each must name the memory it uses; adding it after guests are built against calls that allocate silently means changing all of them. Moving from D to any other option means finding every kernel allocation and giving it an owner. For CPU, b and a differ in whether time is a recurring right (a budget) or a slice handed round; donation on calls (a, b) fixes who pays for a server's work, which every call path must carry. C and d need admission control at the first allocator, as the floor in *Revocation* does.

**Who decides.** #6 (whether kernel memory and CPU time are resources the interface hands out, and the call shape that follows); M3 (the frame allocator and domain creation); M4 (scheduling between domains, and taking the CPU back from a looping guest, decided for this project in §1). *Reasoning, where the evidence leans:* A is the one option in §2 whose source states it removes kernel resource exhaustion as a denial-of-service path (seL4 manual §2.4), which matches role 2's "accounted to someone" (§1); its cost is in the interface, which is #6's.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. caller supplies kernel memory | helps: a crashing guest exhausts only its own memory | neutral: allocation is an explicit call, recorded like any other | neutral: allocation is off the data path | helps: no shared kernel pool to exhaust (seL4 manual §2.4) |
| B. charged heap | helps: as A, if the cap holds | neutral: as A | neutral: as A | hinders: the heap is still shared, so fragmentation and its locks cross tenants |
| C. reserved guarantees | helps: a guest's floor survives others' load | helps: the same reservation on every run | hinders: memory held for guarantees is idle when unused | helps: a tenant cannot take another's guarantee (Nemesis §6.2) |
| D. uncharged heap | hinders: a misbehaving guest can exhaust kernel memory for all | neutral | helps: no accounting cost | rules out a bound on kernel memory per tenant |
| a. budget and period | helps: a looping guest stops at its budget | hinders: budget expiry depends on timing, an input to record | helps: a server can be given a high share | helps: a tenant cannot exceed its budget (§6.1.8) |
| b. slices with penalty | helps: an overrunning guest pays, then is destroyed | hinders: as a | neutral: round-robin slices give no priority to the server | helps: bounded overrun; destruction may be too blunt for a slow but honest tenant |
| c. fixed schedule | hinders: slots of a crashed guest go unused | helps: the schedule is the same on every run | hinders: a packet waits for its guest's slot | helps against timing through scheduling (*Leakage and interference*) |
| d. guarantees with admission | helps: as C | helps: as C | hinders: admission refuses work that would fit on average | helps: as C |

### Device sharing

The *DMA and the IOMMU* entry left two parts here: devices shared between guests, and interrupts a shared device cannot forge.

**Options.**

- **A. The device shares itself**: SR-IOV virtual functions or queues, each given to a guest and confined by the IOMMU, with filters and rate limits set by the core (Arrakis §3, §3.4, §4.7).
- **B. A device, or its queues, dedicated to one guest**, with a control plane assigning them (IX §3). *Reasoning:* guests then share the device's service by message to its owner, not the device.
- **C. The core multiplexes**, checking each operation: downloaded packet filters (exokernel 1995, pp. 4-5), shared abstractions moved into the kernel (Xok §3.2), or a virtual firewall-router in the hypervisor whose rules a control domain sets (Xen §3.3.5); Xen's disk requests are translated and checked in the hypervisor and served round-robin (§3.3.6).
- **D. A driver guest or server owns the device and serves the others**, as Nemesis moves drivers out of the kernel (§5) and Barrelfish delivers interrupts to user-space drivers (§4.3).

**Hardware.** A needs SR-IOV, or a device with queues per guest, and an IOMMU (Arrakis §3); the IOMMU is required only on x86_64 and covers few devices on the aarch64 and riscv64 parts examined (§3.5). Arrakis's disk controller had no SR-IOV, so disks had no capability protection (Arrakis §3.9). QEMU 11.1.3's `nvme` device has an `sriov_max_vfs` property (default 0), and `igb` (Intel 82576) is offered on all three architectures (measured here, log "SR-IOV in QEMU"); whether their virtual functions work under each machine was not tried. **Interrupts a shared device cannot forge** need the device identified at the interrupt controller: interrupt remapping on x86_64 (Intel available, AMD unverified, §3.2), the ITS on aarch64 (optional, refused under HVF, §3.3), IMSIC with an IOMMU on riscv64 (one vendor, §3.4). *Reasoning:* under A each virtual function signals its own guest only if this hardware is present; under C and D the trusted owner takes the interrupt and forwards it, so forging is a question only for the owner.

**What is costly to add later.** *Reasoning:* the choice decides whether a guest's device interface is the device's own registers (A, B) or a protocol the core or a server defines (C, D). Guests written against one do not run against the other without a driver in between. C puts device-specific checking code in the core, which grows the trusted base each time a device class is added; D adds a guest whose failure takes the device from every guest sharing it (*Failure and restart*). Interrupt confinement for A must be in the interrupt routing from the start, since a device given out without it can signal any vector.

**Who decides.** #6 (how devices are multiplexed and named, and whether a device or a queue is the unit); M3 or M4, whichever gives a guest its first device; hardware checks come later, since QEMU shows the devices exist, not their isolation (§3.5). Decided for this project (§1): shared devices are designed for, not demonstrated. *Reasoning, where the evidence leans:* prior work found that sharing without a trusted server needs hardware (§2, findings), and that hardware is optional on two of the three architectures, so the hardware supports A where it exists and C or D elsewhere; B avoids sharing rather than providing it.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. device shares itself | helps: each guest's function fails alone | hinders: device writes and interrupts reach guests without the core (*interposition*) | helps: the guest drives its function directly (Arrakis §3) | helps where SR-IOV, the IOMMU and interrupt identification all exist; rules out sharing a device without them |
| B. dedicated device or queues | helps: a crashing guest owns only its device | hinders: as A | helps: the structure IX measured (§3) | rules out sharing one device between tenants |
| C. core multiplexes | hinders: device code in the core can crash it | helps: every operation passes the core | hinders: an entry and a check per operation | helps: one check point; the core's checking code is attack surface and a crosstalk source (Nemesis §5) |
| D. driver guest or server | helps: a driver crash leaves the core running | helps: requests pass one place that can record them | hinders: each operation crosses into the server | helps: the server is outside the core, but shared and trusted by all its clients |

### Authority at boot

What the core receives is set by role A (§1): the memory map, the hardware description (ACPI or devicetree) and the machine state at hand-off. What it may not use is set by roles B and C: UEFI runtime memory "must be reserved and not used by the OS" (`uefi` 2.11 §2.2.2), PMP may hide firmware memory from it on riscv64, and ACPI AML runs with read and write access to memory, I/O and PCI configuration (`acpi` 6.6, Introduction, p. lxiii); these are sourced in §1.

**Options for handing out authority.**

- **A. An initial guest receives all of it and divides it.** seL4 hands "all remaining memory to the initial thread" as untyped capabilities (manual §2.4); its CNode holds capabilities "to all available global resources" (§9.1), including a single IRQControl capability from which interrupt handlers are made (§8.2.1), I/O port control on x86 (§8.2.2), the IOMMU's IOSpace (§8.2.3) and SMMU stream control on Arm (§8.3.1); a boot information frame tells it where they are (§9.2). CHERI gives firmware capabilities for the whole address space at boot, each later stage deriving narrower ones (TR-941 §2.3).
- **B. A privileged control guest, created at boot, alone holds the core's control interface** to create domains and set their memory, CPU and device access (Xen §2.3), and builds new domains itself (§3.4).
- **C. The core divides authority itself, from a static description in its image.** No system in §2 is cited for it; seL4's time-triggered domain schedule is fixed at compile time (manual §6.3), which is one part of it.
- **D. The core keeps allocation policy**, as the 1995 exokernel's kernel "controls the allocation and revocation of these resources" while library OSes manage them (p. 4).

**Firmware services after boot.** *Reasoning:* role C services (UEFI runtime, ACPI AML, PSCI, SBI) act on shared hardware, so whoever may call them holds authority over all guests. Under A or B the question is whether the initial or control guest may call them directly or only through the core. On riscv64 the timer and IPI may be SBI calls (*Calls, events and interrupt delivery*), so the core needs them for itself.

**What is costly to add later.** *Reasoning:* A and B make the initial or control guest part of the trusted base for every guest it creates; moving to C later means the core must take over parsing configuration, which A and B were chosen to keep out. Under A every resource must be a capability the initial guest can hold, including interrupts and I/O ports (seL4 manual §8.2.1, §8.2.2); a resource left out of the boot hand-out has no owner and needs a new mechanism. Which of ACPI or devicetree the core parses fixes code in the trusted base.

**Who decides.** #4 (the boot stack: what firmware hands over, and whether ACPI or devicetree); #3 (the mode the core runs in, which decides which firmware calls it can intercept); #6 (whether authority is represented as capabilities a guest can divide). M3 builds domain creation (roadmap). *Reasoning, where the evidence leans:* A is the structure two sources in §2 describe in detail (seL4, CHERI), and it keeps policy out of the core, which matches role 1 (§1); it leaves the initial guest as trusted as the core.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. initial guest divides | helps: changing the boot policy means changing a guest, not the core | neutral: the hand-out is a sequence of calls that can be recorded | neutral: off the data path | helps if the initial guest is trusted and small; it holds everything until it gives it away |
| B. control guest | helps: as A | neutral: as A | neutral: as A | hinders: the control guest stays privileged after boot, so it is an attack target for the life of the machine (Xen §2.3) |
| C. static description in the core | hinders: each new layout needs a core rebuild | helps: the same layout on every boot | neutral | helps: no privileged guest; the configuration is fixed and reviewable |
| D. core keeps policy | hinders: policy changes are core changes, against role 1 | neutral | neutral | neutral: depends on the policy's correctness |
