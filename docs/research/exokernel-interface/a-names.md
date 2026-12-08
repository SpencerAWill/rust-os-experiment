# A. Names

Status: Reference: not a decision (2026-12-07). A part of [the exokernel interface note](README.md); the decision is [ADR 0007](../../adr/0007-exokernel-interface.md).

## A.1 Glossary

The ADRs already use *core* for the program in kernel mode and *guest* for what runs above it in user mode ([ADR 0004](../../adr/0004-privilege-model.md); [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md)); the roadmap uses *domain* for what M3 creates ([roadmap](../../roadmap.md), M3). The names below keep those three and add the rest. They are this note's working names; the Rust spelling is left to M3.

| Name | Meaning |
|---|---|
| **core** | The program in kernel mode (ring 0, EL1, S-mode) that multiplexes the hardware ([ADR 0004](../../adr/0004-privilege-model.md)). |
| **guest** | The software a domain runs: a microkernel, a library OS, or a program. |
| **domain** | The unit the core isolates and accounts to: one address space, a capability table, and, per part B.7, one execution context on each core it holds time on. |
| **child domain** | A domain created by another domain from part of its capabilities (part D decides the structure). |
| **initial domain** | The first domain, given the authority the core does not keep (*Authority at boot* in [goals-and-hardware](../goals-and-hardware/4b-leakage-to-authority.md#authority-at-boot)). |
| **capability** | An unforgeable reference to a resource with rights, held in a domain's capability table (part C). |
| **slot** | The index a domain uses to name one of its own capabilities in a call; meaningful only in that domain's table. |
| **frame** | A page-sized, page-aligned range of physical memory, named by its physical address (part B.2). |
| **device frame** | A frame of device registers (MMIO), mapped with device memory attributes (part B.1). |
| **port range** | On x86_64, a range of I/O port numbers a domain may use (part B.1). |
| **interrupt source** | One interrupt line or message source of one interrupt controller (part B.1). |
| **core index** | A small integer the core assigns to each processor at boot (part B.3). |
| **time grant** | The right to run on one core for a budget in every period (part B.4). |
| **execution context** | A domain's saved register state on one core, and the entry point events are delivered to. |
| **core call** | A guest's request to the core by system call (SYSCALL, SVC, ecall; [ADR 0004](../../adr/0004-privilege-model.md)). |
| **operation** | One kind of core call, named by an operation number. |
| **event** | A record the core gives a domain about something that happened (an interrupt, a fault, a slice start or end, a notify). |
| **upcall** | The core's transfer of control to a domain's event entry point. |
| **event queue** | Memory the domain supplies in which the core writes event records (part G). |
| **notify** | The event one domain causes in another through a capability, carrying no payload (part H). |
| **map / unmap** | Operations that enter or remove a frame in a domain's address space with given rights. |
| **revoke** | The operation that withdraws capabilities derived from one capability (part E). |

## A.2 The transcript's names and their replacements

Each row names a term from the transcript's interface sketch (lines 476 to 596) and what replaces it here. "Dropped" means the concept has no counterpart in this interface; the reason is given. "Part X" means the replacement's details are decided there.

| Transcript line | Transcript name | Replacement | Reason |
|---|---|---|---|
| 478 | "Layer 0" exokernel | **core** | The ADRs' term ([ADR 0004](../../adr/0004-privilege-model.md)). |
| 479 | "Layer 1 Microkernel (LibOS)" | **guest** (a microkernel guest or a library-OS guest) in a **domain** | The ADRs' term; a guest is the software, the domain the isolated unit (A.1). |
| 479 | "hypercalls/syscalls" | **core call** | ADR 0004 chose system calls, not hypercalls. |
| 481, 591 | `exo-abi` shared crate | the **ABI definitions** shared by the core and guests | The crate's name and layout are M3's ([roadmap](../../roadmap.md), M3). |
| 490 | `CapId` (a 64-bit id) | **slot** | A per-domain index, not a global id; representation in part C. |
| 495, 591 | `ExoCall` | **operation** (operation number) | Readable name; the operation set is part F's. |
| 497 | `YieldSlice` | **yield** (give up the rest of the current slice) | Kept as a concept; part B.5. |
| 498 | `SpawnDomain` | **create domain** (a child domain) | Part D. |
| 499 | `BindCore` | **time grant** on a core | Part B.4: a core is granted as time, not bound whole. |
| 502 | `AllocFrame` (4 KB frames, returning a `CapId`) | dropped | The core holds no allocation policy: frames reach domains in the boot hand-out and are divided by deriving capabilities (part C; *Accounting* option A in [goals-and-hardware](../goals-and-hardware/4b-leakage-to-authority.md#accounting-of-kernel-memory-and-cpu-time)). |
| 503 | `MapFrame` | **map**, with **unmap** | Part B.1; rights and batching in part F. |
| 504 | `RevokeAck` | **revoke**; whether a domain acknowledges a revocation is part E's question | Part E. |
| 507 | `BindIrq` | **bind interrupt** (an interrupt-source capability whose events go to a domain) | Part B.1, part G. |
| 508 | `MapMmio` "via IOMMU" | **map** of a **device frame** | MMIO is reached through the CPU's page tables, not an IOMMU (B.1); the design may not assume an IOMMU ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md), minimum CPU table, "provisional"). |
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
| 579 | Limine loads both binaries | the boot path of [ADR 0005](../../adr/0005-boot-path-and-toolchain.md) | Limine is option A on x86_64 only; aarch64 and riscv64 boot without it. |
| 580 | "Layer 0 initializes ... IOMMU, and physical RAM bitmap" | the core's frame records (part C) | IOMMU dropped (ADR 0003); a bitmap is an implementation detail. |
| 581 | "Domain 0" | **initial domain** | Readable; part C's authority at boot. |
| 581 | `CapId`s to "all remaining physical RAM and PCIe devices" | the **boot hand-out** | Part C. |
| 582 | "io_uring IPC" built by Layer 1 | dropped as a name; rings in shared frames with **notify** | The core has no IPC object; a ring between guests is their own convention over shared frames (part H, H2). |
| 583 | `SpawnDomain` with 2 cores and 512 MB | create domain, then time grants on two cores and frame capabilities | B.4. |
| 589-594 | workspace layout (`layer0-exokernel/`, `layer1-microkernel/`) | dropped | Crate layout is M3's. |

The fields of the event variants (lines 532 to 535: `irq_line`, `timestamp_ns`, `frames_needed`, `deadline_ns`, `from_domain`, `payload`) fall under their variant's row: the interrupt source becomes the record's subject and the timestamp the raw counter (G.3); `frames_needed` and `deadline_ns` belong to a revocation request, which is a message between guests (E.2); `from_domain` becomes the notify badge (H.3); a payload travels in a shared frame (H.2).
