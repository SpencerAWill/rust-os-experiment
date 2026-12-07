# ADR 0007: The exokernel interface, version 0

Status: Accepted (2026-12-07), in [chunk 014](../chunks/014-exokernel-interface/spec.md) ([#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6)). Evidence: [exokernel-interface.md](../research/exokernel-interface.md) ("the note" below, with part letters A to L) and the spike [`spikes/capability-model/`](../../spikes/capability-model/README.md).

## In plain words

This ADR says what a guest can ask the core for, and how. A guest is a microkernel, a library OS or a program. The core is the small program in kernel mode. The core hands out physical memory, processor time, interrupts and device registers as *capabilities*: unforgeable references held in a table, each with rights, that a domain can pass on only in a weaker form. A guest asks by a system call with a number in one register and up to six arguments in others. The core tells a guest what happened (an interrupt, a fault, the end of a time slice, a notification) by writing a record into memory the guest supplied, and never by making a call wait inside the core. The core has no message call and no threads of its own: guests share a frame, notify each other and wait.

**Version 0** means the decisions below are fixed, and the details marked "version 0" (operation numbers, register assignments inside the convention, event fields, sizes) may change in an M3 or M4 chunk's spec without a new ADR, as long as the decisions hold. Only a new ADR that supersedes this one changes a decision.

## Context

[ADR 0003](0003-goals-and-minimum-hardware.md) fixed the goals and four scenarios (S1 to S4); [ADR 0004](0004-privilege-model.md) fixed guests in user mode that call the core by system call, with faults and interrupts reaching them as upcalls or events; [ADR 0005](0005-boot-path-and-toolchain.md) fixed what boot hands the core; [ADR 0006](0006-test-strategy-and-unsafe-policy.md) fixed the `unsafe` and test policy. M3 builds the interface, M4 shows it, and #7 (the shim) and #8 (the crate layout) depend on it. The note weighs the options against the sources (seL4 17.0.0, Aegis, Xok, Barrelfish, Nemesis, Fluke, scheduler activations, Xen) and the architecture manuals, with the spike as test-first evidence for part C and E.

## Decision

### Decisions

1. **Resources and names** (note B). The core multiplexes frames, kernel memory (as memory ranges the caller supplies), cores by a dense core index, time as grants, interrupt sources, device frames, and on x86_64 port ranges. Frames are named by **physical address**, readable only with a separate **address** right (B.2, C.2). *Given up:* opaque names, which hinder DMA and S3 with no IOMMU assumed; physical names hinder S2 and S4, and the right lets a granter reduce that.
2. **A domain is one address space and one execution context per core it holds time on** (H3, B.7). Threads are the guest's own, scheduled inside its slices. *Given up:* seL4-style core threads (adding them later reverses H3 for every guest scheduler) and Barrelfish's separate dispatcher objects.
3. **Time grants** name a core index, a budget and a period; they are carved, never copied, so the grants on a core never exceed it, and the core runs no admission test (B.4, C.6). The core takes the CPU back at the end of a slice with its own timer (B.6).
4. **Capabilities** (C). One flat table per domain, in memory the creator supplies. A derive can only shrink rights or take a part of a range or budget; a request for more rights is an error. A delete re-attaches the capability's children to its parent. Kernel objects are made only in memory ranges the caller names (C.5). Authority at boot is option A: an initial domain holds everything the core does not keep, listed in a boot information frame, with a frame range per boot module (C.4, L.1). *Given up:* seL4's multi-level tables (kept open by a register-width reference), CHERI (not buyable), silent rights downgrade.
5. **A capability is named in a call by slot index and generation**, with a reserved **self** for the caller's own domain; derive can insert into another domain's table only inside an insert window that domain chose (C.7, F.3). *Given up:* naming by slot alone, because slot indices are reused and a reference to a slot that was emptied and refilled would otherwise name the newer capability (the spike's table has no generation, so it can; its README lists this under "Not modelled").
6. **The domain tree** (H1, D). A domain creates children from a subset of its own capabilities. A fault or an unrecognised call goes to the domain's handler, which may be any ancestor, set only by a holder of the domain's **control** right; if the handler accepts no child events it goes to the nearest ancestor that does; if none does, the domain is destroyed (D.6). A flag at creation sends all of a domain's calls to its handler. *Given up:* a flat structure (cannot express a microkernel guest's servers) and freely named handlers (cycles, no tree to destroy).
7. **Revocation** (E). One mechanism: revoke over the derivation tree, in bounded restartable steps; each call does at most *B* units and returns *not finished* until done; a re-issued revoke completes within ⌈*N*/*B*⌉ steps that make progress. While a revoke is unfinished, a derive, a retype or a domain creation below its target is **refused**, not swept. Asking first and deadlines are the granter's policy. Destroying a domain is a stepped revoke. A domain is told by a *revoked* event. *Given up:* a core deadline-then-kill protocol, and swept derives (they let a holder delay forced revocation without bound, which weakens S4).
8. **Calls** (F). The number goes in RAX, X8 or A7, up to six arguments, two results (status and value), and the entry changes no other register (table below). No call blocks except **yield** and **wait**; long work (revoke, destroy, batch) returns *not finished* with its progress. A batch runs a list of 64-byte entries from a frame. Two numbers are fixed forever, assigned by M3 and frozen from then on: **interface version** (major in bits 24 to 30, minor in bits 0 to 23 of the value) and **probe operation**; a range of numbers is reserved to always go to the handler. The program counter in a child call record is the address after the call instruction on all three architectures (on riscv64 the core adds 4 to `sepc`). *Given up:* a negative-value error return, blocking calls, per-call preemption points.
9. **Events** (G). The core writes 128-byte records into a ring in a frame the guest names, with a mask-controlled upcall and a notify word; polling needs no crossing. Every shared layout is little-endian. The ordering is part of the interface (G.3): the core publishes a record before the producer index with release and stores the pending flag with release; the guest swaps the pending flag to zero before it reads the ring; the core fences between its flag store and its load of the mask, and the guest between its mask store and its load of the flag; and a notify makes at most *N* attempts at the OR, then holds its bits in the core and writes a record flagged *unpublished* unless an earlier one is still unread (the guest's consumer index has not passed it), so at most two notify records are unread at a time and the core never does an unbounded read-modify-write on guest memory. A guest copies the upcall save area out before it unmasks and resumes through **return from upcall**, a crossing. Under the steps in G.3 no record stays unread while the guest runs unmasked with no upcall coming; how soon a cross-core upcall arrives is not bounded. Nine event kinds in seven rows (table below). A full ring sets an overflow mark; a domain may handle its own faults first (G.5). Interrupts are taken by the core and delivered as events, acknowledged by the guest (option a of *Calls, events and interrupt delivery*).
10. **Messages** (H2, H). The core holds event delivery, **notify**, **wait**, one alarm per context and **bind/ack interrupt**, and no message call, endpoint or core-scheduled thread. M4's typed message costs 2 crossings per round trip on one core (notify combined into wait). *Given up:* a message call (adding it later breaks no guest; removing it would); directed yield and time donation are deferred (H.7).
11. **Cores** (I). Every per-core thing is named by a domain and a core index, and the feature record says which indices share a physical core or cache. The interface does not promise that a call completes without a *retry* result (the result is reserved now), that a stop on another core has taken effect when it returns, or a total order of calls across cores. It does promise that an unmap, a revoke step or a batch returns only after the removed frames are unreachable on every core. TLB shootdown and address-space tags are the core's, never in a call. The three multicore structures of *Multicore structure* stay open.
12. **Devices, DMA and leakage, shaped** (J). A device is its register frames and interrupt sources, with no device object, and a driver domain is the mediated path. Every CPU or IOMMU mapping is held by a capability, and the boot information says which devices an IOMMU covers. Counter readability is a per-domain setting. Version 0 has no firmware-call, time, random-number or performance-counter operation.

### Entry per architecture (note F.1)

| Architecture | Entry | Call number | Arguments | Results | Registers changed | Error return |
|---|---|---|---|---|---|---|
| x86_64 | `SYSCALL` (the core sets `IA32_EFER.SCE`) | RAX | RDI, RSI, RDX, R10, R8, R9 | RAX status, RDX value | RCX, R11 (so a core may use SYSRET or FRED) | status in RAX |
| aarch64 | `SVC #0` at EL0 | X8 | X0 to X5 | X0 status, X1 value | none besides the two results | status in X0 |
| riscv64 | `ECALL` in U-mode | A7 | A0 to A5 | A0 status, A1 value | none besides the two results | status in A0 |

Every other general-purpose register, the stack pointer and the floating-point and vector state are as the guest left them, except that **return from upcall**, on success, loads every register its block holds. The register block (read and write context, the save areas, return from upcall) holds the general-purpose registers, program counter, stack pointer and flags, a fixed size per architecture. Floating-point and vector state is not in it: the core keeps it per context across preemption, an upcall leaves it live for the handler to save, and version 0 has no operation that reads or writes it (F.1). Call numbers do not depend on the entry instruction (F.2). A U-mode guest's `ECALL` goes to the core and is never an SBI call; the SBI reserves no extension-ID range for non-SBI software, so how a later riscv64 VS-mode guest kind tells its core calls from its SBI calls is open (F.2, L.5). A guest of a later virtualization-mode kind enters by another instruction and shares the numbers (L.5).

### Operations (named, not numbered; note F.4, G, H)

Each operation can also return *bad reference*, *stale reference*, *wrong kind*, *missing right* and *invalid argument*. Rights: **read**, **write**, **execute**, **address**, **derive**, **control**, **insert**, **notify**, **use**.

| Operation | Needs | Errors beyond the common ones |
|---|---|---|
| interface version; probe operation | nothing | none |
| derive (copy or carve) | source with **derive**; destination: **self**, or a domain with **insert** (inside its window) or **control** | rights exceed source; outside source; slot occupied; outside insert window; revoke in progress; too deep; being destroyed |
| retype | a memory range with **derive** | outside source; slot occupied; revoke in progress; too deep |
| delete | holding the capability | revoke in progress (its own revoke is unfinished) |
| revoke | holding the capability | none; *not finished* until done |
| inspect | holding the capability; a selector word (0: kind, rights and size; 1: a time grant's period, or whether an interrupt source is pending) | none beyond invalid argument for another selector |
| physical address | a frame or device frame with **address** | none |
| create domain | memory ranges for the object and table, and for page tables; a flag word | no memory; slot occupied; revoke in progress; too deep (nesting or derivation depth) |
| set handler | the domain with **control**; the handler domain; the handler's own capability to the domain with **control** | not an ancestor; handler holds no control |
| read context; write context | the domain with **control**; a core index; a frame range (**write** to read the context into it, **read** to write it from it) and an offset | no grant on that core; running; *outside source* |
| resume; stop | the domain with **control**; a core index | no grant on that core |
| destroy | the domain with **control** | none; *not finished* until done |
| set insert window | **self**, or the domain with **control** | outside table |
| map; unmap | **self**, or the domain with **control**; a frame with the map rights | rights exceed source; rights not allowed; outside source; misaligned; not a user address; overlaps a mapping; already mapped; no page-table memory; not mapped |
| return from upcall | a frame range with **read** and a byte offset naming a register block in read context's layout (the save area or the guest's copy); it acts on the caller's own context on the current core | *outside source*; invalid argument (a register value the context check refuses); on success it does not return to the caller |
| yield | nothing | none |
| batch | a frame with **read** and **write** holding the list | *outside source*; the failing entry's own error with its index |
| set event queue | **self**, or the domain with **control**; a core index; a frame with **read** and **write**, a byte offset (a multiple of 128), an event entry point, and a flag word whose bits 0 to 5 are log2 of the record count (at most 31; a larger value is *invalid argument*) and whose bit 8 asks for the domain's own faults (six argument words) | *outside source*; *not a user address*; *invalid argument* |
| bind interrupt | an interrupt source with **use**; **self**, or a domain with **control**; a core index | as the common ones |
| ack interrupt | an interrupt source with **use** | as the common ones |
| set timer | **self**, or the domain with **control**; a core index; a value (absolute counter value, zero cancels) | as the common ones |
| wait | nothing; optionally a domain capability with **notify** and a core index (the target as notify names it, absent when the reference is 0, with the core index word 0 (*invalid argument* otherwise); the OR-ed value is the capability's badge); a refused target returns its error without waiting | none |
| notify | a domain capability with **notify**; a core index | none |

Map rights: read, read-write, read-execute and read-write-execute on all three architectures; write without read and execute without read are refused (F.4). Changed rights have no operation in version 0 (unmap and map in one batch). Every operation may be batched except revoke and destroy (stepped), delete unless it gets a fixed bound (M3's), yield and wait (they give up the core), batch (no nesting), create domain (its work grows with the table size), set timer (the alarm structure grows with the contexts), and interface version and probe (frozen); return from upcall only as the last entry (F.6). Map and unmap work grows with the pages they cover, and whether a batch entry's page count is capped is M3's.

### Event record and batch (note G.3, F.6)

| Item | Version 0 |
|---|---|
| Event record | 128 bytes, sixteen 64-bit words: kind (16 bits), core index (16 bits) and flags (32 bits); sequence number; subject (a capability reference or zero); timestamp (the raw architecture counter, whose frequency is in the boot information); words 4 to 15 are the payload by kind |
| Event kinds | interrupt; timer; slice start, slice end; notify; fault; child fault, child call; revoked |
| Byte order and alignment | little-endian everywhere; words at natural alignment; the queue's offset a multiple of 128, a batch list's a multiple of 64 |
| Queue frame | notify word (8 bytes), producer and consumer indices, overflow mark, upcall mask, pending flag (64 bytes with reserved space), then an upcall save area, a masked save area and the ring; sizes may change before M4 |
| Batch entry | 64 bytes: the operation number, its six arguments as in registers, and one word the core writes with the value result; a call runs at most a fixed number of entries, stops at the first failure and returns that entry's index |

### Names

The glossary and the mapping from each name in the transcript to its replacement are in the note, [A.1](../research/exokernel-interface.md#a1-glossary) and [A.2](../research/exokernel-interface.md#a2-the-transcripts-names-and-their-replacements). The names are working names; the Rust spelling is M3's.

### What is left open, and where

Each item is in the note's table of items assigned to #6 and in J.8, with its section.

- **Values and designs left to M3:** the Rust spelling of names and result types; how unused space in a memory range is tracked; a fixed bound on delete; the maximum nesting depth, derivation depth and revoke budget *B*; operation numbers (the SBI reserves no range for non-SBI software, F.2); that a revoke step under multicore structure B or C makes progress or is fair against derives, with a lock per derivation tree or hand-over-hand along the walk (I.6); the canonical check, or a return through IRET, for a program counter written by write context on x86_64 (F.7); the index and generation split; the batch maximum and whether a batch entry's page count is capped; the notify attempt limit *N* (G.3 item 3); whether a later flag adds floating-point and vector state to the register block, with its size from the feature record (F.1); the core's own mapping of physical memory; queue sizes, the alarm structure and a notify fast path; the multicore structure (A, B or C), the shootdown target set, tag assignment and lock order; the default handler core; colouring and table-lookup speculation hardening; firmware calls and IOMMU drivers.
- **M3 or M4, whichever first gives a guest a device:** device grants direct or through a driver domain; DMA in flight at revocation; device filters.
- **M4:** carving a grant with a different period; interrupt charging and the switch-path flush; the default for the address right towards tenants; role-B time; measuring a reply delayed by the receiver's budget.
- **#7 and M5:** counter readability by default and coarsened timestamps; random numbers; when interposition settings may change; time and random-number calls; performance counters; recording a guest with several cores; fault injection.
- **#8:** the ABI crate's name and the workspace layout.
- **Follow-up issues, opened at the chunk's close-out** (no milestone schedules them): whether withholding the address right hides anything from timing; hardware isolation of shared devices; device-filter hardware checks; a virtualization-mode guest kind.
- **Unverified in the note:** whether two x86_64 processors' counters agree; the aarch64 inter-processor interrupt mechanism; whether OpenSBI sets `mcounteren.TM`; a bounds-check speculation barrier on x86_64 and riscv64; aarch64 and riscv64 performance-counter controls; the Linux system-call registers of aarch64 and riscv64 against F.1.

### What the decisions rule out ([ADR 0003](0003-goals-and-minimum-hardware.md)'s rule)

No decision rules out a scenario or a role-2 goal (note K.1, with each decision against S1 to S4, role 2 and trusted roles A to D). The hindrances: S2 by physical names; S3 by the 2 crossings for an application isolated behind a guest kernel and a receiver's budget delaying a reply; S4 by physical names (reduced by the **address** right) and by inputs no core can withdraw. No IOMMU or virtualization feature is required.

## Consequences

- **The cost of changing a decision later** is in the note's K.3. The costliest are the register convention, physical names and H3; the cheapest are new operations, flag bits and event kinds, which are additive (a probe operation, flag words that refuse unknown bits, the record's kind field).
- **Accepted costs:** a core call per mapping (reduced by batching), 2 crossings for a call to a guest kernel, a crossing to resume after an upcall (2 for a fault the domain handles itself; a flag that reserves a register could remove it later without breaking a guest), a copy before validating in M4's message, and a receiver that has used its budget delaying a reply until its next period (all M4's to measure).
- **What the spike shows:** the capability table, derive, delete, revoke in steps, the refused derive and memory supplied by the caller and returned on destroy, host-tested with a broken variant per property and run under QEMU on aarch64 and riscv64. It does not show a fixed bound on delete (its delete is bounded by the table length), carved amounts, objects bound to their supplier, a generation in a reference, domains that own their tables, the refusal of retype and create domain below a marked capability (it models derive only), or any concurrency; those are M3's. It does enforce the domain nesting limit on create.
- **No ADR 0003 to 0006 is amended.** If M3 or M4 finds that a decision here cannot hold, a new ADR supersedes this one.
