# The exokernel interface: names, resources, domains and calls

Status: Draft (2026-12-06). Reference: not a decision.

> **Provenance.** Written on 2026-12-06 by `researcher` agents for [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6) from primary sources: the seL4 Reference Manual 17.0.0, the exokernel (SOSP 1995), Xok/ExOS (SOSP 1997), Barrelfish (SOSP 2009) and scheduler activations (ACM TOCS 1992) papers, each read on 2026-12-06 and cited by section, and the specifications in `reference/text/`, cited by document id, version and section. "Measured here" means a command was run on the maintainer's machine (Apple M4 Pro) and its output is in the chunk's [log.md](../chunks/014-exokernel-interface/log.md) under 2026-12-06, named by the entry's first words. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. The seed conversation ([transcript](sources/gemini-architecture-conversation.txt)) is cited in part A only, as the source of the names being replaced; it is an idea source, not evidence, and none of its code or text is reused ([ADR 0001](../adr/0001-licence-and-originality.md)). No code from the systems compared is reproduced. The note records options; the decision is an ADR's.

## A. Names

### A.1 Glossary

The ADRs already use *core* for the program in kernel mode and *guest* for what runs above it in user mode ([ADR 0004](../adr/0004-privilege-model.md); [ADR 0003](../adr/0003-goals-and-minimum-hardware.md)); the roadmap uses *domain* for what M3 creates ([roadmap](../roadmap.md), M3). The names below keep those three and add the rest. They are this note's working names; the Rust spelling is left to M3.

| Name | Meaning |
|---|---|
| **core** | The program in kernel mode (ring 0, EL1, S-mode) that multiplexes the hardware ([ADR 0004](../adr/0004-privilege-model.md)). |
| **guest** | The software a domain runs: a microkernel, a library OS, or a program. |
| **domain** | The unit the core isolates and accounts to: one address space, a capability table, and, per part B.7, one execution context on each core it holds time on. |
| **child domain** | A domain created by another domain from part of its capabilities (part D decides the structure). |
| **initial domain** | The first domain, given the authority the core does not keep (*Authority at boot* in [goals-and-hardware](goals-and-hardware.md#authority-at-boot)). |
| **capability** | An unforgeable reference to a resource with rights, held in a domain's capability table (part C). |
| **slot** | The index a domain uses to name one of its own capabilities in a call; meaningful only in that domain's table. |
| **frame** | A page-sized, page-aligned range of physical memory, named by its physical address (part B.2). |
| **device frame** | A frame of device registers (MMIO), mapped with device memory attributes (part B.1). |
| **port range** | On x86_64, a range of I/O port numbers a domain may use (part B.1). |
| **interrupt source** | One interrupt line or message source of one interrupt controller (part B.1). |
| **core index** | A small integer the core assigns to each processor at boot (part B.3). |
| **time grant** | The right to run on one core for a budget in every period (part B.4). |
| **execution context** | A domain's saved register state on one core, and the entry point events are delivered to. |
| **core call** | A guest's request to the core by system call (SYSCALL, SVC, ecall; [ADR 0004](../adr/0004-privilege-model.md)). |
| **operation** | One kind of core call, named by an operation number. |
| **event** | A record the core gives a domain about something that happened (an interrupt, a fault, a slice start or end, a notify). |
| **upcall** | The core's transfer of control to a domain's event entry point. |
| **event queue** | Memory the domain supplies in which the core writes event records (part G). |
| **notify** | The event one domain causes in another through a capability, carrying no payload (part H). |
| **map / unmap** | Operations that enter or remove a frame in a domain's address space with given rights. |
| **revoke** | The operation that withdraws capabilities derived from one capability (part E). |

### A.2 The transcript's names and their replacements

Each row names a term from the transcript's interface sketch (lines 476 to 596) and what replaces it here. "Dropped" means the concept has no counterpart in this interface; the reason is given. "Part X" means the replacement's details are decided there.

| Transcript line | Transcript name | Replacement | Reason |
|---|---|---|---|
| 478 | "Layer 0" exokernel | **core** | The ADRs' term ([ADR 0004](../adr/0004-privilege-model.md)). |
| 479 | "Layer 1 Microkernel (LibOS)" | **guest** (a microkernel guest or a library-OS guest) in a **domain** | The ADRs' term; a guest is the software, the domain the isolated unit (A.1). |
| 479 | "hypercalls/syscalls" | **core call** | ADR 0004 chose system calls, not hypercalls. |
| 481, 591 | `exo-abi` shared crate | the **ABI definitions** shared by the core and guests | The crate's name and layout are M3's ([roadmap](../roadmap.md), M3). |
| 490 | `CapId` (a 64-bit id) | **slot** | A per-domain index, not a global id; representation in part C. |
| 495, 591 | `ExoCall` | **operation** (operation number) | Readable name; the operation set is part F's. |
| 497 | `YieldSlice` | **yield** (give up the rest of the current slice) | Kept as a concept; part B.5. |
| 498 | `SpawnDomain` | **create domain** (a child domain) | Part D. |
| 499 | `BindCore` | **time grant** on a core | Part B.4: a core is granted as time, not bound whole. |
| 502 | `AllocFrame` (4 KB frames, returning a `CapId`) | dropped | The core holds no allocation policy: frames reach domains in the boot hand-out and are divided by deriving capabilities (part C; *Accounting* option A in [goals-and-hardware](goals-and-hardware.md#accounting-of-kernel-memory-and-cpu-time)). |
| 503 | `MapFrame` | **map**, with **unmap** | Part B.1; rights and batching in part F. |
| 504 | `RevokeAck` | **revoke**; whether a domain acknowledges a revocation is part E's question | Part E. |
| 507 | `BindIrq` | **bind interrupt** (an interrupt-source capability whose events go to a domain) | Part B.1, part G. |
| 508 | `MapMmio` "via IOMMU" | **map** of a **device frame** | MMIO is reached through the CPU's page tables, not an IOMMU (B.1); the design may not assume an IOMMU ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md), minimum CPU table, "provisional"). |
| 509 | `RegisterPacketFilter` | dropped from the interface for now | A packet filter is device sharing and interposition, which part J shapes and defers; a core abstraction is admitted only where guests cannot provide it safely (part H). |
| 518, 591 | `ExoSharedPage` | **event queue** | Part G decides its layout. |
| 520, 521 | `event_head`, `event_tail` | dropped as names | Queue indices are part G's layout. |
| 522 | `events: [ExoEvent; 64]` | dropped | A fixed count; the queue's size follows the memory the domain supplies (part G). |
| 525 | `interrupts_enabled` | **upcall mask** (whether the core may upcall now), if part G keeps one | A guest cannot mask hardware interrupts under ADR 0004; ExOS disables "software interrupts" such as slice-end upcalls for critical sections (Kaashoek et al. 1997, §9.3). |
| 530 | `ExoEvent` | **event** (event record) | Part G. |
| 531 | `None` | dropped | An empty queue is shown by its indices (part G). |
| 532 | `HardwareIrq` with line and timestamp | **interrupt event** | Part G; what time source a timestamp uses is part G's. |
| 533 | `TimerTick` | **slice start** and **slice end** events | B.5: the core notifies slice boundaries, as Xok does (Kaashoek et al. 1997, §5.1). |
| 534 | `MemoryRevokeRequest` | a **revoke request** event, if part E keeps a visible request | Part E. |
| 535 | `DomainMessage` with sender and four-word payload | **notify**; data travels in shared frames | Part H tests whether a message call belongs in the core. |
| 539 | `exo_call` assembly bridge | **call stub** (the guest-side function that makes a core call) | Part F. |
| 541 | "syscall or vmcall" | system call only | ADR 0004: no virtualization instructions. |
| 552, 553 | `status`, `ret_val` | **error code** and **result** | Part F. |
| 556-564 | `rax`, `rdi`, `rsi`, `rdx`; `rcx`, `r11` clobbered | the **register convention** per architecture | Part F. |
| 568-571 | `Ok` / `Err` | a result type | Rust types are M3's. |
| 579 | Limine loads both binaries | the boot path of [ADR 0005](../adr/0005-boot-path-and-toolchain.md) | Limine is option A on x86_64 only; aarch64 and riscv64 boot without it. |
| 580 | "Layer 0 initializes ... IOMMU, and physical RAM bitmap" | the core's frame records (part C) | IOMMU dropped (ADR 0003); a bitmap is an implementation detail. |
| 581 | "Domain 0" | **initial domain** | Readable; part C's authority at boot. |
| 581 | `CapId`s to "all remaining physical RAM and PCIe devices" | the **boot hand-out** | Part C. |
| 583 | `SpawnDomain` with 2 cores and 512 MB | create domain, then time grants on two cores and frame capabilities | B.4. |
| 589-594 | workspace layout (`layer0-exokernel/`, `layer1-microkernel/`) | dropped | Crate layout is M3's. |

## B. Resources, their names, and what a domain is

### B.1 What the core multiplexes, and how each is named

- **Frames.** Physical memory is handed out in page-sized frames. The exokernel exports physical memory by physical page number (Engler et al. 1995, pp. 3-4, cited in *Physical names* of [goals-and-hardware](goals-and-hardware.md#physical-names-visible-to-guests)); seL4 hands it out as frame capabilities that answer a request for their physical address ([seL4 Reference Manual 17.0.0](https://sel4.systems/Info/Docs/seL4-manual-latest.pdf) §7.1.2). Named by physical address; see B.2.
- **Kernel memory.** The memory the core needs for a domain, its capability table and its page tables. seL4 makes every kernel object by retyping untyped memory the caller holds (manual §2.4). Whether the interface does the same is *Accounting* in [goals-and-hardware](goals-and-hardware.md#accounting-of-kernel-memory-and-cpu-time) and part C's question; it is named here only as a resource the core multiplexes.
- **Cores and time.** See B.3 and B.4.
- **Interrupts.** A devicetree interrupt specifier is meaningful only within its interrupt domain, and interrupts are routed through the `interrupt-parent` hierarchy (`devicetree` 0.4 §2.4). *Reasoning:* a source is therefore named by its controller and its number in that controller, and given as a capability per source, as seL4 does with an IRQHandler capability made from a single IRQControl capability (manual §2.3; §8.2.1 via [goals-and-hardware](goals-and-hardware.md#authority-at-boot)). Delivery is an event (part G).
- **Device registers, MMIO.** On each architecture device registers sit in the physical address space and are reached through the page tables: on x86_64 "the normal segmentation and paging protection" applies to memory-mapped I/O (`intel-sdm` 325462-093 Vol. 1 §20.5; §20.3.1); on aarch64 device memory attributes are "used for memory-mapped peripherals" (`arm-arm` DDI 0487 M.d §B2.10.2); on riscv64 each address range is characterized as main memory or I/O (`riscv-isa-manual` 20261127 Vol. II §3.6.1). *Reasoning:* a device register range is therefore a device frame, mapped with device attributes, by the same map operation as memory; seL4's device untyped memory "can only be retyped into frames or other untyped objects" (manual §2.4), the same split.
- **x86_64 I/O ports.** Port access from user mode is controlled by IOPL and the I/O permission bit map in the TSS (`intel-sdm` 325462-093 Vol. 1 §20.5, §20.5.2); ADR 0004 never gives a guest IOPL 3 ([privilege-model](privilege-model.md#2-x86_64)). *Reasoning:* a port range is a capability, enforced by the core writing the bitmap when it switches domains; seL4 has I/O port capabilities that each identify a range of ports, issued from an IOPortControl capability, with no overlap between issued ranges (manual §8.2.2). aarch64 and riscv64 have no port space (*reasoning*: neither manual's I/O sections above describe one).

### B.2 Physical or opaque frame names

*Physical names* in [goals-and-hardware](goals-and-hardware.md#physical-names-visible-to-guests) offers A (physical addresses visible), B (guest-physical addresses translated by hardware) and C (opaque names). B needs second-stage translation, which exists only under a privilege option that runs guests with virtualization hardware (same entry); ADR 0004 chose user-mode guests, so B is out of reach. Between A and C, per scenario (the entry's table): A helps S1 and S3 and hinders S2 and S4; C hinders S1 and S3 and helps S2 and S4. Neither rules a scenario out.

*Reasoning:* without an IOMMU, which the design may not assume ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)), a guest that drives a DMA device writes physical addresses into its descriptors; under C it must ask the core for each one, which costs S3 a core call per buffer and leaks the address anyway. Colouring (*Leakage* option C) also needs physical address bits (*Physical names* entry). A changes more later (guests store addresses) but C would be converted to A in practice by every DMA-capable guest.

**Lean: A**, frames named by physical address, with the address readable through the frame capability as in seL4 (manual §7.1.2). *Reasoning:* if part C gives reading the address its own right, a granting domain can withhold it from an S4 tenant without a device; that keeps S4's hindrance a policy of the granter rather than of the core. Left open: whether withholding the address hides anything a tenant could not learn by timing (*unverified*; not looked for).

### B.3 Cores and their names; alike cores

Hardware names processors differently: local APIC ids on x86_64, `MPIDR` on aarch64 and hart ids on riscv64, all handed over at boot ([boot-path](boot-path.md), the Limine responses table). *Reasoning:* the core gives each a dense **core index** at boot and uses it in every call, so guests do not depend on one architecture's id format.

*Alike cores* ([goals-and-hardware](goals-and-hardware.md#alike-cores-and-memory-and-newer-protection-features)) offers A, every core alike, against B, a feature set per core read at boot; client parts mix core types (same entry). *Reasoning:* naming cores by index costs nothing either way, and a per-core feature record readable by guests keeps B open; whether the core uses it in placement is not part of the interface, because placement is the granting domain's choice (B.4). M4 runs on one core ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)), so none of this is shown there.

### B.4 How cores and time are granted

The options in the sources:

- **Budget and period per core.** seL4 (MCS) represents CPU time as scheduling contexts, configured through a scheduling-control capability "for each node" (manual §2.3); "Threads run on the node that their scheduling context is configured for" (§6.1.10); the kernel "will not permit a thread to run for more than b out of every p microseconds" (§6.1.8), with no admission test, and budget equal to period gives round-robin (§6.1.8).
- **A vector of slices.** "Aegis represents the CPU as a linear vector, where each element corresponds to a time slice", with timer interrupts marking each slice's start and end (Engler et al. 1995, p. 7); Xok divides time into "round-robin-scheduled slices with explicit notification of the beginning and the end of a time slice" (Kaashoek et al. 1997, §5.1).
- **A fixed time-triggered schedule** of seL4 domains, configured by a holder of the Domain capability (manual §6.3).
- **Whole cores**, a core given to one guest (*Multicore* option D in [goals-and-hardware](goals-and-hardware.md#multicore-structure)).

*Reasoning:* a **time grant**, a capability naming a core index, a budget and a period, covers the others: budget equal to period on one core is a whole core, equal budgets in round robin is the Aegis vector, and a fixed schedule is a set of grants the initial domain configures. Grants are divided like other capabilities (part C). The core performs no admission test, as in seL4 (manual §6.1.8), so the sum of grants on a core is the granting domain's concern; what overcommitment does (lower priority, or refused at derive time) is part C's. The *Accounting* entry lists the same choice as options a to d ([goals-and-hardware](goals-and-hardware.md#accounting-of-kernel-memory-and-cpu-time)).

### B.5 What the core schedules and what a domain schedules

The sources that leave scheduling within a slice to the guest: the kernel "allocates processors to address spaces", while each address space's thread system "has complete control over which threads to run" (Anderson et al. 1992, §3); "Dispatchers on a core are scheduled by the local CPU driver", and a dispatcher "typically runs a core-local user-level thread scheduler" (Baumann et al. 2009, §4.5); Aegis' slice-end handlers do context switching, and "it can be used to implement scheduler activations" (Engler et al. 1995, p. 7).

*Reasoning:* the core schedules **domains on each core**, from the time grants held on it; a domain schedules **its own threads** within its slice. The core tells it when the slice starts and ends (an upcall each, as Xok, §5.1) and when a fault or interrupt occurs that needs a decision (part G). **Yield** gives the rest of the slice back. Xok's authors write that "the combination of time slices, initiation/termination upcalls, and directed yields has proven its value repeatedly" (Kaashoek et al. 1997, §9.1); whether a directed yield (to a named domain) is an operation is part H's.

### B.6 Taking the CPU back from a looping domain

M4 must show the core taking the CPU back from a guest that loops ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)). The core's timer interrupt reaches it while a guest runs on each architecture if the core keeps one condition: on x86_64 `RFLAGS.IF` set and IOPL below 3, on aarch64 `PSTATE.I` clear in `SPSR_EL1` on entry, and on riscv64 nothing, since higher-privilege interrupts are always enabled ([privilege-model](privilege-model.md) §2, §3, §4, "Preemption", with QEMU runs measured there). On riscv64 the timer is armed through SBI, and the core uses an abstract "arm a timer on this core" ([ADR 0005](../adr/0005-boot-path-and-toolchain.md)). *Reasoning:* at budget exhaustion the core saves the running domain's context and runs the next grant; a slice-end upcall that the domain does not answer within a bound is the same case. Aegis charges a slice overrun to the next slice and destroys an environment past a threshold (Engler et al. 1995, p. 7); whether the core also does this is part G's.

### B.7 What a domain is: H3 and its alternatives

**The options.**

- **H3.** A domain is one address space with one execution context on each core it holds a grant on; its threads are its own, scheduled within its slice through events; a guest isolates its applications only by creating child domains.
- **Alternative 1, seL4.** Address spaces and threads are separate objects held by capability: a TCB "represents a thread of execution", a VSpace is built "for one or more threads" (manual §2.3), each TCB has a CSpace and VSpace "which may be shared with other threads" (§6.1.1), and the kernel schedules threads with "256 priority levels" (§6.1.6). Page tables are separate objects the user creates and maps (§7, "Developers need to create and map all paging structures").
- **Alternative 2, Barrelfish.** "A process in Barrelfish is represented by a collection of dispatcher objects, one on each core on which it might execute"; the CPU driver schedules dispatchers through an upcall interface, "the mechanism used in Psyche and scheduler activations" (Baumann et al. 2009, §4.5). Threads across cores in one address space are a user-level library's work; "Barrelfish is responsible only for multiplexing the dispatchers on each core" (§4.8).

The Aegis environment is close to H3: it "stores the information needed to deliver events to applications", all resource use is charged to it, and its contexts, including an addressing context, "are the event-handling contexts required to define a process" (Engler et al. 1995, p. 7). *Reasoning:* H3 is Barrelfish's structure with the per-core dispatcher made part of the domain rather than a separate object type.

**The measures** (counted from the designs; *reasoning* unless cited). A *core crossing* is one entry into the core (a call, fault or interrupt) and its return.

| Measure | H3 | seL4 VSpace and TCB | Barrelfish dispatcher |
|---|---|---|---|
| Part L's guests expressible | yes: a microkernel guest is a domain whose servers and apps are child domains; M4's two guests are two domains on one core; a POSIX domain maps processes to child domains, as ExOS maps process ids to Xok environments (Kaashoek et al. 1997, §5.2.1), and runs threads in user space | yes: a guest creates VSpaces and TCBs for its apps | yes: processes as dispatcher sets; a POSIX-like threads library exists (Baumann et al. 2009, §4.5) |
| App's call to its guest kernel, round trip | 2 (app's call routed to the parent as an event; the parent's reply call), if part D routes unrecognised calls that way | 2 (Call on an endpoint; the server's reply) | 2 if synchronous (the LRPC of Table 1, §4.3); 0 if both poll shared memory on different cores (§4.6) |
| Switch between two threads of one guest | 0 if voluntary; 1 (the timer) if preemptive | 1 (Yield, an IPC, or the timer; manual §2.2 system call list) | 0 if voluntary; 1 if preemptive |
| A thread blocking on a call | the thread waits in the guest's scheduler, which runs another; the wake-up is one event. If a core call or a fault could block the context, the domain loses the core unless the core upcalls (scheduler activations' "blocked" upcall, Anderson et al. 1992, Table II) | 1 (the kernel blocks the thread and runs another) | as H3, by upcall (§4.5) |
| Core object types for "domain" | 1 (domain, containing its address space and per-core contexts) | at least TCB, VSpace, page-table objects (one to four kinds per architecture, manual §7.1.1) and, with MCS, scheduling context | dispatcher, plus page-table capabilities (§4.7) |
| Per-core state local (part I) | contexts and grants are per core; the address space is shared by the domain's cores, so unmapping needs shootdown | a thread may be moved to another core by changing its affinity or scheduling context (manual §6.1.2, §6.1.10); seL4's multicore kernel uses a big lock (*Multicore* A) | local by design: CPU drivers share no state (§4.3); page tables shared or replicated (§4.8) |

**Did guest-scheduled threads work where tried?**

- *Scheduler activations:* on the CVAX Firefly, user-level FastThreads forked a null thread in 34 µs and did a signal-wait in 37 µs, against 948 and 441 µs for Topaz kernel threads (Anderson et al. 1992, Table I); on scheduler activations the figures were 37 and 42 µs (Table IV). Upcall signal-wait through the kernel took 2.4 ms, "a factor of five worse than Topaz threads", which the authors put down to their implementation, not the design (§5.2).
- *Barrelfish:* one-way LRPC, which includes a scheduler activation and a pass through the user-level thread scheduler, took 757 cycles on its 2×2-core AMD system, against about 420 cycles for an L4 raw IPC (Baumann et al. 2009, §4.3, Table 1).
- *Xok/ExOS:* time slices with start and end upcalls "proven its value repeatedly" (Kaashoek et al. 1997, §9.1); the paper does not describe threads (measured here: `grep -c -i thread` over its text gives 0). ExOS fork took 6 ms, against under 1 ms on OpenBSD, "because Xok does not yet allow environments to share page tables" (§6.1).

**Against S1 to S4, role 2 and trusted roles A to D** (*reasoning*).

- S1: helps; a crashing guest loses only its domain's contexts, and each guest picks its own thread model.
- S2: neutral to helps; one context per core per domain means fewer core-visible scheduling decisions to record, and thread switches inside a domain are deterministic given its inputs.
- S3: helps; thread switches and wake-ups stay in the guest, as on Barrelfish.
- S4: neutral; isolation is by domain in all three options.
- Role 2: multicore performance is kept open by per-core contexts; the shared address space's shootdown cost is the same in all three.
- Trusted roles A to D: no effect; the domain shape changes nothing below the core.

**Verdict.** The evidence supports **H3**. No option rules out a part L guest, a scenario or an M4 demonstration (criterion 1); H3 has the fewest object types for the core to build and verify (criteria 2 and 5), and the same crossings as the others for an app-to-kernel call and fewer for thread switches (criterion 4). User-level threads beat kernel threads by an order of magnitude where measured (Anderson et al. 1992, Tables I and IV). Two costs are recorded as limits: a thread that blocks on something the core does needs an upcall so its domain keeps the core, which parts F and G must provide (or core calls must never block); and fork in a POSIX domain is slow if child domains cannot share page tables (ExOS §6.1), which part D should weigh. Moving to seL4's separate objects later would add types and change every guest's thread code (*reasoning*, criterion 3).
