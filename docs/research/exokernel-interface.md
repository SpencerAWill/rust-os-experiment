# The exokernel interface: names, resources, domains and calls

Status: Reference: not a decision (2026-12-07); the decision is [ADR 0007](../adr/0007-exokernel-interface.md).

> **Provenance.** Written on 2026-12-06 by `researcher` agents for [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6) from primary sources: the seL4 Reference Manual 17.0.0, the exokernel (SOSP 1995), Xok/ExOS (SOSP 1997), Barrelfish (SOSP 2009) and scheduler activations (ACM TOCS 1992) papers, each read on 2026-12-06 and cited by section, and the specifications in `reference/text/`, cited by document id, version and section. "Measured here" means a command was run on the maintainer's machine (Apple M4 Pro) and its output is in the chunk's [log.md](../chunks/014-exokernel-interface/log.md) under 2026-12-06 or 2026-12-07, named by the entry's first words. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. The seed conversation ([transcript](sources/gemini-architecture-conversation.txt)) is cited in part A only, as the source of the names being replaced; it is an idea source, not evidence, and none of its code or text is reused ([ADR 0001](../adr/0001-licence-and-originality.md)). Engler et al. 1995 is cited by the page numbers printed on the pages of the copy at <https://pdos.csail.mit.edu/6.828/2008/readings/engler95exokernel.pdf>, which match its PDF page numbers (1 to 16; checked on 2026-12-07, log "decision Engler page numbers"). No code from the systems compared is reproduced. The note records options; the decision is an ADR's.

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
| 582 | "io_uring IPC" built by Layer 1 | dropped as a name; rings in shared frames with **notify** | The core has no IPC object; a ring between guests is their own convention over shared frames (part H, H2). |
| 583 | `SpawnDomain` with 2 cores and 512 MB | create domain, then time grants on two cores and frame capabilities | B.4. |
| 589-594 | workspace layout (`layer0-exokernel/`, `layer1-microkernel/`) | dropped | Crate layout is M3's. |

The fields of the event variants (lines 532 to 535: `irq_line`, `timestamp_ns`, `frames_needed`, `deadline_ns`, `from_domain`, `payload`) fall under their variant's row: the interrupt source becomes the record's subject and the timestamp the raw counter (G.3); `frames_needed` and `deadline_ns` belong to a revocation request, which is a message between guests (E.2); `from_domain` becomes the notify badge (H.3); a payload travels in a shared frame (H.2).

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

M4 must show the core taking the CPU back from a guest that loops ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)). The core's timer interrupt reaches it while a guest runs on each architecture if the core keeps one condition: on x86_64 `RFLAGS.IF` set and IOPL below 3, on aarch64 `PSTATE.I` clear in `SPSR_EL1` on entry, and on riscv64 nothing, since higher-privilege interrupts are always enabled ([privilege-model](privilege-model.md) §2, §3, §4, "Preemption", with QEMU runs measured there). On riscv64 the timer is armed through SBI, and the core uses an abstract "arm a timer on this core" ([ADR 0005](../adr/0005-boot-path-and-toolchain.md)). *Reasoning:* at budget exhaustion the core saves the running domain's context and runs the next grant; a slice-end upcall that the domain does not answer within a bound is the same case. Aegis charges a slice overrun to the next slice and destroys an environment past a threshold (Engler et al. 1995, pp. 7-8); whether the core also does this is part G's.

### B.7 What a domain is: H3 and its alternatives

**The options.**

- **H3.** A domain is one address space with one execution context on each core it holds a grant on; its threads are its own, scheduled within its slice through events; a guest isolates its applications only by creating child domains.
- **Alternative 1, seL4.** Address spaces and threads are separate objects held by capability: a TCB "represents a thread of execution", a VSpace is built "for one or more threads" (manual §2.3), each TCB has a CSpace and VSpace "which may be shared with other threads" (§6.1.1), and the kernel schedules threads with "256 priority levels" (§6.1.6). Page tables are separate objects the user creates and maps (§7, "Developers need to create and map all paging structures").
- **Alternative 2, Barrelfish.** "A process in Barrelfish is represented by a collection of dispatcher objects, one on each core on which it might execute"; the CPU driver schedules dispatchers through an upcall interface, "the mechanism used in Psyche and scheduler activations" (Baumann et al. 2009, §4.5). Threads across cores in one address space are a user-level library's work; "Barrelfish is responsible only for multiplexing the dispatchers on each core" (§4.8).

The Aegis environment is close to H3: it "stores the information needed to deliver events to applications", all resource use is charged to it, and its contexts, including an addressing context, "are the event-handling contexts required to define a process" (Engler et al. 1995, p. 8). *Reasoning:* H3 is Barrelfish's structure with the per-core dispatcher made part of the domain rather than a separate object type.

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

## C. Capabilities and authority

Sources new in parts C and D, each read on 2026-12-06 and cited by section: Ford, Hibler, Lepreau, Tullmann, Back and Clawson, ["Microkernels Meet Recursive Virtual Machines"](https://www.usenix.org/legacy/publications/library/proceedings/osdi96/full_papers/hibler/hibler.txt), OSDI 1996, cited as "Fluke"; Härtig, Hohmuth, Liedtke, Schönberg and Wolter, ["The Performance of µ-Kernel-Based Systems"](https://os.inf.tu-dresden.de/pubs/sosp97/), SOSP 1997, cited as "L4Linux"; Watson, Moore, Sewell and Neumann, ["An Introduction to CHERI"](https://www.cl.cam.ac.uk/techreports/UCAM-CL-TR-941.pdf), UCAM-CL-TR-941, September 2019, cited as "TR-941". The seL4 manual is still 17.0.0, cited as "manual".

### C.1 Representation

**Options in the sources.**

- **seL4: tables of slots, linked into a graph.** "A CNode is a table of slots, each of which may contain a capability", CNodes may hold capabilities to further CNodes, and a thread names a capability by the address of its slot (manual, Chapter 3); a slot takes 32 bytes on 64-bit architectures (§3.1.1); the multi-level lookup exists because "CSpaces are designed to permit sparsity" (§3.3).
- **Fluke: capabilities inside kernel objects at virtual addresses.** A process holds a capability in a "reference object" and names it "by the virtual address of the kernel object in which it is contained; it never has direct access to the capability itself" (Fluke §4.2.4).
- **CHERI: capabilities in registers and memory, checked by hardware**, derived under "capability monotonicity": a new capability "cannot exceed the permissions and bounds of the capability from which it was derived" (TR-941 §2.3). Not buyable (*Revocation* option E in [goals-and-hardware](goals-and-hardware.md#revocation)), so it is a later option, not a representation for M3.

**Lean: one flat table per domain**, sized when the domain is created, in kernel memory the creator supplies (C.5). A slot holds the kind of resource, which one (a physical range, an object, a budget), the rights (C.2), the derivation links (C.3), and at most one mapping. *Reasoning:* a flat table gives a lookup of fixed cost, which keeps the bounded work per call of goals-and-hardware §5; sparsity, seL4's reason for a graph (manual §3.3), matters less to a guest that names a few hundred resources. Passing the slot as a full register-width value keeps a later multi-level table possible without changing the call convention (*reasoning*). seL4 lets a frame capability be mapped in one place only: "the page may be mapped in multiple VSpaces by copying the capability" (manual §10.7.6.6, Arm page map). Taking the same rule, a capability's one mapping is recorded in its slot, so revoking capabilities also finds every mapping made through them, with no separate reverse map (*reasoning*).

### C.2 Rights

seL4 attaches Read, Write, Grant and GrantReply rights to some capability types; for pages Read and Write mean mapping readable and writable (manual §3.1.4, Table 3.1), and a request for more rights than the source has is "silently downgraded" (§3.1.4). Rights here, *reasoning* unless cited, version-0 details that M3 may adjust:

| Capability kind | Rights |
|---|---|
| memory range (untyped memory, C.5) | **derive** (carve a part, or retype into frames or kernel objects) |
| frame range and device frame range | **read**, **write**, **execute** (the map rights; which combinations each architecture encodes is part F's), **address** (read the physical address), **derive** |
| domain | **control** (configure, map into, read and write the context of, start, stop and destroy the domain, set its handler), **insert** (derive into its table, C.7), **notify** (part H) |
| time grant | **derive** (carve part of the budget, C.6); holding a grant in its table is what lets a domain run |
| interrupt source, port range | **use** (receive the interrupt, or access the ports), **derive** |

- **Closing B.2's open item: the address right.** seL4 answers a request for a frame's physical address (manual §7.1.2), and its page rights cover only mapping (Table 3.1). *Reasoning:* a separate **address** right lets a granting domain give an S4 tenant memory without its physical address, while a guest that drives DMA gets it; the right is cheap now and costly later, because every capability created before it existed would hold it implicitly. Whether withholding the address hides anything a tenant could learn by timing stays open (B.2).
- **A request for more rights than the source has is an error**, not seL4's silent downgrade (*reasoning*: a guest asking for a right it lacks has a bug the error shows).
- **The derive right** controls passing on. *Reasoning:* without it a domain cannot hand a guest a capability that stops at that guest; it does not confine data, which can still be copied through shared memory.

### C.3 Derivation, deletion, and what a derivation records

seL4 records every derivation in a capability derivation tree: "The revoke method removes all capabilities (in all CSpaces) that were derived from a selected capability" (manual, Chapter 3; tree in §2.4.1, §3.1.5). Ordinary original capabilities "can have one level of derived capabilities" and untyped copies "always create children" (§3.1.5). Deleting the last capability to an object destroys it, and a container's destruction deletes the capabilities it holds (§3.2). A revoke can stop part way in two cases (§3.2), which part E takes up.

Two kinds of derivation are needed here (*reasoning*):

- **Copy**, for frames, device frames, interrupt sources, port ranges and domains: the child names the same resource, or a sub-range of it, with equal or fewer rights; parent and child are both usable, which is how memory is shared.
- **Carve**, for memory ranges (C.5) and time grants (C.6): the child takes a part, and the source loses that part until the child is deleted or revoked, when it returns. A carved resource is never copied, so no two holders can use the same kernel memory or the same CPU time.

**Delete** removes one capability. *Reasoning, the lean:* its children are re-attached to its own parent, so authority a domain passed on outlives the domain's own copy (M4's surviving guest keeps a frame it was given even if the giver crashes) and stays reachable by an ancestor's revoke. The interface requires a fixed bound on a delete's work, whatever the number of children, since each call's work is bounded (F.5). Kept as a list of children per capability with a tail pointer, re-attaching is a splice of that list into the parent's, a fixed amount of work, but only if the children's own parent links need no rewriting (*reasoning*). E.4's derive walks parent links, so each child has one, and rewriting them makes a delete's work, and a revoke unit's (E.3), the number of children, at most the table length (*reasoning*). **Open for M3:** either a delete re-attaches at most a fixed number of children per call and is re-issued like revoke (E.3), which takes delete out of F.6's batchable list, or parent links are replaced by something E.4's walk can use without per-child rewriting (*reasoning*; neither was tried). The spike does not show a fixed bound: its delete finds and re-attaches children by one pass over the caller's fixed table, so its work is bounded by the table length (log 2026-12-07, "decision children found by scanning the caller's fixed table"). The alternative, a delete that also revokes everything below it, would make each delete unbounded and would take a shared frame from the receiver when the giver drops it.

**What a derivation records**, so that revoke, destroy and restart can find everything (*reasoning*): in each slot, the link to its parent and to its first child and next sibling; the carved amount (C.5, C.6); and its one mapping (C.1). The objects a domain owns are found from its memory ranges (C.5), its capabilities from its table. Nothing else is needed to reclaim a domain: its table is emptied slot by slot, its memory ranges revoked before they are deleted (E.5), and its objects return to the memory they were made in.

### C.4 Authority at boot

*Authority at boot* option A ([goals-and-hardware](goals-and-hardware.md#authority-at-boot)) is the one the sources describe in detail: seL4 hands "all remaining memory to the initial thread in the form of capabilities to Untyped Memory" (manual §2.4), its first table holds capabilities "to all available global resources" (§9.1), and a boot information frame says which slot holds what (§9.2); CHERI firmware starts with capabilities covering "the full address space", narrowed at each later stage (TR-941 §2.3). Option B (a control guest) stays privileged for the machine's life, and C and D put policy in the core (same entry's table).

**Lean: A.** *Reasoning:* the core builds the **initial domain** with a capability table holding:

- a memory range capability for each region of usable RAM the boot information reports, minus the core's own image, stacks and per-core data and the memory firmware reserves (UEFI runtime memory "must be reserved and not used by the OS", `uefi` 2.11 §2.2.2, cited in the same entry);
- a device frame range for each device region in the devicetree or ACPI tables, an interrupt-control capability for each interrupt controller from which per-source capabilities are derived (as seL4's single IRQControl, manual §9.1, Table 9.1), and on x86_64 a port range covering all ports (seL4 I/O port control, §8.2.2);
- a time grant with budget equal to period on each core (B.4), so it starts owning all CPU time;
- a domain capability to itself with every right, so it can configure its own handler and context;
- a boot information frame mapped read-only, listing what each slot holds, as seL4's (§9.2).

The core keeps the timer and inter-processor interrupts, which on riscv64 go through SBI ([ADR 0005](../adr/0005-boot-path-and-toolchain.md)). *Reasoning:* SBI is called by `ecall` from S-mode, and an `ecall` from a user-mode guest traps to the core, not to firmware, so a guest cannot reach firmware services except through the core; whether the initial domain may ask the core to make firmware calls for it (ACPI methods, UEFI runtime services) is deferred to part J. The initial domain is in the trusted base of every guest it creates (same entry, "What is costly to add later").

### C.5 Kernel memory supplied by the caller

*Accounting* option A, kernel memory supplied by the caller, is the one whose source says it removes kernel resource exhaustion as a denial-of-service path: in seL4 every kernel object is made by retyping untyped memory the caller holds, so there are "no arbitrary resource limits in the kernel apart from those dictated by the hardware" (manual §2.4). Device untyped memory "can only be retyped into frames or other untyped objects" (§2.4), and an untyped capability with children cannot be derived again until they are revoked (§3.1.5, Table 3.2). Hyperkernel goes further: user space names the page to allocate and the kernel only checks it is free, which "avoids loops in the kernel" (Hyperkernel §4.1, cited in [goals-and-hardware](goals-and-hardware.md#5-measuring-and-verifying) §5).

**Lean: A, with seL4's split between untyped memory and frames.** *Reasoning:*

- The boot hand-out gives **memory ranges** (untyped memory). A memory range is carved into smaller ranges or retyped into frames, for mapping, or into kernel objects: a domain with its table of a given size, and page-table pages. A frame range cannot become kernel memory, so memory a guest has mapped, or shared with another guest, never holds core objects.
- **Every call that creates a kernel object names the memory range it goes in**, and fails with an error if the range has too little unused space; destroying the object makes its space unused in that range again. How the core tracks unused space is M3's: seL4's watermark (manual §2.4.1) needs one counter per range but reuses space only once every object in the range is gone; a record per object reuses earlier but needs more state.
- **Page-table pages** for a domain come from a memory range bound to the domain when it is created; a map that needs a new page-table page takes it from there, and fails if it is empty. Naming the range in every map call instead would add an argument to each entry of a batched map (part F).
- **A domain's subtree is the memory it was given.** Revoking the memory range a parent built a child from destroys the child, every object the child made from it (its own children included) and every frame retyped from it, together with their mappings (seL4 does this for untyped memory, §2.4.1). Destroying a subtree is therefore one revoke, done in bounded steps (part E).

### C.6 CPU-time accounting

B.4 made a **time grant** a capability for a budget and a period on one core, with no admission test in the core, and left overcommitment to this part. The *Accounting* entry lists the CPU options a to d ([goals-and-hardware](goals-and-hardware.md#accounting-of-kernel-memory-and-cpu-time)); seL4 does no admission test (manual §6.1.8, §6.1.10) and lends a caller's scheduling context to a passive server for the length of a call (§6.1.11).

**Closing B.4's open item: overcommitment.** *Reasoning, the lean:* a time grant is **carved**, never copied (C.3). Deriving a grant of budget *b* from one of budget *B* with the same period leaves the source with *B* − *b*, and deleting or revoking the derived grant returns *b*. The initial domain starts with the whole of each core (C.4), so the grants on a core can never add up to more than the core's time, without a global admission test: each derive checks only its source. Version 0 requires the derived grant to keep its source's period; carving with a different period (comparing *b*/*p* against the source's unused share) is left to M4, which has one guest per grant. Whether every grant then gets its full budget in every period depends on the core's scheduling algorithm, which B.5 leaves open; that the shares adding up to at most one core suffices under earliest-deadline-first is the standard result of Liu and Layland (JACM 1973), *unverified* here: both copies found could not be downloaded (log, 2026-12-06).

**Who pays.** *Reasoning:*

- A domain runs only on the grants in its table; its time is charged to the grant it is running on.
- A core call's work is charged to the caller's running grant, since it runs in the caller's slice. Revocation done in bounded steps (part E) is then paid by the domain that asked for it, step by step.
- An interrupt is charged to whichever domain was running when it arrived, since the core cannot know the owner before it has taken the interrupt; this is a cost one guest's device can impose on another (*Leakage and interference*, part J). Time in firmware below the core (role B) cannot be charged to anyone ([goals-and-hardware](goals-and-hardware.md#accounting-of-kernel-memory-and-cpu-time)).
- A handler runs on its own grants while it handles a child's fault (D.6). Lending the faulting domain's time to it, as seL4 donates a caller's scheduling context to a passive thread it calls (manual §6.1.9, §6.1.11) and as the exokernel's protected control transfer donates the slice (Engler et al. 1995, p. 9), is left with directed yield to part H (B.5).

### C.7 Passing a capability between domains that are not parent and child

M4's two guests share a frame, and neither created the other. Options in the sources:

- **Transfer in a message through a core endpoint.** seL4 copies capabilities named in a message to the receiver if the sender's endpoint capability has the Grant right; "The sender retains access to the sent capability" (manual §4.2.2). Fluke passes capabilities through IPC "freely between arbitrary processes ... allowing communication to short-circuit the process hierarchy" (Fluke §4.2.4). Both need a message object in the core, which part H tests (H2).
- **A common ancestor grants to both.** *Reasoning:* the initial domain created both guests and holds a domain capability to each, so it derives the frame into both tables. No new mechanism is needed.
- **Derive into another domain's table.** *Reasoning:* the derive operation takes a destination table, named by a domain capability with the **insert** right. A parent uses it to fill a child's table (D.6); a common ancestor can derive an insert-only capability to guest B into guest A's table, after which A can pass B a capability without the ancestor, and the passed capability is a child of A's, so A can revoke it.

**Lean:** M4 uses the common ancestor; version 0 has **derive with a destination table** as the general mechanism, which also serves child creation, so passing capabilities adds no operation. The receiver learns which slot was filled from a notify and a shared frame (part H). Recorded risk: an insert capability lets its holder fill the receiver's table; whether the receiver limits inserts to a range of slots it chooses is a version-0 detail for part F. A message endpoint in the core is part H's question.

### C.8 Part C in one sentence each

The spike (`spikes/capability-model/`) implements, per bullet: **Derive** within the caller's one table, without carved amounts (the part a carve takes from a memory range or a time grant) and without a derive into another domain's table, since it has one table; **Delete**, bounded by its table length; **Kernel memory**, except that an object is not bound to the range it came from ([spike README](../../spikes/capability-model/README.md#not-modelled), "Not modelled", for each exception). It does not implement **Accounting**: its sources (`spikes/capability-model/src/`) have no time grant, and charge no call's work to one; the only charging they do is of kernel memory, which `Memory::create` in `src/memory.rs` charges to the memory supplied when an object is created (property P4, the **Kernel memory** bullet).

- **Derive:** makes a new capability, in an empty slot of the caller's table or of a table the caller holds an insert capability to, as a child of the source in the derivation tree, with rights that are a subset of the source's (more is an error) and, for a range or a budget, a part of the source's; a carved part leaves the source until the child is deleted or revoked.
- **Delete:** removes one capability, with work bounded by the table length (a fixed bound is C.3's open item); its children are re-attached to its parent, so an ancestor's revoke still reaches them, and a carved part returns to the parent.
- **Kernel memory:** a kernel object is created only in a memory range the caller holds and names, creation fails when the range has too little unused space, and destroying the object returns its space to that range.
- **Accounting:** a domain runs only on time grants it holds, grants are carved so the grants on a core never exceed the core, and a core call's work is charged to the caller's running grant.

## D. Domain structure

### D.1 The options

- **H1, the domain tree.** A domain creates child domains from a subset of its capabilities through the same interface; each domain's faults and the calls the core does not recognise go to a handler, its parent by default. M4 needs one level; deeper nesting is designed for.
- **Flat.** One domain per guest, created from the boot authority; a guest cannot create domains, so it isolates its applications by other means (the compiler, which [ADR 0003](../adr/0003-goals-and-minimum-hardware.md) allows) or not at all.
- **Freely named handlers.** Domains are created without a hierarchy, and each names any handler it holds a capability to, as seL4 threads name an exception endpoint; with no handler, a faulting seL4 thread is paused and "will not run again" (manual §6.1.13, §6.1.13.1). An unknown system call is delivered with the caller's registers "so that it may, for example, emulate the system call if a thread is being virtualised" (§6.2.2).
- **Fluke, recursive virtual machines.** A parent nests children whose entire state is "logically a subset of the state of the parent process" (Fluke §3.1); the kernel's low-level calls are never interposed on, since a parent need "merely ... retain control over the resources to which the system calls refer" (§4.2); a child's page faults go to the parent "as an IPC message" (§4.2.1); higher-level services are IPC protocols each layer may interpose on (§4.3); the parent can read and set the state of every kernel object of a child (§4.2.2, §4.2.3).

L4Linux shows the same structure as H1 for one guest: each Linux process is an L4 task whose pager is the Linux server, and L4 "converts any Linux user-process page fault into an RPC to the Linux server" (L4Linux §4.2); system calls are IPCs to the server, either from a modified C library or from a "trampoline" exception handler that catches the native trap instruction for binary compatibility (§4.2).

### D.2 The measures

A *crossing* is one entry into the core and its return (B.7). Counts are from the designs (*reasoning*) unless a figure is cited.

| Measure | H1, domain tree | Flat | Freely named handlers | Fluke |
|---|---|---|---|---|
| An application's call to its guest kernel, round trip | 2: the call, routed to the handler as an event; the handler's call that resumes the application with the result | 0, a procedure call within the guest's domain, with no hardware isolation; the application cannot be a separate domain | 2, as H1 | 2 per IPC round trip; each layer that interposes on the protocol adds a round trip (§4.3) |
| A page fault fixed by the guest kernel | 2 if the map and the resume are one batched call (part F), 3 otherwise | not applicable to an application inside the guest; a fault of the guest itself goes to the initial domain or destroys it | as H1 | 3: the fault IPC to the parent, its remap, its reply (§4.2.1) |
| A core call by an application | 1 | 1 | 1 | 1, whatever the depth (§4.2) |
| Figures with machine and date | none of this project's; L4Linux has the structure (below) | none | seL4's are not cited here | below |
| Part L's guests (B.7) | all: a microkernel guest's servers and applications are child domains, and a compatibility domain's calls go to its handler | a microkernel guest cannot isolate its servers in hardware, so part L step 2 cannot be expressed | all, if guests may create domains, which gives H1 without the default | all but binary compatibility, which the paper does not describe |
| Core object types and operations added beyond H3's domain | none; in the domain, a parent link and a handler; operations create, destroy, set handler, read and write context, resume | none; create and destroy, for the initial domain only | as H1, with a handler that may be any domain | several types, each with create, destroy, move, reference, get-state and set-state, plus type-specific operations (§4.2, Figure 7) |
| Destroying or revoking a subtree | one stepped revoke of the memory range the child was built from (C.5) | per domain; no subtree | the same as H1, since lifetime follows the supplied memory (C.5) whatever the handler; a handler that is destroyed leaves its domains without one | the parent destroys the subtree (§3.1.1); cost not reported |

**Figures.**

- *L4Linux, 133 MHz Pentium, L4 version 2, Linux 2.0.21* (L4Linux §5.1; SOSP 1997): `getpid` took 223 cycles on native Linux, 526 on L4Linux and 753 through the trampoline; entering and leaving kernel mode cost 82 cycles natively, against "two IPCs taking 356 cycles in total" on L4Linux (§5.2, Table 2, Figure 5). Recompiling Linux was 6–7% slower than native, and the AIM benchmark averaged 8.3% slower (§5.3); "Typical penalties range from 5% to 10%" (§5.4). Running the server in a small address space, so that crossings flush no TLB, "improves IPC performance by at least a factor of 2" (§4.2).
- *Fluke, 200 MHz Pentium Pro, 128 MB* (Fluke §6; OSDI 1996): a null system call took 2.0 µs, a context switch 7.5 µs and a null cross-domain RPC 14.9 µs (Table 3). Nesting layers cost "typically 0--35%, but only on certain classes of applications" (abstract): a tracing layer that interposes on file reads cost 34% on a file-read test, and a layer that remaps memory through itself cost 1–4% per level in the kernel (§6.3).

**What reduces the two crossings.** *Reasoning*, with the sources that show each:

- One call for the handler's reply and its mapping work (batching, part F), so a fault costs 2, not 3.
- Address-space tags, so a crossing flushes no TLB: L4Linux's factor of 2 above came from avoiding flushes on a Pentium (§4.2); whether each architecture's tags (PCID, ASID) serve here is part I's question.
- A shared queue the guest kernel polls on another core, which needs no crossing (Barrelfish, B.7).
- Work the application's own library can do, as a library OS would, which needs no crossing at all. L4Linux sent even `getpid` to the server to keep Linux changes small (§4.2).

### D.3 Weighed with H3, and B.7's limits

H3 (supported in B.7) gives a domain one context per core and no core-scheduled threads, so under H1 a guest's applications are its child domains and every isolated application costs a domain object, a table and page tables, all from memory the guest supplies (C.5). The two fit (*reasoning*): H3 leaves a single place, the domain, for the parent link and the handler, and C.5's caller-supplied memory already gives H1's subtree lifetime, which Fluke names "hierarchical resource management" (§3.1.1). So H1 adds to the core a parent link, a handler and the routing in D.6, not a new object type.

B.7 recorded two limits; under H1:

- **A thread that blocks on something the core does.** While a child's fault or unrecognised call waits for its handler, the child's context on that core is stopped, and the child's other threads cannot run there. *Reasoning:* the handler can resume the child at its event entry with a "blocked" event, so the child's own scheduler runs another thread, as scheduler activations' "blocked" upcall does (Anderson et al. 1992, Table II, in B.7); that is handler policy and needs no core operation beyond resume. The exokernel's alternative, delivering hardware exceptions to the application itself (Engler et al. 1995, p. 8), would let a child see its own faults first; that is a delivery question, left to part G.
- **Fork without shared page tables.** Under H1 and H3 a POSIX domain's fork creates a child domain and maps each frame into it, copy-on-write faults coming back to the parent as events; batched maps (part F) cut the calls, but ExOS's 6 ms fork against under 1 ms on OpenBSD, "because Xok does not yet allow environments to share page tables" (Kaashoek et al. 1997, §6.1, in B.7), is the expected order of cost. Sharing page-table pages between domains would be a later operation; M4 does not fork. Recorded as a limit for a POSIX compatibility domain.

### D.4 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** H1 helps: a microkernel guest isolates its servers in hardware and handles their faults, and a crashing guest's subtree goes with it. Flat hinders: a microkernel guest cannot be one in the sense S1 means. Freely named handlers and Fluke help as H1.
- **S2, record and replay:** neutral across all four; each fault and routed call is a core crossing, so a recorder at the core sees it.
- **S3, fast server:** H1, free handlers and Fluke cost 2 crossings per call from an isolated application to its guest kernel (L4Linux: 2.4 times native `getpid`, 5–10% on whole workloads, §5.2, §5.4); flat costs none but isolates nothing. A server on S3's path can run as one domain, so the cost falls only on applications that are isolated.
- **S4, untrusted tenants:** H1 and Fluke help: a parent controls everything its children reach (Fluke's "border control", §3.2), and a child cannot change its own handler unless it holds its own domain capability with the control right. Fluke's authors note that Mach "allows a task to change its own exception port reference, potentially allowing a buggy or uncooperative task to escape the debugger's control" (§5.3); freely named handlers carry the same risk unless the right to set the handler is withheld.
- **Role 2:** no option rules out production use, hostile guests or multicore; routing is per domain and needs no shared state beyond the parent link (part I).
- **Trusted roles A to D:** no effect. Above the core, every domain trusts its ancestors, the initial domain at the top (C.4).

### D.5 Verdict

The evidence supports **H1**, with two refinements taken from the alternatives: the handler may be any ancestor, set by whoever holds the domain's capability with the control right (seL4's freedom, limited to the tree), and a domain cannot set its own handler unless given that capability (Fluke §5.3).

- *Criterion 1:* no option rules out a role-2 goal, a scenario or an M4 demonstration. Flat hinders S1 and cannot express part L step 2, but ADR 0003 lets a guest isolate its programs with the compiler, so it rules nothing out.
- *Criterion 2:* M4 needs one level, which H1 and flat both give.
- *Criterion 3:* adding a hierarchy later would change domain creation for every guest, while removing H1's ancestor restriction on handlers later breaks no guest (*reasoning*).
- *Criterion 4:* H1 has the same crossings as freely named handlers and Fluke; flat's 0 buys no isolation. The two-crossing cost stands (L4Linux, above) and is reduced by batching and address-space tags.
- *Criterion 5:* H1 adds no object type to H3's domain. Fluke adds several types with state export for each; its full state visibility serves checkpointing and migration (§3.1.2), which M3 and M4 do not need.
- *Criterion 6:* "a guest's applications are its children" is one rule a learner can follow.

### D.6 Under H1: creating a child, routing, and the fallback

**Creating a child.** *Reasoning*, with the operations named but not numbered (part F gives the convention):

1. **Create domain:** names a memory range for the domain object and its table, the table's size, and a memory range for its page tables (C.5). It returns a domain capability with every right in the caller's table. The new domain's parent is the caller, its handler is the caller, and it is stopped.
2. **Derive** into the child's table through that capability (C.7): frames, time grants carved from the parent's (C.6), interrupt sources, and anything else the child should hold. The child starts with nothing else: not its own domain capability, unless the parent gives it, so it cannot change its own handler. Everything it holds is derived from the parent's capabilities, so it is a subset by construction.
3. **Map** frames into the child's address space through the domain capability, as Fluke's parent remaps memory into a child (§4.2.1) and L4Linux's server maps pages into a process (§4.2).
4. **Write the context** (entry point, stack, argument registers) and **start** it, as seL4's thread-register calls do (manual §6.1.14).

A flag given at creation makes every call of the child go to its handler, for a compatibility domain whose own call numbers would collide with the core's (*reasoning*: under ADR 0004 call numbers do not depend on the entry instruction, so a foreign system call can look like a core call); part F fixes the flag and part L step 5 tests it.

**Routing.** A fault, or a call the core does not recognise, in domain *D* becomes an event carrying *D*'s registers and the cause (part G fixes the record; seL4 §6.2.2 and §6.2.7 carry the same contents). It goes to *D*'s handler if that domain accepts child events (it has an event queue set up to receive them); otherwise to the nearest ancestor above the handler that does. *D*'s context on that core stays stopped until the receiver resumes it (with registers changed, if it chooses), or destroys it. The walk is bounded by a maximum nesting depth fixed in the core (*reasoning*: it keeps the routing work bounded, goals-and-hardware §5; M4 needs depth 1, and the value is M3's). Limiting handlers to ancestors also rules out cycles. A pager that is a sibling is reached through the parent, at 2 more crossings, until the restriction is lifted.

**Fallback.** If no ancestor up to the top accepts the event, or *D* has no handler, *D* is destroyed in E.5's units: its contexts are stopped; each memory range in its table is revoked, which destroys its child domains and the objects made from it, and then deleted; every other capability in its table is deleted (C.3, so what it passed on survives under its parent's capabilities) and its mappings removed; its time grants go last; and its table, domain object and page-table pages return to the ranges they came from (C.5); all in bounded, restartable steps charged to *D*'s own remaining grants (*reasoning*; part E bounds the steps). This combines *Failure and restart* option B, delivery to a handler (seL4 manual §6.2), with option A as the fallback, as Nemesis kills a domain that misses its revocation deadline and reclaims its frames (Hand 1999, §6.2), both in [goals-and-hardware](goals-and-hardware.md#failure-and-restart); seL4 instead pauses a thread with no handler for good (manual §6.1.13.1). The initial domain has no ancestor, so a fault in it destroys everything above the core; it is trusted for that reason (C.4).

**Part D in one sentence** (routing and the memory return are spike property P5): a fault or unrecognised call in a domain goes to its handler, or, if the handler does not accept child events, to the nearest ancestor above it that does, within the depth limit; if none does, the domain is destroyed, its memory ranges revoked and its other capabilities deleted, and its memory returned to its supplier.

## E. Revocation

Sources new in part E, each read on 2026-12-06 and cited by section: Blackham, Shi and Heiser, ["Improving Interrupt Response Time in a Verifiable Protected Microkernel"](https://trustworthy.systems/publications/nicta_full_text/5391.pdf), EuroSys 2012, cited as "Blackham 2012"; Nevill, ["An Evaluation of Capabilities for a Multikernel"](https://barrelfish.org/publications/nevill-master-capabilities.pdf), ETH Zurich Master's Thesis 46, 2012, cited as "Nevill"; Nelson et al., ["Hyperkernel: Push-Button Verification of an OS Kernel"](https://unsat.cs.washington.edu/papers/nelson-hyperkernel.pdf), SOSP 2017, cited as "Hyperkernel"; Hand, ["Self-Paging in the Nemesis Operating System"](https://www.usenix.org/legacy/events/osdi99/full_papers/hand/hand.pdf), OSDI 1999, cited as "Hand 1999"; the seL4 source at commit `1552ac299c50fa8eaa8a4cee5fec9ab0e5f8935b`, read for the behaviour of its revoke (log, "seL4 revoke at commit"). The seL4 manual is still 17.0.0.

### E.1 The options, and which combination

*Revocation* in [goals-and-hardware](goals-and-hardware.md#revocation) lists A (visible, then an abort protocol), B (ask with a deadline, then kill), C (revoke over a derivation tree without asking), D (no forced revocation) and E (sweeping tagged capabilities). What the sources do with a holder that does not give a resource back:

- **Exokernel, take and tell.** A revocation request ("please return a memory page") can become an imperative ("return a page within 50 microseconds"); if the library OS does not comply, the exokernel "simply breaks all existing secure bindings to the resource and informs the library operating system", records the loss in a repossession vector and raises a "repossession" exception (Engler et al. 1995, p. 6). Killing the library OS was rejected "because we believe that most programmers have great difficulty reasoning about hard real-time bounds" (p. 6). A few pages are never repossessed (p. 6).
- **Nemesis, deadline then kill.** The frames allocator asks a domain to "release k frames by time T"; "If these are not all unused, or if the application fails to reply by time T, the domain is killed and all of its frames reclaimed"; guaranteed frames are "immune from revocation in the short term" (Hand 1999, §6.2).
- **seL4, revoke without asking.** `seL4_CNode_Revoke()` deletes every derivation-tree child of a capability and keeps the capability itself (manual §3.2).

**Lean: C is the core's one revocation mechanism; A and B are policies a granting domain builds on it.** *Reasoning:*

- The core holds no allocation policy (A.2, `AllocFrame` dropped), so it never decides on its own that a resource must come back; the domain that granted it does. A revoke is a call by the holder of the source capability, as in seL4.
- Asking first, waiting for a deadline and then forcing are steps of that domain's policy, built from a notify and a shared frame (E.2). The core supplies the forced step (the revoke, E.3) and the telling (E.6).
- D is rejected: it "rules out taking resources back from a hostile guest short of destroying it" (S4, the entry's table), and destroying is itself a revoke here (C.5). E is not buyable (same entry).
- No guaranteed floor in the core. The exokernel's few pages and Nemesis's guaranteed frames are promises by an allocator with admission control (Hand 1999, §6.2); here any ancestor can revoke what it granted, and every ancestor is already in a domain's trusted base (D.4, C.4). A floor is a promise a granter may make and keep in its own policy (*reasoning*).

### E.2 Visible revocation, then forced

*Reasoning*, the lean, as version 0:

1. **Request.** The granter writes a request into a frame it shares with the holder (which slots, or how much, and by when) and notifies it (part H). The holder learns of it as a notify event (part G). The granter can name the holder's slot because it chose that slot when it derived into the holder's table (C.7). Nemesis's frame stack, a list of frames ordered by how willing the domain is to lose each, kept where the allocator can read it (Hand 1999, §6.2), is a convention a guest may adopt in the same frame; the core does not read it.
2. **Compliance.** The holder deletes the capabilities (C.3) or answers that it has. A delete is one call per capability; batching is part F's.
3. **Deadline.** The granter keeps its own deadline; it needs a time source and a wake-up, which part G provides (slice events, timer).
4. **Forced.** At the deadline the granter revokes (E.3): exokernel-style, the holder loses the capabilities and is told (E.6), and keeps running. Or the granter destroys the holder (E.5), Nemesis-style, if it holds the holder's domain capability with the control right, which a parent does (D.6).

The choice between taking and killing is the granter's, per grant. *Reasoning:* the exokernel's objection to killing (hard real-time bounds, p. 6) and Nemesis's reason for it (a domain that misses T is not keeping its contract, §6.2) are both policy arguments, and part D's handler and fallback already give a parent both tools. A.2's "revoke request" row (transcript line 534) is therefore a message between guests, not a core event.

### E.3 Revocation in bounded, restartable steps

seL4 makes a long operation restartable: "simply re-executing the original system call will continue the operation", with any state kept in the objects, not the thread (Blackham 2012, §2.1), which rests on "incremental consistency", composite objects added and removed one component at a time (§2.1); each preemption point needs the proof updated, sometimes with a weaker invariant (§2.2). Its revoke deletes one descendant per loop iteration and calls a preemption point after each (log, "seL4 revoke at commit"). Hyperkernel leaves derivation-tree revoke out because it "involves potentially unbounded loops over recursive data structures" (Hyperkernel §4.4). Barrelfish across cores requires that "once a revoke has been successfully initiated, that revoke must continue to completion", while partial views are allowed if invariants hold (Nevill §2.4).

**Lean.** *Reasoning:*

- **A unit of work** is one delete of a descendant of the revoke target *X*: the first child of *X* is deleted, its own children are spliced into *X*'s child list in its place (C.3), its one mapping is removed with the TLB entry for it (C.1; on other cores, part I), and a carved part returns to its parent (C.3). Each unit leaves the tree consistent; its work is fixed only once C.3's open item on parent links is settled. Destroying a domain object adds units of its own (E.5).
- **A step** is one revoke call. It does at most *B* units, *B* a constant fixed in the core (M3's value), and returns "not finished" when units remain; the caller re-issues the same call. Unlike seL4, whose preemption point returns only once enough work is done *and* an interrupt is pending (log, "seL4 revoke at commit"), the step stops at *B* whatever the interrupts: the work per crossing is then bounded without depending on interrupt timing, and what a step does is a function of the table alone, which a recorder (S2) need not capture.
- **State between steps** is one mark on *X*'s slot, "revoke in progress", and the tree itself: the next unit always takes *X*'s first child. No continuation is kept, as in seL4.
- **Cost** is charged to the caller's running grant, step by step (C.6).
- **The holder's own delete of *X*** while it is marked is refused with an error; otherwise its descendants would be re-attached to *X*'s parent unrevoked and the revoke lost. seL4 lists this case, the revoke target's storage deleted during the revoke, as one of two in which a revoke "may only partially complete" (manual §3.2). A delete of *X* by an ancestor's revoke or by destruction (E.5) still proceeds, and the descendants it re-attaches stay under that ancestor's revoke.

### E.4 A derive made between two steps: refused or swept

Between two steps the holders of *X*'s descendants run, and may derive from them. Nevill shows the race: "a copy and revoke may be ordered such that the copy occurs between two steps of a revoke, leaving a capability in the system that should have been deleted by the revoke operation" (Nevill §2.1, Figure 2.3). The two answers:

- **Swept.** The derive succeeds and a later step deletes the new capability. seL4 does this: its revoke re-reads the target's next entry in the derivation list on every iteration, and a new capability is inserted directly after its source, so one derived below the target between steps lies in the range the re-issued revoke deletes (log, "seL4 revoke at commit"). Nevill permits the same across cores: a retype whose results "are deleted by the revoke once created" breaks no invariant, and the client "must be able to handle unexpected deletion" (Nevill §3.1, Figure 3.1). The cost: a revoke finishes only once derives below *X* stop. *Reasoning:* a hostile holder deriving in a loop below *X*, on another core or in its own slices, can keep a re-issued revoke from finishing; whether this happens on seL4 in practice was not looked for (*unverified*).
- **Refused.** The derive fails with an error while the revoke is unfinished. Blackham 2012 uses the same idea for endpoint deletion: "Forward progress is ensured by deactivating the endpoint at the beginning of delete operations", so no thread can start another operation on it (§3.3); for badge removal the kernel records the last waiting thread at the start, "so that new waiting clients do not affect the execution time of the original operation" (§3.4).

**How a derive knows it is below a revoke.** *Reasoning:* the mark is on *X* only, so the derive walks the parent links of its source up to the root, refusing if it meets a marked slot. Marking each descendant as the revoke reaches it does not close the race: a derive from a descendant not yet marked adds another unmarked one. The walk is bounded by a **maximum derivation depth** fixed in the core, a derive past it failing; this is a new constant beside D.6's nesting depth (M3's value), and it limits how deep guests can delegate. seL4 bounds ordinary capabilities to "one level of derived capabilities", while untyped copies "always create children" and so derive deeper (manual §3.1.5).

**Decision: refused**, *reasoning*, on the decision criteria numbered as in B.7 and D.5: (1, whether a scenario or role-2 goal is ruled out) neither rules out a scenario, but swept lets a hostile holder delay forced revocation without bound, which weakens S4's "needs no cooperation"; refused gives the forced path of E.2 a finish the granter can count on. (3, the cost of changing later) A later move from refused to swept only turns errors into successes, while swept to refused breaks guests that derive during a revoke. (5, what keeps verification possible) Refused makes completion a property of the tree at the start: no descendants are added, each unit deletes one, so *N* descendants at the start take at most ⌈*N*/*B*⌉ steps that make progress, a bound a host test or a proof can state; swept needs an assumption about other domains. The cost is the ancestor walk per derive, bounded by the depth limit (4, crossings: none added).

**The sentence the spike implements (P2, P6):** while a revoke of capability *X* is unfinished, a derive whose source is *X* or a descendant of *X* (found by walking parent links, at most the maximum derivation depth, to a slot marked "revoke in progress") is refused with an error and changes nothing, and derives from any other capability and deletes of any capability but *X* proceed as usual; so a re-issued revoke always completes within ⌈*N*/*B*⌉ steps that make progress, *N* being the number of *X*'s descendants when the revoke started. On one core every step makes progress; under multicore structures B and C a step may return *not finished* having done nothing (I.6), so the bound counts only the steps that delete at least one descendant.

*Reasoning*, for P2: a refused derive leaves the table as the reference model's single revoke at the completion point leaves it, since that revoke deletes the same derive's result and anything derived from it, and returns its carved part. The spike tests this.

### E.5 Destroying a domain is a stepped revoke

C.5 made a child's lifetime the memory it was built from: revoking that memory range destroys the child and everything it made, in bounded steps. D.6's fallback destroys a faulting domain with no handler in bounded, restartable steps. Both are the same operation (*reasoning*, the lean):

- **The trigger.** A unit that deletes a domain object's original capability (the one create domain returned, a child of the memory range, D.6) begins destroying the domain; a copy of the domain capability is just deleted. A destroy call by a holder of the control right does the same.
- **The units of a destruction**, in order: stop the domain's contexts and mark it "being destroyed", after which a derive *into* its table through an insert capability (C.7) is refused, so its table only empties; for each memory range in its table, revoke it and then delete it, which destroys the child domains and objects made from it; delete every other slot, which re-attaches what the domain passed on to its parent's capabilities (C.3) and removes each mapping; time grants last, since they fund the steps below; then free the table, the domain object and the page-table pages into the ranges they came from (C.5). Memory ranges are revoked rather than deleted because C.3's re-attachment would otherwise let the domain's children outlive it, against D.6.
- **Restart.** The mark on the domain is the state; each further revoke step of the range, or destroy call, continues it.
- **Who pays.** A parent's revoke or destroy is charged to the parent (C.6). D.6's fallback has no caller: the core runs destruction steps in the dying domain's own slices, charged to its own grants (D.6), and if none remain it is left stopped, and the next revoke of an ancestor's range or destroy call finishes it.
- **Freed memory** is not cleared in the revoke; it is cleared when next made into an object or frame, as seL4 clears objects on creation in steps (Blackham 2012, §3.5).

Under refused (E.4), a destruction's unit count is fixed at its start too: the domain cannot run, nothing can be inserted into its table, and nothing can be derived below the range being revoked.

### E.6 What a domain is told

- **On a request:** a notify event and a record in a shared frame, from the granter (E.2); part H fixes the record's form, part G the event's.
- **On a forced revoke:** for each capability a unit deletes from a domain's table, other than the caller's own, the core appends a **revoked** event naming the slot to that domain's event queue, if it has one. If the queue is full, it sets the queue's overflow mark and the domain reads its table to find what is gone (*reasoning*; part G fixes the record and the overflow). This is the exokernel's repossession vector and exception (Engler et al. 1995, p. 6) as per-slot events. Events per step are at most *B*, so telling stays within the step's bound. Without the event, a domain whose frame was unmapped would learn of it by a fault, and under D.6 its fault goes to its handler, not to itself.
- **On destruction of a child:** the parent's slot holding the child's domain capability is emptied by the destruction, and the parent gets the revoked event for it.
- **To the caller:** "not finished" until the last step, then success; a refused derive returns its own error. The errors are part F's.

### E.7 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; a misbehaving guest loses resources without being killed, or is destroyed, at its granter's choice.
- **S2, record and replay:** neutral; requests and revoked events are inputs to record, as the *Revocation* table says of A and C, and step results do not depend on interrupt timing (E.3); a deadline depends on timing, which is recorded.
- **S3, fast server:** neutral; no upcall on the data path unless a granter revokes, and the ancestor walk adds bounded work to each derive.
- **S4, hostile tenants:** helps; forced revocation needs no cooperation and, under refused, cannot be delayed by derives.
- **Role 2:** the per-step bound serves the verification of goals-and-hardware §5 (bounded work per call, Hyperkernel §4.4). Across cores, a mark set on one core must be seen by a derive on another before the derive's walk passes it, and each unmap needs a shootdown; Barrelfish needed an ownership model for this (Nevill §2.1). That is part I's; the spike is single-threaded and shows nothing about cores.
- **Trusted roles A to D:** no effect.

### E.8 Part E in one sentence each

The spike implements these three, with C.8:

- **Revoke step:** a revoke call deletes at most *B* descendants of its target, each by deleting the target's first child and splicing that child's children into its place, and returns "not finished" while descendants remain; re-issuing it continues from the tree as it stands.
- **Between steps:** the sentence in E.4.
- **Delete of the target:** refused while its revoke is unfinished, unless done by an ancestor's revoke or a destruction; the spike has no destruction of capability tables, so it implements the refusal and the ancestor's revoke only.

Not implemented by the spike:

- **Destroy:** a domain is destroyed in the same units, its memory ranges revoked, its other slots deleted, its time grants last; the spike models only the return of a domain's memory ([spike README](../../spikes/capability-model/README.md#not-modelled), "Not modelled").

## F. Calls and the register convention

Sources new in part F, read on 2026-12-07: Barham, Dragovic, Fraser, Hand, Harris, Ho, Neugebauer, Pratt and Warfield, ["Xen and the Art of Virtualization"](https://www.cl.cam.ac.uk/research/srg/netos/papers/2003-xensosp.pdf), SOSP 2003, cited as "Xen 2003", read with `pdftotext`; and, from `reference/text/`, `intel-sdm` 325462-093, `amd-apm` (Vol. 3, publication 24594 Rev. 3.39), `arm-arm` DDI 0487 M.d, `riscv-isa-manual` 20261127, `x86-64-psabi` 1.0, `arm-aapcs64` 2026Q3, `riscv-psabi` 1.0 and `riscv-sbi` 3.0. The spike's results are cited by their `log.md` entries (2026-12-07). Operations are named, not numbered; numbers, Rust types and constants are M3's.

### F.1 The register convention per architecture

| Architecture | Entry instruction | Call number | Arguments (6) | Results (2) | Registers the entry instruction changes | Error return |
|---|---|---|---|---|---|---|
| x86_64 | `SYSCALL` from ring 3, "Fast call to privilege level 0 system procedures", entering at `IA32_LSTAR`; `#UD` unless `IA32_EFER.SCE` is 1 (`intel-sdm` Vol. 2B, SYSCALL, Description and Operation; `amd-apm` Vol. 3, SYSCALL) | RAX: "The number of the syscall has to be passed in register %rax" (`x86-64-psabi` §A.2.1 item 3; §A.2, Linux's kernel conventions, is marked "informative only", so it is cited here as precedent, not as a rule for this core); RAX passes no argument (Figure 3.4) | RDI, RSI, RDX, R10, R8, R9, the "kernel interface" sequence (§A.2.1 item 1); "System-calls are limited to six arguments" (item 4) | RAX status, RDX value: the "1st return register" and "2nd return register" (Figure 3.4) | RCX and R11: SYSCALL loads RCX with the address of the next instruction and R11 with RFLAGS (`intel-sdm` Vol. 2B, SYSCALL, Operation, the `CR4.FRED = 0` branch; `amd-apm` Vol. 3, SYSCALL, "The current value of RFLAGS is saved in R11."); SYSRET reads them back, "loading RIP from RCX and loading RFLAGS from R11" (`intel-sdm` Vol. 2B, SYSRET) | status in RAX (*ok*, *not finished*, or a named error), value in RDX |
| aarch64 | `SVC #0` at EL0; "This instruction causes an exception to be taken to EL1", recorded in `ESR_EL1` with EC 0x15 "and the value of the immediate argument" (`arm-arm` §C6.2.466); from EL0 taken to EL1 if `HCR_EL2.TGE` is 0 (§D1.4.9, RTNSNV) | X8, the "Indirect result location register (Caller-saved)", not a parameter register (`arm-aapcs64` §6.1.1, Table 2) | X0 to X5, from the "Parameter/result registers (Caller-saved)" r0 to r7 (§6.1.1, Table 2) | X0 status, X1 value; r0 to r7 also "return result values from a function" (§6.1.1) | none of X0 to X30: exception entry writes `SPSR_EL1`, `ELR_EL1`, `ESR_EL1` and PSTATE (`arm-arm` §D1.4.2, RDQXFW); `ELR_EL1` holds "the address of the instruction that follows" the SVC (§D1.4.1.5, RDKWPP) | status in X0, value in X1 |
| riscv64 | `ECALL` in U-mode, which raises an environment-call-from-U-mode exception "and performs no other operation" (`riscv-isa-manual` Vol. II §3.3.1), cause 8 in `scause` (§4.1.8), delegated to S-mode by firmware ([privilege-model](privilege-model.md) §4, measured there); "The EEI will define how parameters for the service request are passed" (Vol. I §2.1.8) | A7, as the SBI puts its extension ID in a7 (`riscv-sbi` Chapter 3); an argument register in `riscv-psabi` §1.1, Table 1 | A0 to A5, as the SBI's "a0 through a5 contain the arguments" (`riscv-sbi` Chapter 3); psABI argument registers a0 to a7 (§2.1) | A0 status, A1 value; a0 and a1 "are also used to return values" (`riscv-psabi` §2.1); the SBI returns its error and value pair the same way (Chapter 3) | none of x1 to x31: the trap writes `sepc` with the ECALL's own address, "not the address of the following instruction" (Vol. II §3.3.1, §4.1.7), `scause` (§4.1.8) and `sstatus.SPIE`/`SIE` (§4.1.1) | status in A0, value in A1 |

**What the call changes** (*reasoning*, the lean): a call changes the two result registers and, on x86_64, RCX and R11; every other general-purpose register, the stack pointer and the floating-point and vector state are as the guest left them. The SBI makes the same promise for its calls: "All registers except a0 & a1 must be preserved across an SBI call by the callee" (`riscv-sbi` Chapter 3). Linux on x86_64 promises it too: "The kernel clobbers registers %rcx and %r11 but preserves all other registers except %rax" (`x86-64-psabi` §A.2.1 item 2, an informative section). Preserving the rest costs the core nothing extra, since it saves a domain's whole register state when it switches domains ([privilege-model](privilege-model.md) §2 to §4, Option A, "What the core saves"). The one exception is asked for: **return from upcall** (F.4, G.5), when it succeeds, loads every register the block it names holds (below), the result registers and on x86_64 RCX and R11 included, so nothing of the caller's general-purpose registers, program counter, stack pointer or flags survives it but what the block holds; its floating-point and vector state stays as it was at the call.

**The register block, and floating-point and vector state** (*reasoning*, the lean). The register block, the layout of read context's and write context's buffer, of G.3's two save areas and of return from upcall's argument, holds the general-purpose registers, the program counter, the stack pointer and the flags, plus whatever fixed-size user state F.7's context check names (the exact list per architecture is M3's). Its size is therefore fixed per architecture, and so are the queue frame's layout and its 128-byte offsets (G.3). Floating-point and vector state is not in it, because its size is not fixed per architecture: on x86_64 the XSAVE area's size is what CPUID leaf 0DH reports "for an XSAVE area containing all the user state components corresponding to bits currently set in XCR0" (`intel-sdm` 325462-093 Vol. 1 §13.2); on aarch64 the SVE vector lengths are "IMPLEMENTATION DEFINED", between 128 and 2048 bits (`arm-arm` DDI 0487 M.d §B1.4.1, RQSVCQ); on riscv64 VLEN, "The number of bits in a single vector register", is an implementation-defined parameter of each hart (`riscv-isa-manual` 20261127 Vol. I §9.1.1). That state belongs to the context, and the core keeps it in its own memory: it saves it whenever it takes the core from the context (a slice end, G.4, or a switch of domains) and loads it back before it resumes or upcalls the context, so a guest preempted in the middle of a floating-point computation, masked or not, finds those registers as it left them. **An upcall leaves floating-point and vector registers live**, as the interrupted thread had them: a handler that uses them saves and restores them itself, as Aegis leaves all but three registers to the handler (G.3). The cost falls on the handler: its code must avoid those registers or save the ones it uses, and since return from upcall does not load them, it restores them before that call. Read and write context do not reach them in version 0, so a handler cannot inspect or set a stopped child's floating-point or vector state; adding an operation for it later, with an area sized by the processor's features, is additive and found by probe operation (F.8), like L.5's larger context block.

**Why six arguments and two results** (*reasoning*). On x86_64, RCX cannot carry an argument because SYSCALL overwrites it (above), so R10 replaces it, as the psABI's kernel sequence does (§A.2.1 item 1). The only other registers are RBX, RBP and R12 to R15, which the psABI makes callee-saved (Figure 3.4), so a call stub that used them would save and restore them on every call. Figure 3.4 also lists %r16 to %r31 as temporary registers; they are Intel APX's (§3.2.1) and exist only on processors with APX, so this count is for x86_64 without APX, which version 0 does not assume. Six is therefore x86_64's natural count, and the same count on all three keeps each operation's argument list architecture-independent; aarch64 and riscv64 leave X6, X7 and A6 unused. Two results fit every operation in F.4 (a status and one value; the count per operation is checked after F.4's table) and are the two return registers each procedure-call standard already has, so a call stub returns a two-word structure with no moves on the way out.

**Status, not a negative value.** Linux returns an error as a value "between -4095 and -1" in RAX (`x86-64-psabi` §A.2.1 item 5). *Reasoning:* a separate status register keeps the whole 64-bit value for results such as physical addresses and capability references (F.3), and is the SBI's error-and-value pair (Chapter 3).

**The entry instruction is always present.** `SVC` (`arm-arm` §C6.2.466) and `ECALL` (`riscv-isa-manual` Vol. I §2.1.8) are defined without a feature gate, so their presence on every aarch64 and riscv64 processor is an architectural argument from those sections, not product evidence. SYSCALL is listed as "Valid" in 64-bit mode (`intel-sdm` Vol. 2B, SYSCALL, opcode table), and the core must set `IA32_EFER.SCE` (same, Operation).

**FRED.** With FRED enabled, SYSCALL performs "FRED event delivery" and the handler returns with ERETU (`intel-sdm` Vol. 2B, SYSCALL, "When FRED Transitions are Enabled"); the operation that writes RCX and R11 is the `CR4.FRED = 0` branch only (same, Operation). *Reasoning:* the convention still lists RCX and R11 as changed, so a core may use SYSRET or FRED, and later switch, without changing a guest.

### F.2 Independence from the entry instruction

ADR 0004 requires that call numbers and the register convention not depend on the entry instruction, so that a later guest kind in a virtualization mode can share the ABI ([ADR 0004](../adr/0004-privilege-model.md)); such a guest would enter by VMCALL or VMMCALL, `HVC`, or `ecall` from VS-mode (cause 10) ([privilege-model](privilege-model.md) §7.3). The convention above meets it (*reasoning*, per point):

- **The number is in a general-purpose register on all three, never in an instruction field.** `SVC` carries a 16-bit immediate into `ESR_EL1` (`arm-arm` §C6.2.466); the core ignores it, and a guest writes `SVC #0`. SYSCALL and ECALL have no operand at all (`intel-sdm` Vol. 2B, SYSCALL, operand encoding "N/A"; `riscv-isa-manual` Vol. II §3.3.1).
- **The return address is the core's business.** x86_64 hands it over in RCX, aarch64 in `ELR_EL1` past the SVC, and riscv64 in `sepc` at the ECALL itself (F.1), so on riscv64 the core adds the instruction's length, 4 bytes (ECALL is in the I-type format, and the base formats "are a fixed 32 bits in length", `riscv-isa-manual` Vol. I §2.1.8, §2.1.2), before it returns or saves the context. A caller never sees it; a handler sees one convention on all three: the program counter in a child call record and in the stopped context is the address after the call instruction (G.3).
- **The changed registers are a superset.** A guest that treats RCX and R11 as changed is correct whether or not an entry instruction writes them, so the same guest code works after SYSCALL, after a FRED SYSCALL and after an entry that writes neither.
- **The core reads the call from saved state.** At the trap boundary every entry becomes the same record: the operation number and six argument words, read from the saved registers by architecture-specific code, then handled by architecture-independent code. That record is also what a shim at the trap boundary sees of each call ([shim-layer](shim-layer.md); #7).
- **One constraint carries over to a riscv64 guest in VS-mode.** The SBI is the interface between supervisor-mode software, "S-mode or VS-mode", and its execution environment, which can be M-mode firmware or "some hypervisor executing in hypervisor-mode (HS-mode)" (`riscv-sbi` 3.0 Chapter 1); "An ECALL is used as the control transfer instruction between the supervisor and the SEE" (Chapter 3). A version-0 guest runs in U-mode, and its ECALL traps to the core in S-mode (cause 8, F.1); it is not an SBI call and cannot collide with one. The collision arises only for a later guest kind in VS-mode, whose `ecall` (cause 10) reaches the core as its SBI implementation, since the hypervisor "is expected to implement the SBI for its VS-mode guest" ([privilege-model](privilege-model.md) §4, Option B, quoting `riscv-isa-manual` Chapter 5): the core must then tell a core call from an SBI call by a7 alone. The SBI's EIDs are "signed 32-bit integers" (`riscv-sbi` Chapter 3) and spread across that space: legacy extensions 0x00 to 0x0F (Chapter 5), the base extension 0x10 (Chapter 4), standard extensions at ASCII-derived values such as TIME, 0x54494D45 (Chapter 6; Chapters 7 to 20 likewise), and experimental, vendor and firmware-specific spaces 0x08000000 to 0x08FFFFFF, 0x09000000 to 0x09FFFFFF and 0x0A000000 to 0x0AFFFFFF (Chapters 21 to 23), the last "reserved for SBI implementations" (Chapter 23). The specification reserves no range for software that is not an SBI extension, and later standard extensions take new EIDs, so "numbers outside the SBI's EIDs" cannot be guaranteed by choosing values: *unverified*, and open. *Reasoning*, the options for whoever adds that guest kind: a VS-mode guest makes core calls through one EID the core holds as its SBI implementation (in the firmware-specific space, whose lower 24 bits "must match the lower 24 bits of the SBI implementation ID", Chapter 23, so it needs an implementation ID; how one is assigned was not looked for), with the operation number moved to another register, which bends ADR 0004's "same register" rule for that guest kind; or the guest kind's own ADR finds another way. Version 0 fixes nothing here; it is cheaper to settle before such a guest kind exists than after.

### F.3 Naming a capability in a call

The spike names a capability by its slot index alone, and indices are reused after a delete or a revoke, so a stale reference held by a guest can name a newer capability placed in the same slot (log, 2026-12-07, "surprise slot indices are reused after a delete or revoke"). Under C.7 the newer capability may have been put there by another domain, through an insert capability, so the guest cannot always avoid the reuse by managing its own slots.

**Lean: a capability reference is a slot index and a generation in one register.** *Reasoning:*

- Each slot holds a generation counter, incremented whenever the slot is emptied (delete, a revoke unit, destruction). A reference carries the slot's index and the generation it was created with; a lookup checks the index against the table's size, then the generation against the slot's, and fails with *stale reference* on a mismatch or an empty slot.
- **The core assigns generations; the caller chooses slots.** A call that creates a capability (derive, retype, create domain) names the destination slot's index, and the full reference comes back in the value register. Revoked events (E.6) carry full references, so a guest can match them against what it holds.
- **Reference 0 is null.** Generations start at 1 and skip 0 when they wrap, so no slot ever holds generation 0 and the reference whose index and generation are both 0 names no capability. It is the "none" value wherever a reference word is optional: the record's subject word (G.3) is 0 when the event has no subject, and **wait**'s notify target is absent when its reference word is 0, its core index word then having to be 0 too, *invalid argument* otherwise, as F.7 refuses unused bits (G.7). **Self** (below) is a different reserved value, never 0; which value is M3's.
- **The split** (for example a 32-bit index and a 32-bit generation in a 64-bit register) is M3's. C.1's point stands: a register-width reference leaves room for a multi-level table later.
- **The cost.** A generation field per slot (4 bytes at a 32-bit generation, against seL4's 32-byte slot in C.1), one comparison per lookup, and one error kind. A generation wraps after 2^32 − 1 reuses of one slot (0 is skipped), after which a reference held across all of them would name the wrong capability; that is the remaining hole, and a wider generation narrows it.
- **The alternative,** seL4's, names a slot by address with no generation (manual, Chapter 3, in C.1), leaving reuse to the guest's own slot management; under C.7's insert into another domain's table, the guest does not control every reuse.

**A reference for the caller itself.** C.2 puts mapping into a domain under that domain's **control** right, and D.6 gives a child no capability to itself. *Reasoning:* one reserved reference value, **self**, names the caller's own domain in map, unmap, derive and set insert window, and needs no capability, since mapping a frame the caller already holds into its own address space, or deriving into its own table, gives it nothing new. Control over the caller's handler and context still needs a domain capability with the control right (D.6).

**The insert window** (C.7's open risk). *Reasoning, the lean:* a domain sets a window, a first slot and a count, with **set insert window** on **self**; a derive through a domain capability that has the **insert** right but not **control** must name a destination inside the receiver's window, or it fails with *outside insert window*. A holder of **control** (a parent filling a child's table, D.6) is not limited by it. The window starts empty, so no domain receives inserts it has not asked for.

### F.4 The operations

Each row: the operation, the capabilities and rights it needs, what it returns in the value register, and its errors beyond those every operation that takes a reference can return: *bad reference* (index outside the table), *stale reference* (F.3), *wrong kind*, *missing right* and *invalid argument* (unknown flag bits, a zero count, an arithmetic overflow). Rights are those of C.2. *Reasoning* throughout, except where a part is cited.

| Operation | Needs | Returns | Errors (beyond the common ones) |
|---|---|---|---|
| **interface version** | nothing | major and minor version in one word, the minor in bits 0 to 23 and the major in bits 24 to 30 (F.8) | none |
| **probe operation** | nothing | whether the core implements a given operation number (F.8) | none |
| **derive** (copy or carve, C.3, C.8) | the source with **derive**; the destination: **self**, or a domain capability with **insert** (inside the window) or **control**; the destination slot; the rights; two range words: offset and length for a range, the budget for a time grant (the second word zero), or, when the source is a domain capability, the badge in the first word, the second zero (H.3) | the new reference | *rights exceed source*; *outside source* (a range or budget not within the source's unused part); *slot occupied*; *outside insert window*; *revoke in progress* (E.4); *too deep* (the maximum derivation depth, E.4); *being destroyed* (E.5) |
| **retype** (C.5) | a memory range with **derive**; the destination slot; a page offset in the range and a page count | a reference to the new frame range | *outside source*; *slot occupied*; *revoke in progress* (the memory range or an ancestor is marked, E.4); *too deep* (the maximum derivation depth, E.4) |
| **delete** (C.3) | holding the capability | nothing | *revoke in progress*, when the target's own revoke is unfinished (E.3) |
| **revoke** (E.3) | holding the capability | units done; status *ok* or *not finished* (F.5) | none |
| **inspect** | holding the capability; a selector word | selector 0: kind in bits 0 to 7, rights in bits 8 to 15, and in bits 16 to 63 the size (pages for a frame, device frame or memory range, ports for a port range, the budget for a time grant, in the unit of B.4's budget, which neither B.4 nor C.6 fixes and which is M3's; zero otherwise); selector 1: the kind's second field (the period of a time grant, whether an interrupt source is pending, G.6; zero otherwise) | none beyond *invalid argument* for another selector |
| **physical address** (B.2, C.2) | a frame or device frame range with **address** | the physical address | none |
| **create domain** (D.6) | a memory range with **derive** for the domain object and its table, and one for its page tables (C.5); the table size in slots, which with the domain object's fixed size sets the unused space the first range must have (C.5); the destination slot; a flag word (F.8's forward-all flag) | the new domain's reference | *no memory* (the first range has too little unused space for the domain object and a table of that size, C.5); *slot occupied*; *revoke in progress* (a memory range named or an ancestor is marked, E.4); *too deep* (the maximum nesting depth, D.6, or the maximum derivation depth, E.4) |
| **set handler** (D.6, G.5) | the domain *D* with **control**; a capability to the handler domain (or **self**); the reference, in the handler's table, of the handler's own capability to *D* with **control**, which the core keeps and puts in child fault and child call records (G.5); optionally the handler's core for delivery (I.7) | nothing | *not an ancestor* (D.6); *handler holds no control* (that reference does not name a capability to *D* with **control** in the handler's table) |
| **read context**, **write context** | the domain with **control**; a core index; a frame range (**write** to read the context into it, **read** to write it from it) and an offset | nothing | *outside source* (the register block is not within the frame range); *no grant on that core*; *running* (the context is not stopped) |
| **resume**, **stop** (D.6) | the domain with **control**; a core index | nothing | *no grant on that core* |
| **destroy** (E.5) | the domain with **control** | units done; *ok* or *not finished* | none |
| **set insert window** (F.3) | **self**, or the domain with **control** | nothing | *outside table* |
| **map** | **self**, or the domain with **control**; a frame or device frame range with each map right asked for; a page offset in the range, a virtual address, a page count, the map rights | nothing | *rights exceed source*; *rights not allowed* (below); *outside source*; *misaligned*; *not a user address*; *overlaps a mapping*; *already mapped* (one mapping per capability, C.1); *no page-table memory* (C.5) |
| **unmap** | **self**, or the domain with **control**; the frame range whose mapping is removed | nothing | *not mapped* |
| **yield** (B.5) | nothing | nothing, when the domain next runs | none |
| **return from upcall** (G.5) | a frame range with **read** and a byte offset in it, naming a register block in read context's layout (the upcall save area itself, or the guest's copy of it); it acts on the caller's own context on the current core | on success, nothing: the caller continues with every register the block holds as it holds it, the result registers included, and floating-point and vector state as at the call (F.1); on an error, the status, and the caller continues after the call | *outside source* (the block is not within the frame range); *invalid argument* (a register value F.7's context check refuses) |
| **batch** (F.6) | a frame range with **read** and **write** holding the list; an offset, a start index and a count | the index reached; *ok* or *not finished* | *outside source* (the list is not within the frame range); the failing entry's own error, with its index |
| **set event queue**, **bind interrupt**, **ack interrupt**, **set timer**, **wait**, **notify** | named here; parts G (G.3, G.4, G.7) and H (H.3) define them | | |

**Checked against F.1's six arguments and two results** (*reasoning*, counting the words each row above and parts G and H name): interface version 0, yield 0; probe operation, delete, revoke, physical address, destroy and ack interrupt 1; inspect, resume, stop, unmap, notify and return from upcall 2, and wait at most 2; set insert window, bind interrupt and set timer 3; retype (memory range, destination slot, offset, page count), set handler, read and write context, and batch 4; create domain (two memory ranges, table size, flag word, destination slot) 5; derive, map and set event queue 6. Every operation returns a status and at most one value word: a reference, the units done, the index reached, inspect's selected word, or the version word; return from upcall, when it succeeds, returns neither, since it loads every register its block holds (F.1).

Retype and create domain make a child of a memory range, so E.4's refusal below a marked capability and its depth limit apply to them as to derive; the spike models both for derive only (E.4, P2).

**Map rights per architecture.** The map rights are subsets of read, write and execute; which combinations a page table can express differs:

- x86_64: a user-mode page with a translation "may be read" whenever its protection key permits; writes need R/W 1 in every entry; fetches need XD 0 when `IA32_EFER.NXE` is 1 (`intel-sdm` Vol. 3A §5.6.1). So read alone, read-write, read-execute and read-write-execute exist, and neither write-only nor execute-only does without protection keys (*reasoning* from that section).
- aarch64: `AP[2:1]` gives EL0 read-write (01) or read-only (11) or no data access (00, 10) (`arm-arm` §D8.4, Table D8-63), and `UXN` 0 adds EL0 execute, so `AP` 00 or 10 with `UXN` 0 is execute-only at EL0 (Table D8-65); with `SCTLR_EL1.WXN` 1 a writable page is not executable (same table, "UnprivWXN"). Write-only does not exist.
- riscv64: "Writable pages must also be marked readable"; read-only, read-write, execute-only, read-execute and read-write-execute exist (`riscv-isa-manual` Vol. II §4.3.1, Table 119).

*Reasoning, the lean:* version 0 allows read, read-write, read-execute and read-write-execute on all three, and refuses write without read and execute without read with *rights not allowed*, the first because no architecture has it, the second because x86_64 does not. Allowing execute-only later turns an error into a success and breaks no guest. Whether writable pages may also be executable is a guest's policy, so the core leaves `SCTLR_EL1.WXN` 0 and read-write-execute means the same on all three.

**Changed rights** have no operation in version 0: a guest unmaps and maps again, in one batch (F.6).

### F.5 Results, long calls and where a preempted call resumes

**No call blocks** (*reasoning*, the lean). Every operation does a bounded amount of work and returns; the only calls that give up the core are yield and part G's wait, which give it up for the whole domain, as the domain asked. A guest's threads therefore never wait inside the core, which answers part F's share of B.7's limit on "a core call ... could block the context": the domain keeps the core, and its own scheduler runs another thread. Waiting for a resource is waiting for an event (part G).

**The core is not preempted inside a call.** Entry masks interrupts on aarch64 (`PSTATE.I` is set, `arm-arm` §D1.4.2, RWTXBY) and riscv64 (`SIE` is set to 0, `riscv-isa-manual` Vol. II §4.1.1), and on x86_64 when the core's `IA32_FMASK` clears IF (`intel-sdm` Vol. 2B, SYSCALL, Description). *Reasoning:* with every call bounded, an interrupt waits at most one call's bound, and the core needs no saved state for a half-done call.

**Long work is split into steps, each a call.** Revoke and destroy do at most *B* units per call (E.3, E.5), and batch at most a fixed number of entries (F.6). The status is *not finished* while work remains, and the value is the units done. The spike's `revoke_step` returns `Progress::Done(n)` or `Progress::More(n)`, *n* the units done (log, 2026-12-07, "decision names kept as the plan's"); the QEMU scenario checks the progress of three steps, two *More* then *Done*, and passed on aarch64 and riscv64 on the final spike code commit `dd1e51824dcf1278a2d666a715aebab28315d93e` (log, 2026-12-07, "done stage 5 re-verification of the spike"). The spike passes the budget as an argument; the core fixes *B* (E.3), and a guest passes none.

**Where it resumes.** *Reasoning:* the guest re-issues the same call. Between two steps the guest is ordinary user code: its slice may end and another domain run, and its own scheduler may run other threads first. The state between steps is in the core's objects, never in the calling thread: the revoke mark (E.3), the destruction mark (E.5), and for a batch the start index the guest passes back. seL4 resumes its long operations the same way: "simply re-executing the original system call will continue the operation" (Blackham 2012, §2.1, in E.3). The alternative, the core rewinding the guest's program counter to the entry instruction so that the re-issue happens without the guest seeing it, needs an instruction-specific rewind (F.2) and takes the choice of what to run between steps from the guest's scheduler; it is not taken.

### F.6 Batching and the list format

Xen 2003 batches page-table updates: one hypercall carries a set of page-table updates, in which "Xen validates and applies a list of updates, returning control to the calling domain when this is completed" (§3.1); guests "locally queue updates before applying an entire batch with a single hypercall" (§3.3.3); and XenoLinux could "amortize each hypercall across 2048 updates (the maximum size of its batch buffer)" when creating page tables (§4.2; on a Dell 2650 dual processor 2.4GHz Xeon server with 2GB RAM, §4). In this design a page fault fixed by a guest kernel costs 2 crossings, not 3, if the map and the resume are one call (D.2).

**Lean: one batch operation over a list in a frame.** *Reasoning:*

- **The list** is an array of fixed-size entries in a frame range the caller holds with **read** and **write**, named by the capability and a byte offset, a multiple of 64, never by a virtual address (F.7). The call's arguments are the frame range, the offset, the start index and the count.
- **An entry** is eight 64-bit words, 64 bytes: the operation number, its six arguments as in registers, and one word the core writes with the operation's value result. An entry is the register convention laid out in memory, so a guest's call stub and its batch builder share one encoding.
- **What may be batched:** every operation of F.4 whose work per entry has a bound the core fixes, so that the batch's bound per call (below) bounds the call: derive, retype, delete (only if C.3's open item gives it a fixed bound), inspect, physical address, set handler, read context, write context, resume, stop, set insert window, map, unmap, notify (bounded by G.3 item 3's attempt limit), set event queue (G.3), bind interrupt and ack interrupt (G.4, each a fixed amount of work), and return from upcall, as the last entry only (G.5): it does not return to the caller, so the batch ends there with the entries before it done, and in any other position it fails with *invalid argument*. Map's and unmap's work grows with the pages they cover, and the batch's bound counts entries, not pages; whether a batch entry's page count is capped is M3's (*reasoning*). **Not batched**, each for a reason (*reasoning*):
  - **revoke** and **destroy**: each is itself stepped and re-issued (E.3, E.5), so an entry would need its own *not finished* inside the batch's;
  - **yield** and **wait**: each gives up the core for the domain (F.5, G.7), and a batch returns to its caller;
  - **batch**: lists do not nest;
  - **create domain**: its work grows with the table size the caller chooses, since every slot of the new table must start empty; M3 may cap the table size per call and admit it, which breaks no guest;
  - **set timer**: keeping a core's alarms ordered costs work that grows with the contexts on that core (G.4);
  - **interface version** and **probe operation**: their numbers and behaviour are frozen for every version (F.8), while the batch operation's number may change until M4 (F.8) and this list is a version-0 lean, so the two stay callable without depending on either; a batch gains nothing from them, since neither changes state.
- **Order and failure.** Entries run in order. The batch stops at the first entry that fails and returns that entry's error and index; the entries before it have taken effect, and their value words are written. The guest fixes the cause and re-issues from that index, or not.
- **Bound.** A call runs at most a fixed number of entries (M3's value), then returns *not finished* with the index reached; the guest re-issues with that index as the start (F.5).
- **TLB invalidation** for unmaps in a batch may be done once at its end, but before the call returns, so a guest never sees a frame unmapped in its table and still reachable through a stale TLB entry. Xen relies on guests committing updates "immediately before a TLB flush" (Xen 2003, §3.3.3), which the core does not need to, since it does the invalidation itself. On other cores this is part I's.

### F.7 Validating what a guest passes

Nothing a guest passes is trusted. Xen 2003 validates every update: "to ensure safety, requests are validated before being applied" (§3.3.3). *Reasoning*, the rules for the core:

- **Capability references:** the index is checked against the table's size before the table is read, then the generation, the kind and the rights (F.3). Whether the processor may read beyond the table speculatively before the bounds check resolves is a leakage question for part J.
- **Integers:** offsets and lengths are checked against the capability's range with overflow checks; virtual addresses must be aligned and in the user part of the address space; flag and rights words must have no unknown bit set, so a later version can give those bits a meaning without an old guest's stray bits changing behaviour.
- **Guest memory is named by capability, not by pointer.** A buffer (a batch list, a register block for read and write context or return from upcall, an event queue) is a frame range the caller holds, with **read** to be read and **write** to be written, and a byte offset inside it. Device frame ranges are refused with *wrong kind*, since a read of a device register is not a plain memory read (*reasoning*; devices are reached through MMIO, B.1). The core reaches the frame through its own mapping of physical memory (M3's), so it never follows a guest's page tables and never takes a page fault on a guest's behalf. The cost: a guest must know which frame holds its buffer, which a guest that built its own address space does.
- **Read once.** A batch list or a context block is in memory the guest can change while the core reads it: from another core, or from another domain that shares the frame. The core copies each entry into its own memory once and validates and acts on the copy only. A change during the copy can only make the core run a different valid entry, as if the guest had written it before the call.
- **The list's capability is checked again before each entry.** An entry may delete the frame range that holds the list, and a later entry could retype the memory beneath it into a kernel object (C.5); if the core kept writing value words through the first check, it would write into that object. Re-checking the list's reference before each entry (one lookup per entry) stops the batch with *stale reference* instead.
- **A context written by write context is checked before it is run.** On x86_64, "The SYSRET instruction generates #GP(0) if the value of RCX is not canonical", and an OS that has already loaded the user stack pointer must keep that #GP handler from running on the user stack (`intel-sdm` 325462-093 Vol. 2B, SYSRET, Description). *Reasoning:* a handler could write a non-canonical program counter into a child's context, so the core checks that it is canonical when write context runs (failing with *invalid argument*), or returns to such a context through IRET rather than SYSRET; which is M3's. The other registers a guest may write (flags, segment and system state) need the same per-architecture rule, also M3's.
- **The table can change during a call only on another core** (single core: never, since no call is preempted, F.5). A derive on one core and a revoke on another are part I's question, as E.7 records.

### F.8 The ABI version, which operations exist, and calls the core does not implement

**Options in the sources.** The SBI's base extension "only contains functionality for probing which SBI extensions are available and for querying the version of the SBI", and "All functions in the base extension must be supported by all SBI implementations" (`riscv-sbi` Chapter 4); its version has the minor number in the low 24 bits and the major in the next 7 (§4.1), and its probe returns whether an extension is available (§4.4). An unsupported extension or function returns `SBI_ERR_NOT_SUPPORTED` (Chapter 3). seL4 gives its initial thread a boot information frame (manual §9.2, in C.4).

**Probing by calling does not work here.** Under D.6 a call the core does not recognise goes to the domain's handler as an event, and with no handler the domain is destroyed. So an unknown operation number never comes back as an error.

**Lean** (*reasoning*):

- **Two operations whose numbers never change once assigned:** **interface version**, returning a major and a minor number in one value word, the minor in bits 0 to 23 and the major in bits 24 to 30, as the SBI packs its own version (`riscv-sbi` §4.1) (a major change can break guests, a minor change only adds operations), and **probe operation**, returning whether the core implements a given number. M3 assigns these two numbers and they are frozen from then on, for every later version; the other numbers are also M3's but may change until M4 (ADR 0007 version 0). The interface version reads 0 until then.
- **The boot information frame** (C.4) carries the same version, so the initial domain learns it without a call.
- **A range of operation numbers the core never implements,** reserved for calls between a guest's applications and its guest kernel. Such a call always goes to the handler (D.6), and a later core version cannot take its number over. Without the reservation, a guest that picked a number for its own calls would break when a later core defined it; with H1, a guest kernel's own call interface runs over exactly this path (D.2).
- **The forward-all flag** (D.6), given to create domain: every call the domain makes, whatever its number, goes to its handler as an event, and the core executes none. It serves a compatibility domain whose own system call numbers overlap the core's, which follows from F.2: the number is in a register, so the core cannot tell a foreign call from its own. The domain then cannot call the core itself, interface version and probe included; its handler acts for it, at the 2 crossings of D.2 per call. A second entry path for core calls from such a domain (a different instruction) would tie the ABI to the instruction, against ADR 0004, so it is not offered.
- **A handler can supply a missing operation.** A call the core does not implement reaches the handler, which can emulate it for an older core; probe answers for the core only.

### F.9 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; one convention and one operation list on three architectures, operations named for what they do, and a guest learns what the core offers by probing.
- **S2, record and replay:** helps; every call is one record of a number and six words at the trap boundary (F.2), step results do not depend on interrupt timing (E.3, F.5), and the calls that also read guest memory, return from upcall and write context (a register block) and batch (its list), copy what they read once (F.7), so a recorder captures that copy with the call record.
- **S3, fast server:** neutral to helps; batching cuts the crossings for mapping work (Xen 2003's 2048 updates per hypercall, F.6), and naming buffers by capability costs the guest a lookup it already has.
- **S4, untrusted tenants:** helps; every argument is validated, lists are read once, the address right and the insert window keep a tenant from learning addresses or filling tables it was not given, and generations stop a stale reference from reaching a capability given later.
- **Role 2:** the per-call bound keeps verification possible, which the design tries not to rule out ([goals-and-hardware](goals-and-hardware.md) §1); what happens when two cores act on one table is part I's.
- **Trusted roles A to D:** no effect; the convention changes nothing below the core.

### F.10 Part F in one sentence each

- **Convention:** a guest puts an operation number in RAX, X8 or A7 and up to six arguments in RDI, RSI, RDX, R10, R8, R9, in X0 to X5 or in A0 to A5, enters by SYSCALL, `SVC #0` or ECALL, and gets a status and a value back in RAX and RDX, X0 and X1, or A0 and A1; the call changes no other register except RCX and R11 on x86_64, and return from upcall, on success, replaces every register its block holds (F.1).
- **References:** a capability is named by a slot index and a generation; a stale reference fails, and **self** names the caller's own domain.
- **Long calls:** revoke, destroy and batch return *not finished* with their progress, and the guest re-issues the call; no call blocks and none is preempted.
- **Batching:** a list of 64-byte entries, each an operation in its register layout plus a value word, in a frame the caller names by capability, copied entry by entry and run in order until one fails.
- **Version:** interface version and probe operation have numbers M3 assigns and then freezes for every version; a reserved range goes always to the handler; a forward-all domain's calls all go to its handler.

## G. Events and faults

Sources new in part G, read on 2026-12-07 with `pdftotext`: none new as documents. Re-read for events: the seL4 manual 17.0.0 (Chapters 4 to 6, §8.1); Engler et al. 1995 (pp. 7 to 10, 13); Kaashoek et al. 1997 (§5.1, §5.2, §9.1, §9.3); Xen 2003 (§2.1, §3.1 to §3.3); Hand 1999 (§6.3 to §6.5, §7.1); Baumann et al. 2009 (§4.5, §4.6, §5.2, §5.4); Anderson et al. 1992 (Table II). From `reference/text/`: `intel-sdm` 325462-093, `arm-arm` DDI 0487 M.d and `riscv-isa-manual` 20261127, for the counters guests can read. Operations are named, not numbered, as in part F.

### G.1 What reaches a domain

The options are those of *Calls, events and interrupt delivery* in [goals-and-hardware](goals-and-hardware.md#calls-events-and-interrupt-delivery): delivery by A (synchronous calls with protected control transfer), B (events and rings with a notify call) or C (polling); interrupts by a (the core turns them into events), b (direct to the guest, ruled out by [ADR 0004](../adr/0004-privilege-model.md)) or c (downloaded handlers). What each source delivers:

- **Aegis** delivers four kinds of events: "exceptions, interrupts, protected control transfers, and address translations" (Engler et al. 1995, p. 8). Timer interrupts "denote the beginning and end of time slices" and go to separate start-of-slice and end-of-slice entry points (pp. 7, 8).
- **Xok** gives "explicit notification of the beginning and the end of a time slice" (Kaashoek et al. 1997, §5.1, in B.4), and wakeup predicates, downloaded expressions the kernel evaluates "when an environment is about to be scheduled" (§5.1).
- **Xen** sends notifications "by updating a bitmap of pending event types and, optionally, by calling an event handler specified by the guest OS" (Xen 2003, §2.1). Each guest "can program a pair of alarm timers", and "Timeouts are delivered using Xen's event mechanism" (§3.3.2).
- **seL4**: "Interrupts are delivered as notifications"; the source is not delivered again until the driver calls `seL4_IRQHandler_Ack()`, which "informs the kernel that the userspace driver has finished processing the interrupt and the kernel can send further pending or new interrupts" (manual §8.1). Faults go to an exception handler, "delivered in such a way as to imitate a Call from the faulting thread" (§6.2).
- **Nemesis** sends a memory fault "to the faulting domain" as an event; an event transmission "involves a few sanity checks followed by the increment of a 64-bit value" (Hand 1999, §6.3, §6.4).

**Lean: nine event kinds, in seven rows**, *reasoning* unless cited:

| Kind | Cause | Subject named in the record |
|---|---|---|
| **interrupt** | a source bound to this context (**bind interrupt**, G.4) fired | the interrupt source |
| **timer** | this context's alarm (**set timer**, G.4) expired | none |
| **slice start**, **slice end** | the core began, or took back, this context's slice (B.5, B.6) | the time grant |
| **notify** | another domain's **notify** (H.3) raised a bit in this context's notify word; written only when the word goes from zero to non-zero, or, if the core's run of attempts at the OR failed, when no earlier record flagged *unpublished* is still unread (G.3 item 3, G.6) | none; the bits are in the word, or in a record flagged *unpublished* (G.3 item 3) |
| **fault** | this domain's own fault, if it handles its own (G.5) | **self** |
| **child fault**, **child call** | a fault or an unrecognised call in a domain below, routed here (D.6, G.5) | the receiver's reference to that domain, or to its own child on the path (G.5) |
| **revoked** | a unit of someone's revoke deleted a slot in this table (E.6) | the deleted slot's reference |

A revocation request is a message between guests over a shared frame and a notify (E.2), not a core event, so it has no kind here.

### G.2 Delivery: ring, upcall, polling

The sources combine the three. Xen records the event and then, optionally, calls the guest's handler (§2.1), and the guest may hold the callback off (§3.1, G.3). Aegis dispatches an exception by saving "three scratch registers into an agreed-upon 'save area'", loading the cause, and jumping "to an application-specified program counter value" in user mode, in 18 instructions and 1.5 µs on a DECstation5000/125 (Engler et al. 1995, p. 8). seL4 notifications are polled or waited on: Wait blocks while the word is zero, Poll does not (manual §5.2). Barrelfish polls shared memory, and "a dispatcher awaiting messages on URPC channels will poll those channels for a short period before blocking" (Baumann et al. 2009, §4.6); with sleep and wake-up costing about 6000 cycles, polling for as long as that bounds the overhead at twice it (§5.2).

**Lean: B with polling allowed, and a for interrupts.** *Reasoning:*

1. The core writes every event as a record into the domain's **event queue**, a ring in a frame range the domain names (G.3).
2. The core sets the queue's pending flag. If the context's **upcall mask** is clear, the core then upcalls: it saves the interrupted registers in the queue frame's upcall save area (the register block of F.1; floating-point and vector state stays live, F.1), sets the mask, and enters the domain at its event entry point (G.3). The save area is valid only while the mask stays set, and the interrupted context is resumed by **return from upcall**, one crossing (G.5 item 1). If the mask is set, it does not upcall (G.4). The order of these accesses is G.3's ordering item 4.
3. The domain may read the ring at any time without a crossing, which is polling, and may give up the core until an event arrives with **wait** (G.7).

Interrupts are always taken by the core and become events (option a). Option b would need a guest to own the hardware interrupt, which ADR 0004 forbids. Option c is rejected on the Xok authors' own evidence: "Downloaded interrupt handlers are of questionable utility on exokernels", since their second benefit, "fast upcalls to unscheduled processes", "does not require downloading code, only an upcall mechanism" (Kaashoek et al. 1997, §9.3).

Option A's synchronous transfer is part H's question.

### G.3 The event queue and the event record

**Set event queue** (*reasoning*, the lean): needs **self**, or the domain with **control**; a core index; a frame range with **read** and **write**, and a byte offset in it, a multiple of 128; an event entry point, a virtual address in the domain; and a flag word, whose bits 0 to 5 hold the base-2 logarithm of the record count (so the count is a power of two), at most 31, since the producer and consumer indices count modulo 2^32 (below) and a ring of 2^32 records would look the same full as empty; a larger value fails with *invalid argument* (F.7); and whose bit 8, the one version-0 flag, asks for the domain's own faults (G.5); every other bit must be zero (F.7). It fails with *outside source* if the queue (the 64-byte header, both save areas and the 2^k records) does not fit in the frame range from the offset, and with *not a user address* if the entry point is not in the user part of the address space (F.7). That is six argument words, F.1's limit: the record count is packed into the flag word rather than passed alone, so the byte offset stays and the queue is named like every other buffer, by a frame range and an offset (F.7). It replaces any earlier queue for that context. The frame range is named by capability, not by pointer, so the core writes records through its own mapping and never takes a fault delivering one (F.7). It does a fixed amount of work, so it may be batched (F.6).

**The queue frame**, version 0 (*reasoning*; sizes are leans, M3 may change them before M4):

| Part | Size | Written by | Meaning |
|---|---|---|---|
| notify word | 8 bytes, first, so it is aligned for an atomic OR | core ORs bits in, in at most *N* attempts (item 3), guest swaps it to zero | the notify badges received (H.3), except bits the core holds unpublished after a failed run (item 3) |
| producer index | 4 bytes | core, by a release store only | count of records written, modulo 2^32; a published copy of the index the core keeps in its own memory (item 2), never read back by the core |
| consumer index | 4 bytes | guest | count of records consumed; the core reads it once per delivery (F.7) and treats a value that makes the ring look over-full as "full" |
| overflow mark | 4 bytes | core sets, guest swaps it to zero | at least one record was dropped since the guest last cleared it (G.6) |
| upcall mask | 4 bytes | guest; core sets it on upcall | non-zero: do not upcall (G.4) |
| pending flag | 4 bytes | core sets with release, guest swaps it to zero with acquire | an event was delivered since the guest last took the flag (ordering item 4) |
| reserved | to 64 bytes | | zero |
| upcall save area | fixed per architecture, in read context's register block layout (F.1) | core | the registers of the context the last upcall interrupted; valid only while the mask stays set (G.5) |
| masked save area | fixed per architecture, in the same layout | core | the registers of a context preempted while masked (G.4) |
| records | count × 128 bytes | core | the ring |

Two save areas are needed because a slice can end while the upcall handler runs with the mask set: if it reused the upcall save area, the core would overwrite the interrupted thread's registers while the handler still needs them (*reasoning*). The upcall save area is overwritten by the next upcall, which can come as soon as the mask is clear, so a handler that will clear the mask (G4) before it resumes the interrupted thread must first copy the save area into its own memory, while the mask is still set (G.5 item 1; *reasoning*). Aegis saves only three registers and leaves the rest to the handler (Engler et al. 1995, p. 8); Nemesis saves the full context, at 750 ns on its PC164 (Hand 1999, §7.1). Saving the whole register block is the lean, because it lets the core take the CPU back without the guest's help (G.4); floating-point and vector state is not in the block, and the core keeps it in its own memory across a preemption (F.1).

**Byte order and alignment** (*reasoning*, the lean): every layout the core and a guest share (the queue frame, the event record, the batch list, the context block and the boot information frame) is little-endian, and every field is at its natural alignment, 8 bytes for a word. The queue's byte offset is a multiple of 128 (set event queue, above) and its records start at the first multiple of 128 after the masked save area; a batch list's byte offset is a multiple of 64, the entry size (F.6). x86_64 is little-endian only (`intel-sdm` 325462-093 Vol. 1 §1.3.1). On aarch64 "SCTLR_EL1.E0E ... determines the data endianness for execution at EL0" (`arm-arm` DDI 0487 M.d §B2.9.3; §D7.3), and on riscv64 "UBE controls whether explicit load and store memory accesses made from U-mode are little-endian (UBE=0) or big-endian (UBE=1)" (`riscv-isa-manual` 20261127 Vol. II §4.1.1.3); the core runs guests with both selecting little-endian, so one layout serves all three.

**Ordering between the core and the guest** (*reasoning*, the lean; part of the interface, since guests on other cores read the queue while the core writes it, I.4). The memory models differ: x86_64 does not reorder loads with loads, nor stores with other stores except for "streaming stores (writes) executed with the non-temporal move instructions" and "string operations" (`intel-sdm` Vol. 3A §11.2.2), whose exception covers only the stores within one string operation, as "String operations are not reordered with other store operations" (§11.2.4.1); but "Reads may be reordered with older writes to different locations" (§11.2.2; §11.2.3.4). The core therefore writes records, indices and flags with ordinary stores or string operations, never non-temporal moves, since the guest's reading on x86_64 relies on store order (*reasoning*); aarch64 orders accesses only as its formal model and its barriers say (`arm-arm` §B2.3; DMB, §B2.6.2); riscv64 under RVWMO orders two accesses to different addresses only through a fence, an acquire or release annotation or a dependency (`riscv-isa-manual` Vol. I §3.1.1.3, preserved program order rules 4 to 13).

1. **Records before the index.** The core writes a record, then stores the producer index with release ordering; the guest loads the producer index with acquire ordering before it reads the records it covers. The guest stores the consumer index with release ordering after it has read the records, and the core loads it with acquire ordering, so it never overwrites a record still being read.
2. **One producer per queue at a time, and the core's own copy of the index.** Two cores can deliver to one context's queue at once (I.4). The core keeps the queue's producer index and the context's sequence number in its own memory and serialises, per queue, the choice of slot, the sequence number and the producer index (by a lock in its own memory or an atomic on its own copy; which is M3's), held for the bounded work of one delivery; it advances the index only over records already written and publishes it to the frame with a release store (item 1). It never reads the published index back and never does a read-modify-write on it, so a guest that writes it misleads only itself. The same per-queue serialisation covers **wait**'s check (unread records, the pending flag, the notify word and item 3's unpublished bits) together with the context giving up the core, and a delivery's wake-up, so a delivery between the check and the sleep finds the context waiting and wakes it: no wake-up is lost (G.7). Whether the lock is fair between cores is M3's (*reasoning*).
3. **The notify word, in a bounded number of attempts.** The core raises bits with an atomic OR that returns the old value, with release ordering, and writes a notify record only if the old value was zero (G.1, G.6); the guest takes the word with an atomic swap to zero with acquire ordering. A sender's stores to a shared frame precede its notify call, and the core's OR follows them, so a receiver whose swap sees the sender's badge also sees the message (H.2).

   The word is in memory the guest writes, and this OR is the only read-modify-write the core does on guest-writable memory (item 2 keeps the indices out of it). How each architecture does it:

   - **x86_64** has no OR that returns the old value: `LOCK OR` sets only flags, "according to the result" (`intel-sdm` 325462-093 Vol. 2B, OR, Flags Affected), so the core's fetch-OR is a loop of `LOCK CMPXCHG`, which fails whenever the word differs from the value it read, since it compares the accumulator with the destination (Vol. 2A, CMPXCHG, Operation), and so fails only after a store to the word; the passages read state no bound on how often that can repeat (*reasoning*).
   - **aarch64** has `LDSETL`, an OR that returns the old value with release semantics, only with FEAT_LSE (`arm-arm` DDI 0487 M.d §C6.2.231), which ADR 0003 lists as optional. Without it the OR is a Load-Exclusive/Store-Exclusive loop, and "it is permissible for the LoadExcl/StoreExcl loop not to make forward progress if a different thread is repeatedly doing any of the following in a tight loop: Performing stores to a PA covered by the Exclusives monitor" (§B2.12.5), whose granule may be up to 2048 bytes (same section), so stores to the mask, the pending flag or the consumer index beside the word count as well. The same passage lists, besides stores, prefetching with intent to write, data cache maintenance and TLB maintenance to a physical address the monitor covers, and allows that "The Exclusives monitor can be cleared at any time without an application-related cause, provided that such clearing is not systematically repeated"; so a run can fail with no store by the receiver at all. With FEAT_LSE, the same conditions only let software "maximize the likelihood" that such a loop makes progress (same section), which is one more reason to use `LDSETL` there.
   - **riscv64** has `AMOOR.D` (Zaamo, `riscv-isa-manual` 20261127 Vol. I §5.6), one instruction, which the manual's rationale has an implementation "guarantee ... eventually completes" (same section, a non-normative note). ADR 0003's minimum is "RV64 with S- and U-mode" and does not name Zaamo; the alternative, an LR/SC loop (Zalrsc), has no progress guarantee "if other harts or devices continue to write to that reservation set" (Vol. I §5.2.1).

   *Reasoning:* without a bound, a receiver whose contexts on other cores store to their own notify word in a tight loop could hold a sender's notify call on the x86_64 or the aarch64-without-LSE loop without end, on a core whose interrupts are masked for the call (F.5), breaking the per-call bound and letting one tenant stall another (S4). So the lean:

   - **At most *N* attempts per run** (*N* is M3's; one where the OR is a single instruction). If every attempt fails, the core ORs the badge into a word in its own memory for that context, its **unpublished notify bits**, under item 2's serialisation. It then writes a notify record with the flag *unpublished* in word 0 and all its unpublished bits in payload word 4, through C1 to C5 below, unless an earlier unpublished record is still **outstanding**; while one is, a failed run only ORs into the unpublished bits and writes no record. The core keeps, per context, the position (producer index) of the last unpublished record it wrote; that record is outstanding from when it is written until the consumer index the core loads at C1 has passed that position, counted modulo 2^32 as item 1's indices are, or until set event queue replaces the queue. A record dropped on a full ring (G.6) is not outstanding; the overflow mark covers it.
   - **Why the consumer index** (*reasoning*). The alternative, clearing the state when the guest swaps the notify word, does not work: the core does not see the swap, and the word is the one its runs are failing to write. The consumer index is a value the core already loads at C1 of every delivery, and passing the record is what the bound needs, since it shows the guest has read it. A guest that writes a consumer index past records it has not read gets more records than the bound and misleads only itself, as with item 2's indices.
   - **Publishing later.** At each later delivery to the queue, upcall or resume of the context, and core call the context makes, the core first makes one run of at most *N* attempts to OR its unpublished bits into the notify word. If the run succeeds it clears its unpublished bits and then does C3 to C5 below, as a delivery does, writing no record; an outstanding unpublished record stays outstanding, since it is still in the ring. If the run fails, the core does what a failed notify run does: it writes an unpublished record carrying the bits if none is outstanding, and nothing otherwise.
   - **The bound** (*reasoning*). At most two notify records are unread in a context's ring at a time: one written when the word went from zero to non-zero, since a guest that follows G3's order stores its consumer index past that record before it swaps the word back to zero, so the next such record can only follow its consumption; and one flagged *unpublished*, since a second is written only after the consumer index has passed the first. A fail-publish-fail cycle therefore adds no record while the last one is unread, and a receiver that sizes its ring from G.6's table does not overflow from notifies.
   - **What the guest sees.** The notify word and the notify records are both hints: a receiver ORs the payload of every record flagged *unpublished* into what it took from the word. A bit can arrive twice, in a record and later in the word, which a set of badges absorbs. Bits held while a record is outstanding reach the guest at the first publish point after it has consumed that record: its next core call, its next resume or upcall, or the next delivery to its queue makes a run that either puts them in the word, with the pending flag set (C3), or fails, finds no record outstanding and writes one carrying them. How often a run fails differs per architecture: on x86_64 only after a store to the word, by any holder of the queue frame with **write** (the guest's own swap included); on aarch64 without FEAT_LSE also with no store by the receiver at all (the monitor clearing above). Each failure costs at worst one more unpublished record or a later publish, and the sender's call stays bounded at *N* attempts.
4. **The pending flag, the overflow mark and the mask** (G.4, G.6). Each side's accesses, in program order; items 1 to 3 are the same accesses seen per pair, and this list is the whole protocol:

   *The core, delivering one event* (on any core, serialised per queue by item 2):

   - **C1.** Load the consumer index with acquire (item 1).
   - **C2.** If the ring has room, take the slot, the sequence number and the producer index from the core's own copies (item 2), write the record, and store the producer index to the frame with release (item 1). If it is full, drop the record and store the overflow mark 1 (G.6). A notify first makes item 3's run of at most *N* attempts at the OR, and reaches C1 only if the OR's old value was zero, or if the run failed; after a failed run, C1's consumer index decides whether an unpublished record is still outstanding (item 3), and if one is, the core writes no record and stops there.
   - **C3.** Store the pending flag 1 with release. The release orders C2's stores before it: a store-release orders the accesses before it in program order, not those after (`arm-arm` §B2.6.10; `riscv-isa-manual` Vol. I §3.1.1.3, rule 6), so a plain store of the flag could become visible before the producer index, and a guest could see the flag, load the index and read the old value.
   - **C4.** A full fence (below).
   - **C5.** Load the mask. If it is clear, upcall the context (G.2), through an interrupt between cores if it runs on another (I.4); the upcall is made on the context's own core, while the guest is not running there, which reads the mask again, does nothing if it is now set, and otherwise sets it (G.2), so two deliveries upcall once. If it is set, stop.

   *The guest, taking events* (its upcall handler, which runs with the mask set, or a poller):

   - **G1.** Swap the pending flag to 0 with acquire, before reading the ring. A record delivered after the swap sets the flag again, which G6 sees. A guest that read the ring first and cleared the flag afterwards would erase the flag of a record delivered in between, while its mask was set and no upcall came, and the record would wait for the next event.
   - **G2.** Swap the overflow mark to 0 with acquire; if it was 1, reread the state G.6 lists after G3.
   - **G3.** Load the producer index with acquire, read the records it covers, and store the consumer index with release (item 1); swap the notify word to 0 with acquire (item 3).

   *The guest, clearing the mask* (G.4):

   - **G4.** Store the mask 0.
   - **G5.** A full fence (below).
   - **G6.** Load the pending flag with acquire. If it is 1, set the mask again and return to G1; otherwise run on unmasked. How the guest keeps this loop and an upcall that interrupts it from both consuming the ring is its own (*reasoning*).

   **The fences.** C3 then C5, and G4 then G6, are the store-buffering pattern that all three models allow to go wrong without a fence (x86_64, §11.2.3.4 above; aarch64 and riscv64, as above): both loads could read the old values, the guest seeing no flag and the core seeing the mask set. C4 and G5 are a full fence: a locked instruction (an `XCHG` with memory is one) or `MFENCE` on x86_64 (`intel-sdm` Vol. 3A §11.2.3.9; Vol. 2B, MFENCE, Description); `DMB SY` on aarch64, since a DMB orders only the accesses its option names, `ST` ordering writes before and after and `LD` reads before, so neither orders a store before a later load, and in DDI 0487 M.d `ISH` is listed as having "the same behavior as SY" and deprecated (`arm-arm` §B2.6.2; §C6.2.150, DMB, `<option>`); `FENCE RW,RW` on riscv64, which "orders all memory operations in its predecessor set before all memory operations in its successor set" (`riscv-isa-manual` Vol. I §2.1.7; §3.1.1.3, rule 4). On aarch64 a Store-Release followed in program order by a Load-Acquire is also ordered, but "This does not apply when a Store-Release instruction appears in program order before a Load-AcquirePC instruction" (`arm-arm` §B2.6.10): C3 and C5 may replace C4 by that pair only as `STLR` then `LDAR`, a Load-Acquire (§C6.2.402; §C6.2.192), never `LDAPR`, a Load-AcquirePC (§C6.2.183), whose feature FEAT_LRCPC "enables the reordering of a Store-Release followed by a Load-Acquire to a different address" (§A2.2). On riscv64 without Zalasr, plain loads and stores carry no acquire or release annotation, and "there must be a FENCE RW,RW between the store-release and load-acquire" (`riscv-isa-manual` Appendix B.1.5). With Zalasr 1.0, which the same edition lists as Ratified, a store-release `SD.RL` "always has a release-RCsc annotation" and a load-acquire `LD.AQ` "always has an acquire-RCsc annotation" (Vol. I §5.7.3, §5.7.2), so preserved program order rule 7, "a and b both have RCsc annotations" (§3.1.1.3), orders the pair; B.1.5's premise that "RISC-V does not currently have plain load and store opcodes with aq or rl annotations" was not revised when Zalasr was added in document version 20260120 (Preface to that version). *Reasoning:* the interface states the full fence (`DMB SY`, `FENCE RW,RW`) as its requirement, since ADR 0003 does not require Zalasr; M3 may use the aarch64 `STLR`-then-`LDAR` pair instead (the `LDAR` page names no feature it depends on, §C6.2.192), and the riscv64 Zalasr pair where it is present. On one core the pattern cannot arise, since the core delivers only while the guest is not running.

   **What it guarantees** (*reasoning*, from the orderings cited above). For every event the core delivers, at least one of these holds: C5 finds the mask clear and the context is upcalled; or the guest's next G1 or G6 reads the flag C3 set, and the G3 that follows reads the record, or, if it was dropped, G2 finds the overflow mark. An event delivered before a G1 is covered by that G1 (its swap reads the flag, and the release in C3 makes the producer index visible to G3); one delivered after it is covered by G6 or by C5, as the fences forbid both of them reading old values. So no record stays unread while the guest runs unmasked with no upcall coming. A notify that finds the word already non-zero writes no record and sets no flag; its bits are taken by the swap in the G3 that follows the record of the notify that made the word non-zero, since the atomic operations on that one word take effect one after another (*reasoning*). A notify whose run of attempts failed (item 3) has its bits either in a record flagged *unpublished*, or in the core's unpublished bits while an earlier such record is outstanding; those reach the guest at the first publish point after it has consumed that record, either in the word, followed by C3 to C5, or in a new unpublished record, so they are found as any event is (*reasoning*). It does not bound how soon a cross-core upcall arrives (I.4), and it orders nothing a sender writes to a shared frame, which is item 3's.

**The record**, 128 bytes, sixteen 64-bit words (*reasoning*):

| Word | Field |
|---|---|
| 0 | kind (16 bits), core index (16 bits), flags (32 bits) |
| 1 | sequence number, per context, incremented for every record including dropped ones, so a gap shows loss |
| 2 | subject: a capability reference (slot and generation, F.3), or 0, the null reference (F.3), when the kind has no subject |
| 3 | timestamp: the architecture's counter when the core wrote the record |
| 4 to 15 | payload, by kind |

The payloads that need the space:

- **Fault** (own or child): the architecture-independent cause (page fault, alignment, illegal instruction, breakpoint, arithmetic), the faulting address, the program counter, the stack pointer and the raw syndrome (`ESR_EL1`, `scause` with `stval`, or the x86 error code). seL4's virtual memory fault message carries four words: program counter, address, whether it was an instruction fetch, and the status register (manual §6.2.7). The program counter is the address of the faulting instruction on all three, as each architecture reports it: on x86_64 the return address of a fault "points to the faulting instruction, rather than to the instruction following" it (`intel-sdm` 325462-093 Vol. 3A §7.5); on aarch64 a synchronous exception other than an exception-generating instruction returns to "the address of the instruction that generates the exception" (`arm-arm` §D1.4.1.5, RQYCWH); on riscv64 `sepc` holds "the virtual address of the instruction that ... encountered the exception" (`riscv-isa-manual` Vol. II §4.1.7). A cause an architecture reports after the instruction, as x86_64 does for the exceptions §7.5 classes as traps, is not covered by this rule; which causes those are per architecture, and whether the core moves them to the same convention, is M3's (*unverified* per cause).
- **Child call**: the program counter, the operation number and the six argument words, as F.2's call record. The program counter is the address after the call instruction on all three architectures: what RCX and `ELR_EL1` already hold, and on riscv64 `sepc` plus 4, added by the core before it writes the record (F.2). seL4 passes an unknown system call to the handler with the caller's registers, so that it "may, for example, emulate the system call" (manual §6.2.2, in D.1). With them in the record the handler needs no read context call, so D.2's two crossings hold.

A child call needs eight payload words beyond a four-word header; a 64-byte record (F.6's batch entry size) would hold four, so 128 bytes is the smallest power of two that holds it. All other registers of a stopped child stay readable with read context (D.6).

**The timestamp** is the raw counter, not a converted time, so the core does no division on the event path; its frequency goes in the boot information frame (C.4). *Reasoning:* a guest can then compare event times with the counter it reads itself, which each architecture lets the core allow: on x86_64 RDTSC runs at any privilege level when `CR4.TSD` is clear (`intel-sdm` 325462-093 Vol. 3A §2.5); on aarch64 `CNTKCTL_EL1.EL0VCTEN` controls EL0 reads of `CNTVCT_EL0` (`arm-arm` DDI 0487 M.d §D24.10.15); on riscv64 "U-mode may only access a counter if the corresponding bits in scounteren and mcounteren are both set" (`riscv-isa-manual` 20261127 Vol. II §4.1.5). `mcounteren` is the firmware's; whether OpenSBI sets its TM bit was not checked (*unverified*). A readable clock is also a timing source for side channels (part J), so whether a grant can withhold it is J's.

### G.4 Deferring events without masking interrupts

Under ADR 0004 a guest cannot mask hardware interrupts. The sources defer *delivery* instead. Xen: "A domain may explicitly defer event handling by setting a Xen-readable software flag: this is analogous to disabling interrupts on a real processor" (Xen 2003, §3.1). ExOS implements critical sections "by disabling software interrupts (e.g., time slice termination upcalls)", which "removes the need to communicate to manage a lock" (Kaashoek et al. 1997, §9.3). In Nemesis, until a thread is run "the application is said to be running within an activation handler", where "further activations are disallowed" (Hand 1999, §6.5).

**Lean: the upcall mask**, a word in the queue frame (G.3). *Reasoning:*

- The core **sets the mask** when it upcalls, so the handler is not re-entered.
- While the mask is set, the core still **takes every hardware interrupt** (ADR 0004), writes the record, and sets the pending flag, but does not upcall.
- **Clearing the mask** is the guest's, with no crossing: G.3's ordering item 4, steps G4 to G6, or the same steps done by the core inside **return from upcall** (G.5 item 1). Before G4 the guest copies the upcall save area into its own memory if it still needs it, since an upcall after G4 overwrites it (G.3). The guest clears the mask, puts a full fence after it, and loads the pending flag with acquire; if it is set, it masks again and takes the events (G1 to G3, which take the flag with a swap *before* reading the ring). Under that protocol no event is missed, in the sense item 4 states: each is either upcalled or found by the guest's next swap or load of the flag. Across cores this needs all of it, the core's release on the flag and fence before it loads the mask included; with any part left out, an event can wait in the ring, without an upcall, until the next one arrives.
- **The mask defers only the domain's own upcalls.** The core still takes the CPU at budget exhaustion (B.6); it saves a masked context's register block into the masked save area, and its floating-point and vector state into its own memory (F.1), and, at the domain's next slice, resumes it there directly with a slice start record pending, instead of upcalling. A domain that never clears its mask therefore delays only itself.

**Closing B.6's open item.** Aegis lets the end-of-slice handler save its own context, so it must bound that time, recording overruns in "an excess time counter" and destroying an environment past a threshold (Engler et al. 1995, pp. 7-8). Here the core saves the context itself at budget exhaustion, with no grace period, so no overrun can happen and no counter is needed (*reasoning*). The cost is the full save on every preemption, which a preemptive core pays anyway.

**Bind interrupt and ack interrupt** (*reasoning*, the lean): **bind interrupt** needs an interrupt source with **use**, **self** or a domain with **control**, and a core index; it directs the source's events to that context's queue. The core masks the source at the controller when it fires, as seL4 does until the acknowledgement (manual §8.1), and **ack interrupt**, needing the same source with **use**, unmasks it. At most one interrupt record per source is outstanding, so a stuck line cannot fill the ring.

**Set timer** (*reasoning*, the lean): needs **self**, or the domain with **control**; a core index (the context); and a value, an absolute counter value, or zero to cancel. One alarm per context; on expiry the core writes a timer record. The core multiplexes the alarms on the hardware timer it keeps (C.4), as Xen multiplexes guest alarm timers and expects guests "to maintain internal timer queues" (Xen 2003, §3.3.2). Keeping alarms ordered costs work that grows with the number of contexts on a core, and the structure that bounds it is M3's; one alarm per context bounds the count.

### G.5 Faults, and where the handler resumes or destroys

The sources disagree on who sees a fault first. Aegis "dispatches all hardware exceptions to applications (save for system calls)", which can "immediately resume execution without entering the kernel", provided "all exception state be available for user reconstruction" (Engler et al. 1995, p. 8). Nemesis dispatches all faults but TLB misses "directly to the faulting application in order to prevent QoS crosstalk", and "the kernel-part of fault handling is complete once the dispatch has occurred" (Hand 1999, §6.4). seL4 sends a fault to the thread's exception handler (manual §6.2). D.3 left the choice to this part.

**Lean: a domain may handle its own faults first; otherwise D.6 routes them.** *Reasoning:*

1. **Own delivery.** A fault in domain *D* is delivered to *D* itself as a **fault** record and an upcall if *D* asked for this with a flag to set event queue and its upcall mask is clear. The interrupted registers are then in the upcall save area, valid only while the mask stays set (G.3): the next upcall, which can come as soon as the guest clears the mask (G4), overwrites them. So a handler that will clear the mask before it resumes the interrupted thread, to run other threads first, copies the save area into its own memory while the mask is still set (*reasoning*).

   **Resuming the interrupted context.** Aegis lets an application "immediately resume execution without entering the kernel", which "requires that all exception state be available for user reconstruction" (Engler et al. 1995, p. 8); the page does not say how its MIPS code held the jump target once every register was restored (*unverified*: p. 8 was read for it). Here, on aarch64 and riscv64, that cannot be done in guest code without a reserved register, short of self-modifying trampolines reached by immediate branches (*reasoning*): to restore every general-purpose register and then continue at the saved program counter, the last instruction must take its target from somewhere other than a general-purpose register. aarch64's `BR` and `RET` each branch "to an address in a register" (`arm-arm` DDI 0487 M.d §C6.2.46, §C6.2.338), and riscv64's `JALR` adds an immediate "to the register rs1" (`riscv-isa-manual` 20261127 Vol. I §2.1.5.1); no user-mode branch that takes its target from memory was found in the passages read (*unverified* as a negative). What remains is an immediate: aarch64's `B` branches "to a label at a PC-relative offset", within ±128MB (§C6.2.35), and riscv64's `JAL` to a signed offset, within ±1 MiB (Vol. I §2.1.5.1), so a guest could write a trampoline per thread ending in such a branch to the saved program counter. That costs self-modifying code with its instruction-cache maintenance (whose rules were not looked up, *unverified*), the branch's range, and a trampoline per thread, so it is not counted as an option below. x86_64 has `JMP r/m64`, "absolute indirect" through memory (`intel-sdm` 325462-093 Vol. 2A, JMP), but a resumption by `RET` through the interrupted stack would write below the interrupted RSP, into the 128-byte red zone that "shall not be modified by signal or interrupt handlers" (`x86-64-psabi` 1.0 §3.2.2).

   The options (*reasoning*): (a) a register per architecture that an upcall's resumption may lose, which every piece of guest code, whatever its compiler, must then never hold a value in, since an upcall can come at any instruction. aarch64 has a candidate, X18, whose "role ... is platform specific" and which a platform ABI may reserve (`arm-aapcs64` 2026Q3 §6.1.1); riscv64's psABI has no such register, gp and tp being "Unallocatable" with meanings of their own (`riscv-psabi` 1.0 §1.1, Table 1), so it would need a compiler-level reservation. (b) An operation, **return from upcall** (F.4), costing a crossing, that loads every register a block the guest names holds (F.1).

   **Lean: (b)** (*reasoning*). It changes nothing in F.1's convention and asks no compiler to reserve a register; its cost is one crossing per resumption after an upcall. Its arguments are a frame range with **read** and a byte offset, 2 of F.1's six words: the block is the upcall save area itself if the mask has stayed set since the upcall, or the guest's copy. The core reads the block once and checks it as it checks write context's block (F.7), then does steps G4 to G6 for the guest: it stores the mask 0, fences, and loads the pending flag with acquire; if the flag is set, it sets the mask again, writes the block into the upcall save area and upcalls the context at its event entry point instead of resuming, so no event is missed between the handler's last look at the ring and the resumption; otherwise it resumes with the block's registers. On x86_64 it cannot leave through SYSRET, which loads "RIP := RCX" and RFLAGS from R11 (`intel-sdm` 325462-093 Vol. 2B, SYSRET, Operation), so the block's RCX and R11 could not be restored; it leaves through IRET, which pops the instruction pointer, the code segment selector and the flags image and, on a return to a less privileged level, the stack pointer and SS, from the core's stack (Vol. 2A, IRET, Description), or, with FRED, ERETU, which establishes "the state based on the contents of the stack" (Vol. 2A, ERETU, Description). It may be the last entry of a batch (F.6), so an own-delivered page fault costs 2 crossings, the fault and one batch of **map** and **return from upcall**, as a routed one does (D.2), and an own-delivered fault that needs no map costs 2, the fault and the call. Option (a) can be added later as a set event queue flag by which a guest declares the register reserved and resumes itself without the call; that breaks no guest, since unknown flag bits are refused today (F.7), whereas removing (b) later would. On x86_64 a guest may already resume itself without the call, through `JMP r/m64`, if three conditions hold (*reasoning*): it leaves the red zone alone; it restores RFLAGS without the interrupted stack, since POPFQ is "Pop top of stack and zero-extend into RFLAGS" (Vol. 2B, POPF/POPFD/POPFQ, opcode table) and pushing the value onto the interrupted stack first writes into the red zone, so it pops the flags from another stack before it reloads RSP and then uses only instructions that change no flags, as MOV (Vol. 2B, MOV, Flags Affected) and a JMP without a task switch (Vol. 2A, JMP, Flags Affected) do; and it keeps the saved registers and the jump target in per-thread memory it addresses without a general-purpose register, since every one has been restored, for example through the FS segment base, which 64-bit mode still adds (Vol. 1 §3.4.2.1). The core, for its part, writes the save areas only in the queue frame and never writes to a guest's stack, so it never touches the red zone; a handler that runs on the interrupted thread's stack on x86_64 first moves the stack pointer at least 128 bytes down or switches to a stack of its own (*reasoning*, from §3.2.2). "red zone" was searched for in `arm-aapcs64` and `riscv-psabi` and not found.
2. **Routed delivery.** Otherwise (no queue, the flag not set, or the mask set) the fault follows D.6's routing to the handler or the nearest ancestor that accepts child events. A fault with the mask set is a fault inside *D*'s own event handling, so *D* cannot take it; this includes an event entry point that is not mapped.
3. **Unrecognised calls** always follow D.6 and F.8, never own delivery, since the reserved call range exists to reach the guest kernel.
4. **What the record names.** Set handler (D.6) takes the domain capability that the handler holds to *D*, with **control**; the core keeps that reference and puts it in the child fault or child call record, so the handler can act on *D* at once. If that capability has since been deleted, the handler counts as not accepting. A receiver further up (D.6's "nearest ancestor above the handler") may hold no capability to *D*; it is given its reference to its own child on the path, and can stop, destroy or re-handle that subtree, but not repair *D* directly. This refines D.6; spike P5 does not model it.
5. **Restart.** *D*'s context on that core stays stopped until the receiver acts, as D.6 says. The receiver resumes it in one batch (F.6): write context if it changes registers, map if it fixes a page, then resume. With the fault, that is D.2's two crossings. Resume continues the context at its saved program counter, which is the record's (G.3): after a child call, the instruction after the call, with the result registers as write context set them; after a fault, the faulting instruction again, unless write context moved it. Or it destroys *D* (E.5), or resumes *D* at its event entry with a "blocked" record so that *D*'s own scheduler runs another thread (D.3).
6. **No receiver.** As D.6: *D* is destroyed.

Own delivery serves a guest that runs a library OS's paging, as ExOS does over Aegis (Engler et al. 1995, pp. 9-10), and a guest kernel still controls its children's mappings (D.6), since a child can map only what it holds.

### G.6 A full queue, and the overflow mark

E.6 has the core set the queue's **overflow mark** when a revoked record does not fit, and the domain reread its table. The sources avoid overflow by keeping state, not a log. Xen's pending events are "stored in a per-domain bitmask" (Xen 2003, §3.1); seL4's notification is one word that Signal ORs the badge into (manual §5.1, §5.2); a Nemesis event increments "a 64-bit value" (Hand 1999, §6.3).

**Lean: the ring is a hint; the core's state is the truth.** *Reasoning.* On a full ring the core drops the record, sets the overflow mark and the pending flag, and still upcalls if the mask is clear. It does a fixed amount of work and never waits. For each kind the state to reread is:

| Kind | Where the truth is | Records outstanding at most |
|---|---|---|
| interrupt | the source stays masked until ack (G.4); **inspect** on the source (selector 1, F.4) reports it pending | one per bound source |
| timer | the alarm reads zero once fired | one per context |
| slice start, slice end | the domain is running, or is being upcalled | one of each per context |
| notify | the notify word, plus the bits the core holds unpublished after a failed run of attempts, which the next successful run publishes (G.3 item 3) | two: one written on the word's change from zero, and one flagged *unpublished*, written only when no earlier one is unread (G.3 item 3, "The bound") |
| fault (own) | the upcall save area | one; a second fault is routed (G.5) |
| child fault, child call | the child stays stopped; read context includes its stop reason | one per stopped child context |
| revoked | the table (E.6) | at most *B* per step (E.3) |

A guest that sizes its ring for its bound sources, children and expected revocations does not overflow, provided it follows G3's order (consumer index before the notify swap) and advances its consumer index only past records it has read; one that does overflow recovers by rereading.

### G.7 Blocking, and the wait operation

F.5 says no call blocks except yield and "part G's wait". B.7 recorded that a thread blocking on something the core does would need an upcall so its domain keeps the core, as scheduler activations' upcall "Scheduler activation has blocked" (Anderson et al. 1992, Table II).

**Wait** (*reasoning*, the lean): needs nothing; its optional arguments are a notify target named as notify names one, a domain capability with the **notify** right and the target core index (H.3), so at most 2 words; the target is absent when the reference word is 0, the null reference (F.3), and the core index word must then be 0 as well, *invalid argument* otherwise (F.3, F.7). A notify target that is refused (a stale reference, a missing **notify** right, a core index with no context) makes wait return that error without waiting (*reasoning*): the call checks its arguments before it acts (F.7), and a sender that waited after a refused notify would wait for a reply to a request its receiver was never told of (H.2 step 1). The value OR-ed into the target's notify word is that capability's badge, which the waiting sender cannot choose (H.3). If the ring holds unread records, or the pending flag, the notify word or the core's unpublished notify bits are set (G.3 item 3), it returns at once; the check and the giving up of the core are serialised with deliveries to the queue (G.3 item 2), so an event delivered between them wakes the context; otherwise the context gives up the core and becomes runnable again when an event is recorded for it, and is then upcalled or resumed. With a notify target, the notify happens first in the same call, which is seL4's `seL4_ReplyRecv`, which "exists mostly for efficiency reasons" to do in "a single kernel system call instead of two" (manual §2.2). The remaining budget in the period is kept; how the core picks the next grant to run is B.5's open scheduling algorithm.

**No "blocked" upcall is needed.** Every core call returns (F.5), so a thread never waits inside the core. The two waits a domain does see are its own choice (wait, yield) or a fault: an own-delivered fault comes back to the domain's handler, whose scheduler can run another thread while it resolves it (G.5), which is the blocked upcall's purpose; a routed fault is D.3's case, served by the handler.

### G.8 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; one record format for every event, own-delivered faults for a library OS, routed faults for a microkernel guest's servers.
- **S2, record and replay:** helps; each event is a record with a sequence number and timestamp written at one place in the core, so a recorder at that place sees every input a domain receives. Interrupt timing within a guest is set by where the core upcalled it, which a recorder must also capture.
- **S3, fast server:** helps; a server can poll its ring and shared rings with no crossing (Barrelfish's lighttpd gained "mainly due to avoiding kernel-user crossings", Baumann et al. 2009, §5.4), and coalesced notifies leave at most one record unread, two if the core's run of attempts at the OR fails (G.3 item 3).
- **S4, untrusted tenants:** helps; the mask defers only the domain's own upcalls, the core takes the CPU back regardless, and a full ring cannot make the core wait or lose state. A tenant learns the counter; whether that is withheld is part J's.
- **Role 2:** each delivery is bounded work and touches only the target context's queue; delivery to a context on another core needs an interrupt between cores, which is part I's.
- **Trusted roles A to D:** no effect.

### G.9 Part G in one sentence each

- **Delivery:** the core writes each event as a 128-byte record into the context's ring and upcalls it if its mask is clear; the domain may also poll the ring or wait.
- **Deferring:** the upcall mask, set by the core on upcall and cleared by the guest, defers upcalls only; the core sets a pending flag with release on every delivery and fences before it reads the mask, and the guest takes the flag with a swap before reading the ring and fences after clearing the mask, so each event is upcalled or found (G.3, ordering item 4); hardware interrupts are always taken by the core, and the CPU is taken back at budget exhaustion whatever the mask.
- **Faults:** a domain that asked for it gets its own faults while unmasked, copies the upcall save area out before it unmasks, and resumes the interrupted context by **return from upcall**, a crossing (G.5); otherwise, and for every unrecognised call, D.6's routing applies, and the receiver resumes, restarts or destroys the stopped context.
- **Overflow:** a dropped record sets the overflow mark, and the domain rereads the state, which the core always keeps: masked sources, the notify word, stopped children, its table.

## H. Messages between domains

Sources new in part H, read on 2026-12-07: none new as documents. Re-read for messages: the seL4 manual 17.0.0 (§2.2, Chapter 4, Chapter 5, §6.1.6); Engler et al. 1995 (pp. 8 to 10, 13); Kaashoek et al. 1997 (§5.2, §9.1); Xen 2003 (§3.2); Baumann et al. 2009 (§4.1, §4.3, §4.6); Blackham 2012 (§3.1, §3.3, §3.4).

### H.1 The options

H2 (spec §4.2) says the core multiplexes, protects and notifies, and what a guest can build safely from granted resources stays out of it, including messages over shared frames with a notify event. Its alternatives:

- **H2: shared frames, notify and wait.** The core gives two domains a shared frame (C.7), a **notify** right on each other's domain capability, and **wait** (G.7); the message format, queueing and flow control are the guests'. Xen's I/O rings do this between a guest and a driver domain, with producer and consumer pointers in shared memory; they "decouple the production of requests or responses from the notification of the other party", and a domain can defer notification "by specifying a threshold number of responses" (Xen 2003, §3.2). ExOS pipes are "implemented using Xok's software regions, coupled with a 'directed yield' to the other party when it is required to do work" (Kaashoek et al. 1997, §5.2). Barrelfish's URPC sends cache-line-sized messages through shared memory and the receiver polls (Baumann et al. 2009, §4.6).
- **A message call in the core (seL4, L4).** seL4 endpoints use "a rendezvous model and as such is synchronous and blocking" (manual §4.2). A message is a tag and message registers, the first in CPU registers and the rest in an IPC buffer; the tag's label "is not interpreted by the kernel and is passed unmodified as the first data payload of the message" (§4.1). Capabilities travel in a message if the sender's endpoint capability has Grant, and "The sender retains access to the sent capability" (§4.2.2). Call is "a standard Send operation atomically followed by a variant of Receive which waits for a Reply", and `seL4_ReplyRecv` replies and waits in one call (§2.2). A one-shot reply capability is guaranteed by the kernel never to block (§4.2.4).
- **Threads scheduled by the core** (B.7's alternative 1). seL4 schedules threads "with 256 priority levels" (manual §6.1.6), and an endpoint "maintains a linked list of all threads waiting to send or receive a message" (Blackham 2012, §3.3). This is what lets a message call block one thread without stopping its address space.
- **Protected control transfer** (exokernel), between the two: it "changes the program counter to an agreed-upon value in the callee, donates the current time slice to the callee's processor environment", is atomic, and does not overwrite "any application-visible register", so registers serve "as a temporary message buffer" (Engler et al. 1995, p. 9). It moves control, not a message object.

### H.2 The test case: M4's typed message under H2

ADR 0003 asks that two guests "exchange a typed message using only permissions they were given" ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)). Under H2, *reasoning*, counted from the design:

**Setup**, done once by the initial domain *I*: create domains *A* and *B* (D.6), one call each, since create domain is not batched (F.6); then, in one batch (F.6), retype a frame range from its memory and derive it into both tables with **read** and **write** (C.7, the common ancestor); derive a domain capability to *B* with only **notify** and badge 1 into *A*'s table, and one to *A* with badge 2 into *B*'s (H.3); bind nothing else. Each guest then sets its event queue (G.3) and maps the shared frame (**self**, F.3). *A* and *B* hold nothing that names the other's table or memory beyond these.

**The message**, a guest convention in the shared frame: a sequence number, a type tag, a length and the payload. "Typed" is a convention in every option: seL4's label is not interpreted by the kernel either (manual §4.1).

**One round trip**, one core:

1. *A* writes the request into the frame, then calls **wait** with its notify capability to *B* and *B*'s core index as the notify target: one crossing. The core ORs that capability's badge, 1, into *B*'s notify word, writes a notify record into *B*'s ring, makes *B* runnable, and stops *A* until an event arrives for it.
2. The core runs *B* (if *B*'s grant has budget left, G.7), resuming its earlier wait or upcalling it. *B* swaps its notify word to zero with acquire ordering, sees badge 1, and so also sees what *A* wrote before its call (G.3, ordering item 3), and **copies the message into its own memory before checking it**: *A* can still write the frame, so *B* applies F.7's read-once rule itself. It checks the type tag and the length against what it expects, acts, and writes the reply.
3. *B* calls **wait** with its notify capability to *A* (badge 2) and *A*'s core index: one crossing. *A* runs and reads the reply.

That is **2 crossings** per round trip, or **4** if notify and wait are separate calls. Nothing in it is a core message: the core moved a badge bit and a context switch.

**Failure.** If *B* never answers, *A*'s wait does not return; *A* arms **set timer** (G.4) before waiting, and the timer record ends the wait. This meets the *Failure and restart* point that "call paths need a timeout or error return from the first version" ([goals-and-hardware](goals-and-hardware.md#failure-and-restart)). If *B* is destroyed, *A*'s notify capability to it is revoked and *A* gets a revoked record (E.6).

### H.3 Notify

**Notify** (*reasoning*, the lean): needs a domain capability with the **notify** right, and a core index (the context to notify; M4 has one core). The capability carries a **badge**, one word set by whoever derived it (in derive's first range word, which carries the badge when the source is a domain capability, F.4), as seL4's badge is "a data word chosen by the invoker of the mint operation" (manual §4.2.1). The core ORs the badge into the target context's notify word, as seL4's Signal "updates the notification word by bit-wise or-ing it with the badge" (§5.2); writes a notify record only if the word was zero (G.6); and makes the context runnable if it was waiting. It returns at once. If its attempts at the OR all fail, the badge goes into the core's unpublished bits and, unless an earlier record flagged *unpublished* is still unread, into a new such record (G.3 item 3). **Wait** takes the same two arguments for its optional notify target (G.7). A sender cannot choose its badge, and a capability derived from a badged one keeps the badge, as seL4's badged capabilities "cannot be unbadged, rebadged" (§4.2.1, §5.1); so a receiver tells senders apart by the deriver's choice; a sender in a loop sets bits already set and adds no records.

It is bounded work with no queue: at most *N* attempts at the OR, then the fallback to the core's unpublished bits (G.3 item 3), since on x86_64, and on aarch64 without FEAT_LSE, an OR that returns the old value is a loop that stores to the word can defeat, and on aarch64 without FEAT_LSE other accesses near the word and the monitor's own clearing can too (G.3 item 3); the target's own context is the only thing that waits on its word. seL4 notifications can have several threads waiting (manual §5.2), which needs a queue; under H3 there is one context per core (B.7), so none is needed.

Notify carries no data (A.1). The badge is not a payload: the sender cannot change it.

### H.4 The measures

A crossing is an entry into the core and its return (B.7). Counts are from the designs (*reasoning*); figures are cited with their machine.

| Measure | H2: shared frame, notify, wait | Message call in the core | Threads scheduled by the core |
|---|---|---|---|
| Crossings per M4 round trip, one core | 2 (notify combined with wait), 4 if separate | 2: Call, then the server's ReplyRecv (manual §2.2) | 2 with an endpoint as in the middle column; the threads add no crossing and save none |
| Crossings per round trip, sender and receiver on two cores | 0 if both poll (Barrelfish's URPC, Baumann et al. 2009, §4.6); 2 plus an interrupt between cores to wake a waiting receiver (part I) | 2, plus an interrupt between cores (part I) | as the middle column |
| Latency figures | DEC5000, 1995: ExOS shared-memory ping-pong with Aegis's directed yield, 5.7 µs each way (Engler et al. 1995, Table 8, p. 10); 2×2-core AMD Opteron 2220, 2.8 GHz (Baumann et al. 2009, §4.1): URPC between cores, 450 cycles (Table 3) | DEC5000, 1995: ExOS LRPC over protected control transfer, 6.3 µs round trip (Table 8, p. 10); same AMD: L4 IPC, 424 cycles, L4Ka::Pistachio of 2009-02-25 (Table 3, footnote 3) | same AMD: Barrelfish's own one-way LRPC, through a scheduler activation and its user-level thread scheduler, 757 cycles (§4.3, Table 1) |
| Core object types added | none: notify is a right on the domain capability, the queue is the guest's frame | endpoint, reply object; message registers and an IPC buffer (manual §4.1, §4.2.4) | thread (TCB) and, with MCS, scheduling context (B.7) |
| Core operations added | set event queue, notify, wait, set timer, bind interrupt, ack interrupt; all needed for events anyway (part G) | send, receive, call, reply-receive, capability transfer in a message (§4.2.2), plus part G's | thread create, configure, suspend, resume, priority, plus the middle column's |
| Fit with F.5 and H3 | yes: no call blocks; wait gives up the core for the whole domain, as it asked | no: a rendezvous call blocks, and under H3 it would stop the domain's only context on that core (B.7) | yes, by making threads core objects, which reverses H3 |
| Verification (goals-and-hardware §5) | every operation does fixed work; no queue of waiters | an endpoint's queue of waiting threads is unbounded, so its deletion needs a preemption point (Blackham 2012, §3.3), and so does badge removal (§3.4) | as the middle column, plus a scheduler over any number of threads; seL4 had to remove lazy scheduling because dequeuing blocked threads was unbounded and "it is not feasible or even meaningful to add a preemption point" there (§3.1) |

**What the figures show.** On the DEC5000 a round trip by shared memory and directed yield was two one-way trips of 5.7 µs, about 11.4 µs, against 6.3 µs by protected control transfer (Engler et al. 1995, Table 8). Both ran over Aegis's directed yield or transfer, which donates "the remainder of a process' current time slice to another (specific) process" (p. 13); protected control transfers "are treated as a special case for efficiency" on their own system call path (p. 8), 30 instructions (p. 9). *Reasoning:* the gap is the fast path into the callee, not the message copy, and H2's combined notify-and-wait can take such a path in M3. On the Opteron, URPC between cores was within 7% of L4's in-core IPC, and "inter-core messages are cheaper than intra-core context switches in direct cost" (Baumann et al. 2009, §4.6). None of these is this project's machine; M4 measures its own.

**Latency open item.** Under H2 the receiver runs on its own time grant, so a reply waits if *B* has used its budget for the period. seL4's MCS lends the caller's scheduling context to a passive server (manual §6.1.11, in C.6) and the exokernel's transfer donates the slice (Engler et al. 1995, p. 9). Directed yield and time donation are deferred (H.5). *Reasoning:* M4 needs only that the message arrives, not a bound on when.

### H.5 What the core admits, and why guests cannot provide it

For each abstraction the core keeps under H2 (spec 014-R5), *reasoning* from the cited sources:

| Abstraction | Why a guest cannot provide it safely |
|---|---|
| **Event delivery** (the record, the upcall, the mask) | Only the core takes traps and interrupts: a guest runs with interrupts unmasked and cannot mask them ([ADR 0004](../adr/0004-privilege-model.md)), and entering a domain at its entry point is a privileged switch of address space. A guest could poll for its own state, but not learn of a fault or a slice end it did not cause. |
| **Notify and wait** | On one core, a domain that is not running cannot read shared memory; only the core can make it run. Xok's authors note that fast "upcalls to unscheduled processes" need "only an upcall mechanism" (Kaashoek et al. 1997, §9.3), but the mechanism must be the core's. Barrelfish's dispatchers poll, then block and ask their monitor "to be notified when messages arrive" (Baumann et al. 2009, §4.6); here no guest can wake another without the core. |
| **One alarm per context** | The core keeps the hardware timer (C.4). A guest timer service could serve other guests through notify, but would itself need a wake-up at a time it chooses. Xen gives each guest alarms and leaves the timer queues to guests (Xen 2003, §3.3.2); one alarm per context is the same split. |
| **Bind and ack interrupt** | The interrupt controller is shared by all sources; masking one is a controller register write that the core holds (C.4). Mapping the controller into a guest would let it mask or steal every source. |

**Not admitted** (*reasoning*):

- **A message call, endpoints and message copying.** The shared frame carries the data, and a guest copies it once (H.2). The call would block against F.5 and H3, and add unbounded queues (H.4).
- **Capability transfer in a message.** Derive with a destination table and the insert window does it without a message (C.7, F.3).
- **Threads and priorities.** H3 (B.7).
- **Directed yield and time donation.** A guest cannot provide them, since only the core switches domains and accounts time (C.6). Xok's authors found "time slices, initiation/termination upcalls, and directed yields" valuable, including for "two applications communicating through a shared message queue" to "yield to each other" (Kaashoek et al. 1997, §9.1). They are deferred, not rejected: M4 does not need them, and adding an optional target to wait later breaks no guest (criterion 3).

### H.6 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; a microkernel guest builds its own IPC (synchronous, asynchronous, typed or not) over frames and notify, and two different guests can use two different protocols. A guest that wants seL4-style IPC implements it in its own domain tree.
- **S2, record and replay:** helps; the only core inputs are notify records and wake-ups. Data written to a shared frame by another domain is an input the recorder must capture as memory, which a message call would have shown at the trap boundary instead.
- **S3, fast server:** neutral to helps; 2 crossings per round trip on one core as with a message call, 0 across cores by polling, and Xen-style rings batch many requests per notify (§3.2). The cost is the latency open item (H.4).
- **S4, untrusted tenants:** helps; a tenant reaches another only through a frame and a notify right it was given; a notify flood leaves at most two records unread in the receiver's ring, the second only if the core's run of attempts at the OR fails, and none more until the receiver has read it (G.3 item 3); the receiver validates a copy. The risk is a receiver that reads the shared frame twice, which is the guest's bug, not the core's.
- **Role 2:** fixed work per operation and no queues serve verification; across cores, wake-ups need part I's interrupts.
- **Trusted roles A to D:** no effect.

### H.7 Verdict

The evidence supports **H2** for messages: the core holds event delivery, notify, wait, one alarm per context and interrupt binding, and no message call, endpoint or core-scheduled thread.

- *Criterion 1:* none of the three options rules out a role-2 goal, a scenario or an M4 demonstration; seL4-style IPC remains buildable by a guest (H.6).
- *Criterion 2:* M4's typed message needs only C.7's shared frame and H.3's notify and wait (H.2), all of which part G needs anyway.
- *Criterion 3:* adding a message call or time donation later breaks no guest; removing one would. The lean is the reversible side.
- *Criterion 4:* 2 crossings per round trip, as seL4's Call and ReplyRecv, if notify is combined with wait; 0 across cores by polling. The measured gap between shared memory with yield and a protected control transfer on Aegis (H.4) is a fast-path question for M3, not a reason for a message object.
- *Criterion 5:* no new object type; every operation does fixed work with no queue of waiters, whereas endpoints needed preemption points in seL4 (Blackham 2012, §3.3, §3.4).
- *Criterion 6:* *share a frame, notify, wait* is three steps a learner can follow.

**Recorded costs:** a receiver that has used its budget delays the reply until its next period (H.4); every guest must copy before validating (H.2). Both are M4's to measure.

### H.8 Part H in one sentence each

- **Message:** two domains exchange a typed message by writing it into a frame they both hold and calling wait with a notify target, 2 crossings per round trip, the receiver copying the message before checking its type and length.
- **Notify:** ORs the badge its deriver chose into the target context's notify word in at most *N* attempts, holding it in the core and recording it in a flagged record if they fail, writes a record only when the word, or the held bits, become non-zero, and makes the target runnable, with no queue.
- **Admitted:** event delivery, notify and wait, one alarm per context, and interrupt binding are in the core because no guest can wake, interrupt or enter another domain; message calls, endpoints, core threads and time donation are not.

## I. Cores and per-core state

Sources new in part I, read on 2026-12-07: Nevill, "An Evaluation of Capabilities for a Multikernel" (cited in part E), re-read with `pdftotext` for §2.1, §2.2 and §3.1 (log, "Nevill thesis re-read"); and, from `reference/text/`, `intel-sdm` 325462-093, `arm-arm` DDI 0487 M.d, `riscv-isa-manual` 20261127 and `riscv-sbi` 3.0 (log, "manual passages for part I"). Barrelfish (Baumann et al. 2009) is cited only through the sections cited in B.7, G.8 and H.4, since the SOSP copy could not be fetched again (log, "Barrelfish SOSP 2009 re-read"). The spike has one core and no concurrency, so nothing here is measured. *Multicore structure* in [goals-and-hardware](goals-and-hardware.md#multicore-structure) offers A (one kernel, a big lock), B (one kernel, fine-grained locks), C (a kernel per core, replicated state kept consistent by messages) and D (whole cores per guest, combinable with the others); that entry has M3 build the choice and reasons that an interface that "names cores and keeps per-core state per core" leaves A, B and C open longer than one that assumes global state. This part says what that means for each item earlier parts deferred here.

### I.1 What is named per core

*Reasoning*, collecting what parts B to H already fixed:

| Per-core thing | Named by | Where fixed |
|---|---|---|
| A processor | its **core index**, dense, assigned at boot | B.3 |
| Its features | a per-core feature record in the boot information frame | B.3, C.4 |
| CPU time on it | a **time grant**: core index, budget, period | B.4, C.6 |
| A domain's execution there | the domain's **context** on that core, one per core it holds a grant on | B.7 (H3) |
| Events to that context | its event queue, mask, notify word and alarm | G.1 to G.4, H.3 |
| An interrupt source's target | bind interrupt's core index | G.4 |
| A call aimed at a context | the core index argument of read and write context, resume, stop, set event queue, bind interrupt and notify | F.4, G.4, H.3 |
| The core index in an event | 16 bits of record word 0 | G.3 |

Nothing in this list is global except the core index space itself. Capability tables, frames and page tables belong to a domain, not a core, and a domain with grants on two cores uses them from both (B.7). Those are the shared objects I.3 to I.5 deal with.

**The feature record** (B.3) also carries topology (*reasoning*): which core indices are hardware threads of one physical core, and which share a cache. Ge et al. treat timing channels between hyperthreads as "inherent" and keep SMT off or within one domain (Ge et al. 2019 §3.1, cited in [goals-and-hardware](goals-and-hardware.md#leakage-and-interference)); a granting domain can only follow that rule if it can see which indices are siblings. Adding the field later is additive, but a granter written before it would hand siblings to two tenants without knowing.

### I.2 What the interface must not assume about one core

M4 runs on one core ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)), and every guest written for it could come to rely on facts that hold only there. *Reasoning*, the lean: the interface states these now as not promised, so that A, B and C stay open:

1. **A capability operation may return *retry*.** Under C a derive from a capability owned by another core must go through that core: Nevill's design gives every capability an owning core that "is then used as the synchronization point when necessary for all operations on these capabilities" (Nevill §2.1). Under B a call may find a lock held. No call blocks (F.5), so the call returns a transient error the guest re-issues, as it already does with *not finished*. Reserving the error now costs one error code; adding it after guests treat every derive error as fatal breaks them.
2. **Stop of a context on another core has not necessarily taken effect when the call returns.** The target may be running there and has to be interrupted (I.4). Read context already returns *running* for a context that is not stopped (F.4), so a guest that stops a child on another core re-issues read context until it succeeds. On one core the stop is immediate, since the target is not running (*reasoning*).
3. **No total order of calls across cores.** Two cores' calls on the same table are ordered by the structure M3 chooses (a lock under A and B, the owner's message order under C). A recorder (S2) records per-core order and the cross-core order the core imposed, which only the core sees (*reasoning*).
4. **Event timestamps from two cores may be compared only as far as the counters agree.** G.3 makes the timestamp the raw counter. On riscv64 "the real-time clocks of all harts must be synchronized to within one tick" (`riscv-isa-manual` 20261127 Vol. I §4.3); on aarch64 the system counter "must provide a uniform view of system time" (`arm-arm` DDI 0487 M.d §D12.1.2); on x86_64 an invariant TSC "will run at a constant rate in all ACPI P-, C-. and T-states" (`intel-sdm` 325462-093 Vol. 3B §20.17.1), which says nothing about agreement between processors; whether the TSCs of two processors agree is *unverified* (the passage was read; no statement on cross-processor agreement was found in it). The feature record can say whether the core found them synchronised (*reasoning*).
5. **Core indices are not all online.** Cores are started by the core at boot; on riscv64 `sbi_hart_start` asks firmware "to start executing the target hart in supervisor-mode" (`riscv-sbi` 3.0 Chapter 9). Version 0 has no hot-plug, and the boot information lists the indices that exist (*reasoning*).

What the interface does promise across cores (*reasoning*, the lean): **an unmap, a revoke step and a batch return only after the frames they removed are unreachable from every core** (I.3); **a notify or event to a context on another core is delivered**, with a wake-up if the target waits (I.4).

### I.3 The shared address space and TLB invalidation

A domain's address space is shared by its contexts on every core it holds a grant on (B.7). Removing a mapping must reach other cores' TLBs, and each architecture does it differently:

- **x86_64.** Software that changes a paging entry "must account for the fact that there may be entries in the TLBs and paging-structure caches of logical processors other than the one used to modify the paging-structure entry"; this "TLB shootdown" "can be done using memory-based semaphores and/or interprocessor interrupts (IPI)" (`intel-sdm` 325462-093 Vol. 3A §5.10.5). IPIs are sent through the local APIC (Vol. 3A §13.6).
- **aarch64.** A TLB maintenance instruction with the IS qualifier "applies to all TLBs in the Inner Shareable domain" (`arm-arm` DDI 0487 M.d §D8.17.5), so no IPI is needed for the invalidation itself.
- **riscv64.** "SFENCE.VMA orders only the local hart's implicit references to the memory-management data structures", and "other harts must be notified separately" (`riscv-isa-manual` 20261127 Vol. II §4.2.1); the SBI RFENCE extension asks firmware to do it on a set of harts (`riscv-sbi` 3.0 Chapter 8).

**Lean** (*reasoning*):

- **Invalidation is the core's**, never a guest's: [privilege-model](privilege-model.md) finds shootdown on unmap to be the core's work on x86_64 and aarch64, whose guests cannot issue the instructions (§2, §3), and on riscv64 the core must interrupt other harts (§4); the promise in I.2 needs the core to wait for completion.
- **Once per call, not per unit.** F.6 already invalidates a batch's unmaps once at its end; a revoke step (E.3) does the same for its *B* units. The step's time then includes one round of waiting for other cores, on riscv64 a call into firmware (role B), which the core cannot bound. The step's bound *B* bounds the core's own work, not the other cores' answer time; whether that is acceptable for verification (goals-and-hardware §1) is M3's to judge.
- **Which cores.** At least every core on which the domain holds a grant; with address-space tags (I.5) also every core that ran the domain since its tag was last flushed there. Which set the core tracks is M3's and invisible to guests.

This closes F.6's and E.3's deferral: the interface guarantee is I.2's promise; the mechanism is per architecture and M3's.

### I.4 Interrupts between cores: wake-ups, notify, stop

G.8, H.4 and H.6 deferred delivery to a context on another core. A record is written into the target context's queue, which is memory any core can write; what needs the other core is making the target run if it waits, upcalling it if it runs unmasked, and stopping it (I.2 item 2). *Reasoning:* all three are an interrupt between cores, sent by the core, never by a guest:

- **x86_64:** an IPI through the local APIC (`intel-sdm` 325462-093 Vol. 3A §13.6).
- **riscv64:** "Interprocessor interrupts manifest at the receiving harts as the supervisor software interrupts", sent by the SBI IPI extension (`riscv-sbi` 3.0 Chapter 7, §7.1), so through firmware; ADR 0005 already gives the core IPIs through SBI (C.4).
- **aarch64:** a GIC software-generated interrupt. The register that sends it, ICC_SGI1R_EL1, is listed in `arm-arm`'s register index, but its behaviour is the GIC architecture's (`arm-gic`), which is not in `reference/text/`, so the mechanism is *unverified* here.

**What the interface fixes:** nothing new. Notify and bind interrupt already take a core index (F.4, H.3, G.4). The order in which a record, the producer and consumer indices, the notify word, the overflow mark, the pending flag and the mask become visible between the core and a context on another core is G.3's ordering list, whose item 4 gives every step and its fence; the interrupt only wakes or upcalls the target. Under C, a notify to another core is a message between kernels rather than a write into shared memory, which the caller does not see (*reasoning*). The cost the interface exposes is H.4's: a waiting receiver on another core costs an interrupt between cores; a polling one costs none (Barrelfish's URPC, Baumann et al. 2009, §4.6, cited in H.4).

### I.5 Address-space tags (D.2's question)

D.2 asked whether PCID and ASID let a crossing between domains avoid a TLB flush:

- **x86_64:** "A PCID is a 12-bit identifier"; with CR4.PCIDE set the processor "may retain cached information when software switches to a different linear-address space with a different PCID" (`intel-sdm` 325462-093 Vol. 3A §5.10.1).
- **aarch64:** "The ASID size is an IMPLEMENTATION DEFINED choice of 8 bits or 16 bits" (`arm-arm` DDI 0487 M.d §D8.16.3.2), and ASIDs and VMIDs are used "to reduce TLB maintenance requirements" (§D8.16.3, heading).
- **riscv64:** "The number of ASID bits is UNSPECIFIED and may be zero", at most 16 for Sv39 and larger (`riscv-isa-manual` 20261127 Vol. II §4.1.11); "the meaning of an ASID is local to a hart" (§4.2.1).

*Reasoning:* the answer to D.2 is yes where tags exist, and riscv64 may have none, so the interface cannot depend on them. Tags are the core's, assigned per domain and per core, and never appear in a call; a hart-local ASID even lets each core assign its own. How many domains share a tag space, and when a tag is recycled with a flush, is M3's. This closes D.2's deferral with no interface effect.

### I.6 Capability tables across cores (E.7 and F.7)

E.7 asked that a revoke mark set on one core be seen by a derive on another before the derive's walk passes it; F.7 noted that a table changes during a call only on another core. Nevill shows what goes wrong without ordering: "a copy and revoke may be ordered such that the copy occurs between two steps of a revoke, leaving a capability in the system that should have been deleted by the revoke operation" (Nevill §2.1, Figure 2.3), and that "deleting the last copy of a descendant may affect the outcome of the retype check", resolved by marking it "in-delete" (§3.1). E.3 cites the same work's rule that an initiated revoke "must continue to completion" (Nevill §2.4).

How each structure meets E.4's refusal rule (*reasoning*):

| | A, big lock | B, fine-grained locks | C, kernel per core |
|---|---|---|---|
| Mark seen by a derive on another core | the lock orders the mark's write before any later derive's walk | the mark is written and the walk reads it under the same lock, or with release and acquire ordering under each architecture's memory model (`intel-sdm` Vol. 3A §11.2.2; `arm-arm` §B2.3; `riscv-isa-manual` Vol. I §3.1) | the mark lives on the owning core; a derive elsewhere asks the owner (Nevill §2.1) and gets *retry* while its revoke runs |
| Two calls on one table | serialised | one lock per table is not enough, since a derive's ancestor walk (E.4) and a revoke cross tables; a lock per derivation tree, or hand-over-hand locking along the walk; deadlock order is M3's | only the owner changes it; others send messages |
| Read once (F.7) | needed for other domains sharing a frame | needed | needed |
| What a guest sees | nothing | *retry* on contention, if M3 chooses try-locks | *retry* or a delayed result |

**What the interface fixes:** I.2's *retry*, and that a revoke step's "not finished" may be returned without progress if another core holds the tree (*reasoning*: under B and C a step may find nothing it can do; the caller re-issues as before). E.4's rule itself, refused while marked, does not change, but its bound then counts only steps that make progress (E.4). **Left to M3:** that under B or C a step either makes progress or is fair against derives, so that steps without progress cannot repeat without end; without it E.4's finish is not one the granter can count on across cores (*reasoning*). F.9's two cores acting on one table is this row; the spike is single-threaded and shows none of it (E.7).

### I.7 Routing and other per-domain state (D.4)

D.4 found that routing needs no shared state beyond the parent link. *Reasoning:* the parent link and a domain's handler are read on every routed fault and written only by set handler and destruction; under A and B they are read under the domain's lock or with acquire ordering, under C they live on the domain's owning core. A fault on a core the handler holds no grant on is delivered to the handler's context on some core it does hold one on; which one (the lowest index, or one the handler names) is a parameter set handler can carry, and its default is M3's. Delivery is then I.4's.

### I.8 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** neutral; a guest written for one core runs on many if it handles *retry* and an asynchronous stop.
- **S2, record and replay:** neutral; the core's cross-core ordering (I.2 item 3) is an input only the core sees, so a recorder sits in the core; running a recorded guest on one core (*Interposition* E, J.5 question 6) avoids it.
- **S3, fast server:** helps; per-core contexts, queues and polling across cores keep the data path off shared core state; shootdowns cost the unmapping domain.
- **S4, untrusted tenants:** neutral to helps; the feature record's topology lets a granter keep tenants off sibling hardware threads (I.1); a shootdown one tenant causes interrupts the other cores it ran on, which are its own grants' cores plus any core that still holds its tag (I.3).
- **Role 2:** every promise in I.2 holds under A, B and C; the decision between them stays M3's, as goals-and-hardware's *Multicore structure* entry asks. D is a grant pattern (budget equal to period, B.4), not a structure.
- **Trusted roles A to D:** on riscv64 shootdown and IPIs go through firmware (role B), as goals-and-hardware's entry and ADR 0005 say.

### I.9 Part I in one sentence each

- **Naming:** every per-core thing is named by a domain and a dense core index, and the feature record says which indices share a physical core or cache.
- **Not promised:** that a capability call completes without *retry*, that a stop on another core is done when it returns, or a total order of calls across cores.
- **Promised:** an unmap, revoke step or batch returns only after the removed frames are unreachable on every core, and a notify reaches a context on any core.
- **Tags and invalidation:** the core's, per architecture, never in the interface.

## J. Devices, DMA, leakage and interposition

The spec asks, for each item, what the interface fixes now because it is costly to add later, and who decides the rest. The full mechanisms are not this chunk's. No chunk is yet scheduled in M3, M4 or M5 (log, "no M3, M4 or M5 chunk issue"), so deferrals name a milestone, or #7 (the shim) and #8 (the crate layout). The options and their sources are in [goals-and-hardware](goals-and-hardware.md) and are not repeated; the design may not assume an IOMMU ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md), as in B.2).

### J.1 Device sharing: the unit and its name

*Device sharing* offers A (the device shares itself: SR-IOV functions or queues with an IOMMU, Arrakis), B (a device or its queues dedicated to one guest), C (the core multiplexes) and D (a driver guest serves the others) ([goals-and-hardware](goals-and-hardware.md#device-sharing)).

**Fixed now** (*reasoning*, the lean):

- **The unit is what the hardware separates**: a device frame range for its registers (B.1) and the interrupt sources it raises (B.1, G.4). A whole device and one SR-IOV function or queue are the same kind of grant if the hardware gives the function its own register range and interrupts; the core has no device object and no device class. This is what lets A and B use the interface unchanged.
- **The mediated path beside the direct one** is D: a driver domain holds the device and serves others over shared frames and notify (H2). It needs no core operation, so offering it beside the direct path costs the interface nothing; the spec's "room for a mediated path" is already there.
- **C is not in the core.** Checking device operations in the core grows the trusted base with each device class (same entry, "What is costly to add later"); the exokernel's packet filters are the precedent, and `RegisterPacketFilter` was dropped in A.2 for this reason.

**Deferred:** whether a device's functions are granted to guests directly (A) or through a driver domain (D), per device, to **M3 or M4**, whichever gives a guest its first device (same entry); whether hardware isolation holds on real devices, to the hardware checks after M4, which no chunk schedules yet ([open-questions](open-questions.md)).

### J.2 DMA and the IOMMU

*DMA and the IOMMU* offers A (IOMMU-confined), B (the guest is trusted with all memory), C (a trusted driver checks addresses) and D (IOPMP, a draft) ([goals-and-hardware](goals-and-hardware.md#dma-and-the-iommu)).

**Fixed now** (*reasoning*, the lean):

- **Physical names** (B.2, A) let B and C work without an IOMMU: a guest or driver writes physical addresses into descriptors.
- **Every mapping, CPU or IOMMU, is held by a capability**, so revoke reaches it. C.1's one mapping per frame capability extends to an IOMMU mapping as a second kind; seL4 keeps a page in a VSpace or an IOSpace, not both (manual §8.2.3, cited in the same entry). Adding IOMMU mappings later is then a new map target, not a new revocation rule.
- **Granting an unconfined DMA-capable device is granting all memory** (option B). The feature record (B.3) or the boot information says which devices an IOMMU covers, so a granter knows when it is making that grant. Hiding it would let a granter give a hostile tenant a device that defeats S4 without knowing.
- **Cache attributes** for non-coherent DMA (same entry, "Coherence") need a map flag later; F.7 refuses unknown flag bits, so adding one breaks no guest.

**Deferred:** IOMMU drivers and which devices they cover to **M3 or later**, on hardware (same entry); whether firmware leaves the IOMMU on to #4, settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md); DMA in flight when a frame is revoked, an open problem in prior work (same entry), to **M3 or M4**, whichever first gives a guest a DMA-capable device.

### J.3 Leakage and interference

*Leakage and interference* offers A (named, not defended), B (flush and pad), C (cache colouring), D (time partition) and E (core and bandwidth partition) ([goals-and-hardware](goals-and-hardware.md#leakage-and-interference)). The items earlier parts sent here:

- **Physical names and colouring.** C needs the frame allocator to know physical address bits (same entry); B.2's lean A exposes them, and C.5 puts a domain's kernel objects in memory its granter gave it, which is where per-domain kernel data for colouring would go (Ge et al. §3.3, in the same entry, *reasoning*). Colouring "rules out sharing of physical frames between domains" (Ge et al. §3.2, in the same entry), which H2's shared frames need; *reasoning:* this is a policy of the granting domain, which chooses whether two tenants share any frame. **Fixed now:** nothing more. **Deferred:** whether the core's own allocator colours, to **M3** (frame allocator).
- **The address right (C.2).** Whether withholding a frame's physical address hides anything a tenant could learn by timing stays *unverified*: no source on inferring physical address bits by timing was looked for in this chunk. **Fixed now:** the right exists (C.2), which is the costly-later part. **Deferred:** the question, to measurement after M4, which no chunk schedules; the decision that would use it (whether S4 granters withhold the right by default) to **M4**.
- **Readable counters (G.3, G.8).** Each architecture lets the core withdraw a guest's counter reads per context: CR4.TSD on x86_64 (`intel-sdm` Vol. 3A §2.5, cited in G.3), `CNTKCTL_EL1` on aarch64 (`arm-arm` §D24.10.15), `scounteren` on riscv64 (`riscv-isa-manual` Vol. II §4.1.5), the last only if firmware's `mcounteren` allows the read at all (G.3; whether OpenSBI sets its TM bit is still *unverified*). **Fixed now** (*reasoning*): whether a domain may read the counter is a **per-domain setting held in the domain**, set by a holder of **control**, defaulting to readable; event timestamps (G.3) reveal the counter at event times whatever the setting, so withholding the instruction alone hides less than it seems. **Deferred:** the default and whether timestamps are coarsened, to **#7** and **M5** (interposition uses the same control, J.5).
- **Interrupt charging (C.6).** An interrupt is charged to the domain running when it arrives. *Reasoning:* moving the charge afterwards to the domain the source is bound to (G.4) needs only the core's accounting, not a call. **Deferred** to **M4** (scheduling between domains).
- **Speculative reads beyond a table (F.7).** Whether the processor reads past the capability table before the index check resolves is a property of the core's code, not the interface. aarch64 has a barrier against data-value and flag predictions, CSDB (`arm-arm` DDI 0487 M.d §B2.6.4); a matching x86_64 and riscv64 mechanism for bounds checks was not found in the passages searched (*unverified*). **Fixed now:** nothing. **Deferred:** to **M3** (the capability table).
- **Flushing on a domain switch (B) and SMT siblings.** The switch path and its padding are **M4**'s (scheduling); sibling topology is in the feature record (I.1).

### J.4 Firmware services after boot (C.4)

C.4 left whether the initial domain may ask the core to make firmware calls for it (ACPI methods, UEFI runtime services). *Reasoning,* the lean: version 0 has no such operation. The core makes the firmware calls it needs itself (timer, IPIs, remote fences and hart start through SBI; I.3, I.4), and UEFI runtime memory stays reserved (C.4). A later operation is found by F.8's probe, so adding one breaks no guest. **Deferred** to **M3**, whose boot hand-out decides what the initial domain receives (C.4).

### J.5 The nine interposition questions

The questions are those of *Interposition* in [goals-and-hardware](goals-and-hardware.md#interposition); the per-architecture trap table is there. Placement of the shim and its first feature are **#7**'s; **M5** builds them (roadmap). For each question, what the interface fixes now (*reasoning* unless cited):

1. **Inputs reached without a core entry, and withdrawal per guest.** Device registers, DMA and shared frames are reached only through capabilities, so revoke withdraws them for one guest. Counters are a per-domain setting (J.3). Random-number instructions cannot be withdrawn this way: RDRAND runs at all privilege levels and can only be hidden by CPUID faulting on x86_64, and RNDR traps only to EL3 on aarch64 (same entry's table). **Fixed now:** every withdrawable input is withdrawable per domain. **Deferred:** what to do about random numbers, to **#7**.
2. **A domain property, fixed at creation or changeable.** **Fixed now:** interposition settings live in the domain (as J.3's counter setting), written by a holder of **control**; whether they may change while the domain runs, or only while it is stopped, is **#7**'s.
3. **A mediated path beside the direct one per device class.** Answered by J.1: a driver domain over frames and notify needs no core operation, and the direct path is the same grant of device frames and interrupts. **Fixed now.**
4. **Time and random numbers as core calls or a page.** The counter frequency is in the boot information and the counter in every record (G.3); there is no time call and no random-number call in version 0. Adding either is additive under F.8's probe. **Deferred** to **#7** (whether cooperating guests need them) and **M5**.
5. **Performance counters.** Version 0 gives guests none: on x86_64 RDPMC at user level needs CR4.PCE set (`intel-sdm` 325462-093 Vol. 2B, RDPMC), which the core leaves clear; the aarch64 and riscv64 controls were not checked (*unverified*). Exposing them later is additive; withdrawing them after guests use them is not (same entry). **Deferred** to **#7** and **M5**.
6. **A recorded guest with several cores.** Option E is a grant pattern: grants on one core only (B.4). Option F needs the core to change a recorded guest's mappings; page-table pages are kernel memory that only the core writes (C.5) and guests map by call (F.4), so F stays possible. **Fixed now:** that guests never write page tables directly. **Deferred** to **#7** and **M5**.
7. **Fault injection.** Every call has documented errors (F.4) and every event passes one place (G.2), so an injector at the core boundary can fail a call with an error the guest must already handle, or drop an event into the overflow path (G.6). **Fixed now:** nothing more. **Deferred:** which calls and events, and recording them, to **#7** and **M5**.
8. **Bind-time checks for work that bypasses the core.** Yes for every path in this interface: a mapping is checked when it is made (C.1, F.7) and withdrawn by revoke; device filters and rate limits (Arrakis §3.4, §4.7, cited in the same entry) are hardware the core would configure. **Fixed now:** the check is at bind time and revocation is the only withdrawal. **Deferred:** device filters, to **M3 or M4** for the first device and to the hardware checks after M4 (unscheduled).
9. **Time in role B.** No trap sees it; a grant's budget is measured by the core's timer, so role-B time is charged to whichever grant is running (C.6). **Fixed now:** nothing; the interface says it cannot account for it. **Deferred:** measuring it, to **M4** (scheduling).

### J.6 Against S1 to S4, role 2 and trusted roles A to D

*Reasoning:*

- **S1, kernel lab:** helps; devices as frames and interrupts let a guest write its own driver, and a driver domain is ordinary guest code.
- **S2, record and replay:** helps; a recorded guest can be given only mediated devices, no counter and one core, each per domain (J.5 questions 1, 3, 6), without changing other guests.
- **S3, fast server:** helps; the direct path is the default, and per-domain settings cost a register write per switch (same entry, "Cost per guest").
- **S4, untrusted tenants:** neutral; withdrawal is per domain, but random-number instructions and timing through shared caches stay open where hardware allows no defence (J.3, J.5 question 1), and an unconfined DMA device given to a tenant gives away all memory (J.2).
- **Role 2:** no IOMMU or virtualization feature is required; each hardware-dependent defence is optional.
- **Trusted roles A to D:** no change from C.4; role-B time stays unaccounted (J.5 question 9).

### J.7 Part J in one sentence each

- **Devices:** a device or a queue is granted as its register frames and interrupt sources, with no device object, and a driver domain is the mediated path.
- **DMA:** every CPU or IOMMU mapping is held by a capability, and the boot information says which devices an IOMMU covers.
- **Leakage:** the address right and a per-domain counter setting are fixed now; colouring, flushing and interrupt charging are M3's and M4's.
- **Interposition:** every input that can be withdrawn is withdrawn per domain through capabilities or domain settings, and the rest is #7's and M5's.

### J.8 For ADR 0007: what is left open, and where

**Values and designs left to M3** (section where stated): the Rust spelling of names (A.1); Rust result types (A.2); how unused space in a memory range is tracked (C.5); the maximum nesting depth (D.6); the revoke step budget *B* (E.3); how a delete and a revoke unit keep a fixed bound with parent links (C.3); the maximum derivation depth (E.4); operation numbers, the two of F.8 frozen once assigned (F.8); the badge, budget and inspect field widths, and the unit of a time grant's budget and period (F.4); that a revoke step under multicore structure B or C makes progress or is fair against derives (I.6); the canonical check, or a return through IRET, for a program counter written by write context on x86_64 (F.7); the fixed-size user state the register block holds beyond the general-purpose registers, program counter, stack pointer and flags, per architecture (F.1); which fault causes are reported after the instruction, per architecture (G.3); the index and generation split of a reference (F.3); the maximum entries per batch call (F.6), and whether a batched map or unmap has a page-count cap and create domain a table-size cap that would admit it (F.6); the number *N* of attempts at the notify OR (G.3 item 3); the core's own mapping of physical memory (F.7); queue frame and record sizes, which may change before M4 (G.3); the alarm ordering structure (G.4); the fast path for notify and wait (H.4, H.7); the multicore structure A, B or C, the cores a shootdown targets, the tag assignment and the lock order (I.3, I.5, I.6); the default handler core for routed faults (I.7); whether the allocator colours (J.3); speculation hardening of the table lookup (J.3); firmware calls for the initial domain (J.4); IOMMU drivers, on hardware (J.2).

**Left to M3 or M4, whichever gives a guest its first device:** device grants direct or through a driver domain (J.1); DMA in flight at revocation (J.2); device filters (J.5 question 8).

**Left to #8:** the ABI crate's name and the workspace layout (A.2).

**Left to M4:** carving a grant with a different period (C.6); measuring a reply delayed by the receiver's budget and the copy before validation (H.7); the default for the address right towards tenants (J.3); interrupt charging and the switch-path flush (J.3); role-B time (J.5 question 9).

**Left to #7 and M5:** counter readability by default and coarsened timestamps (J.3); random numbers (J.5 question 1); when interposition settings may change (question 2); time and random-number calls (question 4); performance counters (question 5); multicore recording (question 6); fault injection (question 7).

**Left to measurement after M4, with no chunk scheduled:** whether withholding the address right hides anything from timing (J.3); hardware isolation of shared devices and device filters (J.1, J.5 question 8).

**Still *unverified* in parts I and J:** whether two x86_64 processors' TSCs agree (I.2); the aarch64 IPI mechanism (I.4); whether OpenSBI sets `mcounteren.TM` (G.3, J.3); an x86_64 and riscv64 bounds-check speculation barrier (J.3); the aarch64 and riscv64 performance-counter controls (J.5).

**Deferrals to parts I and J closed here:** B.7's per-core state (I.1, I.3); D.2's tags (I.5); D.4's routing (I.7); E.3's and F.6's remote invalidation (I.3); E.7's and F.7's cross-core table changes and F.9's two cores on one table (I.6); G.8's, H.4's and H.6's cross-core delivery (I.4); A.2's packet filter (J.1); C.4's firmware calls (J.4); C.6's interrupt charging, F.7's speculative read, G.3's and G.8's counter, and B.2's and C.2's address right (J.3).

## K. Fit

Each decision of parts B to J, taken together, is set against ADR 0003's scenarios (S1, kernel lab: two different guest kernels side by side, one crashing without affecting the other; S2, record and replay of one guest; S3, fast server: one guest driving a network card with little core involvement, on several cores; S4, untrusted tenants: hostile guests sharing a machine and one of its devices), its role-2 goals (production use, hostile guests, performance on real multicore hardware, where hardware is heading), and its trusted roles (A, boot code that ran before the core, trusted for the memory map and hardware description it hands over; B, resident code more privileged than the core, such as SMM, EL3 firmware or M-mode SBI firmware, whose running time the core cannot see; C, firmware services the core calls, such as UEFI runtime services, ACPI, PSCI and SBI; D, microcode and other processors) ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)). ADR 0003's rule: a design that **rules out** a role-2 goal or a scenario needs an ADR saying what is given up; one that **hinders** one says why. The verification costs are those of [goals-and-hardware](goals-and-hardware.md#5-measuring-and-verifying) §5: bounded work per call, no allocation policy in the core, and per-core state, with the fewest core object types and operations. Each part's own fit section (B.7, D.4, E.7, F.9, G.8, H.6, I.8, J.6) has the detail; this part collects it and adds the cost of changing each decision later. *Reasoning* throughout, citing the section that holds the evidence.

### K.1 Against S1 to S4, role 2 and trusted roles A to D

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
| Shared frames, notify and wait; no message call (H2, H.7) | helps | helps, with shared-frame data recorded as memory (H.6) | neutral to helps | helps: a notify flood leaves at most two records unread (G.3 item 3) | open | none |
| Per-core naming; *retry* and asynchronous stop not promised away (I) | neutral | neutral: cross-core order is a core-only input (I.2) | helps | neutral to helps: topology lets granters keep tenants off sibling threads (I.1) | all three multicore structures stay open (I.8) | B: on riscv64 shootdown and IPIs go through SBI (I.3, I.4) |
| Devices as register frames and interrupts; driver domains; per-domain interposition settings (J) | helps | helps | helps | neutral: random-number instructions and shared caches stay open where hardware has no control (J.6) | no IOMMU or virtualization feature required (J.6) | D: an unconfined DMA device given to a tenant gives away all memory (J.2) |

No decision rules out a scenario or a role-2 goal. The hindrances, each with its reason in the section named: S2 by physical names (B.2), S3 by the two crossings for an isolated application (D.2) and the receiver's budget delaying a reply (H.4), and S4 by physical names (reduced by the **address** right) and by inputs no core can withdraw (J.5 question 1). Role 2's "where hardware is heading" is hindered by ADR 0004's user-mode guests, not by this interface ([ADR 0004](../adr/0004-privilege-model.md), Consequences; L.5).

### K.2 The verification costs

| Cost | Where the interface stands | Exceptions and limits |
|---|---|---|
| **Bounded work per call** | Every operation returns (F.5); revoke and destroy do at most *B* units per call (E.3, E.5); batch runs at most a fixed number of entries (F.6); routing walks at most the maximum nesting depth (D.6); a derive's ancestor walk at most the maximum derivation depth (E.4); notify and event delivery do bounded work with no queue of waiters (G.6, H.4), the notify OR at most *N* attempts on guest memory, the core's only read-modify-write there (G.3 items 2 and 3) | **Delete** and a revoke unit cost the number of children while parent links must be rewritten (C.3, open for M3); **set timer**'s ordering grows with the contexts on a core (G.4, M3's structure); a step that removes mappings waits for other cores' invalidation, on riscv64 through firmware (role B), which the core cannot bound (I.3) |
| **No allocation policy in the core** | Every kernel object is made in a memory range the caller names (C.5); the caller chooses every destination slot (F.3); page-table pages come from a range bound to the domain (C.5); event queues and batch lists are the guest's frames (F.6, G.3); grants are carved, so no admission test (C.6) | How unused space in a range is tracked (C.5), address-space tags (I.5) and the alarm structure (G.4) are the core's own bookkeeping, not policy, and are M3's |
| **Per-core state** | Contexts, event queues, notify words, alarms and time grants are per core, named by a core index (I.1); nothing is global except the index space (I.1) | Capability tables, frames and page tables are per domain and shared by its cores, so each multicore structure needs I.6's ordering for the revoke mark, and unmapping needs shootdown (I.3) |
| **Fewest object types and operations** | Object types: memory range, frame range, device frame range, domain, time grant, interrupt source, port range (C.2) and interrupt control (C.4); no thread, endpoint or message object (B.7, H.5); F.4's operations, two of them with numbers frozen once M3 assigns them (F.8) | Every addition is found by probe (F.8) |

The spike (`spikes/capability-model/`) tested derive, revoke steps and routing on one core with no concurrency, and its delete is bounded by its table length (log, 2026-12-07, "decision children found by scanning the caller's fixed table"); none of the multicore rows is measured (part I's introduction).

### K.3 The cost of changing each decision later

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

## L. End to end

The interface walked through the whole system, in five steps. Each names the operations (F.4) and the events (G.1) it uses; a step the interface cannot express is a **finding**, either fixed in the decision or recorded as a limit. *Reasoning* unless cited. *I* is the initial domain; *A* and *B* are two guests.

### L.1 Boot: the initial domain divides authority between two guests

**Before any call.** Role A hands the core a memory map and a hardware description (ADR 0003); the core builds *I* from them as C.4 lists: a memory range for each usable region, a device frame range for each device region, interrupt control, on x86_64 a port range covering all ports, a time grant with budget equal to period on each core, a domain capability to itself, and the boot information frame, which also carries the interface version (F.8) and the counter frequency (G.3).

**Finding 1: the guest images are not in C.4's hand-out.** On x86_64 the boot path is Limine ([ADR 0005](../adr/0005-boot-path-and-toolchain.md)), whose Module response gives each file's address, size and path, the file arriving as bytes, not loaded as an executable, and whose memory map types modules apart from usable memory ([boot-path](boot-path.md) §2.1). C.4 gives *I* only usable RAM, so *I* would hold no capability to the bytes of the two guests it must start. **Fixed in the decision:** the hand-out also holds a frame range, with **read** and **derive**, for each boot module, listed in the boot information frame. On aarch64 and riscv64 the core is a plain executable started by QEMU (ADR 0005), and how guest images reach memory there (built into the core image, or placed by QEMU) is M2's or M3's.

**Dividing authority** (one batch, F.6, except where noted):

| Action of *I* | Operations |
|---|---|
| Learn the version, if not from the boot information | **interface version**, **probe operation** (F.8), each its own call, since neither is batched (F.6) |
| Receive its children's faults and calls | **set event queue** on **self**, with a frame retyped for the ring (G.3) |
| Make the guests' memory | **retype** frames from a memory range; **derive** (carve) memory ranges for each guest's domain object, table and page tables (C.5) |
| Create *A* and *B* | **create domain**, twice, flags zero, each its own call, since create domain is not batched (F.6); each starts stopped, with *I* as parent and handler (D.6) |
| Give each guest its share of the core | **derive** (carve) a time grant from *I*'s, same period, into each table (C.6); *I* keeps a part for itself, since it serves the console below |
| Load each image | **map** a module's frames into *I* (**self**) to read its headers, **derive** the frames into the guest's table or copy them into new frames, and **map** them into the guest through the domain capability (C.2, D.6 step 3) |
| Start each guest | **write context** (entry point, stack, arguments), **resume** (D.6 step 4) |
| Share a frame and notify rights for M4's message | as H.2's setup: **derive** a frame into both tables, and a domain capability with only **notify**, badged, into each (H.3) |

**Console output**, which M4's demonstrations need for their test to read. Under QEMU the boot console is a UART: devicetree's `/chosen` node has a `stdout-path` property naming the node of the boot console device (`devicetree` 0.4 §3.6, Table 3.7). Measured here (log, 2026-12-07, "console devices measured here", QEMU 11.1.3): on aarch64 `virt` a PL011 at 0x0900_0000, 0x1000 bytes; on riscv64 `virt` an NS16550A at 0x1000_0000, 0x100 bytes, alone in its 4 KiB page; on x86_64 `q35` an ISA serial port at I/O base 0x3F8, interrupt 4. In this interface the first two are device frame ranges and the third a port range (B.1), all in *I*'s hand-out (C.4). Two ways to give a guest output:

- **A device-register grant.** *I* **derive**s the UART's device frame range (or the port range 0x3F8 to 0x3FF) into one guest, which **map**s it with **read** and **write** and writes the transmit register itself; on x86_64 the core opens the ports through the TSS bitmap when the guest runs (B.1). Only one guest can have it: two guests writing one UART's registers would interleave their bytes, and neither can arbitrate.
- **A parent's service** (the lean). *I* keeps the UART and **map**s it into itself (**self**). Each guest gets a console frame shared with *I* and a notify capability to *I* with its own badge, derived from *I*'s capability to itself (C.4, H.3). A guest writes bytes into its frame and calls **notify**; *I* receives a **notify** event, sees the badge, copies the bytes out (F.7's read-once rule, applied by *I*), and writes them to the UART. Both guests print, their output told apart by badge. It needs no core operation beyond those of H2, and it is part J's mediated path (J.1) with the UART as the device.

**Events used:** **notify** (console), **child fault** and **child call** (D.6, in *I*'s ring), **slice start** and **slice end** if a guest asks for them. M4's other demonstrations need no operation: the core takes the CPU back at budget exhaustion (B.6); a guest's crash is a **child fault** to *I*, which calls **destroy** (E.5) while the other guest runs.

### L.2 A microkernel guest runs its servers and applications as child domains

Guest *A* is a microkernel. Its own tree (D.6):

| Action | Operations | Events |
|---|---|---|
| Create a server and an application from its own memory | **derive** (carve) memory ranges; **create domain** for each; **derive** time grants carved from *A*'s (C.6) | |
| Give the server a device | **derive** a device frame range and an interrupt source into the server's table; the server **map**s the frames and calls **bind interrupt**, then **ack interrupt** after each one (G.4) | **interrupt** |
| Connect application and server | as H.2, with *A* as the common ancestor: **derive** a shared frame and badged notify capabilities into both (C.7) | **notify** |
| Application calls *A*'s kernel | a number in F.8's reserved range traps and becomes a **child call** to *A*; *A* answers with **write context** and **resume** in one **batch**: 2 crossings (D.2) | **child call** |
| Application page fault | routed to *A*; **map**, **write context** if needed, **resume** in one **batch**: 2 crossings (D.2, G.5) | **child fault** |
| *A* schedules threads inside each domain | none: each domain's own scheduler runs in its slice (B.5) | **slice start**, **slice end**, **timer** (**set timer**) |
| A server crashes | *A* receives the fault and **destroy**s or restarts the server; *A*'s other children keep running (D.6, E.5) | **child fault**, **revoked** in the domains that held capabilities derived from the server's |

**Limit, not a finding.** A pager that is a sibling of the application cannot be its handler, since handlers are ancestors (D.6); *A* either forwards the fault to the pager at 2 more crossings, or creates the application from the pager so that the pager is an ancestor. Both are expressible. How *A* divides its own time among its children is through the grants it carves; the core's scheduling algorithm across grants is B.5's open item.

### L.3 M4's typed message between two guests

H.2 walks it in full. **Operations:** **retype** and **derive** (the shared frame, into both tables), **derive** (badged **notify** capabilities), **create domain** (in L.1), **set event queue** and **map** (**self**) by each guest, **wait** with a notify target (send and wait in one call), **set timer** (the timeout). **Events:** **notify**, **timer** (a missing reply), **revoked** (the peer destroyed, E.6). 2 crossings per round trip on one core (H.2). Both guests use only what *I* gave them in L.1, which is M4's "using only permissions they were given" ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md)).

### L.4 The shim sees each crossing as an architecture-independent event (#7)

ADR 0004 places the shim inside the core at the trap boundary, or as a less privileged component the core forwards events to ([ADR 0004](../adr/0004-privilege-model.md), decision 5). At the trap boundary:

- **Every call** arrives as F.2's record: the operation number and six argument words, read from saved registers by architecture-specific code, whatever the entry instruction (F.2). Return from upcall and write context also read a register block, and batch a list, from guest memory; each is copied once into core memory (F.7), so the shim captures that copy with the call, and sees each batch entry as a call.
- **Every event** is written as a G.3 record at one place in the core (G.8): kind, core index, sequence number, subject, timestamp and payload. A fault's payload has an architecture-independent cause beside the raw syndrome (G.3); a shim written once for three architectures works on the first and passes the second through.
- **Per-domain policy** is the interposition settings held in the domain and written by a holder of **control** (J.5 question 2), which is where the shim note puts its per-domain policies ([shim-layer](shim-layer.md), "Proposed placement"; that note is transcript-derived, so this is a match with a proposal, not evidence).

**Operations used:** at the trap boundary the shim observes every operation of F.4 and adds none in version 0; the interposition settings are written through the domain capability with **control** (J.5 question 2); the forwarding variant below uses **create domain** (forward-all flag), **set handler**, **set event queue**, **write context**, **resume** and **batch**. **Events:** all nine kinds of G.1 at the trap boundary; **child call** and **child fault** in the forwarding variant.

**Limit, recorded for #7.** What enters a domain without a crossing is not a crossing, so the shim cannot see it: data in shared frames and rings read by polling (H.6), counter reads unless the domain's counter setting withdraws them (J.3), random-number instructions, which cannot be withdrawn at user level on x86_64 or aarch64 (J.5 question 1), cross-core ordering only the core sees (I.2 item 3), and role-B time (J.5 question 9). **The forwarding variant** is expressible for calls and faults: a domain created with the forward-all flag (F.8) under a shim domain as handler sends every call to it as a **child call**, at 2 crossings (F.8), and its routed faults arrive as **child fault**. Its interrupts, timer and slice events go to its own queue, not to the handler, so a less privileged shim sees those only if the core also forwards them, which version 0 does not; that is #7's to decide.

### L.5 A later compatibility domain, or a virtualization-mode guest kind, on the same ABI

**A compatibility domain** ([compatibility](compatibility.md)), for a Linux system-call personality: a personality domain *P* creates the foreign program's domain *X* with the forward-all flag (F.8). *X*'s SYSCALL on x86_64 puts the number in RAX and arguments in RDI, RSI, RDX, R10, R8 and R9, the same registers as F.1 (`x86-64-psabi` §A.2.1, in F.1), so each foreign call reaches *P* whole as a **child call** record (G.3). *P* does the work with its own operations (**map** into *X* through **control** for memory calls, for one), then **write context** with the result and **resume**, in one **batch**: 2 crossings per foreign call (F.8). Faults reach *P* as **child fault**. Whether the aarch64 and riscv64 Linux conventions also match F.1's registers was not checked (*unverified*); a mismatch costs *P* a register shuffle, not an interface change, since *P* reads the full context. D.3's fork cost (no shared page tables) is the recorded limit for a POSIX personality. A WASI runtime is an ordinary library inside a domain, its calls are procedure calls into the runtime, and it needs no flag (*reasoning*; the [compatibility](compatibility.md) note's row "implement the WASI calls on our rings" is transcript-derived and gives no source).

**A virtualization-mode guest kind** (ADR 0004's option B, added later with its own ADR): its calls arrive by VMCALL or VMMCALL, `HVC`, or `ecall` from VS-mode (cause 10) ([privilege-model](privilege-model.md) §7.3), and F.2 makes them the same record, with the number in the same register on x86_64 and aarch64; on riscv64 such a guest's `ecall` is also its SBI call, and how the core tells the two apart is open (F.2). **Finding 2, recorded as a limit:** the rest of such a guest is not expressible in version 0. **Map** has no guest-physical (second-stage) target; G.3's fault causes have no second-stage fault or exit kinds; **read context** and **write context** carry no guest-privileged register state (EL1 system registers, VS-mode CSRs, VMCS fields). ADR 0004 gives these up until B is added ([ADR 0004](../adr/0004-privilege-model.md), Consequences), and each is additive: a create-domain flag for the guest kind, a map target, new cause values and a larger context block, found by **probe operation** (F.8). The only part that is costly later, how a riscv64 VS-mode guest's core calls are told apart from its SBI calls, is not fixed by version 0: the SBI reserves no EID range for it (F.2), so it is left to the ADR that adds the guest kind, and settling it earlier is cheaper.

**Operations used:** **create domain** (forward-all flag), **set handler**, **set event queue**, **map**, **write context**, **resume**, **batch**, **probe operation**. **Events:** **child call**, **child fault**.

### L.6 Findings

1. **Guest images at boot** (L.1): C.4's hand-out gains a frame range per boot module; fixed in the decision.
2. **A virtualization-mode guest kind** (L.5): only its call path is expressible in version 0; the rest is recorded as a limit, additive later.

Limits recorded, not findings: the sibling pager (L.2, D.6), the inputs a shim cannot see without a crossing and the forwarding variant's missing events (L.4, J.5), and fork without shared page tables (L.5, D.3).

## Items assigned to #6

Every item assigned to this issue, with the section that treats it and its outcome. *Answered* means the note gives a lean for ADR 0007; *shaped* means the note fixes what is costly to add later and defers the rest to the chunk or milestone named. No M3, M4 or M5 chunk issue exists yet (log, 2026-12-07, "no M3, M4 or M5 chunk issue"), so deferrals name a milestone of the [roadmap](../roadmap.md), #7 (the shim) or #8 (the crate layout). Items with no milestone to fit go to **a follow-up issue to be opened when ADR 0007 is accepted**.

| # | Item | Source of the item | Sections | Outcome |
|---|---|---|---|---|
| 1 | Which resources the interface multiplexes | [open-questions](open-questions.md) row 4 | B.1, B.3, B.4, C.5 | **Answered:** frames, kernel memory as memory ranges, cores by index and time as grants, interrupt sources, device frames, x86_64 port ranges |
| 2 | How capabilities are represented and revoked | open-questions row 4 | C.1 to C.3, E, F.3 | **Answered:** a flat table per domain, slot and generation references, a derivation tree, revoke in bounded re-issued steps with derives below it refused. **Deferred to M3:** the constants and a fixed bound on delete (C.3) |
| 3 | The call ABI per architecture | open-questions row 4 | F.1 to F.8 | **Answered:** SYSCALL, `SVC #0`, ECALL; number in RAX, X8, A7; six arguments; status and value. **Deferred to M3:** operation numbers (F.8); open for a later riscv64 VS-mode guest kind: telling core calls from SBI calls (F.2) |
| 4 | The shared event page or ring | open-questions row 4 | G.2, G.3, G.6 | **Answered:** a ring of 128-byte records in a guest frame, an upcall mask, an overflow mark. **Deferred to M3:** sizes, which may change before M4 |
| 5 | *Multicore structure* | goals-and-hardware entry | I | **Shaped:** per-core naming, *retry* and asynchronous stop not promised away, cross-core guarantees for unmap and notify. **Deferred to M3:** A, B or C |
| 6 | *DMA and the IOMMU* | goals-and-hardware entry | J.2 | **Shaped:** every mapping held by a capability; the boot information says which devices an IOMMU covers. **Deferred:** IOMMU drivers to M3 or later; DMA in flight at revocation to M3 or M4, whichever first gives a guest a DMA device |
| 7 | *Revocation* | goals-and-hardware entry | E | **Answered:** revoke over the derivation tree is the core's one mechanism; asking first and deadlines are the granter's policy; derives below a running revoke refused. **Deferred to M3:** *B* and the maximum derivation depth |
| 8 | *Calls, events and interrupt delivery* | goals-and-hardware entry | F, G, H | **Answered:** delivery by events in rings with polling allowed (option B), interrupts taken by the core as events (option a), no message call (H2) |
| 9 | *Leakage and interference* | goals-and-hardware entry | J.3 | **Shaped:** the **address** right and a per-domain counter setting. **Deferred:** colouring to M3; switch-path flushing and interrupt charging to M4; counter default to #7 and M5; whether withholding the address hides anything from timing to a follow-up issue to be opened when ADR 0007 is accepted |
| 10 | *Alike cores and memory* | goals-and-hardware entry | B.3, I.1 | **Answered:** dense core indices and a per-core feature record with topology; placement is the granter's |
| 11 | *Accounting of kernel memory and CPU time* | goals-and-hardware entry | C.5, C.6 | **Answered:** kernel memory supplied by the caller; time grants carved. **Deferred to M4:** carving with a different period, role-B time |
| 12 | *Device sharing* | goals-and-hardware entry | J.1 | **Shaped:** the unit is a register frame range and its interrupts; a driver domain is the mediated path. **Deferred:** direct or mediated per device to M3 or M4, whichever gives a guest its first device; hardware isolation of shared devices to a follow-up issue to be opened when ADR 0007 is accepted, and real hardware to the roadmap's "Later" |
| 13 | *Authority at boot* | goals-and-hardware entry | C.4, J.4, L.1 | **Answered:** option A, an initial domain holding all authority, with boot modules added (L.1, finding 1). **Deferred to M3:** firmware calls for the initial domain (J.4) |
| 14 | *Failure and restart* | goals-and-hardware entry | D.6, E.5, G.5, H.2 | **Answered:** faults routed to a handler or an ancestor, destruction as a stepped revoke as the fallback, timeouts by **set timer** |
| 15 | *Physical names visible to guests* | goals-and-hardware entry | B.2, C.2 | **Answered:** physical names (A), readable only with the **address** right |
| 16 | *Interposition* question 1: inputs reached without a core entry | goals-and-hardware entry | J.5 | **Shaped:** each withdrawable input is withdrawable per domain. **Deferred to #7:** random numbers |
| 17 | *Interposition* question 2: a domain property, fixed or changeable | same | J.5 | **Shaped:** settings live in the domain, written with **control**. **Deferred to #7:** when they may change |
| 18 | *Interposition* question 3: a mediated path per device class | same | J.1, J.5 | **Answered:** a driver domain, with no core operation |
| 19 | *Interposition* question 4: time and random numbers as calls or a page | same | G.3, J.5 | **Shaped:** counter frequency in the boot information, counter in every record, no call. **Deferred to #7 and M5** |
| 20 | *Interposition* question 5: performance counters | same | J.5 | **Shaped:** none given to guests in version 0. **Deferred to #7 and M5** |
| 21 | *Interposition* question 6: a recorded guest with several cores | same | J.5 | **Shaped:** guests never write page tables directly. **Deferred to #7 and M5** |
| 22 | *Interposition* question 7: fault injection | same | J.5 | **Shaped:** documented errors per call and one event path. **Deferred to #7 and M5** |
| 23 | *Interposition* question 8: bind-time checks for work that bypasses the core | same | J.5 | **Answered:** checks at bind time, revocation the only withdrawal. **Deferred:** device filters to M3 or M4 for the first device, and their hardware checks to a follow-up issue to be opened when ADR 0007 is accepted |
| 24 | *Interposition* question 9: time in role B | same | J.5, C.6 | **Shaped:** the interface states it cannot account for it. **Deferred to M4:** measuring it |
| 25 | Guests call the core by system call, not hypercall | [ADR 0004](../adr/0004-privilege-model.md) decision 5; [privilege-model](privilege-model.md) §7.3 | F.1 | **Answered** |
| 26 | Faults and interrupts reach a guest by upcall or event, defined from the first version | ADR 0004 decision 5; privilege-model §7.3 | G.1, G.2, G.5 | **Answered** |
| 27 | Call numbers and the register convention independent of the entry instruction | ADR 0004 decision 5; privilege-model §7.3 | F.2, L.5 | **Answered** for U-mode guests, whose calls are never SBI calls (F.2). **Open,** for the later chunk that adds a riscv64 VS-mode guest kind: telling its core calls from its SBI calls, which the SBI reserves no EID range for (F.2) |
| 28 | The cost of a core call per mapping, reduced by batching | ADR 0004, Consequences; privilege-model §7.3 | F.6 | **Answered:** a batch of 64-byte entries in a frame |
| 29 | Physical names visible or opaque | privilege-model §7.3 | B.2 | **Answered:** visible (item 15) |
| 30 | Interrupts through the core or polling | privilege-model §7.3 | G.2 | **Answered:** through the core as events, with rings a guest may poll |
| 31 | Per-guest trap controls or guest cooperation for interposition | privilege-model §7.3 | J.3, J.5 | **Shaped:** per-domain settings held in the domain. **Deferred to #7 and M5:** defaults |
| 32 | A virtualization-mode guest kind's entry (VMCALL or VMMCALL, `HVC`, `ecall` from VS-mode) sharing the ABI | privilege-model §7.3 | F.2, L.5 | **Answered** for the call path; the rest is a limit (L.5, finding 2). **Deferred** to the later chunk that adds ADR 0004's option B, which the roadmap does not yet schedule: a follow-up issue to be opened when ADR 0007 is accepted |

## Verdicts

- **H3, what a domain is: supported** (B.7). A domain is one address space with one execution context on each core it holds a grant on; its threads are its own, scheduled within its slices through events. Against seL4's threads and address spaces it adds no thread or address-space object; against Barrelfish's dispatchers it folds the per-core context into the domain. Its cost, a domain that loses the core while a call blocks, is removed by F.5 (no call blocks) and G.7 (wait).
- **H1, the domain tree: supported, refined** (D.5, D.6, G.5). A domain creates children from a subset of its capabilities; faults and unrecognised calls go to the handler, which may be any ancestor, set by a holder of the domain's capability with **control**, and a domain cannot set its own handler without that capability. 2 crossings per application call to its guest kernel, and 2 per fault fixed in one batch, 3 without it (D.2). The handler's record names the domain by the handler's own capability (G.5).
- **H2, the strict stance: supported** (H.7). The core keeps event delivery, notify, wait, one alarm per context and bind and ack interrupt, each because no guest can provide it safely (H.5); it has no message call, endpoint or core-scheduled thread. M4's typed message takes 2 crossings per round trip on one core (H.2).

The three fit together: H3 gives H1 one place for the parent link and the handler (D.3), and the rule that no call blocks is what lets H3 do without core threads (F.5, G.7). Part L found two gaps, one fixed in the decision (boot modules) and one recorded as a limit (a virtualization-mode guest kind), and neither changes a verdict.
