# Goals and hardware baseline

Status: Draft (2026-11-29). Reference: not a decision.

> **Provenance.** Written from 2026-11-29 to 2026-12-04 from primary sources: the specifications in [`reference/text/`](../../reference/README.md) (cited by document id, version and section), vendor and project documentation (cited by URL), and read-only QEMU 11.1.3 queries run on the maintainer's M4 Pro (each marked "measured here", with the command and output in the [M1.7 log](../chunks/005-goals-hardware-baseline/log.md)). The goals, scenarios, M4 demonstration and exclusions in §1 are decisions made with the maintainer, stated here as "decided for this project". Statements of what a design must do that follow from those decisions, rather than from a source, are labelled *reasoning*. Nothing is taken from the seed conversation without an independent source.

## 1. Goals and trust

**Goal roles.**

Decided for this project:

1. **Optimized for now:** experimenting with the exokernel, library OSes, other kernels and the shim; learning. The maintainer can explain how the code works.
2. **Not to be ruled out:** production use, hostile guests, performance on real multicore hardware, where hardware is heading.
3. **Tie-break:** experimentation wins, but closes off nothing in role 2 without an ADR saying what is given up and why.

**What each role asks of a design.**

*Reasoning*, from the roles above; later sections test designs against these.

| Role | Asks of a design |
|---|---|
| 1, experimenting | Policy lives in guests (library OSes, other kernels, the shim's features), so trying an idea means changing a guest, not the core. The core exposes resources rather than abstractions, so two very different guest designs can sit on it ([S1](#11-reference-scenarios)). |
| 1, learning and explaining | A core small enough to read end to end; hardware rules written next to the code that relies on them; as much logic as possible testable on the host rather than only under QEMU. |
| 2, production use | Failure is designed for: a guest's crash, a full memory pool and a stuck device have defined outcomes; kernel memory and CPU time are accounted to someone. |
| 2, hostile guests | Every path by which a guest reaches memory, devices, interrupts, time or another guest goes through a check the core controls, including device DMA; resources can be taken back from a guest that does not cooperate; leakage through shared caches, timers and scheduling is at least named. The trust statement below bounds what any core can promise. |
| 2, multicore performance | Nothing in the core's structure forces every core through one lock or one serial path; a guest can drive a device with little core involvement ([S3](#11-reference-scenarios)). |
| 2, where hardware is heading | Hardware assumptions are explicit and few; legacy mechanisms are not baked in; there is room for newer protection features (memory tagging, capability hardware, confidential computing) without redesigning the core. |
| 3, tie-break | When a choice helps experiments and hinders a role-2 item, the choice can be made, but the record (an ADR for ruling out, the spec for hindering) says what is lost. |

**What M4 must show.**

Decided for this project, on one CPU core, tested automatically on all three architectures (x86_64, aarch64, riscv64) under QEMU:

- two meaningfully different guest designs run at once;
- the hardware blocks each from reading or writing the other's memory, except what is explicitly shared;
- the core takes the CPU back from a guest that loops forever;
- they exchange a typed message using only permissions they were given;
- one guest's crash leaves the other running.

Multicore, forced revocation of memory and shared devices are designed for, not demonstrated. This chooses no CPU mode and does not stop a guest from isolating its own programs with the compiler. The two guest designs are chosen in M4.

**Real hardware and the minimum CPU rule.**

Decided for this project: the design targets real machines and runs only on QEMU for now; no board or date is committed and no target hardware is assumed to be owned; what QEMU cannot show is marked unverified. A recent feature is required when it makes the core simpler or safer, or keeps a role-2 option open, and only if (a) it works in a QEMU setup this project can run (on the M4 Pro or in CI) and (b) processors that can be bought have it from at least two independent vendors outside server hardware, on each architecture that requires it (for x86_64, Intel and AMD). A server-only or single-vendor feature stays optional, with the reason it matters recorded; legacy mechanisms not needed are skipped; the shared design depends on no feature unless each architecture has it or a stated alternative. Section 3 applies the rule.

**Not attempted.**

Decided for this project, until a later ADR says otherwise:

- 32-bit;
- compatibility with existing software in the core (a guest or a layer above may provide it);
- stable interfaces;
- a daily-use desktop;
- a commitment to formal verification or security certification (the design tries not to rule verification out);
- defence against physical attacks.

Confidential computing, full virtual machines and GPUs or accelerators stay open options.

**What runs below the core, and is therefore trusted.**

Whatever boot path [#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4) chooses, code below the core falls into the roles below. Code in a role can read or change state the core relies on, so the core's guarantees to guests (isolation, preemption, crash containment) hold only if that code behaves; this is what "trusted" means here. Examples are named to show each role exists; which firmware and loader the project uses is #4's choice, and which CPU mode the core runs in is [#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3)'s.

| Role | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| **A. Boot code that ran before the core.** Builds the initial machine state, loads the core image and hands over the memory map and hardware description. Trusted for what it hands over; gone after hand-off unless it also fills role B or C. | UEFI firmware and an OS loader: after a successful `ExitBootServices()`, boot services are terminated and the loader is responsible for the system (`uefi` 2.11, §2.1.3 "UEFI OS Loaders"). Under QEMU, EDK2 (dev-environment [§2](dev-environment.md#firmware-and-smoke-boots)). | The same UEFI hand-off where UEFI is used (`uefi` 2.11, §2.1.3); before it, Trusted Firmware-A's cold-boot stages BL1 and BL2 ([TF-A firmware design, §5.4.1 "Cold boot"](https://tf-a.docs.trustedfirmware.org/en/latest/design/firmware-design.html), read 2026-11-29, release not stated on the page). | M-mode firmware, which starts the next stage in S-mode: OpenSBI under QEMU reports `Domain0 Next Mode : S-mode` (measured here, log "OpenSBI banner"); optionally a UEFI loader after it (EDK2 on riscv64, dev-environment [§2](dev-environment.md#firmware-and-smoke-boots)). |
| **B. Resident code with more privilege than the core,** which stays after boot and can run without the core's consent. | System Management Mode: entered only by an SMI, a nonmaskable interrupt independent of the OS's interrupt handling; runs firmware in a separate address space (SMRAM) "transparently to the operating system", with all interrupts disabled, then resumes the interrupted code with `RSM` (`intel-sdm` 325462-093, Vol. 3C §34.1, §34.2). QEMU's q35 machine has an `smm` property (measured here, log "QEMU machine properties"); whether the EDK2 image uses SMM was not checked. | EL3 runtime firmware: in TF-A, BL31 is the EL3 runtime software, which checks each SMC against the SMC Calling Convention before dispatching it and initializes runtime services including PSCI; as Secure Monitor it switches between the normal world (EL1/EL2) and a Secure-EL1 payload (BL32) "in response to SMCs" ([TF-A firmware design, §5.4.1.5, §5.4.2, §5.4.6](https://tf-a.docs.trustedfirmware.org/en/latest/design/firmware-design.html)). If the core runs at EL1, whatever holds EL2 is also in this role: "EL2 is higher than EL1", and "EL2 provides support for the virtualization of EL0 and EL1" (`arm-arm` DDI 0487 M.d, §D1.1, rules RVPSDB and IWRRKQ, read from the local PDF); it provides "a second stage of address translation" that can remap the address map an EL1 OS defines, and can trap that OS's writes to the registers that control the memory system (§D24.2.61, HCR_EL2, note under TRVM) (log "Arm ARM EL2 over EL1"). | The M-mode SBI implementation ("platform runtime firmware executing in machine-mode", `riscv-sbi` 3.0, Chapter 1). M-mode "has the highest privileges", and code in it "is usually inherently trusted" (`riscv-isa-manual` 20261127, Vol. II §1.2); it is "the first mode entered at reset" and can implement features "too difficult or expensive to implement in hardware directly" (Vol. II, Chapter 3). PMP lets M-mode hide regions from S and U modes (Vol. II §3.7): under QEMU, OpenSBI v1.8.1's own regions and the CLINT (at `0x2000000` in the devicetree) are listed `S/U: ()` (measured here, log "OpenSBI banner"). |
| **C. Firmware services the core calls,** which run on the core's behalf and touch hardware the core must not then use. | UEFI runtime services (time, variables, reset): their memory "must be reserved and not used by the OS" (`uefi` 2.11, §2.2.2). ACPI AML, executed by the OS's interpreter, which "has read/write access to defined address spaces, including system memory, I/O, PCI configuration" (`acpi` 6.6, Introduction, p. lxiii). | UEFI runtime services and ACPI as on x86_64 where the platform uses them (same sources), or a devicetree. PSCI for starting and stopping cores, called by SMC to EL3 (TF-A firmware design, §5.4.4) or by HVC: QEMU's default `virt` machine advertises PSCI with `method = "hvc"`, and with `secure=on,virtualization=on` it advertises none (measured here, log "QEMU virt PSCI node"). *Reasoning:* with neither EL2 nor EL3 emulated by default (QEMU [`virt` documentation](https://www.qemu.org/docs/master/system/arm/virt.html), `secure` and `virtualization` default `off`, page for QEMU 11.1.92), QEMU itself answers those calls; QEMU's source was not read to confirm it. | SBI calls: the timer (`riscv-sbi` 3.0, Chapter 6), inter-processor interrupts (Chapter 7) and starting a hart, before which M-mode firmware "MUST configure any physical memory protection" (§9.1). Without the Sstc extension, S-mode timers "have to all be provided by M-mode", which multiplexes them onto its one timer (`riscv-isa-manual` 20261127, Vol. II §8.8); QEMU's default CPU reports `sstc` (measured here, log "OpenSBI banner"). |
| **D. Other processors and code below the instruction set.** | Microcode updates, loaded by the BIOS at initialization to correct errata (`intel-sdm` 325462-093, Vol. 3A §12.11). On AMD, the AMD Secure Processor, treated as "fully trusted" with the SoC hardware in the SEV-SNP threat model ([AMD SEV-SNP white paper](https://docs.amd.com/v/u/en-US/SEV-SNP-strengthening-vm-isolation-with-integrity-protection-and-more), January 2020, "Threat Model Details", p. 5; read from a copy of the same PDF). An Intel counterpart was not looked up: unverified. | Platform-specific; no general source found: unverified. | Platform-specific; no general source found: unverified. |

*Reasoning* on what this means for the goals:

- **Hostile guests and S4.** No core can protect a guest from code in roles B to D: on x86_64 SMM runs with interrupts disabled in an address space the OS cannot reach (`intel-sdm` Vol. 3C §34.1), and on riscv64 PMP lets M-mode deny the core access to firmware memory while M-mode keeps full permissions by default (`riscv-isa-manual` Vol. II §3.7). The trusted base of any design here therefore includes them. Confidential computing, an open option, is the one model found that moves firmware out of it: under SEV-SNP the host BIOS and hypervisor are untrusted while the AMD-SP stays trusted (AMD white paper above, p. 5).
- **Record and replay and S2.** Time spent in role B, and its effects on shared hardware, are invisible to the core on x86_64 ("transparently", `intel-sdm` Vol. 3C §34.1); on riscv64 without Sstc every timer interrupt passes through M-mode (`riscv-isa-manual` Vol. II §8.8). A replay design must either treat these as noise it cannot capture or depend on the firmware's cooperation.
- **Fast server and S3.** Role C calls on the data path (for example, timer programming through SBI without Sstc) cost a trip to a more privileged level; the size of that cost is not measured here.
- **Testing under QEMU.** Under QEMU the roles are filled by QEMU and the firmware it ships (EDK2, OpenSBI, QEMU's own PSCI); real firmware may behave differently, which is one of the things QEMU does not show (section 3).

### 1.1 Reference scenarios

Decided for this project: imagined uses that test a design. They are not features the project commits to build, and they pull against each other on purpose.

- **S1, kernel lab:** two very different guest kernels run side by side; one keeps crashing or misbehaving without affecting the other.
- **S2, record and replay:** one guest's run is recorded and replayed with the same behaviour, to track down a bug.
- **S3, fast server:** one guest drives a network card with as little core involvement as possible, on several CPU cores.
- **S4, untrusted tenants:** guests actively hostile to each other share a machine, including one of its devices.

Each option of each decision in section 4 is judged against them: supports, hinders, rules out, or no effect, with the reason. *Reasoning*, as a first view of where they pull apart (section 4 states the conflicts per decision): S2 wants every nondeterministic input to pass through a point that can record it, while S3 wants the guest to reach its device without the core; S3 wants a guest to own a device directly, while S4 wants a device shared between hostile guests, which needs the core or the IOMMU in the path; S1 tolerates a crashing guest, while S4 assumes a malicious one, so containment that is enough for S1 may not be enough for S4.

## 2. Prior work

Ten systems, each read in a primary source: the paper or the project's own document, cited by section, or by page where the text has no numbered sections. Each entry says what to borrow, what has aged, and which of the decisions in section 4 it informs, using these short names: *multicore*, *DMA and IOMMU*, *revocation*, *calls and events*, *leakage and interference*, *alike cores and features*, *accounting*, *device sharing*, *boot authority*, *failure and restart*, *interposition*. "Borrow" is always *reasoning*: it is what this project could take, not what the source recommends. In "aged", cited facts are marked by their source and judgment is marked *reasoning*. Costs are the sources' own measurements, on their hardware and their dates, and are not comparable across entries. None of the ten was dropped: each informs at least two entries. None was added; MINIX 3 appears only as Theseus's comparison point.

**MIT exokernel: Aegis and ExOS (1995), Xok and ExOS (1997).**
Sources: Engler, Kaashoek and O'Toole, ["Exokernel: an operating system architecture for application-level resource management"](https://pdos.csail.mit.edu/6.828/2008/readings/engler95exokernel.pdf), SOSP 1995, cited by page; Kaashoek et al., ["Application Performance and Flexibility on Exokernel Systems"](https://pdos.csail.mit.edu/papers/exo-sosp97/exo-sosp97.html), SOSP 1997, cited by section.

- *What it does.* The kernel exports "all privileged instructions, hardware DMA capabilities, and machine resources", with physical names and allocation visible (1995, pp. 3-4). A *secure binding* "decouples authorization from the actual use of a resource": it is checked once, at bind time, and is implemented by hardware, by a software TLB, or by downloaded code such as packet filters (pp. 4-5). Revocation is visible: the library OS is asked to give a resource back, "even the processor is explicitly revoked at the end of a time slice" (p. 5). If it does not comply, the *abort protocol* "breaks all existing secure bindings to the resource and informs the library operating system", recorded in a repossession vector; killing the library OS was considered and rejected; a small set of pages (five to ten) is guaranteed never to be repossessed (pp. 5-6). Breaking a binding means flushing its TLB entries "and any queued DMA requests" (p. 5). CPU time is a vector of time slices, round-robin; an environment whose excess-time counter passes a threshold "is destroyed" (p. 7). "All resource consumption is associated with an environment" (p. 7). A protected control transfer donates the caller's time slice and installs the callee's context atomically, without overwriting application-visible registers; "access control is managed by the application itself" (p. 8).
- *Two years later (Xok, on x86).* Protected sharing moved into the kernel as software abstractions (a buffer-cache registry, software regions), because doing it in user-level servers "would cost many additional context switches" (1997, §3.2). Wakeup predicates, downloaded and evaluated in the kernel, ensure "a buggy or crashed process will not hang a correctly behaved one" (§3.3); the disk system XN checks library file-system metadata with untrusted deterministic functions (§4). On x86 the hardware defines page tables, so applications change them by system call (§5.1). The authors' own lessons: "Exokernel interface design is not simple", it took "multiple designs over several years" (§9.2); "Downloaded interrupt handlers are of questionable utility", the speed came from an upcall mechanism; downloaded code is worth having for trust, not speed (§9.3); exposed kernel data structures are not "a well-defined API" (§9.1).
- *Borrow.* Bind-time checks with cheap use; visible revocation with a forced fallback that breaks bindings rather than killing the guest; a guaranteed floor that is never repossessed; charging every use to an environment; control transfer that donates time.
- *Aged.* Aegis ran on MIPS DECstations with a software-loaded TLB (1995, p. 6); on x86, Arm and RISC-V the page-table walker is in hardware, so the software-TLB binding does not carry over directly, as Xok already found (1997, §5.1). Of a multiprocessor exokernel, the 1995 paper says "Another prototype exokernel, Glaze, is being built for an experimental SPARC-based shared-memory multiprocessor" (1995, p. 6), and neither paper evaluates multicore. *Reasoning:* the revocation deadline ("return a page within 50 microseconds", 1995, p. 5) assumes the guest is scheduled and cooperative enough to answer; a hostile guest that ignores it is handled only by the abort path, which these papers describe for pages but not for devices with DMA in flight.
- *Informs:* revocation, calls and events, accounting, device sharing, interposition (downloaded code is a form of it).
- *Costs.* Null system call 1.6-2.3 µs on Aegis against 21.3 µs on Ultrix, exception dispatch about 1.5 µs against 130-154 µs, on a DEC5000 (1995, Tables 4-5); synchronous protected control transfer in 30 instructions (p. 8). Protection in Xok: 300,000 system calls against 81,000 without it, total run 41.1 s against 39.7 s; one-byte pipe latency 13 µs with shared memory, 30 µs with protection, 34 µs on OpenBSD (1997, §6.3).

**seL4.**
Sources: seL4 Foundation, [seL4 Reference Manual 17.0.0](https://sel4.systems/Info/Docs/seL4-manual-latest.pdf) (dated 30 October 2026); Klein et al., ["seL4: Formal Verification of an OS Kernel"](https://www.sigops.org/s/conferences/sosp/2009/papers/klein-sosp09.pdf), SOSP 2009; [Verified configurations](https://docs.sel4.systems/projects/sel4/verified-configurations.html) page (read 2026-11-29, no date shown).

- *What it does.* The kernel "does not dynamically allocate memory for kernel objects": user level makes them by retyping Untyped Memory capabilities, so there are "no arbitrary resource limits in the kernel apart from those dictated by the hardware" (manual §2.4). Derived capabilities form a derivation tree; `seL4_CNode_Revoke()` deletes all capabilities derived from one, and memory is zeroed when it is retyped again (§2.4.1). Revoke can complete only partly in two cases, which user level should avoid "by construction"; revoking a page table unmaps frames without revoking their capabilities (§3.2). With the MCS configuration, a scheduling context's budget and period mean the kernel "will not permit a thread to run for more than b out of every p microseconds" (§6.1.8); there is no admission test in the kernel. Domains, a compile-time option, run a time-triggered schedule to "isolate independent subsystems, so as to limit information flow between them" (§6.3). "Interrupts are delivered as notifications" through IRQHandler capabilities, which the initial thread derives from the IRQControl capability (§8.1); on x86 the choice of interrupt vectors is left to user level (§8.2.1). DMA is named as "a security risk because the CPU's MMU is bypassed"; the IOMMU is supported on Intel x86 through IOSpace capabilities, a page is mapped in a VSpace or an IOSpace but not both, and IOMMU faults are aborted with no handler (§8.2.3); on Arm, the SMMU v2.0 (§8.3.1). At boot the kernel "hands all remaining memory to the initial thread" (§2.4), whose CNode holds capabilities "to all available global resources" (§9.1).
- *Borrow.* Kernel memory supplied by the caller from its own untyped memory, which settles who pays for kernel state; one revoke operation over a derivation tree; budgets and periods as the unit of CPU accounting; interrupts as notifications to a handler capability; an initial thread holding all authority, which it then divides.
- *Aged, or limited.* The 2009 proof is uniprocessor only; multiprocessors are "outside the scope", and the kernel runs mostly with interrupts disabled, with a few preemption points chosen to trade proof complexity against latency (2009, §3.3). The verified configurations do not "take into account address translation for devices (System MMU or IOMMU), debug/profiling/printing interfaces, or the kernel startup at boot"; MCS proofs for Arm are in progress (verified-configurations page). *Reasoning:* the proofs therefore do not yet cover the parts this project expects to depend on most, multicore and the IOMMU.
- *Informs:* accounting, revocation, calls and events, DMA and IOMMU, boot authority, leakage and interference (domains), multicore (by its limits).
- *Costs.* 8,700 lines of C and 600 of assembler; about 2.2 person-years to write the kernel including its Haskell prototype, and about 20 for the proof (2009, §5.2); the proof assumes the compiler, assembly code, boot code, cache management and hardware are correct (2009, abstract).

**Barrelfish (the multikernel).**
Source: Baumann et al., ["The Multikernel: A new OS architecture for scalable multicore systems"](https://www.sigops.org/s/conferences/sosp/2009/papers/baumann-sosp09.pdf), SOSP 2009.

- *What it does.* Three principles: "make all inter-core communication explicit", "make OS structure hardware-neutral", and "view state as replicated instead of shared" (§3). Each core runs a CPU driver that "shares no state with other cores" and is "event-driven, single-threaded, and nonpreemptable"; "as with an exokernel" it "abstracts very little" and delivers hardware interrupts to user-space drivers (§4.3). A user-space monitor per core keeps replicated state consistent by agreement protocols (§4.4). Cores exchange cache-line-sized messages over coherent shared memory, by polling (§4.6). TLB shootdown and unmap done by messages scaled better than IPI-based shootdown in Linux 2.6.26 and Windows Server 2008 R2 on a 32-core AMD machine (§5.1, Figure 7).
- *Borrow.* Per-core kernel state with explicit messages between cores; shootdown by message; a kernel per core that does little beyond dispatch, which is close to an exokernel.
- *Aged.* The capability system was modelled on seL4's retype and revoke, and the authors write: "In hindsight, this was a mistake: the capability code is unnecessarily complex, and no more efficient than scalable per-processor memory managers… All cores must still keep their local capability lists consistent" (§4.7). The paper ran only on x86-64 servers (Xeon and Opteron), with an ARM port in progress (§4, §5). *Reasoning:* the case for the multikernel rested on shared-state update cost growing with cores and cache lines (§2, Figure 3), measured on 2009 multi-socket servers; whether the cost matters at the core counts this project will run on is a question for section 4, not a settled fact.
- *Informs:* multicore, revocation (cross-core consistency of capabilities), calls and events, alike cores and features (hardware-neutral structure).
- *Costs.* x86-64 CPU driver 7,135 lines of C and 337 of assembly; local RPC 757-1,549 cycles (Table 1); cross-core message latency 180-618 cycles depending on topology (Table 2); on a 2×2-core AMD machine, a cross-core message 450 cycles against 424 for L4 IPC on one core (Table 3).

**Dune.**
Source: Belay et al., ["Dune: Safe User-level Access to Privileged CPU Features"](https://www.usenix.org/system/files/conference/osdi12/osdi12-final-117.pdf), OSDI 2012.

- *What it does.* Dune "uses the virtualization hardware in modern processors to provide a process, rather than a machine abstraction" (abstract): a Linux kernel module puts a process in VMX non-root ring 0, where it uses page tables, exceptions and privilege modes directly, and makes system calls to Linux with `VMCALL` (§3). The EPT mirrors the Linux page table and is filled lazily on EPT faults (§3). Timer interrupts still cause VM exits, so a Dune process cannot keep the CPU (§2). The paper's applications are a sandbox, privilege separation and a garbage collector (§5).
- *Borrow.* Virtualization hardware as a way to give a guest privileged features without emulating a machine; system-call interception by the guest itself.
- *Aged.* Intel VT-x only; AMD support was a "possible future addition" (§3.7), and the module was based partly on KVM. Nested paging makes TLB misses dearer, "because… the hardware page walker must traverse two page tables", reduced with large pages (§6.1).
- *Informs:* calls and events, interposition, alike cores and features (virtualization extensions as a required or optional feature).
- *Costs (cycles, Xeon E3-1230 v2, Linux 3.2, Table 2).* `getpid` 138 on Linux against 895 under Dune; page fault 2,687 against 5,093; page walk 35.8 against 86.4. System-call interception: `ptrace` 27,317 against 1,091 for Dune's trap (Table 3); page-fault delivery more than four times faster than `SIGSEGV` (§2). The sandbox ran SPEC2000 on average 2.9% slower than Linux, with outliers of 20.9% (mcf) and 10.1% (ammp) put down to EPT overhead; with large pages on both sides the averages were within 0.1% (§6.3.1).

**Arrakis.**
Source: Peter et al., ["Arrakis: The Operating System is the Control Plane"](https://www.usenix.org/system/files/conference/osdi14/osdi14-paper-peter_simon.pdf), OSDI 2014.

- *What it does.* Applications reach virtualized devices directly; the kernel only sets them up (abstract). It relies on SR-IOV virtual functions and the IOMMU: "In a real system, the IOMMU carries out this task" (§3). Receive filters are "kernel-protected capabilit[ies]", transmit queues carry rate specifiers, and virtual interface cards are handed out first come, first served (§3.4). Doorbells go "directly from hardware to user programs via hardware virtualized interrupts when applications are running and via the control plane… when applications are not running" (§3.6). Built as a fork of Barrelfish, adding SR-IOV, an Intel 82599 driver, MSI-X doorbells and an Intel IOMMU driver (§3.8).
- *Borrow.* The split of the paper's title: the core as control plane, with the data path in guests; filters as capabilities; doorbell delivery that depends on whether the receiver is running.
- *Aged, or limited.* The 82599 offers 64 virtual functions and filters only on MAC address and VLAN (§3); the RAID controller had no SR-IOV, so disks had no capability protection (§3.9). Performance isolation came from per-interface hardware rate limiting (§4.7). Tested on Xeon E5-2430 servers. *Reasoning:* the design depends on SR-IOV and an IOMMU, which section 3 has to check on the hardware this project targets; where a device lacks SR-IOV, sharing it falls back to the core or a server.
- *Informs:* device sharing, DMA and IOMMU, calls and events (interrupt routing), leakage and interference (rate limits).
- *Costs.* Linux spends 3.36 µs per packet, about 70% of it in the network stack, plus 2.2 µs for a context switch (§2.1); emulating a virtual storage interface on a dedicated core costs 3 µs (§2); "hardware I/O virtualization incurs negligible performance overhead" (§3.9); Redis latency 2 to 5 times lower and throughput up to 9 times higher than on Linux (abstract).

**IX.**
Source: Belay et al., ["IX: A Protected Dataplane Operating System for High Throughput and Low Latency"](https://www.usenix.org/system/files/conference/osdi14/osdi14-paper-belay.pdf), OSDI 2014.

- *What it does.* Linux is the control plane; each dataplane gets dedicated cores, large pages and NIC queues and, "similar to the Exokernel", runs a single application (§3). It runs to completion with adaptive batching and polling, yet "we still rely on interrupts as a mechanism to regain control" (§3); receive-side scaling gives each core its own flows without synchronization (§3). Protection is three-way: Linux in VMX root ring 0, the dataplane in non-root ring 0 through Dune, the application in ring 3 (§4.1). A timeout interrupt catches application threads that hold a core too long (over 10 ms, §4.5).
- *Borrow.* Dedicated cores and queues per guest with flow-consistent steering; batching bounded so latency stays bounded; a preemption backstop under polling.
- *Aged, or limited.* "The current IX prototype does not yet use an IOMMU. As a result, the IX dataplane is trusted code that has access to descriptor rings with host-physical addresses" (§4.5). Intel VT-x and 82599 NICs only (§4.2); Xeon E5-2665 servers.
- *Informs:* device sharing, DMA and IOMMU (by its absence), multicore, calls and events, failure and restart (the timeout).
- *Costs.* One-way latency 5.7 µs against 24 µs for Linux, with batches of at most 64 packets (§5.2); about 39,000 lines (§4.2).

**Nemesis.**
Source: Hand, ["Self-Paging in the Nemesis Operating System"](https://www.usenix.org/legacy/events/osdi99/full_papers/hand/hand.pdf), OSDI 1999.

- *What it does.* Nemesis targets *QoS crosstalk*, where one application's load degrades another's guarantees through shared servers or the kernel; it is vertically structured, "similar to… the Aegis Exokernel", with explicit guarantees for CPU, disk, network and memory (§4). Each application pages itself, with "no safety net" (§5). The frame allocator gives each domain a contract of guaranteed and optimistic frames; guaranteed frames are immune from revocation, the sum of guarantees must fit in memory (admission control), and optimistic frames are taken back by asking the domain to "release k frames by time T": "If these are not all unused, or if the application fails to reply by time T, the domain is killed and all of its frames reclaimed" (§6.2). Faults reach the domain by event channel and the kernel never blocks (§6.4).
- *Borrow.* Guarantees with admission control, plus a revocable surplus with a deadline; the term and test of crosstalk for judging any shared path.
- *Aged, or contested.* Its critique of exokernels: resources are "multiplexed in space… but not in time", for example a library file system is not guaranteed disk bandwidth, and drivers inside the exokernel cause crosstalk, which Nemesis answers by moving drivers out (§5). *Reasoning:* the paper's single-core, 1999 setting does not address cache or memory-bandwidth interference between cores; global performance is named as open (§8).
- *Informs:* accounting, revocation (deadline then kill, the opposite choice to the exokernel's abort protocol), leakage and interference, device sharing.
- *Costs.* 3 µs overhead for a user-space trap (§8); with a 50% disk guarantee, a file system's bandwidth held while another domain paged heavily (§7.3).

**Xen (2003).**
Source: Barham et al., ["Xen and the Art of Virtualization"](https://www.cl.cam.ac.uk/research/srg/netos/papers/2003-xensosp.pdf), SOSP 2003.

- *What it does.* Paravirtualization (Table 1, §2.1): guests batch page-table updates that Xen validates, events replace interrupts, guests see real and virtual time, and I/O goes through asynchronous rings. Events set a bit in a pending bitmap and may call a guest callback, which the guest can hold off with a software flag, "akin to traditional Unix signals" (§2.1, §3.1). I/O rings carry producer and consumer pointers with buffers out of band, notification is decoupled from production, and buffers come from the guest so "the overhead of managing buffers is carried out later where computation may be accounted to the appropriate domain", which prevents "the crosstalk inherent in shared buffer pools" (§3.2). Domain0, created at boot, alone may use the control interface to create and destroy domains and set their scheduling, memory and device access (§2.3); only Domain0 has unchecked disk access (§3.3.6). Memory is partitioned statically, with a balloon driver (§3.3.4); network packets pass a virtual firewall-router whose rules Domain0 sets (§3.3.5).
- *Borrow.* Guest-supplied buffers so work is charged to the guest that causes it; event bitmaps with guest-side masking; one privileged control domain at boot, separate from the core.
- *Aged.* Guest kernels ran in ring 1, with segmentation protecting Xen's top 64 MB of address space (§2.1). In 64-bit mode segment bases are treated as zero and "the processor does not perform runtime limit checking on code or data segments" (`intel-sdm` 325462-093, Vol. 1 §3.3.4; Vol. 3A §6.3.1), so that protection does not carry over to x86-64. *Reasoning:* hardware virtualization and nested paging, which Dune and IX use, replaced most of the trapping and validation Xen did in software. Xen in 2003 had the hypervisor itself multiplex devices for Domain0; separate driver domains are not described in this paper.
- *Informs:* calls and events, accounting, boot authority, device sharing, leakage and interference (shared buffer pools).
- *Costs.* Not recorded here: the paper's measurements are whole benchmarks on a 2003 dual-Xeon machine, against VMware and User-mode Linux, and none isolates a cost one of the section 4 entries depends on.

**Theseus.**
Source: Boos et al., ["Theseus: an Experiment in Operating System Structure and State Management"](https://www.usenix.org/system/files/osdi20-boos.pdf), OSDI 2020.

- *What it does.* Theseus aims to reduce *state spill*, one component holding state on behalf of another, so that components can be replaced at run time and recovered after faults (§1). Components are *cells*, one per Rust crate, whose bounds are kept at run time (§3). It runs everything in a single address space at a single privilege level, using "type and memory safety to realize isolation instead of hardware protection" (§3). It runs on x86_64 with several cores, in about 38,000 lines of Rust with 72 unsafe blocks, and suits systems "under a single operator's control" (§1).
- *Borrow.* State spill as a test for whether a component can be restarted or replaced; ownership of shared state by the party that created it.
- *Aged, or limited.* Unsafe code is "an Unfortunate Necessity"; infectious unsafe code can break isolation, and the compiler and `core`/`alloc` must be trusted; "unsafe languages require hardware protection or dynamic interposition on memory accesses" for isolation (§8). Spill could not be removed everywhere: each task keeps a runnable flag, and file systems keep spill to support legacy interfaces (§8). *Reasoning:* language isolation does not cover guests written in other languages or hostile guests, so for this project it informs failure handling inside a trusted component rather than isolation between guests.
- *Informs:* failure and restart, interposition (live replacement), alike cores and features (no reliance on hardware protection).
- *Costs.* Of 800,000 injected faults, 0.083% became observable failures, and Theseus recovered from 69% of those; most failures came from Rust and LLVM lacking asynchronous unwinding (§7.2). Of 13 faults placed in the comparable IPC paths of both systems, Theseus recovered from all but two, which hung without crashing, and MINIX 3 from none, its kernel crashing in 11 (§7.2). About four person-years of work (§1).

**CHERI.**
Sources: Watson et al., ["An Introduction to CHERI"](https://www.cl.cam.ac.uk/techreports/UCAM-CL-TR-941.pdf), UCAM-CL-TR-941, September 2019, revised July 2020; Watson et al., ["CHERI Instruction-Set Architecture (Version 9)"](https://www.cl.cam.ac.uk/techreports/UCAM-CL-TR-987.pdf), UCAM-CL-TR-987, September 2023.

- *What it does.* Pointers become capabilities with bounds and permissions, twice the native pointer width (128 bits on 64-bit machines) plus a one-bit tag kept out of band, which the hardware clears when the value is corrupted (TR-941 §2.2). Reachable capabilities cannot grow until execution passes to another domain (*monotonicity*); at boot the architecture gives firmware capabilities for the whole address space, and each stage, firmware, loader, hypervisor, OS, application, derives narrower ones (TR-941 §2.3). Tags make sweeping revocation possible: memory freed is quarantined until a sweep replaces the remaining capabilities to it (TR-941 §5.1.2). DMA is not constrained by CHERI on its own; the recommendation is that DMA strip tags, that only trustworthy engines handle capabilities, and that "Capabilities held by devices will require additional work to locate or revoke… This is an area for further research" (TR-987 §3.11.4).
- *Borrow.* Boot as a chain of narrowing grants from one root, which matches seL4's initial thread; intentional use of a caller's capability to avoid confused deputies (TR-941 §2.3).
- *Aged, or not yet available.* As of TR-987 (2023), CHERI-RISC-V is "a non-standard extension" (Xcheri, §4.3.1), Arm's Morello is "an experimental instantiation" on an in-progress board design, and CHERI-x86-64 is a sketch (§1.2.3, §3). Whether a ratified RISC-V CHERI extension or buyable processors exist in November 2026 was not confirmed: the latest source found, a CHERI Alliance presentation from April 2025, calls the CHERI RISC-V base architectures unratified ([Kurd, "CHERI standardisation"](https://cheri-alliance.org/wp-content/uploads/2025/04/2.2-Tariq-Kurd-CHERI-standardisation.pdf)). Unverified for the present.
- *Informs:* alike cores and features (a newer protection feature, speculative for now), revocation, DMA and IOMMU, boot authority.
- *Costs.* OS code "experiences little performance overhead"; language runtimes are more sensitive to the larger pointers (TR-941 §6.3). Tag storage in DRAM adds memory traffic, which a hierarchical tag table reduces (TR-941 §3).

**Findings across the ten that section 4 can use.** Each is a reading of the entries above, so *reasoning*, with the sources it rests on.

- *Revocation from an uncooperative guest* has two answers in prior work: break the bindings and tell the guest (exokernel 1995, pp. 5-6), or kill it (Nemesis §6.2; the exokernel's excess-time rule, p. 7). Both are described for memory and CPU; for a device holding capabilities or DMA mappings, CHERI calls it open research (TR-987 §3.11.4) and the exokernel names flushing queued DMA without saying how (p. 5).
- *Device sharing without a trusted server* has so far needed hardware: SR-IOV filters and the IOMMU in Arrakis (§3, §3.4), dedicated queues in IX (§3). Where hardware lacks it, sharing went back into the kernel (Xok §3.2) or a control domain (Xen §2.3, §3.3.5). This is evidence for the seed note's trade-off that a shared device "tends to need a shared server", with the qualification that the server can be the hardware.
- *Accounting* is solved for kernel memory by making callers supply it (seL4 §2.4) and for CPU by budgets (seL4 §6.1.8) or slices with a penalty (exokernel p. 7); Xen charges I/O work to the guest by using its buffers (§3.2).
- *Multicore* evidence is thin where it is strongest: seL4's proofs are uniprocessor (2009, §3.3), the exokernel papers did not evaluate multicore, and the multikernel's evidence is from 2009 servers (§2, §5).

## 3. Hardware

### 3.1 How features are labelled and checked

This section covers, for each architecture, the CPU and the platform parts an entry in §1's expensive-to-reverse list depends on: the IOMMU, the interrupt controller and the timers. How hardware is described, the firmware and the boot loader are #4's question. Decided for this project:

- **Labels.** Each feature is **available** (processors that can be bought have it, with a named processor or product and a source), **specified** (published or ratified, not widely available) or **speculative** (announced, proposed or research).
- **Required** means the minimum CPU rule of §1 holds: (a) it works in a QEMU setup this project can run, and (b) buyable processors from two independent vendors outside servers have it (for x86_64, Intel and AMD). Anything else is optional, with the reason recorded. An unverified claim cannot support a required feature. Virtualization features are assessed for each option of #3 and not required.
- **CI**: only runs the existing workflows already make count; none of them starts QEMU (`.github/workflows/ci.yml` runs formatting, clippy, tests, docs, typos and `cargo deny`), so no feature here has CI evidence.

How this note applies those rules (the author's standard, not a project decision):

- **Product sources**, from most to least trusted:
  1. *Vendor product pages and datasheets* naming the feature for a named processor. They use marketing names ("OS Guard", "NX bit") rather than CPUID bits, and AMD's pages name few features.
  2. *Third-party CPUID dumps of a named processor*: raw CPUID register values from a public collection, decoded here against the bit positions in `intel-sdm` and `amd-apm`. Each dump is one machine, collected by someone else and not reproducible here; firmware settings, microcode or a hypervisor can change what CPUID reports. Each dump used has the hypervisor-present bit (CPUID.01H:ECX[31]) clear. A feature resting on dumps is labelled available with "(dump)".
  3. *Manuals* (`intel-sdm`, `amd-apm`) show a feature is specified, not that a product has it.
- **QEMU checks** are one of:
  - *measured*: a read-only query run here (QMP `query-cpu-model-expansion`, `query-cpu-definitions`, `qom-list` or `qom-get` on a machine started with `-S`, or `-device help`), with the command and output in the M1.7 log;
  - *documentation only*: QEMU's documentation or source at a named version.
  
  A required feature is **provisional** when its QEMU check is documentation only, or when it is a device or timer that QEMU was shown to provide but no code of ours has programmed; the note names the chunk that should. A CPU feature or mode that QEMU's realised CPU (or the devicetree QEMU generates) reports present is measured and not provisional, even though no code of ours has used it yet; so is a property the architecture manual makes mandatory for a mode QEMU reports (4-level paging in long mode, SUM and MXR with Sv39, a 48-bit virtual address space and execute-never on AArch64). The spec (§4.2) makes only documentation-only checks provisional; this note also counts unprogrammed devices and timers, and it reads a property the manual makes mandatory for a measured mode as covered by that measurement, which the spec does not address.
- **What QEMU does not show** is listed per architecture. A claim only our own code running on QEMU or hardware would settle is unverified, with the chunk that should test it.

Under TCG, QEMU accepts a `+feature` flag it does not implement, prints "TCG doesn't support requested feature" and starts a CPU without it; the realised CPU, not the command line, is the evidence (measured here, log "x86 TCG warnings" and "x86 realised CPU").

### 3.2 x86_64

**Setup.** On the M4 Pro, QEMU 11.1.3 runs x86_64 only under TCG: `-accel help` lists only `tcg` (measured here, log "step 3 (x86_64 hardware) started"). TCG's `-cpu max` reports vendor "AuthenticAMD" and model "QEMU TCG CPU version 2.5+" (measured here, log "x86 TCG max model"); it is the reference below because it has the most features. Of the named Intel models, Nehalem, Westmere and older (Penryn, Conroe, core2duo) are usable unchanged under TCG; SandyBridge and IvyBridge lack only `tsc-deadline`; Haswell and every later Intel model listed lack `pcid`, `tsc-deadline` and `invpcid`, among others (measured here, log "x86 CPU definitions (re-run)"). The usable Nehalem model reports "GenuineIntel" but has none of SMEP, SMAP, PCID, x2APIC, TSC-deadline, invariant TSC or 1 GB pages (same log entry).

**Products used for the two-vendor test.** All are client parts (desktop or laptop).

- *Intel, vendor sources.* Core Ultra 7 155H (laptop, Q4'23; [ARK](https://www.intel.com/content/www/us/en/products/sku/236847/intel-core-ultra-7-processor-155h-24m-cache-up-to-4-80-ghz/specifications.html)) and Core Ultra 9 285K (desktop, Q4'24; [ARK](https://www.intel.com/content/www/us/en/products/sku/241060/intel-core-ultra-9-processor-285k-36m-cache-up-to-5-70-ghz/specifications.html)): both list instruction set "64-bit", VT-x, VT-x with EPT, VT-d, CET and Intel OS Guard, which Intel names as SMEP ([Intel](https://www.intel.com/content/www/us/en/developer/articles/technical/software-security-guidance/best-practices/related-intel-security-features-technologies.html), 2018). Core Ultra 200H and 200U datasheet, Vol. 1, Doc. 842704 Rev. 002, May 2025 ([PDF](https://cdrdv2-public.intel.com/842704/842704-002.pdf)): §1.3 lists VT-x, VT-d, APICv, Execute Disable Bit, SMEP, SMAP, UMIP, CET, LASS, Secure Key, APIC and x2APIC; §6.2 gives VT-d 2.1 with interrupt remapping and 48-bit (4-level) page walks, and says VT-d "may not be available on all SKUs"; §28.2.1 and §28.2.3 list the 8254 timers and the HPET.
- *AMD, vendor sources.* Ryzen 9 9950X3D2 Dual Edition (desktop, Zen 5, April 2026; [AMD](https://www.amd.com/en/products/processors/desktops/ryzen/9000-series/amd-ryzen-9-9950x3d2-dual-edition.html)): AMD-V (SVM), AVIC, AMD-Vi (I/O MMU virtualization), second level address translation, NX bit and AMD Shadow Stack. Ryzen 9 9950X ([AMD](https://www.amd.com/en/products/processors/desktops/ryzen/9000-series/amd-ryzen-9-9950x.html)): x86-64 and AMD-V. Ryzen AI 9 HX 370 (laptop; [AMD](https://www.amd.com/en/support/downloads/drivers.html/processors/ryzen/ryzen-ai-300-series/amd-ryzen-ai-9-hx-370.html)): "4x Zen 5, 8x Zen 5c", AMD-V, NX bit. AMD's per-family processor programming references for these parts were not found (log, "no AMD client PPR").
- *CPUID dumps* from the [InstLatx64 collection](https://github.com/InstLatx64/InstLatx64) (AIDA64 on Windows, fetched 2026-11-29): AMD Ryzen 9 9950X, Ryzen 7 9700X, Ryzen 9 9950X3D (desktop, Zen 5), Ryzen AI 9 HX 370 and Ryzen AI 7 PRO 360 (laptop, Zen 5), Ryzen 5 7600X (desktop, Zen 4); Intel Core Ultra 5 125H (laptop) and Core Ultra 5 245K (desktop). Also a Sysinternals Coreinfo listing for a Ryzen 9 9950X3D ([gist](https://gist.github.com/ivan/4c5b32daa285e830ec4de8e7191e8447), 2025-04-08), a second tool on a second machine. Decoded here, log "CPUID decode" and "other leaves".

**Features.** "Dump" means the CPUID dumps above; "excludes" is what requiring the feature would rule out.

The QEMU (TCG) column's "measured" and "not supported" entries come from the log entries "x86 TCG max model", "x86 TCG warnings", "x86 realised CPU", "x86 TCG local APIC", "q35 interrupt controllers", "q35 timers" and "x86 IOMMU devices".

| Feature | Label | Intel product | AMD product | QEMU (TCG) | For the design | Requiring it excludes |
|---|---|---|---|---|---|---|
| Long mode with 4-level paging | available | ARK "64-bit" (155H, 285K); dump LM (125H, 245K) | 9950X page "x86-64"; dump LM (all six) | `lm` true, measured | the target itself. A processor with long mode uses 4-level paging unless CR4.LA57 is set (`intel-sdm` 325462-093 Vol. 3A §5.1.1, §5.1.4; `amd-apm` 4.11 Vol. 2 §5.3), so "64-bit" implies 4-level paging | nothing beyond the choice of x86_64 |
| 1 GB pages | available (dump) | dump Page1GB (125H, 245K) | dump Page1GB (all six); Coreinfo PAGE1GB (9950X3D) | `pdpe1gb` true, measured | fewer page-table levels for large mappings (`intel-sdm` Vol. 3A §5.1.4, CPUID.80000001H:EDX[26]) | processors without it; which ones was not checked |
| NX (execute disable) | available | datasheet 842704 §1.3; dump | 9950X3D2 and HX 370 pages "NX bit"; dump | `nx` true, measured | W^X for every domain's mappings (`intel-sdm` Vol. 3A §5.1.4, CPUID.80000001H:EDX[20]) | nothing found to lack it among x86_64 parts; *reasoning*, not sourced |
| SMEP, SMAP | available | OS Guard on 155H, 285K; datasheet §1.3; dump | dump (all six); Coreinfo (9950X3D) | `smep`, `smap` true, measured | the core cannot run or silently read guest pages; hardens *revocation* and *calls and events* (`amd-apm` Vol. 2 §5.6.5, §5.6.6) | processors without them; which ones was not checked |
| UMIP | available (dump) | datasheet §1.3; dump | dump (9950X, HX 370) | `umip` true, measured | guests cannot read descriptor-table addresses | not checked |
| Local APIC, timer one-shot and periodic | available | datasheet §1.3 "APIC"; dump APIC (125H, 245K) | dump APIC (all six); Coreinfo APIC | CPU has a `lapic` child of type `apic`, measured (log "x86 TCG local APIC"); the timer was not programmed | per-core interrupts and the preemption tick M4's scheduling needs; *accounting* (`intel-sdm` Vol. 3A §13.5.4, Table 13-2; `amd-apm` Vol. 2 §16.4.1) | nothing found |
| I/O APIC | available | datasheet 842704 §28.1: the interrupt timer subsystem "houses the HPET, Legacy 8254 Timers and APIC Interrupt Controllers", "APIC - Supports up to 120 IRQs"; §28.2.3 names "the I/O APIC" | Ryzen AI 9 HX 370 (ASUS ProArt PX13): Linux boot log "IOAPIC[0]: ... address 0xfec00000, GSI 0-23", "IOAPIC[1]: ... GSI 24-55", "ACPI: Using IOAPIC for interrupt routing" ([LKML](https://lkml.iu.edu/2604.0/04180.html), 2026-04-02; one machine). `amd-apm` Vol. 2 §16.1 lists "I/O interrupts from the IOAPIC" among the local APIC's sources, in "a Typical APIC Implementation" (Figure 16-1) | q35 `ioapic` device, 24 inputs, at 0xfec00000, measured (log "q35 interrupt controllers"); no interrupt delivered | device interrupts sent as messages to a chosen core's local APIC (`intel-sdm` Vol. 3A §13.1); *device sharing* | nothing found. It is a platform device, not a CPU feature, and a desktop AMD part was not checked (log "AMD desktop I/O APIC") |
| MSI delivery to the local APIC | available | datasheet §28.1: each HPET timer can route "to APIC or directly to hose [sic] using MSI"; integrated devices list "MSI and MSI-X support" | HX 370 log above: lspci "MSI: Enable+" on an AMD root port; `amd-apm` Vol. 2 §16.1 "Message Signalled Interrupts" | q35 `apic-msi` region at 0xfee00000, measured (same entry); no MSI delivered | a PCI device writes a message to an address that selects the core (`intel-sdm` Vol. 3A §13.11); without remapping the device chooses the target | nothing found |
| Timer calibration source | see text | CPUID 15H core crystal (dump); HPET and 8254 (datasheet §28.2) | none found; AMD parts have no leaf 15H (dump) | q35 `hpet` and `pit`, measured (log "q35 timers") | the APIC timer counts a bus or crystal clock divided by a programmed value (`intel-sdm` Vol. 3A §13.5.4), so its rate must be learned | see the timer paragraph below |
| x2APIC | available (Intel); AMD mixed | datasheet §1.3, §12.7.14; dump (125H, 245K) | dump: 7600X yes; 9950X, 9700X, 9950X3D, HX 370, AI 7 PRO 360 no; Coreinfo (9950X3D) no | `x2apic` true, measured | MSR access and wider APIC IDs (`intel-sdm` Vol. 3A §13.12); *multicore* | per the dumps, current Zen 5 client systems as configured; xAPIC is the fallback (`intel-sdm` Vol. 3A §13.4) |
| IOMMU (VT-d, AMD-Vi) | available | VT-d on 155H, 285K; datasheet §6.2 | AMD-Vi on 9950X3D2 page | `intel-iommu` and `amd-iommu` devices realise on q35, measured; translation not exercised | DMA confined to a domain's frames: *DMA and IOMMU*, *device sharing*, *revocation* of a device's mappings | SKUs or boards without it ("may not be available on all SKUs", datasheet §6.2); whether firmware can switch it off is unverified |
| Interrupt remapping | available (Intel); AMD unverified | datasheet §6.2 | unverified: the AMD page names AMD-Vi, not remapping; IOMMU capabilities are not in CPUID | `intremap=on` accepted by both devices, measured; not exercised | a device cannot send interrupts it was not granted: *device sharing*, *failure and restart* | as for the IOMMU |
| TSC-deadline mode | available (Intel, dump); absent on AMD | dump (125H, 245K) | dump 0 (all six); Coreinfo no; `amd-apm` Vol. 2 §16.4.1 has only periodic and one-shot (searched here, log "AMD APM 4.11") | not supported, measured | one MSR write per absolute deadline (`intel-sdm` Vol. 3A §13.5.4.1) | fails (a) and AMD's half of (b) |
| Invariant TSC | available (dump) | dump (125H, 245K) | dump (all six); Coreinfo TSC-INVARIANT | not supported, measured | a constant-rate clock usable instead of HPET or ACPI timers (`intel-sdm` Vol. 3B §20.17.1; `amd-apm` Vol. 2 §13.2.4); *accounting* | fails (a) |
| PCID | available (Intel, dump); AMD absent in every dump | dump (125H, 245K) | dump 0 (all six); Coreinfo PCID no | not supported, measured | keep TLB entries across address-space switches (`intel-sdm` Vol. 3A §5.10.1; `amd-apm` Vol. 2 §5.5.1); cost of *calls and events* | fails (a) and, per the dumps, AMD's half of (b) |
| INVPCID | available (dump) | dump (125H, 245K) | dump (all six) | not supported, measured | targeted TLB invalidation | fails (a) |
| CET shadow stack | available | CET on 155H, 285K; dump | Shadow Stack on 9950X3D2; AMD PRO security white paper; dump | `cet-ss` not supported, measured | return-address integrity in the core and guests | fails (a) |
| CET IBT | available (Intel); absent on AMD | CET on 155H, 285K; dump | dump 0 (all six); not named by AMD | `cet-ibt` not supported, measured | indirect-branch targets checked | fails (a) and AMD's half of (b) |
| PKU (user protection keys) | available (dump) | dump (125H, 245K) | dump (all six); `amd-apm` Vol. 2 §5.6.7 | `pku` true, measured | permission changes within one address space without a TLB flush; a cheap *interposition* or call path | not checked |
| PKS (supervisor keys) | available (Intel, dump); absent on AMD | dump (125H, 245K) | dump 0 (9950X, HX 370) | `pks` true, measured | the same for the core's own memory | AMD's half of (b) |
| LA57 (5-level paging) | specified; not on the client parts examined | dump 0 (125H, 245K); datasheet §6.2 VT-d is 4-level only | dump 0 (all six) | `la57` true, measured | address spaces above 256 TB | every client part examined |
| LASS | available (Intel) | datasheet §1.3 | not checked | not queried | split user and supervisor address halves | not checked |
| RDRAND, RDSEED | available | datasheet §1.3 "Secure Key"; dump | dump (9950X, HX 370); Coreinfo | `rdrand`, `rdseed` true, measured | entropy without a device (`intel-sdm` Vol. 1 §7.3.17) | not checked |

**Timers and calibration.** The local APIC timer meets both conditions as far as presence goes, but its rate is not fixed: it counts the bus clock or the core crystal clock through a divider (`intel-sdm` Vol. 3A §13.5.4; `amd-apm` Vol. 2 §16.4.1 says only "a programmable clock rate"). On the Intel parts, CPUID leaf 15H reports a 38.4 MHz core crystal (dump, 125H and 245K), and the datasheet lists the HPET and 8254 (842704 §28.2). On AMD, the dumps' highest standard leaf is 10H, so leaf 15H is absent, and no source was found that names a timer for AMD client platforms: an HPET or 8254 there is unverified. The ACPI PM timer cannot be assumed either: it is ACPI fixed hardware (`acpi` 6.6 §4.8.2.1), which hardware-reduced ACPI platforms do not implement (`acpi` 6.6 §4.1). How the platform describes its timers is #4's question. QEMU's q35 provides an HPET and a PIT (measured, log "q35 timers"), so the calibration path can be built and tested in QEMU; which reference a real AMD machine offers stays open. The 8259 PIC is a legacy mechanism the design can skip.

**Cores that are not alike.** Both vendors sell client parts with two core types: Intel P- and E-cores (155H: 6 P, 8 E, 2 LP E; ARK), enumerated by CPUID leaf 1AH (`intel-sdm` Vol. 1, Table 21-63), where "software should not assume any" attribute from the core type; and AMD Zen 5 with Zen 5c (HX 370). Intel's datasheet says both types "share the same instruction set and MSRs", and that with hybrid computing enabled the available instruction set is limited compared with the big core (842704 §12.7.5). *Reasoning:* the *alike cores and features* entry should assume one common feature set and per-core performance differences. Only logical CPU #0 of each dump was decoded, so whether the feature bits differ between core types in those dumps was not checked. Whether TCG can present two core types was not checked: unverified.

**Virtualization, for each option of #3.**

- *Core in kernel mode (ring 0), library OSes in ring 3:* requires none of the features below.
- *Core in VMX root or SVM host mode, microkernels in guest kernel mode:* would require VMX with EPT (`intel-sdm` Vol. 3C §26.6, §31.3) or SVM with nested paging (`amd-apm` Vol. 2 §15.25, which calls nested paging "an optional feature of SVM"). Both are available on client parts: VT-x with EPT on the 155H and 285K, AMD-V and second level address translation on the 9950X3D2, and SVM with nested paging in the 9950X and HX 370 dumps. Under TCG here, `vmx` is not supported while `svm` and `npt` are reported (measured here, log "x86 TCG max model" and "x86 TCG warnings"; also measured in M0.1, [dev-environment](dev-environment.md#the-x86-vt-x-gap)). Whether SVM guests run correctly under TCG is unverified, to be tested by the first chunk that runs a guest in that mode. So on the M4 Pro this option meets condition (a) only through SVM, and the Intel half has no QEMU check this project can run.
- Optional for either option: APICv (datasheet §6.3) and AVIC (`amd-apm` Vol. 2 §15.29; 9950X3D2 page; set in the HX 370 dump, clear in the 9950X dump), which reduce interrupt-controller exits; `avic` is false under TCG (measured, log "x86 TCG max model"). Under VMX, CPUID always exits and RDTSC, RDRAND and RDSEED can be made to (`intel-sdm` Vol. 3C §28.1.2, §28.1.3), and SVM can intercept CPUID, RDTSC and RDTSCP (`amd-apm` Vol. 2 Table B-1, vectors 3 and 4; an RDRAND intercept was not found there), which matters for *interposition*.
- *Confidential computing* for S4: SEV-SNP (`amd-apm` Vol. 2 §15.36) is absent from every AMD client dump, which report leaf 8000001FH EAX = 1, Secure Memory Encryption only (`amd-apm` Vol. 3 App. E.4.17). TDX is not enumerated by CPUID leaves the dumps decode, and no product source was found for it: unverified. Neither meets (b) on the evidence here. AMD's client Memory Guard (full memory encryption, AMD PRO security white paper) does not isolate one guest from the core.
- *Cache allocation* for *leakage and interference*: the AMD dumps report L3 cache allocation (leaf 07H EBX bit 15 and leaf 10H EBX bit 1; `amd-apm` Vol. 2 §19.4.1), the Intel dumps do not (leaf 10H EBX without CAT_L3; `intel-sdm` 325462-093 Vol. 1 Table 21-40, Vol. 3B §20.20.3; the Intel dumps' maximum basic leaf is 23H, log "other leaves"). Single-vendor on the client parts examined, so optional. Not assessed under QEMU.

**What QEMU does not show for x86_64.**

- A current Intel CPU: TCG's richest CPU is "AuthenticAMD", and the only Intel models usable unchanged are Westmere and older, which lack SMEP, SMAP, x2APIC and 1 GB pages (measured, log "x86 CPU definitions (re-run)").
- Caches, timing and contention, so nothing about *leakage and interference*, TSC drift between cores or timer accuracy.
- Multicore memory ordering of real parts; TCG's ordering was not studied.
- Whether the local APIC timer, I/O APIC routing, MSI delivery, IOMMU translation, interrupt remapping or SVM guests behave as specified (devices and flags were present, nothing ran).
- Firmware, SMM and microcode behaviour of real boards, whether firmware enables the IOMMU or x2APIC, and which timers a real AMD platform offers.
- Hybrid cores.

**Proposed lists.**

- **Required:** long mode with 4-level paging; NX; SMEP and SMAP. Each has Intel and AMD product sources and was measured in TCG's realised CPU (logs "x86 TCG max model", "x86 realised CPU" and "x86 TCG local APIC").
- **Required, provisional:**
  - the local APIC with its one-shot or periodic timer. Both vendors' parts have an APIC, and QEMU provides one (measured, log "x86 TCG local APIC"), but no code of ours has programmed its timer; the first chunk that takes a timer interrupt should (M4's scheduling between domains at the latest). Calibrating it needs a reference clock: on QEMU and Intel parts an HPET or the 8254 (Intel also CPUID 15H); on AMD client platforms no source was found, so that half is unverified.
  - the I/O APIC and MSI delivery, the device-interrupt path. Intel's datasheet and one AMD laptop's boot log are the product sources, and q35 has both (measured, log "q35 interrupt controllers"), but no interrupt was delivered; the first chunk that takes a device interrupt should (not yet scheduled). The AMD half rests on one third-party log.
  - the IOMMU (VT-d or AMD-Vi). Both vendors' products are sourced and the devices exist in QEMU (measured, log "x86 IOMMU devices"), but translation was not exercised; the first chunk that maps a device's DMA should run it (from [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6)'s interface; not yet scheduled).
- **Optional, meet both conditions but not needed by the core:** 1 GB pages, UMIP, PKU, RDRAND and RDSEED.
- **Optional, fail condition (a) here:** invariant TSC, INVPCID and CET shadow stack (both vendors have them); TSC-deadline, PCID and CET IBT (also missing from AMD's half of (b)).
- **Optional, other:** x2APIC (Intel yes, AMD Zen 5 dumps no; xAPIC is the fallback), interrupt remapping (AMD unverified), PKS (Intel only), LASS (Intel only, AMD not checked), LA57 (on none of the client parts examined).
- **Assessed, not required:** VMX with EPT, SVM with nested paging, APICv and AVIC; SEV-SNP and TDX (not on the client parts examined, or unverified); cache allocation (AMD only among those parts).

### 3.3 aarch64

**Setup.** On the M4 Pro, QEMU 11.1.3 runs aarch64 under both HVF and TCG (`-accel help` lists both; measured here, log "step 4 (aarch64 hardware) started"). They differ, so both were checked:

- *TCG* emulates many CPU models; `-cpu max` "enables all features" TCG implements, and a named CPU emulates only the features its hardware has (QEMU v11.1.3 `docs/system/arm/emulation.rst`). TCG's `virt` machine defaults to GICv2 and no IOMMU (measured here, log "aarch64 TCG devicetrees" and "aarch64 TCG CPU").
- *HVF* runs `-cpu host`, the M4 Pro's own core (MIDR implementer 0x61, Apple; measured here, log "aarch64 HVF"), and accepts only `cortex-a53`, `cortex-a57`, `host` and `max` (log "aarch64 HVF refusals"). Its `virt` machine realises a GICv3 model named `hvf-arm-gicv3`, and it refuses GICv2, GICv4, the ITS, MTE and TrustZone (`secure=on`) (measured, same entries). What interrupt hardware lies under that model was not checked. These refusals limit what can be tested quickly on the M4 Pro. They do not fail condition (a), which TCG on the same machine meets.

QMP shows a few named CPU properties (`pauth`, `has_el2`, `has_el3`, `x-rme`, `lpa2`, the Scalable Matrix Extension, `cntfrq`, `midr`) but no ID register (measured here, log "aarch64 TCG CPU"). Every other CPU feature below is therefore checked through QEMU's documentation only. The Arm Architecture Reference Manual (`arm-arm`), the GIC (`arm-gic`) and PSCI (`arm-psci`) specifications are in `reference/files/` as PDFs, with no text extract in `reference/text/`, and `reference/manifest.toml` does not yet record their versions. The versions cited here are read from the PDFs themselves (`arm-arm` DDI 0487 M.d; `arm-gic` IHI 0069H.b), through `pdftotext` (log "Arm ARM read", "GIC spec read"). Most rows below were written before those PDFs were read and cite QEMU's documentation, Linux's devicetree bindings or LLVM; the execute-never and address-width rows cite the Arm ARM.

**Products used for the two-vendor test.** Arm licenses its cores to many SoC vendors. Here "independent" means different SoC vendors, even when they use the same Arm core design; Rockchip and Broadcom below both use Cortex-A76. No source here is a vendor's feature listing for a CPU feature, so three other kinds of source are used, from most to least trusted:

1. *Mainline Linux devicetrees* at commit fe6ff8d5d675 ([`arch/arm64/boot/dts/`](https://github.com/torvalds/linux/tree/fe6ff8d5d675c01793b9f051d16055dd4aa75244/arch/arm64/boot/dts), fetched 2026-11-29). They name the interrupt controller, IOMMUs and timer, but only what Linux drives, not every silicon feature (log "Linux devicetrees"). The SoCs used:
   - Rockchip RK3588: `rockchip/rk3588-base.dtsi`, 4 Cortex-A76 and 4 Cortex-A55;
   - Qualcomm X1E80100 (Snapdragon X Elite): `qcom/hamoa.dtsi`, 12 Oryon cores;
   - NXP i.MX 95: `freescale/imx95.dtsi`, 6 Cortex-A55; NXP's [product page](https://www.nxp.com/products/i.MX95) says "6x Arm Cortex-A55";
   - MediaTek MT8195: `mediatek/mt8195.dtsi`;
   - Nvidia Tegra234: `nvidia/tegra234.dtsi`;
   - Broadcom BCM2712 (Raspberry Pi 5): `broadcom/bcm2712.dtsi`;
   - Apple M1 and M2: `apple/t8103.dtsi`, `apple/t8112.dtsi`.
2. *Third-party Linux boot logs* of named boards (the kernel's "CPU features: detected" lines). Each is one machine and one kernel version, and the logs are not reproducible here (log "boot logs"):
   - Radxa ROCK 5B and Edgeble NCM6A, both RK3588 ([gist](https://gist.github.com/jrstarke/c77899f53418075121733ae385f1c7f9), [gist](https://gist.github.com/openedev/39be4351dd736994a2929faa626df568));
   - Radxa ROCK 3A, RK3568 ([gist](https://gist.github.com/moonlinux/bb56c787031226fbb9f69121564e76a2));
   - Raspberry Pi 5, BCM2712 ([Arch Linux ARM forum](https://archlinuxarm.org/forum/viewtopic.php?p=72220)).
3. *LLVM's processor models* (llvmorg-23.1.6, `llvm/lib/Target/AArch64/AArch64Processors.td`). This is the compiler's view of a core, not hardware evidence, and is used only where nothing better was found (log "LLVM").

Vendor pages were used where they name a feature: Google's [MTE guide](https://developer.android.com/ndk/guides/arm-mte), Apple's [pointer authentication guide](https://developer.apple.com/documentation/security/preparing-your-app-to-work-with-pointer-authentication) and Apple's [Memory Integrity Enforcement](https://security.apple.com/blog/memory-integrity-enforcement/) post (September 2025) (log "vendor pages"). No feature list could be read for the M4 Pro host: `sysctl hw.optional.arm` is blocked in the sandbox (log "sysctl").

**Features.** "dts" means the devicetree files above and "boot log" the logs above.

The QEMU columns' "measured" and "refused" entries come from the log entries "aarch64 lists", "aarch64 TCG devicetrees", "aarch64 TCG CPU", "aarch64 TCG named CPUs", "aarch64 HVF" and "aarch64 HVF refusals"; "documentation only" entries come from "QEMU documentation at tag v11.1.3" and "QEMU docs". "Covered by the AArch64 measurement" marks a property the manual makes part of the measured AArch64 mode, which §3.1 counts as measured.

| Feature | Label | Products (two vendors) | QEMU (TCG) | QEMU (HVF) | For the design | Requiring it excludes |
|---|---|---|---|---|---|---|
| AArch64 at EL1 and EL0 | available | every SoC listed (dts) | measured: `aarch64` true | measured: runs `host` | the target itself | nothing beyond the choice of aarch64 |
| Execute-never (XN, UXN) | available, by architectural argument | no product source was sought. *Argument from the manual:* in the VMSAv8-64 stage 1 Block and Page descriptors, bit [54] is XN in a regime with one privilege level and UXN in one with two (`arm-arm` DDI 0487 M.d, §D8.3.1.2), defined in §D8.4.1.2.3 with no FEAT_ condition, unlike PAN (FEAT_PAN) or stage 2's FEAT_XNX (§A2.2). So every AArch64 part with stage 1 translation has it, which covers every SoC listed | covered by the AArch64 measurement (§3.1); QEMU's feature list names FEAT_XNX but no entry for the base fields, and QMP has no property for them (QEMU v11.1.3 `docs/system/arm/emulation.rst`) | covered by the AArch64 measurement (§3.1) | W^X for every domain's mappings | nothing, if the argument holds |
| Privileged execute-never (PXN) on user pages | available, by architectural argument | as above: bit [53] is PXN (§D8.3.1.2), and "if UnprivWrite is present, then PrivExecute is removed" for two-level stage 1 regimes (§D8.4.1.2.3), with no FEAT_ condition. *Reasoning:* the core must set PXN on its EL0 mappings itself, since the rule removes privileged execution only from EL0-writable pages | covered by the AArch64 measurement, as above | covered by the AArch64 measurement, as above | the core cannot run EL0 pages, like SMEP on x86_64 | nothing, if the argument holds |
| Virtual address width | available, by architectural argument | *argument from the manual:* the VMSAv8-64 maximum VA is 48 bits, or 52 with TCR_ELx.DS = 1 (4 KB and 16 KB granules) or FEAT_LVA (64 KB) (§D8.1.8, rule RHYPNC); FEAT_LVA is "OPTIONAL from Armv8.1" and FEAT_LVA3 (56 bits) "OPTIONAL from Armv9.3" (§A2.2); ID_AA64MMFR2_EL1.VARange 0b0000 means "supports 48-bit VAs" (§D24.2). The products' own VA sizes were not sourced. Which granules exist is "IMPLEMENTATION DEFINED" (§D8.1.1, rule RJZCBC; ID_AA64MMFR0_EL1.TGran4 can read "4KB granule not supported", §D24.2.87), and no product's granules were checked | measured: `lpa2` true on `max` (52 bits possible); 48 bits covered by the AArch64 measurement (§3.1); FEAT_LVA documented | 48 bits covered by the AArch64 measurement (§3.1); VARange not read | a 48-bit VA on every part the argument covers; more only where DS or FEAT_LVA is available | requiring more than 48 bits excludes parts without LPA2 or LVA, which were not checked |
| GICv3 (system-register CPU interface) | available | RK3588, X1E80100, i.MX 95, MT8195, Tegra234: `arm,gic-v3` (dts); RK3588 boot log "GICv3: 480 SPIs implemented" and "GIC system register CPU interface" | measured: `arm-gicv3` realised with `gic-version=3`; the default is GICv2 (`arm_gic`) | measured: `hvf-arm-gicv3`; GICv2 and GICv4 refused | per-core interrupts, inter-processor interrupts and the timer's PPIs, which M4's scheduling needs; *multicore*, *calls and events* | Raspberry Pi 5 (`arm,gic-400`, which Linux's binding lists under "GIC v1 and v2"), and Apple silicon, which uses its own AIC (`apple,t8103-aic`, `apple,aic2`) |
| GICv3 ITS (MSI translation) | available | RK3588, X1E80100, i.MX 95 (dts) | measured: `arm-gicv3-its` | refused: "ITS not supported on HVF when using the hardware vGIC" (measured) | message-signalled interrupts routed per device: *device sharing* | not checked for MT8195 and Tegra234; on Snapdragon X, Linux's EL2 overlay says Gunyah's ITS emulation "is broken" for some PCIe controllers (`qcom/x1-el2.dtso`) |
| GICv4 (direct virtual interrupt injection) | specified | not checked on any product | measured: accepted only with `virtualization=on`; without it, "tcg does not support GICv4 emulation" | refused (measured) | fewer exits for a core at EL2 that delivers guest interrupts | no product source was found for it, so (b) is unmet on the evidence here; (a) is met under TCG |
| Arm generic timer | available | every dts listed has `arm,armv8-timer`, Apple's included; boot logs: RK3588 and RK3568 at 24.00 MHz, Raspberry Pi 5 at 54.00 MHz | measured: timer node in the dtb, `cntfrq` 1000000000 | measured: `cntfrq` 24000000 | a per-core counter and comparator with its rate in CNTFRQ: the tick for M4, and *accounting* | nothing found. On Apple silicon its interrupts reach the CPU through the AIC as FIQs (`t8103.dtsi`), not as GIC PPIs |
| SMMUv3 | available, partly | RK3588: `arm,smmu-v3` for PCIe only (`mmu600_pcie`; `mmu600_php` disabled); i.MX 95: `arm,smmu-v3`, status "disabled" in the SoC file, not enabled by the EVK board file; X1E80100: PCIe SMMUv3 `status = "reserved"`, "Controlled by Gunyah" (dts) | measured: `arm-smmuv3` with `iommu=smmuv3`; stage 1 unless `stage=2` or `nested` (QEMU v11.1.3 `hw/arm/smmuv3.c`, documentation only); translation not exercised | measured: `arm-smmuv3` realised | DMA confined to a domain's frames: *DMA and IOMMU*, *device sharing*, *revocation* | most DMA-capable devices on the parts examined, whose IOMMUs are other designs: Apple DART, Broadcom's own, Rockchip's own (log "boot logs"), and Qualcomm's and Nvidia's MMU-500-compatible SMMUs (`arm,mmu-500`, `nvidia,smmu-500`); MT8195 has no Arm SMMU node. QEMU emulates none of these |
| PAN (privileged access never) | available (boot log) | RK3588 and RK3568 (Rockchip), Raspberry Pi 5 (Broadcom): "Privileged Access Never" (boot log) | documentation only: FEAT_PAN, PAN2, PAN3 | not checked | the core cannot read EL0 pages by accident, like SMAP on x86_64; hardens *revocation* and *calls and events* | Armv8.0 cores such as Cortex-A53 (LLVM lists it at v8.0, while PAN is added at v8.1; Cortex-A72's level was not checked). Which boards that rules out was not checked |
| VHE | available (boot log) | RK3588, RK3568, Raspberry Pi 5 (boot log) | documentation only: FEAT_VHE | not checked | lets a kernel run at EL2 without changing its page tables; matters only for a core at EL2 | not required |
| LSE atomics | available (boot log) | RK3568, Raspberry Pi 5 (boot log); not in the RK3588 logs, although LLVM lists LSE for Cortex-A76 and A55 | documentation only: FEAT_LSE | not checked | single-instruction atomics for *multicore* locks and counters | v8.0 cores; atomics then use exclusive load and store |
| PAuth | available (Apple); second vendor LLVM only | Apple: arm64e on "Mac and iPads with Apple silicon" (Apple guide); Qualcomm Oryon: LLVM model only | measured: `pauth` true on `max`, cortex-a710 and neoverse-n2; no `pauth` property on cortex-a76 or a53 | measured: `pauth` true | signed return addresses and pointers in the core and guests | Cortex-A76 and A55 parts (RK3588, Raspberry Pi 5, i.MX 95): no `pauth` property on QEMU's cortex-a76 model, and LLVM places A76 and A55 at v8.2, below PAuth's v8.3 |
| BTI | specified (no product source) | LLVM only: Apple M1 excludes BTI; Apple M4 and Cortex-A710 include it by architecture level | documentation only: FEAT_BTI | not checked | indirect-branch targets checked, like CET IBT | every part, as far as sources here show: no product source was found |
| MTE | available (phones) | Google: Pixel 8, 8 Pro, 8a, 9 and 10 series are "known to support MTE" (Google's guide, which names the phones, not their processor); Apple: "A19 and A19 Pro" in iPhone 17 and iPhone Air have EMTE, which Apple calls an enhanced MTE specification made with Arm (Apple's post, which names no Mac chip). Whether EMTE includes every part of FEAT_MTE2 was not checked | measured: `mte=on` realised on `virt`; FEAT_MTE, MTE2, MTE3 documented | refused: "HVF does not support providing MTE" (measured) | memory tags to catch use-after-free in domains | the boards and laptop parts above: no product source was found for MTE on any of them |
| LPA2 (52-bit addresses, 4 KB pages) | specified | not checked | measured: `lpa2` true | not checked | larger physical address space | not checked |
| RME (Realm Management) | specified | none found; not searched further | measured: `x-rme` property, off by default; "experimental" (documentation) | not available: HVF refuses EL3 (`secure=on`) | Arm CCA realms for S4 | everything: no product source was found for RME |
| GCS (guarded control stack) | specified | not checked | documentation only: FEAT_GCS | not checked | shadow stack | not checked |

**Timers and calibration.** The generic timer does not need a second clock to calibrate it: its counter rate is in CNTFRQ, which firmware sets. Linux's timer binding says the devicetree `clock-frequency` should be present "only where necessary to work around broken firmware which does not configure CNTFRQ" (`timer/arm,arch_timer.yaml`, log "Linux devicetrees"). Of the SoC files examined, only i.MX 95 sets it (24 MHz). The rate differs between platforms (24 MHz on Rockchip boards and under HVF, 54 MHz on Raspberry Pi 5, 1 GHz under TCG; logs "boot logs", "aarch64 HVF", "aarch64 TCG CPU"), so the core must read it rather than assume it. The binding lists up to five timer interrupts: secure and non-secure EL1 physical, EL1 virtual, EL2 physical and EL2 virtual. QEMU's dtb lists four by default and a fifth with GICv4 and EL2 (measured, log "aarch64 TCG devicetrees"). Drift and accuracy against real time are not shown by any source here. How the platform describes the timer (devicetree or ACPI GTDT) is #4's question.

**Cores that are not alike.** Several of the client SoCs mix core types:

- RK3588: Cortex-A76 and A55 (dts);
- MT8195: Cortex-A78 and A55 (dts);
- Apple M1: Firestorm and Icestorm (`t8103.dtsi`).

X1E80100 has 12 cores of one type, Oryon (dts). LLVM places Cortex-A76 and A55 at the same architecture level (v8.2). Whether their ID registers report the same optional features was not checked: unverified. *Reasoning:* as on x86_64, the *alike cores and features* entry should assume one common feature set. TCG gives every core the same model unless told otherwise; whether it can mix models in one `virt` machine was not checked.

**Virtualization, for each option of #3.**

- *Core at EL1, library OSes at EL0:* requires none of the features below. Firmware or a hypervisor may still run at EL2:
  - On the Rockchip and Raspberry Pi 5 boards, Linux reports "All CPU(s) started at EL2" (boot log).
  - On Snapdragon X, Qualcomm's Gunyah hypervisor holds EL2. Linux needs an overlay "to boot in EL2", and the PCIe SMMUv3 is "Controlled by Gunyah" otherwise (`qcom/x1-el2.dtso`, `qcom/hamoa.dtsi`).
  - What runs at EL2 on Apple silicon was not checked.
  - QEMU's `virt` advertises PSCI through `hvc` by default and through `smc` with `virtualization=on` (measured here, log "aarch64 TCG devicetrees").
- *Core at EL2, microkernels at EL1:* needs EL2 at boot and stage-2 translation:
  - EL2 at boot: the Rockchip and Raspberry Pi 5 boot logs above. On Snapdragon X only through the EL2 overlay, which also notes ITS problems.
  - QEMU: the realised CPU reports `has_el2` true under TCG with `virtualization=on` (measured, log "aarch64 TCG CPU") and under HVF with `virtualization=on` on the M4 Pro (measured, log "aarch64 HVF"), each read with `qom-get` on a machine stopped with `-S`. M0.1 measured only that QEMU starts with `-M virt,virtualization=on -accel hvf -cpu host` ([dev-environment](dev-environment.md#hvf-nested-virtualisation-el2)). No code of ours has run at EL2 under either accelerator, and whether EDK2 ran at EL2 in M0.1's boots was not checked (same section). Under HVF, the Scalable Matrix Extension property turns false with `virtualization=on` (measured, log "aarch64 HVF").
  - Stage-2 translation was not queried: it is unverified here, beyond EL2 being present. VHE (available, above) matters only if the EL2 core runs a host OS. GICv4 works only under TCG.
- *Confidential computing* for S4: Arm CCA needs RME. RME is specified, and its QEMU support (`x-rme`, TCG only) is "experimental" per QEMU's documentation and was not exercised, so (a) is met at most experimentally. No product with it was found, so it fails (b) on the evidence here. HVF refuses EL3, which only limits testing on the M4 Pro.

**Newer protection features**, in summary:

- MTE: meets both conditions. Two vendors' phones (Google Pixel 8 onwards, Apple A19) are sources for (b), and TCG realises `mte=on` for (a). HVF refuses it, so MTE can be tested on the M4 Pro only under TCG.
- PAuth: meets (a), measured on TCG and HVF (logs "aarch64 TCG CPU", "aarch64 TCG named CPUs" and "aarch64 HVF"). For (b), Apple's half is sourced, but Qualcomm's rests on a compiler model, so (b) is half unverified.
- BTI and GCS: (a) is documentation only, and no product source was found, so (b) is unmet.
- RME: (a) experimental, (b) unmet (above).

**What QEMU does not show for aarch64.**

- CPU ID registers: QMP exposes none, so PAN, VHE, LSE, BTI and GCS under QEMU rest on its documentation. A guest reading ID_AA64MMFR1_EL1 and ID_AA64ISAR registers would settle them.
- Execute-never and privileged execute-never: no ID field reports them, so only a guest that maps a page XN or PXN and takes the expected fault shows QEMU enforces them; they count as measured under §3.1, but enforcement by QEMU is unverified. The VA width of HVF's host CPU (ID_AA64MMFR2_EL1.VARange) was not read either.
- Apple's AIC and DART, and Arm MMU-500-style SMMUs: `-device help` lists `arm-smmuv3`, `virtio-iommu-pci`, `virtio-iommu-device` and `iommu-testdev`, and no AIC, DART or MMU-500 device (measured, log "aarch64 lists"). `virt`'s `gic-version` accepts 2, 3, 4, x-5, host and max (measured, same entry). Whether QEMU can stand in for Gunyah was not checked. Apple silicon itself is used only as HVF's host.
- Under HVF: GICv2, the ITS, GICv4, MTE and EL3 (all refused, measured, log "aarch64 HVF refusals"), so these are tested on the M4 Pro under TCG only. The CPU is the host's, so features cannot be removed to imitate a smaller part.
- Whether the GIC, the timer, SMMUv3 translation or EL2 guests behave as specified: devices and properties were present, but no code of ours ran.
- Real firmware (TF-A, PSCI implementations), what firmware leaves at EL2, timing, caches, contention and memory ordering of real parts.

**Proposed lists.**

- **Required:**
  - AArch64 at EL1 and EL0 (every product; measured on both accelerators).
  - A 48-bit virtual address space: the architectural maximum without DS or FEAT_LVA (`arm-arm` M.d §D8.1.8), so every part has it by the manual, not by product sources. Under TCG, the realised `max` CPU reports `lpa2` true (measured, log "aarch64 TCG CPU"), which by the same rule allows 52 bits with DS = 1. The 48-bit width follows from the manual for any AArch64 CPU QEMU reports, so it counts as measured (§3.1); HVF's host CPU VARange was not read. The first chunk that enables the MMU sets TCR_EL1 for 48 bits.
  - Execute-never (XN, UXN) and privileged execute-never (PXN). Every AArch64 part by architectural argument (no FEAT_ gate in `arm-arm` M.d §D8.3.1.2, §D8.4.1.2.3), not by product sources; they are part of the AArch64 mode QEMU reports, so they count as measured (§3.1). The first chunk that runs EL0 code (M4 at the latest) should map a page XN and one PXN and take the faults under TCG and HVF.
- **Required, provisional:**
  - GICv3 with its system-register CPU interface. Five SoC vendors' devicetrees, and measured on TCG (`gic-version=3`) and HVF (logs "aarch64 TCG CPU" and "aarch64 HVF"), but no code of ours has taken an interrupt through it. M4, which needs a timer interrupt for scheduling between domains, should be the first chunk to do so. This excludes Raspberry Pi 5 (GICv2) and Apple M1 and M2 running bare-metal (AIC; later Apple chips were not checked); supporting either would need a second interrupt-controller driver.
  - The Arm generic timer. Every product examined; measured as a dtb node and as `cntfrq` on both accelerators (logs "aarch64 TCG devicetrees", "aarch64 TCG CPU" and "aarch64 HVF"), but not programmed. M4 should be the first to program it. Its rate comes from CNTFRQ.
  - PAN. Rockchip and Broadcom boot logs. The QEMU check is documentation only, so the first chunk that runs EL0 code (M4 at the latest) should read ID_AA64MMFR1_EL1 under TCG and HVF. It excludes v8.0 cores.
- **Optional, meet both conditions but not needed by the core:**
  - VHE and LSE: Rockchip and Broadcom; QEMU documentation only.
  - The ITS: Rockchip, Qualcomm and NXP devicetrees; measured under TCG (logs "aarch64 TCG devicetrees", "aarch64 TCG CPU"), refused under HVF (log "aarch64 HVF refusals").
  - MTE: Google and Apple phones; measured under TCG (log "aarch64 TCG CPU"), refused under HVF (log "aarch64 HVF refusals").
- **Optional, other:**
  - SMMUv3: two vendors, but covering few devices; on Snapdragon X it is held by Gunyah. *Reasoning:* on aarch64 the design cannot assume every DMA-capable device sits behind one IOMMU model, which bears on *DMA and IOMMU*.
  - PAuth: second vendor from LLVM only.
  - BTI, LPA2, GCS: no product source, so (b) is unmet or unchecked.
- **Assessed, not required:**
  - EL2 with stage-2 translation and VHE, for the EL2 option;
  - GICv4: (a) under TCG with `virtualization=on`, no product source;
  - RME and Arm CCA: no product found.

### 3.4 riscv64

**Setup.** On the M4 Pro, QEMU 11.1.3 runs riscv64 under TCG only (`-accel help` lists only `tcg`; measured here, log "step 5 (riscv64 hardware) resumed"). The `virt` machine is the reference below. Its default CPU has the hypervisor extension on (QEMU v11.1.3 `docs/system/riscv/virt.rst`; `h` true, measured, log "riscv64 TCG hart properties"). Two kinds of CPU were checked (log "riscv64 TCG hart properties"):

- `max`, which turns on most extensions TCG implements;
- the profile CPUs `rva22s64` and `rva23s64`.

The checks themselves are of three kinds:

- *Hart properties.* Unlike on aarch64, QMP exposes one property per extension on the hart object `/machine/soc0/harts[0]` (331 properties, read with `qom-get`).
- *Devicetree.* The devicetree QEMU generates lists the realised extensions in `riscv,isa-extensions` and the paging mode in `mmu-type` (log "riscv64 TCG devicetrees").
- *What TCG accepts.* Under TCG, QEMU rejects an extension property it does not know, and one whose dependency is missing (`zicfiss` without `zimop`). It accepts a profile CPU with a mandatory extension turned off, though. With `-cpu rva23s64,h=off`, the `rva23s64` property still reads true, although RVA23S64 requires H (`riscv-isa-manual` 20261127, Vol. III §5.2, Vol. II §9.7). The sv39, sv48 and sv57 properties show only what was set on the command line; the devicetree's `mmu-type` shows the mode realised. So the extensions are checked one by one, not through the profile property, and paging through `mmu-type` (measured here, log "riscv64 TCG checks of flags" and the two "surprise" entries).

`riscv-isa-manual`, `riscv-aia` and `riscv-sbi` are in `reference/text/`. The RISC-V IOMMU specification is cited from its publisher's release, v1.0.1, "2024-09-11: Ratified" ([riscv-non-isa/riscv-iommu](https://github.com/riscv-non-isa/riscv-iommu/releases/tag/v1.0.1)). No PLIC specification was read; the PLIC is described through devicetrees and QEMU.

**Products used for the two-vendor test.** Here "independent" means different SoC vendors, as on aarch64. Core designs are shared across them:

- SiFive cores are in StarFive's JH7110 (U74), ESWIN's EIC7700 (P550), Microchip's PolarFire SoC (U54) and Tenstorrent's Blackhole (X280).
- T-Head cores are in Sophgo's SG2042 and SG2044 (C920), T-Head's TH1520 (C910), Canaan's K230 (C908) and Allwinner's D1s (C906).

Sources, from most to least trusted:

1. *Vendor and board-maker pages* (log "vendor and board pages", "SBI firmware on products"). They name few ISA extensions:
   - Milk-V Jupiter 2, SpacemiT K3: "The First RVA23-Compliant RISC-V SBC"; "Supports RV Hypervisor 1.0, AIA, and RV IOMMU extensions" ([milkv.io/jupiter2](https://milkv.io/jupiter2)). The page lists an "8-Core X100™ CPU" and an "8-Core A100™ AI CPU"; the A100 cores were not assessed (see "Cores that are not alike" below).
   - Milk-V Titan, UltraRISC UR-DP1000, a Mini-ITX board: "Fully Compliant with RVA22" and "Supports Hardware Virtualization, RISC-V RV64 ISA H(v1.0) Extension" ([milkv.io/titan](https://milkv.io/titan)).
   - StarFive's JH-7110 Boot User Guide for the VisionFive 2 (Version 1.4, 2024/12/11, [PDF](https://doc-en.rvspace.org/VisionFive2/PDF/JH7110_Boot_UG.pdf)), §1.6: OpenSBI is there to "Provide basic system calls for Linux" and "Switch the mode from M mode to S mode".
   - Milk-V Jupiter (SpacemiT K1): its flashing steps write `fw_dynamic.itb` to an `opensbi` partition ([milkv.io](https://milkv.io/docs/jupiter/getting-started/boot)).

   Both Milk-V boards are sold through ARACE and JD, per their pages.
2. *Mainline Linux devicetrees* at commit fe6ff8d5d675 ([`arch/riscv/boot/dts/`](https://github.com/torvalds/linux/tree/fe6ff8d5d675c01793b9f051d16055dd4aa75244/arch/riscv/boot/dts), fetched 2026-11-29 and 2026-12-04). They list each hart's `riscv,isa-extensions`, `mmu-type`, interrupt controllers and `timebase-frequency`, but only what Linux uses (log "Linux devicetrees at torvalds/linux" and "riscv devicetree recheck"). The SoC files used, with board files that name them:
   - `spacemit/k3.dtsi` (SpacemiT K3, 8 X100): boards "SpacemiT K3 Pico-ITX" and "DeepComputing FML13V05";
   - `spacemit/k1.dtsi` (SpacemiT K1, 8 X60): boards "Banana Pi BPI-F3" and "Milk-V Jupiter (K1)";
   - `eswin/eic7700.dtsi` (ESWIN EIC7700, 4 P550): board "SiFive HiFive Premier P550";
   - `starfive/jh7110.dtsi` (StarFive JH7110, U74): board files for the VisionFive 2;
   - `canaan/k230.dtsi` (Canaan K230, C908): board "Canaan CanMV-K230";
   - `sophgo/sg2044-cpus.dtsi` (Sophgo SG2044, 64 C920): board "Sophgo SG2044 SRD3-10". No source found here says whether that board is a server, so SG2044 is not counted as a second vendor below.

   The board files show that boards exist. That each is buyable is sourced only for the Milk-V boards.
3. *A devicetree patch not yet merged*, for the UltraRISC DP1000: posted to the linux-riscv list on 2026-05-14 ([PATCH 5/9](https://lists.infradead.org/pipermail/linux-riscv/2026-May/091403.html); log "UltraRISC DP1000 devicetree patch"). It is marked "(patch)" where used.

No third-party boot logs or compiler models were needed.

**Features.** "dts" means the mainline devicetrees above.

The QEMU (TCG) column's "measured" entries come from the log entries "riscv64 lists", "riscv64 TCG max model", "riscv64 TCG hart properties", "riscv64 TCG devicetrees", "riscv64 devices", "riscv64 TCG checks of flags", the `sv48` surprise after "riscv64 TCG devicetrees", and "OpenSBI banner".

| Feature | Label | Products (two vendors) | QEMU (TCG) | For the design | Requiring it excludes |
|---|---|---|---|---|---|
| RV64 with M-, S- and U-mode | available | every SoC listed (dts `riscv,isa-base = "rv64i"` and an `mmu-type`) | measured: dtb `riscv,isa-base = "rv64i"`, `mmu` true | the target itself, the core in S-mode | nothing beyond the choice of riscv64 |
| M-mode SBI firmware below S-mode | available | StarFive (JH-7110 Boot User Guide §1.6, OpenSBI); SpacemiT K1 (Milk-V Jupiter flashing steps, `opensbi` partition) | measured: OpenSBI v1.8.1 hands over in S-mode (log "OpenSBI banner") | timers, IPIs and hart start go through SBI calls unless hardware extensions replace them (`riscv-sbi` 3.0, Chapters 6, 7, 9); the firmware stays resident (role B, §1) | nothing found; which SBI extensions each vendor build implements was not checked |
| Sv39 paging | available | every SoC listed (dts `mmu-type` sv39, sv48 or sv57) | measured: `mmu-type` sv39 on `rva23s64`, sv57 on the default CPU | three-level page tables for every domain. Sv48 and Sv57 implementations must also support Sv39 (`riscv-isa-manual` 20261127, Vol. II §4.5, §4.6) | nothing found |
| Sv48 | available | ESWIN EIC7700 (dts); UltraRISC DP1000 (patch); also SG2044 (dts) | measured: `mmu-type` sv48 with `-cpu rv64,sv48=on`; the default CPU realises sv57 | 48-bit virtual addresses | SpacemiT K1, K3, StarFive, Canaan, T-Head TH1520, Microchip (dts sv39) |
| R, W, X page bits; SUM and MXR | available | part of Sv39 in the privileged specification, so every product above: Sv39's PTE bits 9-0 "have the same meaning as for Sv32", whose R, W and X give read, write and execute permission (`riscv-isa-manual` 20261127, Vol. II §4.4.1, §4.3.1); SUM and MXR are `sstatus` bits (Vol. II §4.1.1.2), each "read-only 0 if S-mode is not supported or if satp.MODE is read-only 0; otherwise, it must be writable" (Vol. II §3.1.6.4), so a hart with Sv39 has them | part of the measured Sv39 `mmu-type` (log "riscv64 TCG devicetrees"); R, W, X, SUM and MXR were not queried as separate properties | no-execute per page; with SUM=0, S-mode accesses to user pages fault, and "S-mode can never execute instructions from user pages" (Vol. II §4.1.1.2): the counterparts of SMAP and SMEP | nothing |
| Svpbmt (page-based memory types) | available | SpacemiT K1, K3 (dts); Canaan K230 (dts) | measured: true on `max`, `rva22s64` and `rva23s64`; false on the default CPU | memory types per page for device mappings (Vol. II §7.2) | StarFive JH7110, ESWIN EIC7700, UltraRISC DP1000 (patch): not listed there |
| Svinval, Svnapot | available (one vendor outside servers) | SpacemiT K1, K3 (dts); SG2044 (dts, server status unknown) | measured: true on `max` and `rva23s64` | finer TLB invalidation; larger TLB entries for 64 KB runs (Vol. II §7.1, §7.4) | the parts not listing them |
| Sstc (S-mode timer compare) | available (one vendor outside servers) | SpacemiT K1, K3 (dts); SG2044 (dts, server status unknown); not listed for ESWIN EIC7700 (dts), StarFive JH7110 (dts) or UltraRISC DP1000 (patch) | measured: `sstc` true on the default CPU, `max`, `rva23s64`; false on `rva22s64` | S-mode programs `stimecmp` without an SBI call (Vol. II §8.8), if M-mode firmware has set `menvcfg.STCE` (Vol. II §3.1.18) | the parts not listing it, StarFive and ESWIN among them |
| Machine timer (CLINT or ACLINT mtimer) | available | SpacemiT K1 (`spacemit,k1-clint`, `sifive,clint0`), K3 (`spacemit,k3-aclint-mtimer`), ESWIN EIC7700 (`sifive,clint0`), StarFive JH7110 (`sifive,clint0`) (dts) | measured: `clint@2000000` in the default dtb, ACLINT nodes with `aclint=on`; not programmed | the time base every hart shares: `mtime` "must increment at constant frequency" with a platform-given period (Vol. II §3.2.1), given as `timebase-frequency` | nothing found |
| PLIC | available | SpacemiT K1, ESWIN EIC7700, StarFive JH7110: `sifive,plic-1.0.0` (dts); other variants: `thead,c900-plic` (Sophgo, T-Head, Canaan), `ultrarisc,dp1000-plic` (patch) | measured: `sifive,plic-1.0.0` at `0xc000000` in the default dtb; no interrupt taken | wired device interrupts routed to harts; *device sharing*, *calls and events* | SpacemiT K3, which has an APLIC and no PLIC (dts) |
| AIA (APLIC, IMSIC; Smaia, Ssaia) | available (one vendor) | SpacemiT K3: `riscv,aplic`, `riscv,imsics`, `ssaia`, `smaia` (dts); Milk-V Jupiter 2 page "AIA". None of the other SoCs lists it | measured: APLIC and IMSIC nodes with `aia=aplic-imsic`; `ssaia`, `smaia` true on `max` only | message-signalled interrupts per hart and per guest; with IMSICs an IPI is an MSI write instead of an SBI call (`riscv-aia` 1.0, Chapter 7) | every SoC above except K3 |
| IPIs without SBI (ACLINT SSWI or IMSIC) | available (one vendor outside servers) | SpacemiT K3 (`spacemit,k3-aclint-sswi` and IMSIC, dts; log "K3 compatibles recheck"); SG2044 (ACLINT, dts) | measured: `riscv,aclint-sswi` with `aclint=on` | S-mode sends IPIs itself; otherwise through SBI IPI (`riscv-sbi` 3.0, Chapter 7) | the parts with a CLINT only |
| IOMMU | available (one vendor, page only) | SpacemiT K3: Milk-V Jupiter 2 page "RV IOMMU"; no mainline riscv devicetree has an IOMMU node (`grep -i -E 'iommu|smmu'`, log) | measured: `riscv-iommu-pci` realised on `virt` (log "riscv64 devices"), `iommu-sys=on` adds `riscv,iommu`; translation not exercised | DMA confined to a domain's frames: *DMA and IOMMU*, *device sharing*, *revocation*. The IOMMU uses the CPU's page-table formats and has two stages (IOMMU spec v1.0.1 §2.4) | every SoC above, as far as the sources show |
| PMP | specified; not checked on products | no product source found: no devicetree lists PMP | measured: `pmp` true, 16 regions, on the default CPU and `max`; **false** on `rva22s64` and `rva23s64` | the means by which M-mode firmware hides its memory from S-mode (Vol. II §3.7; role B in §1); the core does not program it | not checked |
| Sscofpmf (counter overflow) | available | SpacemiT K1, K3; ESWIN EIC7700 (dts) | measured: true on `max` and `rva23s64` | sampling performance counters for *accounting* and §5's measurements | StarFive JH7110, UltraRISC DP1000 (patch): not listed |

**Timers and calibration.** The RISC-V timer needs no calibration against a second clock. `mtime` increments at a constant frequency, and the platform must provide a way to find its period (`riscv-isa-manual` 20261127, Vol. II §3.2.1), which the devicetree gives as `timebase-frequency`. The rate differs between platforms, so the core must read it:

| Platform | timebase-frequency |
|---|---|
| QEMU `virt` (measured) | 10 MHz |
| SpacemiT K1, K3 | 24 MHz |
| Canaan K230 | 27 MHz |
| Sophgo SG2044 | 50 MHz |
| T-Head TH1520 | 3 MHz |
| ESWIN EIC7700, Microchip PolarFire SoC | 1 MHz |

These are from the dts, apart from QEMU. How S-mode sets a timer interrupt depends on the part:

- With Sstc, through `stimecmp` (Vol. II §4.1.12, §8.8), and only once M-mode has set `menvcfg.STCE`; otherwise access raises an illegal-instruction exception (Vol. II §3.1.18).
- Without it, through the SBI call `sbi_set_timer` (`riscv-sbi` 3.0, §6.1), which M-mode multiplexes onto its own timer (Vol. II §8.8).

Of the parts that can be bought outside servers here, only SpacemiT's list Sstc (dts), so the design needs the SBI path, and Sstc is optional. No product source names the SBI extensions a vendor's firmware implements. A core can find out at boot with `sbi_probe_extension` (`riscv-sbi` 3.0, §4.4). Under QEMU, OpenSBI v1.8.1 runs with `sstc` on (log "OpenSBI banner"). Drift and accuracy are not shown by any source here. How the platform describes the timer is #4's question.

**Cores that are not alike.** Each SoC file lists one type of application core (8 X100 on K3, 8 X60 on K1, 4 P550 on EIC7700, 64 C920 on SG2044; `grep` of the core compatibles, log "riscv devicetree recheck" and earlier entries). StarFive's JH7110 also lists a SiFive S7 core next to its U74 cores (dts); its role was not checked. Milk-V's Jupiter 2 page lists an "8-Core A100™ AI CPU" besides the "8-Core X100™ CPU" ([milkv.io/jupiter2](https://milkv.io/jupiter2), read 2026-12-04, log "Jupiter 2 cores recheck"); the A100 cores were not assessed, and whether they are a second core type the devicetree omits is unverified. The devicetree format gives `riscv,isa-extensions` per hart, so harts that differ can be described. *Reasoning:* as on the other architectures, the *alike cores and features* entry should assume one common extension set. TCG gives every hart the same model unless told otherwise.

**Virtualization, for each option of #3.**

- *Core in S-mode, library OSes in U-mode:* requires none of the features below. The SBI firmware is still resident in M-mode below the core (§1).
- *Core in HS-mode, microkernels in VS-mode:* needs the H extension, with two-stage translation (`hgatp`, Vol. II §5.2.10, §5.5). M-mode's PMP applies "regardless of virtualization mode" (Vol. II §5.5).
  - Products: SpacemiT K3 (dts `h`, `sha`; Milk-V Jupiter 2 page "RV Hypervisor 1.0") and UltraRISC DP1000 (Milk-V Titan page "H(v1.0)"; patch `h`). These are two SoC vendors outside servers.
  - ESWIN's EIC7700 lists `h` (dts). Which hypervisor version its silicon implements was not checked, so it is not counted.
  - QEMU: `h` true on the default CPU, `max` and `rva23s64` (measured, log "riscv64 TCG hart properties"), and the `riscv-iommu-pci` device has `g-stage` on (measured, log "riscv64 devices"). Whether guests run correctly is unverified, to be tested by the first chunk that runs one.
  - Optional for this option:
    - AIA guest interrupt files: K3 only (dts); `aia-guests` 0 to 7 in QEMU, measured (log "riscv64 lists"). They let a guest receive device interrupts without exits (`riscv-aia` 1.0, Chapter 1, §1.2).
    - Sstc's `vstimecmp`: the same parts as Sstc.
- *Confidential computing* for S4: a search of the ISA manual release in `reference/text/` for "Smmtt" and "supervisor domain" found only a mention, in the Ssqosid chapter, that the ID of the originating supervisor domain may accompany a request (log "riscv64 confidential computing search"). QEMU rejects `smmtt=on` ("not found", measured, log "riscv64 TCG checks of flags"). Whether a supervisor-domain or memory-tracking extension has been published was not checked: speculative here.
- *QoS identifiers* for *leakage and interference*: Ssqosid is in the ISA manual (Ssqosid 1.0, listed as ratified) and in the IOMMU specification (v1.0.1 §9.1). QEMU rejects `ssqosid=on` (measured, log "riscv64 TCG checks of flags"), so it fails (a), and no product source was found.

**Newer protection features**, in summary:

- *Zicfiss and Zicfilp* (shadow stack and landing pads; Vol. II §6.9): meet (a), true on `max` (measured, log "riscv64 TCG hart properties"). No product source was found, so (b) is unmet.
- *Pointer masking* (Ssnpm; Vol. II §6.10): true on `max` and `rva23s64` (measured, log "riscv64 TCG max model" and "riscv64 TCG devicetrees"). Only SpacemiT K3 lists it (dts), so (b) has one vendor.
- *Smepmp* (Vol. II §6.3): true on `max` (measured, log "riscv64 TCG hart properties"); no product source was found. It concerns M-mode's own protection, so it is firmware's choice, not the core's.
- *Svukte*: QEMU has only the experimental `x-svukte` property (measured, logs "riscv64 TCG max model" and "riscv64 TCG checks of flags"); not assessed further.

**What QEMU does not show for riscv64.**

- *Vendor interrupt controllers.* `virt` emulates the SiFive-compatible PLIC, the CLINT or ACLINT, and the APLIC and IMSIC (measured, log "riscv64 TCG devicetrees"). Whether the `thead,c900-plic`, `ultrarisc,dp1000-plic` and Andes PLICs behave like it was not checked. `-machine help` lists `k230` and `microchip-icicle-kit` machines, which were not examined.
- *Vendor firmware.* Which SBI extensions it implements, whether it sets `menvcfg.STCE`, and how it uses PMP. The profile CPUs report `pmp` false (measured, log "riscv64 TCG hart properties"); what that changes for firmware was not tested.
- *Profiles.* A profile property is not evidence that the profile holds (above), so the extension list is checked instead.
- *Behaviour.* Whether the timer, the PLIC, the APLIC and IMSIC, IOMMU translation or H-mode guests behave as specified: devices and properties were present, but no code of ours ran.
- *Real hardware.* Timing, caches, contention and the memory ordering of real parts (RVWMO, or Ztso, which `max` reports).
- *Vendor extensions* such as T-Head's vector extension (`xtheadvector` in the TH1520, SG2042 and D1s dts). QEMU's `thead-c906` and `thead-c908` CPUs were not examined.

**Proposed lists.**

- **Required:**
  - RV64 with S- and U-mode, the core in S-mode on M-mode SBI firmware. Every product, with StarFive and SpacemiT sources for the firmware; measured (logs "riscv64 TCG devicetrees", "riscv64 TCG max model" and "OpenSBI banner").
  - Sv39 with the R, W and X bits, SUM and MXR. Every product; Sv39 measured as the realised `mmu-type` (log "riscv64 TCG devicetrees"). R, W, X, SUM and MXR are part of Sv39 and S-mode in the privileged specification (Vol. II §4.4.1, §4.3.1, §3.1.6.4) and were not queried as separate properties.
  - *(Annotation, 2026-12-08: [ADR 0008](../adr/0008-riscv64-atomics.md) has since added the A extension to this list, with its QEMU and two-vendor evidence; this note is unchanged otherwise.)*
- **Required, provisional:**
  - The machine timer and its `timebase-frequency`. SpacemiT, ESWIN and StarFive devicetrees; measured as a dtb node (log "riscv64 TCG devicetrees"), but not programmed. M4, which needs a timer interrupt for scheduling between domains, should be the first chunk to use it.
  - A PLIC. SpacemiT K1, ESWIN and StarFive devicetrees, and measured in QEMU's default dtb (log "riscv64 TCG devicetrees"), but no code of ours has taken an interrupt through it; M4 should. It excludes the SpacemiT K3, which has only an APLIC; supporting it needs a second interrupt-controller driver, as does any vendor PLIC variant that behaves differently (not checked).
- **Not settled:** how S-mode reaches the timer and sends IPIs. The SBI TIME and IPI calls work on every part with SBI firmware that implements them (`riscv-sbi` 3.0, Chapters 6, 7), but no product source names the extensions a vendor build implements, so this half is unverified. Probing with `sbi_probe_extension` on a real board would settle it. Under QEMU, OpenSBI ran (measured, log "OpenSBI banner"), but the calls were not made.
- **Optional, meet both conditions but not needed by the core:** Sv48 (ESWIN; UltraRISC from the patch); Svpbmt (SpacemiT, Canaan); Sscofpmf (SpacemiT, ESWIN).
- **Optional, other:**
  - Sstc, Svinval, Svnapot and ACLINT SSWI: the second vendor outside servers is unverified.
  - AIA: SpacemiT K3 only.
  - IOMMU: SpacemiT K3, from a board page only, with no devicetree node. *Reasoning:* the design cannot assume a riscv64 board has an IOMMU, which bears on *DMA and IOMMU*.
  - Zicfiss, Zicfilp and Smepmp: no product source.
  - Ssnpm: one vendor.
  - Ssqosid: fails (a).
- **Assessed, not required:**
  - H with two-stage translation, for the HS-mode option. SpacemiT K3 and UltraRISC DP1000; measured in QEMU (log "riscv64 TCG hart properties").
  - AIA guest files.
  - Confidential computing: no mechanism found.

### 3.5 Minimum CPU, testing and first boards

This section gathers §3.2 to §3.4. It adds no feature to their lists and drops none; each entry is sourced there unless a new source is given here.

**The proposed minimum.** "Provisional" is as defined in §3.1. The chunk in brackets is the one §3.2 to §3.4 name as the first that should exercise the feature.

| Architecture | Required | Required, provisional | Optional, worth naming |
|---|---|---|---|
| x86_64 (§3.2) | long mode with 4-level paging; NX; SMEP and SMAP | the local APIC with its one-shot or periodic timer (the first chunk that takes a timer interrupt, M4's scheduling at the latest); the I/O APIC and MSI delivery (the first chunk that takes a device interrupt; not yet scheduled); the IOMMU, VT-d or AMD-Vi (the first chunk that maps a device's DMA, from #6's interface; not yet scheduled) | meet both conditions: 1 GB pages, UMIP, PKU, RDRAND and RDSEED. Fail (a) here: invariant TSC, INVPCID, CET shadow stack; also missing from AMD's half of (b): TSC-deadline, PCID, CET IBT. Other: x2APIC (AMD Zen 5 dumps lack it), interrupt remapping (AMD unverified), PKS and LASS (Intel), LA57 (no client part examined) |
| aarch64 (§3.3) | AArch64 at EL1 and EL0; a 48-bit virtual address space; execute-never and privileged execute-never | GICv3 with its system-register CPU interface (M4); the Arm generic timer (M4); PAN (the first chunk that runs EL0 code, M4 at the latest) | meet both conditions: VHE, LSE, the ITS, MTE. Other: SMMUv3 (two vendors, few devices covered), PAuth (second vendor from LLVM only), BTI, LPA2, GCS (no product source) |
| riscv64 (§3.4) | RV64 with S- and U-mode, the core in S-mode on M-mode SBI firmware; Sv39 with the R, W and X bits, SUM and MXR | the machine timer and its `timebase-frequency` (M4); a PLIC (M4) | meet both conditions: Sv48, Svpbmt, Sscofpmf. Other: Sstc, Svinval, Svnapot, ACLINT SSWI (second vendor outside servers unverified), AIA (one vendor), IOMMU (one vendor, board page only), Zicfiss, Zicfilp, Smepmp (no product source), Ssnpm (one vendor), Ssqosid (fails (a)) |

*(Annotation, 2026-12-08: [ADR 0008](../adr/0008-riscv64-atomics.md) has since added the A extension to the riscv64 Required column.)*

Not settled on riscv64 (§3.4): how S-mode reaches the timer and sends IPIs, because no product source names the SBI extensions a vendor's firmware implements. Virtualization features (VMX with EPT, SVM with nested paging, EL2 with stage 2, the H extension) are assessed for each option of #3 and required on no architecture (§3.2 to §3.4, "Assessed, not required").

**What the shared design may depend on.** Decided for this project (§1): the shared design depends on no feature unless each architecture has it or a stated alternative. The table applies that to the capabilities the expensive-to-reverse entries need. "Req." is required and "prov." provisional, as in the table above.

| Capability | x86_64 | aarch64 | riscv64 | May the shared design depend on it? |
|---|---|---|---|---|
| No-execute pages | NX, req. (§3.2) | XN and UXN, req. (§3.3): in every AArch64 part by architectural argument (`arm-arm` DDI 0487 M.d §D8.3.1.2, §D8.4.1.2.3, no FEAT_ gate), part of the AArch64 mode QEMU reports | the X bit, req. (§3.4) | yes. On aarch64 it rests on the manual, not on product sources, until a guest of ours takes an execute-never fault under QEMU (§3.3) |
| The core cannot read user pages by accident | SMAP, req. (§3.2) | PAN, req., prov. (§3.3). Privileged data access to an EL0-accessible address faults when PSTATE.PAN is 1; "mandatory from Armv8.1" (`arm-arm` M.d, §A2.2, FEAT_PAN) | SUM = 0, req. (§3.4) | yes; on aarch64 once a guest of ours has read ID_AA64MMFR1_EL1 under QEMU (§3.3) |
| The core cannot run user pages | SMEP, req. (§3.2) | PXN on EL0 mappings, req. (§3.3); same basis as no-execute. *Reasoning:* the core must set PXN itself, since the architecture removes privileged execution only from EL0-writable pages (`arm-arm` M.d §D8.4.1.2.3) | "S-mode can never execute instructions from user pages", req. (§3.4) | as the no-execute row |
| A per-core timer interrupt | local APIC timer, req., prov. (§3.2) | Arm generic timer, req., prov. (§3.3) | machine timer, req., prov., armed through Sstc's `stimecmp` (optional, SpacemiT only among non-server parts) or the SBI call `sbi_set_timer` (§3.4) | yes, as "arm a one-shot timer on this core". On riscv64 arming it may be a firmware call, and whether vendor firmware implements SBI TIME is open (§3.4; `sbi_probe_extension` at boot would tell) |
| A time base and its rate | the APIC timer's rate is not fixed and must be calibrated: against the HPET or PIT under QEMU, CPUID 15H, the HPET or the 8254 on Intel; on AMD client platforms no reference was found (§3.2). Invariant TSC fails (a) | CNTFRQ, set by firmware: 24 MHz on Rockchip boards and HVF, 54 MHz on Raspberry Pi 5, 1 GHz under TCG (§3.3) | `mtime` at a constant rate given as `timebase-frequency`: 1 MHz to 50 MHz on products, 10 MHz on QEMU (§3.4) | yes, as "a counter whose rate the core learns at boot", not a fixed rate. Which reference an AMD client machine offers for calibration is open (§3.2) |
| Inter-processor interrupts | the local APIC's interrupt command register (`intel-sdm` 325462-093 Vol. 3A §13.6; `amd-apm` 4.11 Vol. 2 §16.5, from its table of contents); part of the local APIC row of §3.2, not checked separately | GICv3 SGIs, "typically used for inter-processor communication", sent by writing ICC_SGI1R_EL1 (`arm-gic` IHI 0069H.b §4.4, from the local PDF; log "GIC spec read"); part of the GICv3 row | the SBI IPI extension (`riscv-sbi` 3.0, Chapter 7), or ACLINT SSWI or IMSIC where present (optional) (§3.4) | yes, as "interrupt core N". The riscv64 path is open, as for the timer |
| A controller that routes device interrupts | the I/O APIC and MSI delivery, req., prov. (§3.2); AMD's half rests on one laptop's boot log | GICv3, req., prov.; the ITS optional (§3.3) | a PLIC, req., prov.; AIA optional (§3.4) | yes, as "route this device interrupt to that core", with one driver per controller. *Reasoning:* the controllers differ too much to share more than that |
| Message-signalled interrupts a device cannot forge | interrupt remapping: Intel available, AMD unverified (§3.2) | the ITS: optional; refused under HVF (§3.3) | IMSIC: one vendor (§3.4) | no: optional on every architecture, and no alternative is stated yet. Left to the *device sharing* entry (section 4) |
| An IOMMU | req., prov. (§3.2) | SMMUv3, optional: few devices covered, and most DMA-capable devices on the parts examined sit behind other IOMMU designs (§3.3) | optional: one vendor, from a board page (§3.4) | no. Neither aarch64 nor riscv64 lets the design assume one, and §3.2 to §3.4 state no alternative. Open, for the *DMA and IOMMU* entry (section 4) to state one. *Reasoning*, candidates only: grant direct DMA only to devices an IOMMU covers, or count a guest that drives an unprotected DMA device as trusted |
| Virtual address width | 48 bits: 4-level paging, req. (§3.2), translates "a 48-bit linear address" (`intel-sdm` 325462-093 Vol. 3A §5.2) | 48 bits, req. (§3.3; `arm-arm` M.d §D8.1.8); 52 only with DS or FEAT_LVA | 39 bits: Sv39, req., "a 39-bit virtual address space" (`riscv-isa-manual` 20261127, Vol. II §4.4); Sv48 is not listed for SpacemiT, StarFive or Canaan parts (§3.4) | yes, at 39 bits: the common floor is riscv64's Sv39. *Reasoning:* a design that assumes more than 39 bits of address space per domain excludes those riscv64 parts |

**What can be tested, and where.**

On the M4 Pro:

- *x86_64, TCG only* (§3.2). Every required x86_64 feature was measured under `-cpu max`, which reports "AuthenticAMD". No current Intel CPU can be emulated: the Intel models usable unchanged lack SMEP and SMAP, and `vmx`, TSC-deadline and PCID are not supported (§3.2).
- *aarch64, TCG and HVF* (§3.3). HVF runs the M4 Pro's own core and refuses GICv2, the ITS, GICv4, MTE and EL3, which TCG on the same machine provides. QMP exposes no ID register, so PAN, VHE and LSE under QEMU rest on its documentation until a guest reads them; execute-never and privileged execute-never have no ID field, so only a guest that takes their faults shows them.
- *riscv64, TCG only* (§3.4). Extensions are checked one by one; a profile CPU's profile property is not evidence that the profile holds.
- On all three, the provisional features are either devices and timers QEMU provides (measured) that no code of ours has programmed, or, on aarch64, PAN, whose QEMU check is documentation only (§3.1 to §3.4). `cargo xtask doctor` boots each architecture's firmware, not our code (dev-environment [§2](dev-environment.md#firmware-and-smoke-boots)).

In CI: nothing. `.github/workflows/` holds `ci.yml`, `codeql.yml` and `scorecard.yml`, and none of them mentions QEMU. `ci.yml`'s jobs run formatting, clippy, tests, docs, the workflow, settings and docs checks, typos and `cargo deny`, plus `cargo xtask spike check`, which "boots nothing" ([xtask README](../../xtask/README.md)) (measured here, log "CI workflows check"). GitHub's Linux runners offer KVM, with the CPU vendor unverified, and its macOS arm64 runners offer no nested virtualization (dev-environment [§2](dev-environment.md#the-x86-vt-x-gap)). A later workflow could use the Linux runners; no existing one does.

Neither shows, so these stay unverified until code runs on hardware (§3.2 to §3.4, "What QEMU does not show"):

- caches, timing, contention and memory ordering of real parts, so nothing about *leakage and interference*;
- real firmware below the core (SMM, TF-A and PSCI, vendor SBI builds; §1's roles B to D), including whether it enables the IOMMU or sets `menvcfg.STCE`;
- interrupt controllers and IOMMUs QEMU does not emulate: Apple's AIC and DART, MMU-500-style SMMUs, vendor PLIC variants;
- a current Intel CPU, hybrid cores, and the timers a real AMD platform offers.

**Candidate first boards**, as of 2026-12-04. Decided for this project (§1): no board is chosen. "Not sourced" means §3.2 to §3.4 have no source for that feature on that product, not that the product lacks it.

| Arch. | Candidate | Proposed required features, per §3.2 to §3.4 | Would exclude or need | Buyable |
|---|---|---|---|---|
| x86_64 | a laptop with an Intel Core Ultra H or U processor (155H; 200H or 200U) | all: long mode, SMEP and VT-d on the 155H's ARK page; NX, SMAP, the APIC and VT-d in datasheet 842704 for the 200H and 200U; the Core Ultra 5 125H dump for NX, SMAP and the APIC (§3.2) | VT-d "may not be available on all SKUs" (datasheet §6.2); whether firmware can switch it off is unverified (§3.2) | the 155H is "Launched", Q4'23, on [ARK](https://www.intel.com/content/www/us/en/products/sku/236847/intel-core-ultra-7-processor-155h-24m-cache-up-to-4-80-ghz/specifications.html) (read 2026-12-04); no particular machine was checked |
| x86_64 | an AMD Zen 5 desktop or laptop (Ryzen 9 9950X, 9950X3D2; Ryzen AI 9 HX 370) | long mode, NX, SMEP, SMAP and the APIC (product pages and dumps); AMD-Vi on the 9950X3D2 page only (§3.2) | a calibration reference for the APIC timer: none found for AMD client platforms; interrupt remapping unverified; x2APIC absent in the Zen 5 dumps, so xAPIC (§3.2) | unverified: AMD's product pages timed out on 2026-12-04 (log "buyability not settled"); the 9950X3D2 page dates it April 2026 (§3.2) |
| aarch64 | Radxa ROCK 5B (Rockchip RK3588) | all: AArch64, GICv3 (dts, boot log), the generic timer at 24 MHz, PAN (boot log); EL2 at boot (§3.3) | SMMUv3 covers PCIe only; other devices sit behind Rockchip's own IOMMU (§3.3) | "Buy Now", "exclusively available through our network of Approved Partners" ([Radxa](https://radxa.com/products/rock5/5b/), read 2026-12-04; the page text does not name the SoC) |
| aarch64 | NXP i.MX 95 EVK (IMX95LPD5EVK-19) | AArch64, GICv3 and the ITS, the generic timer (dts); PAN not sourced (§3.3) | SMMUv3 present but disabled in the SoC file and not enabled by the EVK board file (§3.3) | "Active", $1170.00, "Pending Stock" ([NXP](https://www.nxp.com/design/design-center/development-boards-and-designs/IMX95LPD5EVK-19), read 2026-12-04) |
| aarch64 | a Snapdragon X laptop (X1E80100) | AArch64, GICv3 and the ITS, the generic timer (dts); PAN not sourced (§3.3) | Gunyah holds EL2 and the PCIe SMMUv3; Linux needs an overlay to boot at EL2, and Gunyah's ITS emulation "is broken" for some PCIe controllers (§3.3) | unverified for the X1E80100: Microsoft's Surface Laptop page offers Snapdragon X2 Plus and X2 Elite (read 2026-12-04, log "Surface Laptop"), which §3.3 did not examine |
| aarch64 | Raspberry Pi 5 (Broadcom BCM2712) | AArch64, the generic timer at 54 MHz, PAN (boot log); EL2 at boot (§3.3) | **excluded** by GICv3: it has a GIC-400, listed by Linux under GIC v1 and v2 (§3.3). A GICv2 driver would admit it | "Raspberry Pi 5 16GB is available now for $305", and it "will remain in production until at least January 2036" ([Raspberry Pi](https://www.raspberrypi.com/products/raspberry-pi-5/), read 2026-12-04) |
| aarch64 | Apple silicon Macs | AArch64, the generic timer (§3.3) | **excluded** by GICv3: the M1 and M2 devicetrees use Apple's AIC; later chips were not checked (§3.3). Used here only as HVF's host | not checked |
| riscv64 | Milk-V Jupiter (SpacemiT K1); also Banana Pi BPI-F3 (K1, dts) | all: RV64 with OpenSBI (flashing steps), Sv39, the CLINT, `sifive,plic-1.0.0` (dts); also Sstc, Svpbmt, Sscofpmf (§3.4) | the K1 devicetree lists no AIA and no IOMMU node (§3.4) | Jupiter: official agents Taobao, JD and ARACE ([Milk-V](https://milkv.io/jupiter), read 2026-12-04); BPI-F3 not checked |
| riscv64 | StarFive VisionFive 2 (JH7110) | all: RV64 with OpenSBI (boot guide §1.6), Sv39, the CLINT, `sifive,plic-1.0.0` (dts) (§3.4) | Sstc not listed, so the timer goes through SBI (§3.4) | unverified: StarFive's board pages returned 404 and resellers' pages could not be read on 2026-12-04 (log "buyability not settled") |
| riscv64 | SiFive HiFive Premier P550 (ESWIN EIC7700) | RV64, Sv39 (Sv48 listed), the CLINT, `sifive,plic-1.0.0` (dts); M-mode SBI firmware not sourced for ESWIN (§3.4) | Sstc not listed; `h` listed, but its version was not checked (§3.4) | "Buy" through Arrow, listed under "Available Now"; the page names the SoC "EIC7700X" ([SiFive](https://www.sifive.com/boards/hifive-premier-p550), read 2026-12-04) |
| riscv64 | Milk-V Titan (UltraRISC UR-DP1000) | RV64 and Sv48 (patch), H (board page); its `ultrarisc,dp1000-plic` (patch) may not behave like the PLIC QEMU emulates (not checked); machine timer not sourced (§3.4) | a mainline devicetree (only a patch so far) and, if its PLIC differs, a second driver (§3.4) | sold through ARACE and JD, per its page (§3.4) |
| riscv64 | Milk-V Jupiter 2 (SpacemiT K3) | RV64, Sv39, the ACLINT mtimer (dts); also Sstc, H, AIA, ACLINT SSWI, and an IOMMU per the board page (§3.4) | **excluded** by the PLIC: the K3 has an APLIC and no PLIC (§3.4). An APLIC driver would admit it | sold through ARACE and JD, per its page (§3.4) |

*Tensions*, plainly:

- **The required interrupt controllers exclude parts that are easy to buy or the most capable found.** On aarch64, GICv3 excludes the Raspberry Pi 5, which has a public price and a stated production commitment to 2036, and Apple silicon as far as the M1 and M2 devicetrees show. On riscv64, the PLIC excludes the SpacemiT K3, which is the only part in §3.4's sources with RVA23, AIA, IPIs without SBI and an IOMMU. Admitting any of them costs a second interrupt-controller driver, not a change to the minimum's other rows (§3.3, §3.4).
- **No aarch64 or riscv64 candidate gives IOMMU coverage the design can rely on.** RK3588's SMMUv3 covers PCIe only, i.MX 95's is disabled, Snapdragon X's is held by Gunyah, and on riscv64 only the excluded K3 claims one (§3.3, §3.4). *Reasoning:* experiments that need DMA confined by an IOMMU (S3 and S4 on real hardware) would start on x86_64.
- **Firmware decides more than the CPU.** On Snapdragon X a hypervisor holds EL2 (§3.3); on riscv64 the timer and IPI path depend on what the SBI build implements (§3.4); on x86_64 whether VT-d is on is a firmware matter, unverified (§3.2).
- **Buyability is the weakest column.** Four rows have no buyable source here, and the others rely on vendor pages read on one day.

## 4. Decisions expensive to reverse

Each entry gives the options, what would have to be undone if the choice came late, who decides, and each option's effect on the scenarios of §1.1. Options are not decisions: "Who decides" names the chunk or milestone that holds the choice, and this note decides nothing for #3 or #6. Hardware claims are sourced in §3.2 to §3.5 and prior work in §2, cited by system and section. In the scenario tables each cell says *helps*, *hinders*, *rules out* or *neutral*, then why; the reasons are *reasoning* unless they cite a source.

One source is new to this section: Ge, Yarom, Chothia and Heiser, ["Time Protection: The Missing OS Abstraction"](https://trustworthy.systems/publications/full_text/Ge_YCH_19.pdf), EuroSys 2019, cited as "Ge et al." by section (log "time protection paper").

### Multicore structure

**Options.**

- **A. One kernel, shared state, one big lock.** seL4's multicore version "presently uses a big lock for performance and verifiability" (Ge et al. §4.3); its proof is uniprocessor (seL4 2009, §3.3).
- **B. One kernel, shared state, per-core data and fine-grained locks.** No system in §2 documents such a kernel's locking, so this option has no prior-work citation here.
- **C. A kernel per core sharing no state, with replicated state kept consistent by messages** (Barrelfish §3, §4.3, §4.4), polled (§4.6), with shootdown by message (§5.1) and capability lists kept consistent at a cost its authors regret (§4.7).
- **D. Cores given to guests whole, each guest running to completion on its own cores** (IX §3; Arrakis's data plane, §3). It can be combined with A to C; it decides how often the kernel's cross-core paths run.

**What is costly to add later.** *Reasoning:* the choice fixes whether each kernel structure (frame ownership, capability tables, run queues) is global or per core. Going from A or B to C later means re-placing every structure and turning shared updates into messages, which is the redesign Barrelfish argues for (§3). Whatever the structure, unmapping must remove stale translations on other cores, and the three architectures do it differently: on x86_64 shootdown "can be done using memory-based semaphores and/or interprocessor interrupts (IPI)" (`intel-sdm` 325462-093 Vol. 3A §5.10.5); on aarch64 a TLB maintenance instruction acts "on each PE within the Shareability domain specified by the instruction" (`arm-arm` DDI 0487 M.d §D8.17); on riscv64 `SFENCE.VMA` "orders only the local hart's implicit references", so other harts must be told by IPI (`riscv-isa-manual` 20261127 Vol. II §4.2.1) or through the SBI RFENCE extension (`riscv-sbi` 3.0 Chapter 8). Revocation (below) runs on this path. QEMU does not show real memory ordering or contention (§3.5), so no structure's behaviour under contention can be checked with the existing setup.

**Who decides.** #6, which decides whether cores or time slices are what the interface multiplexes; [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5), for how concurrent code is tested; M3 builds it. Decided for this project (§1): M4 demonstrates on one core, so multicore is designed for, not demonstrated. *Reasoning:* the evidence is thin on every side (§2, findings); an interface that names cores and keeps per-core state per core leaves A, B and C open longer than one that assumes global state.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. big lock | neutral: containment does not depend on kernel concurrency | helps: kernel entries are serialised, so fewer orders to record | hinders: kernel calls from several cores queue on one lock; tolerable only if the data path avoids the kernel (IX §3) | hinders: one tenant's kernel calls delay others' on other cores |
| B. fine-grained locks | neutral: as A | hinders: more interleavings inside the kernel to make repeatable | helps: kernel paths on different cores run in parallel | hinders: contention on shared kernel structures is crosstalk between tenants (Nemesis §4) |
| C. kernel per core | neutral: as A | hinders: cross-core messages add orderings to record, though explicit messages give one place to log them (Barrelfish §3) | helps: no shared kernel state on the data path | helps: no kernel state shared between tenants' cores; capability consistency costs remain (§4.7) |
| D. whole cores per guest | helps: a crashing guest's cores are its own | helps: less interference from other guests to perturb a run | helps: the structure IX measured (§3) | helps against interference between cores, but not against shared caches (*Leakage and interference*) |

### DMA and the IOMMU

§3.5 left this open: an IOMMU is required, provisional, on x86_64 only; on aarch64 and riscv64 the design cannot assume one, and no alternative was stated.

**Options.**

- **A. Guest-programmed DMA only for devices an IOMMU covers.** As in Arrakis (§3) and seL4's IOSpace, where a page is mapped in a VSpace or an IOSpace but not both (manual §8.2.3; SMMU on Arm, §8.3.1). Needs one driver per IOMMU design: VT-d and AMD-Vi (§3.2), SMMUv3 and, on the parts examined, DART, MMU-500 and vendor IOMMUs (§3.3), the RISC-V IOMMU (§3.4). Devices it does not cover get B or C.
- **B. A guest that drives an unprotected DMA device is trusted with all memory.** IX states this for its dataplane, which has "no IOMMU" (§4.5).
- **C. A trusted driver owns the device's descriptors and checks each buffer address a guest supplies**, in a control domain or the hypervisor (Xen §2.3, §3.2) or in the kernel (Xok §3.2). The 1995 exokernel exports "hardware DMA capabilities" and flushes "queued DMA requests" on revocation without saying how (pp. 3-5).
- **D. Bus-master access control without translation: the RISC-V IOPMP.** Its specification is a draft, release v0.86 of 2026-11-26, not ratified ([riscv-non-isa/riscv-iopmp releases](https://github.com/riscv-non-isa/riscv-iopmp/releases), read 2026-12-04; log "IOPMP"), and QEMU 11.1.3's riscv64 `virt` machine has no IOPMP device (measured here, log "IOPMP in QEMU"). Speculative. No aarch64 counterpart was looked for, so whether one exists is unverified.

**Interrupts a device cannot forge.** *Reasoning:* a device that can write memory can write an interrupt controller's doorbell unless something identifies it. On riscv64 "MSIs from devices are simply memory writes", and the AIA leaves their confinement to an IOMMU (`riscv-aia` 1.0, revised 20250312, Chapter 8); IMSIC itself is one vendor (§3.4). On aarch64 the ITS receives a DeviceID "in a manner that cannot be spoofed by any agent capable of performing writes" (`arm-gic` IHI 0069H.b §12.19.12; log "GIC ITS read"), but the ITS is optional and refused under HVF (§3.3). On x86_64 interrupt remapping is available from Intel and unverified for AMD (§3.2). So the same hardware that makes A possible also confines interrupts; a device without it falls under B or C for its interrupts too. §3.5 leaves the shared-device use of this to the *device sharing* entry.

**Coherence.** DMA may bypass caches: devicetree marks devices "capable of coherent DMA operations" with `dma-coherent` where the default is non-coherent (`devicetree` 0.4 §2.3.10), and RISC-V defines cache-block management for non-coherent agents (`riscv-isa-manual` 20261127 Vol. I §4.20.3, §4.20.5). *Reasoning:* whichever option, whoever maps a device's buffers needs the device's coherence and the mapping's cache attributes.

**What is costly to add later.** *Reasoning:* whether a guest may write DMA addresses decides whether frame ownership must cover IOMMU mappings as well as page tables (seL4 keeps the two exclusive, §8.2.3), whether revocation must reach IOMMU tables and DMA in flight, and which drivers are in the trusted base. Moving from C to A changes the interface through which guests program devices; moving from B to A or C withdraws any isolation claim made for a guest that had the device. Device-held capabilities and DMA in flight are an open problem in prior work (CHERI TR-987 §3.11.4; exokernel 1995, p. 5).

**Who decides.** #6, which decides how devices and DMA are multiplexed; #4, since firmware decides whether the IOMMU is on (§3.2, §3.5); the *device sharing* entry, for devices shared between guests; hardware runs in M3 or later, since QEMU only shows the devices are present (§3.2 to §3.4). *Reasoning, where the evidence leans:* only x86_64 lets A be the rule. On the aarch64 and riscv64 parts examined, A covers few devices (§3.5, tensions), so the hardware supports A where an IOMMU covers the device and C, or B stated plainly, elsewhere. D cannot be used before it is ratified and built.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. IOMMU-confined guest DMA | helps: a crashing guest's device writes only its own frames | hinders: device writes reach guest memory without passing the core, so recording needs the device's completions (*interposition*) | helps: the guest drives the NIC directly (Arrakis §3) | helps for covered devices; rules out giving an uncovered device to a hostile guest |
| B. unprotected device, guest trusted | rules out containment for that guest: a bad descriptor can write any memory | hinders: as A, and any memory can change | helps: no translation or checks (IX §3, §4.5) | rules out: a hostile guest with the device controls the machine |
| C. trusted driver checks buffers | helps: buffers are checked before the device sees them | helps: every request and completion passes one place that can record it | hinders: each I/O crosses into the driver (a dedicated-core emulation cost 3 µs in Arrakis §2) | helps: works without an IOMMU; the driver is shared trusted code and a crosstalk source (Nemesis §5) |
| D. IOPMP | helps, if built: as A without translation | hinders: as A | helps, if built: no translation cost | neutral today: no ratified specification, product or QEMU device |

### Revocation

**Options.**

- **A. Visible revocation, then an abort protocol** that breaks bindings and records them in a repossession vector, with five to ten pages never repossessed (exokernel 1995, pp. 5-6).
- **B. Ask with a deadline, then kill** (Nemesis §6.2; for CPU, the exokernel's excess-time rule, p. 7), with guaranteed frames immune and admission control.
- **C. Revoke over a capability derivation tree**, without asking the holder (seL4 manual §2.4.1), with two partial cases (§3.2); across cores the capability lists must stay consistent (Barrelfish §4.7).
- **D. No forced revocation**: static allocation and cooperative return, as Xen's balloon (§3.3.4).
- **E. Sweeping revocation of tagged capabilities** (CHERI TR-941 §5.1.2); speculative, not buyable (§2).

**What is costly to add later.** *Reasoning:* forced revocation needs the core to find every place a resource is reachable: page-table entries, TLB entries on every core (*Multicore structure*), IOMMU mappings and DMA in flight (*DMA and the IOMMU*), and derived capabilities. If structures do not record this from the start (reverse maps, derivation links), adding it later changes all of them. A guaranteed floor (A's pages, B's guaranteed frames) needs admission control from the first allocator.

**Who decides.** #6, which decides how capabilities are represented and revoked; M3 builds revocation (roadmap). Decided for this project (§1): forced revocation is designed for, not demonstrated by M4.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. visible, then abort | helps: a misbehaving guest loses the resource without being killed | hinders: the revocation upcall is an asynchronous input to record | neutral: the guest's data path must handle upcalls, rarely | helps: needs no cooperation to take back; the guest is told |
| B. deadline, then kill | helps: a misbehaving guest is removed | hinders: as A, and the deadline depends on timing | hinders: a busy guest that misses a deadline is killed | helps: needs no cooperation; a guest can be killed for being slow under load |
| C. derivation-tree revoke | helps: no guest action needed | hinders: the guest finds out at its next fault, which is input to record | helps: no upcall on the data path | helps: needs no cooperation; cost grows with the tree and the cores |
| D. no forced revocation | hinders: a crashing guest keeps its memory until destroyed | helps: no asynchronous revocation to record | helps: allocation is static | rules out taking resources back from a hostile guest short of destroying it |
| E. tagged-capability sweep | neutral: no hardware to run on | neutral: as S1 | neutral: as S1 | neutral: as S1; devices remain open (TR-987 §3.11.4) |

### Calls, events and interrupt delivery

**Options for calls into the core and between guests.**

- **A. Synchronous calls, with protected control transfer that donates the time slice** (exokernel 1995, p. 8).
- **B. Asynchronous events and shared-memory rings, with a call only to notify** (Xen §2.1, §3.1, §3.2; seL4 notifications, manual §8.1). Xen kept synchronous hypercalls beside events, for example for page-table updates (§3.1).
- **C. Polling, with an interrupt as backstop** (Barrelfish §4.6; IX §3, §4.5).

**Options for delivering device and timer interrupts to guests.**

- **a. The core takes every interrupt and turns it into an event or upcall** (seL4 manual §8.1; Xok §9.3, where upcalls gave the speed).
- **b. Virtualization hardware delivers directly while the guest runs, the core otherwise** (Arrakis §3.6). Needs APICv or AVIC (§3.2), GICv4 (specified only, §3.3) or AIA guest interrupt files (one vendor, §3.4): optional everywhere, and only under an option of #3 that runs guests with virtualization hardware.
- **c. Handlers downloaded into the core** (exokernel 1995, pp. 4-5); Xok's authors found them "of questionable utility" (§9.3).

**The riscv64 timer and IPI path**, carried from §3.5. A timer is armed with `stimecmp` (Sstc) or `sbi_set_timer`; an IPI goes through SBI IPI, ACLINT SSWI or IMSIC; which of these a vendor's firmware implements is open, and `sbi_probe_extension` at boot tells (§3.4). *Reasoning:* if the interface names "arm a timer" and "interrupt core N" (§3.5's shared-design table) rather than a mechanism, the path can differ per platform. Through SBI, each arm and IPI enters firmware (role C, §1): a cost on S3's path and time S2 cannot see.

**What is costly to add later.** *Reasoning:* the call ABI and the layout of the event page or ring are what every guest and the shim are built against; changing them breaks all of them. Whether interrupts reach guests through the core decides whether the core sees, and can record, every interrupt (S2).

**Who decides.** #6 (the call ABI, the event page or ring); #3 (whether b exists under the chosen privilege model); #4 (the SBI firmware); M4 takes the first timer interrupt. *Reasoning, where the evidence leans:* c is the one option its own authors reported against (Xok §9.3).

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. synchronous calls | neutral: containment does not depend on the call style | helps: each call is an ordered entry the core sees | hinders: one entry per operation | neutral: a donated time slice must still be charged (*accounting*) |
| B. events and rings | neutral: as A | hinders: ring contents change without core entries, so recording needs the notifications and ring state | helps: batches without entries (Xen §3.2) | helps: guest-supplied buffers charge work to the guest (Xen §3.2) |
| C. polling | neutral: as A | hinders: what a poll sees depends on timing | helps: no interrupt cost (IX §3) | hinders: a polling guest holds its core; needs a backstop timeout (IX §4.5) |
| a. via the core | helps: the core can mask or drop a crashing guest's interrupts | helps: every interrupt passes the core | hinders: an entry per interrupt | helps: the core can rate-limit interrupts |
| b. direct by hardware | neutral: the core still routes interrupts while the guest is descheduled | hinders: interrupts reach a running guest unseen | helps: no core entry while running (Arrakis §3.6) | neutral: depends on the confinement in *DMA and the IOMMU* |
| c. downloaded handlers | hinders: guest code runs in the core | neutral: handlers are code the core runs, so loggable, but add a path | neutral: speed came from upcalls instead (Xok §9.3) | hinders: hostile code in the core needs checking or sandboxing |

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

### Failure and restart

**Of a guest.**

- **A. Destroy and reclaim**, as the exokernel destroys an environment over its excess-time threshold (1995, p. 7) and Nemesis kills a domain that misses a revocation deadline and reclaims its frames (§6.2).
- **B. Deliver the fault to a handler the guest names**, which may restart it. seL4 sends faults as messages to a thread's exception handler (manual §6.2); with no handler "the kernel will pause the thread and it will not run again" (§6.1.13.1); with MCS a timeout handler lets a passive server "recover from malicious or untrusted clients whose budget expires" while it serves them (§6.1.13.2), and the fault reports the time consumed (§6.2.6).
- **C. Recover a component in place**, in stages: clean up the failed task, respawn it, then replace corrupted cells (Theseus §6.2), recovering from 69% of observable failures in its fault-injection test (§7.2). This works inside one language-isolated system (Theseus §8), so it applies inside a guest or a trusted component, not between guests.

**Of a driver.** *Reasoning:* restarting a driver is restarting a guest plus two things a driver has that others do not: DMA in flight and interrupts routed to it. With an IOMMU, unmapping its IOSpace stops its device's DMA to memory (seL4 manual §8.2.3); without one, the device may still write wherever its descriptors point (*DMA and the IOMMU*, option B). IX detects a dataplane thread holding the CPU over about 10 ms, marks it non-responsive and notifies the control plane (§4.5); Xok's wakeup predicates make sure "a buggy or crashed process will not hang a correctly behaved one" (§3.3). Whether a device can be reset alone is a property of the device and bus, which no section here has checked.

**Of the core.** *Reasoning:* no source in §2 describes containing a fault in the core itself; Theseus's recovery covers its own components, which are its kernel, because there is one address space (§6.2). The options are a panic that stops the machine, or a reboot that restarts all guests. Which one changes what an S1 user sees, not what survives.

**What is costly to add later.** *Reasoning:* restart needs the state that must be cleaned up to be findable from the failed party: its frames, capabilities, kernel objects, interrupt routes and IOMMU mappings. This is the same bookkeeping as forced revocation (*Revocation*) and as charging (*Accounting*), and is as hard to add late. Fault delivery (B) is part of the call and event ABI (*Calls, events and interrupt delivery*): who receives a fault, and in what message, is fixed for every guest. A server that fails mid-request leaves its clients waiting, so call paths need a timeout or error return from the first version (seL4 manual §6.1.13.2; IX §4.5).

**Who decides.** #6 (fault delivery and what restarting a domain means in the interface); #5 (how failure paths are tested, for example by fault injection as Theseus did, §7.2); M3 (reclaiming a destroyed domain's resources); M4, which shows one guest's crash leaving the other running (decided for this project, §1). *Reasoning, where the evidence leans:* A and B combine: seL4 and Nemesis both have a fallback that removes the guest after the handler or deadline. The driver case leans on the IOMMU again, which is optional on two architectures (§3.5).

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. destroy and reclaim | helps: the crashing guest goes; others keep running | helps: destruction is an event the core sees | hinders: a restarted guest loses its connections and warm state | helps: needs nothing from the guest |
| B. fault to a handler | helps: a supervisor can restart the guest, keeping evidence for debugging | helps: faults are messages that can be recorded | neutral: off the data path unless faults are common | hinders: a hostile guest's handler must not be trusted; the fallback is A |
| C. in-place component recovery | helps inside one guest written for it | neutral: recovery is internal to the guest | helps: state that survives recovery need not be rebuilt | neutral: does not apply between mutually hostile guests (Theseus §8) |

### Physical names visible to guests

Added because §2's sources split on it and it is part of the interface every guest is built against: the 1995 exokernel exports physical names (pp. 3-4) and Xen exposes real machine addresses so guests can use superpages and page colouring (Xen §1, §3.3.4), while Dune gives a process guest-physical addresses through the EPT (Dune §3). *Leakage and interference* option C (colouring) and *DMA and the IOMMU* (device addresses) both depend on it.

**Options.**

- **A. Physical addresses visible to guests**, which keep their own mapping from the contiguous memory they assume to the frames they hold (Xen §3.3.4; exokernel 1995, pp. 3-4). seL4 frame capabilities also answer a GetAddress request with the physical address (manual §7.1.2).
- **B. Guest-physical addresses translated by hardware**, a second stage of translation managed by the core (Dune §3, the EPT). Second-stage translation (EPT, nested paging, EL2 stage 2, the H extension) is assessed for each option of #3 and required on no architecture (§3.5), so B exists only under an option of #3 that runs guests with virtualization hardware.
- **C. Opaque frame names**, with the physical address withheld. No system in §2 is cited for it.

**What is costly to add later.** *Reasoning:* guests built on A put physical addresses in their page tables and device descriptors; moving them to B or C means a translation they did not expect. Moving from C to A later exposes information the interface had hidden. Colouring needs the guest or the core to know a frame's physical address bits.

**Who decides.** #6 (how frames are named); #3 (whether B exists).

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. physical addresses visible | helps: a guest kernel sees the machine as it is | hinders: a replay must get the same frames, or translate addresses in the recording | helps: superpages and device addresses without translation (Xen §1) | hinders: *reasoning:* physical addresses tell a tenant where its frames sit in shared caches, the placement colouring controls (Ge et al. §2.3) |
| B. hardware translation | neutral | helps: a replay can map the same guest-physical layout onto other frames | hinders: two-level page walks cost more (Dune §6.1) | helps: placement is hidden from the guest |
| C. opaque names | hinders: guest kernels that need addresses for devices must ask the core | helps: as B | hinders: device addresses need a core call | helps: as B |

### Interposition

What the shim must be able to observe, control or block, per architecture, and at what cost. Decided for this project: no guest is required to be replayable, and where the shim sits and which feature comes first are not decided here. Two sources are new to this entry: O'Callahan, Jones, Froyd, Huey, Noll and Partush, ["Engineering Record And Replay For Deployability: Extended Technical Report"](https://arxiv.org/abs/1705.05937), arXiv 1705.05937v1, 2017, cited as "rr" by section; and Dunlap, Lucchetti, Fetterman and Chen, ["Execution Replay for Multiprocessor Virtual Machines"](https://web.eecs.umich.edu/~pmchen/papers/dunlap08.pdf), VEE 2008, cited as "SMP-ReVirt" by section (log "rr report", "SMP-ReVirt paper"). rr records Linux processes in user space; SMP-ReVirt records whole guests in a modified Xen (SMP-ReVirt §3).

**Sources of nondeterminism, and what traps each.** "The core" below is whichever privileged layer #3 places it in; "guest at user level" means a guest in ring 3, EL0 or U-mode, and "guest kernel" one in ring 0, EL1 or VS-mode under virtualization hardware.

| Source | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| Interrupts | They pass the core under *Calls, events and interrupt delivery* option a, not b. To replay one at the same point, recorders pair a hardware branch count with the registers (rr §2.4.1; SMP-ReVirt §2). A counter can interrupt on overflow (`intel-sdm` 325462-093 Vol. 3B §22.2.1, the INT flag); rr found "retired conditional branches" the one deterministic counter on Intel and "instructions retired" deterministic on no known x86 model (rr §2.4.1), and the overflow interrupt fires "dozens more instructions" late (§2.4.3). AMD's counters: not checked, unverified | Delivery as on x86_64. The PMU can raise an overflow interrupt (`arm-arm` DDI 0487 M.d §D13.3.1). Whether any event counts deterministically on any core: not checked, unverified | Delivery as on x86_64; without Sstc timer interrupts pass M-mode first (§1). Sscofpmf adds counter overflow interrupts (`riscv-isa-manual` 20261127 Vol. II §8.9), meets both conditions (§3.4). Determinism of any event: unverified |
| Time reads | CR4.TSD makes RDTSC and RDTSCP privileged (`intel-sdm` Vol. 3A §2.5; `amd-apm` 4.11 Vol. 2 §3.1.3), and on AMD also RDPRU (`amd-apm` Vol. 3, RDPRU page). VMX has RDTSC exiting (`intel-sdm` Vol. 3C §27.6.2) and SVM intercepts RDTSC and RDTSCP (`amd-apm` Vol. 2 Table B-1). rr traps and records each RDTSC this way (rr §2.6). Timer devices read through memory (HPET) are reached only if the core maps them (*reasoning*) | CNTKCTL_EL1.EL0VCTEN and EL0PCTEN trap user-level reads of the counters and CNTFRQ_EL0 to EL1 (`arm-arm` §D24.10.15); CNTHCTL_EL2.EL1PCTEN, and with FEAT_ECV EL1TVCT, trap guest-kernel reads to EL2 (§D24.10.2) | Clearing TM, CY or IR in `scounteren` makes U-mode reads of `time`, `cycle` or `instret` raise illegal-instruction (Vol. II §4.1.5); `mcounteren` does the same for S-mode and is M-mode's (§3.1.11); under H, `hcounteren` traps VS and VU reads (§5.2.6) and `htimedelta` offsets their time (§5.2.7) |
| Hardware random numbers | RDRAND and RDSEED are "available at all privilege levels", raising #UD only for LOCK or when CPUID reports them absent (`intel-sdm` Vol. 2B, RDRAND and RDSEED pages). So outside virtualization they cannot be trapped, only hidden: CPUID faulting (MSR 140H bit 0, scope Thread, `intel-sdm` Vol. 4 Tables 2-53, 2-56, 2-57, listed per processor family) and HWCR.CpuidUserDis (`amd-apm` Vol. 2 §3.2.10) make CPUID fault outside ring 0. VMX has RDRAND and RDSEED exiting (Vol. 3C §27.6.2); "RDRAND" does not appear in SVM's intercept table (`amd-apm` Vol. 2 Table B-1; measured here, log "AMD intercepts") | FEAT_RNG's RNDR and RNDRRS are optional from Armv8.4 (`arm-arm` §A2.2.6). Their accessor traps only to EL3, through SCR_EL3.TRNDR with FEAT_RNG_TRAP (§D24.2.160), so a core at EL1 or EL2 cannot trap them. They can be hidden: a user-level read of ID_AA64ISAR0_EL1 is trapped or UNDEFINED, so it raises an exception rather than returning the value (§D24.2.83), and HCR_EL2.TID3 traps guest-kernel reads to EL2 (§D24.2.61) | Zkr's `seed` CSR: U-mode and S-mode access are each enabled by a bit of `mseccfg`, an M-mode register; with the bit clear, access raises illegal-instruction (Vol. II §3.1.19; Vol. I §11.1.4.3). Under H, VS and VU access that HS-mode would be allowed raises a virtual-instruction exception (Vol. II §3.1.19); *reasoning:* so a core in HS-mode can trap it. `zkr` is true on QEMU's `max` (log "riscv64 TCG max model") |
| Device writes to memory | DMA reaches memory without passing the core. A recorder must log the data and its timing, which SMP-ReVirt does by treating a device as an actor that takes pages for a transaction, needing the hypervisor to "interpose and understand the commands" (§2.2); it notes IOMMUs "do not necessarily provide ways" to interpose (§2.2, note 3). So recording needs *DMA and the IOMMU* option C or *Device sharing* C or D, not direct DMA | as x86_64 | as x86_64 |
| Interaction between cores | Trapping a race on shared memory was not looked for in the manuals. Prior work uses two approaches: run one thread at a time (rr §2.1, §2.5), or order sharing by page protections with a concurrent-read, exclusive-write protocol (SMP-ReVirt §2.1), which in Xen used shadow page tables so the protections stay hidden from the guest (§3.2) | as x86_64. Whether a load-exclusive and store-exclusive pair can fail differently on replay: not checked, unverified | as x86_64, with LR and SC: unverified |

Time in role B is invisible to the core on x86_64 (SMM) and, without Sstc, on riscv64 (§1), so no trap above sees it; rr found SMM transitions counted against the recorded process (rr §2.4.2).

**Fault injection.** *Reasoning:* it changes inputs at the same points recording observes them: making a core call fail, dropping or delaying an event, failing an allocation, corrupting a frame the guest owns, or a device error where a trusted driver sits between guest and device (*Device sharing* C or D). To repeat a failing run the injected faults must themselves be recorded, which ties it to the counters above. Theseus measured recovery under fault injection (Theseus §7.2, in *Failure and restart*).

**A permission firewall.** *Reasoning:* blocking an operation needs it to pass a check. Calls and mappings pass the core; work that bypasses it after setup (direct DMA, device queues, shared rings) can be checked only when it is bound, as the exokernel checks secure bindings once at bind time (1995, pp. 4-5), or by device filters and rate limits the core sets (Arrakis §3.4, §4.7). PKU gives a cheaper check within one address space on x86_64 (§3.2).

**Cost per guest.** The controls found are per context: CPUID faulting has scope Thread (`intel-sdm` Vol. 4 Tables 2-56, 2-57), Linux exposes RDTSC trapping to a process through `prctl` (rr §2.6), CNTKCTL_EL1 and `scounteren` are registers of the level the core runs at, and the VMCS or VMCB is per guest. *Reasoning:* the core can load them with each guest, so a guest that does not enable recording pays a register write per switch. The exceptions need firmware: `mseccfg` (M-mode) and SCR_EL3.TRNDR (EL3). Running a recorded guest on one core, or under page protections, costs that guest only: SMP-ReVirt measured about 12% for a kernel build on one CPU and up to 8.7 times slower on two, mostly "traceable directly to sharing" (§4.3). The cost that does not stay per guest is structural: if the interface offers only core-mediated device and interrupt paths, every guest pays for them.

**Options.**

- **A. Every input passes the core for every guest**: no direct device access, interrupts through the core, time and random-number instructions trapped. SMP-ReVirt records a whole guest this way in a hypervisor (§2.2, §3).
- **B. Trap controls set per guest** that enables a feature, other guests running with direct access. rr traps RDTSC per recorded process through Linux, and planned CPUID faulting the same way (§2.6).
- **C. Guest cooperation**: the guest avoids or reports what cannot be trapped, through hidden CPUID or ID bits and a core call for time or random numbers. rr patches the one RDRAND use it found, in libstdc++, and the vdso (§2.5, §2.6). A guest that ignores the hidden bit still runs RDRAND or RNDR (*reasoning*, from the #UD and accessor conditions above).
- **D. Virtualization exits**, under an option of #3 that runs guests with virtualization hardware: covers time on all three architectures and random numbers under VMX and H, not under SVM or at EL2 (table above).
- **E. One core at a time for a recorded guest** (rr §2.1).
- **F. Page-ownership tracking for a recorded multicore guest** (SMP-ReVirt §2.1, §4.3).

**What is costly to add later.** *Reasoning:* paths that let a guest reach a device, a counter or a random-number instruction without the core cannot be recorded from outside; adding a mediated path later means a second device interface. F needs the core to control a recorded guest's mappings, which conflicts with guests writing page tables the core cannot change (*Physical names visible to guests* A). Whether counters are exposed to guests is hard to withdraw once guests use them.

**Who decides.** #6 (the questions below); #3 (whether D exists); [#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7) (where the shim sits and which feature comes first); M5 builds the first features, enabled per domain (roadmap). *Reasoning, where the evidence leans:* B traps time reads on all three architectures; random numbers are the gap on aarch64 and, outside VMX, on x86_64, where C can only hide them.

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. all inputs through the core | helps: the core can stop or inspect any guest | helps: every input passes one place (SMP-ReVirt §2.2) | rules out driving the NIC without the core | helps: one check point, at a cost to every tenant |
| B. per-guest controls | helps: a lab guest can be recorded or have faults injected | helps for time and CPUID; random numbers and DMA need C, D or a mediated device | neutral: unrecorded guests pay a register write per switch (*reasoning*) | neutral: the controls apply only to the guest that asked |
| C. guest cooperation | helps: lab kernels can be written to cooperate | hinders: untrapped instructions in a guest that ignores the hidden bit break replay (rr §2.6) | neutral | rules out relying on it: a hostile guest does not cooperate |
| D. virtualization exits | helps: unmodified guest kernels | helps: the most sources trap, except RDRAND under SVM and RNDR at EL2 | hinders: exits on the trapped sources, and two-level page walks (Dune §6.1) | neutral |
| E. one core at a time | neutral | helps: no races to record (rr §2.1) | hinders, if the server is recorded: one core | neutral |
| F. page-ownership tracking | neutral | helps: multicore guests replay (SMP-ReVirt §2.1) | hinders, if recorded: up to 8.7 times slower with sharing (§4.3) | neutral |

**Questions for #6.**

1. Which inputs may a guest reach without a core entry (counters, random-number instructions, device registers, DMA, shared frames), and can each be withdrawn for one guest?
2. Is the set of interposed sources a property of the domain, fixed at creation, or changeable while it runs?
3. Does each device class have a core-mediated path beside the direct one, so a recorded guest and a fast guest can share the interface?
4. Does the interface offer time and random numbers as core calls or a page, so cooperating guests avoid instructions that cannot be trapped?
5. Are performance counters given to guests, given that replay needs them and that counter nondeterminism "often represents information leakage" between guests (rr §2.4.2)?
6. When a recorded guest has several cores, is it run on one, or may the core change its mappings to track page ownership?
7. Which calls and events can be made to fail by fault injection, and are injected faults recorded?
8. For work that bypasses the core after setup, is the permission check at bind time only?
9. What does the interface say about time spent in role B, which no trap sees?

### Where the scenarios conflict

*Reasoning*, from the entries above; §1.1 gave a first view.

- **S2 against S3: the core in the path or not.** Core-mediated options help S2 and hinder S3: *DMA and the IOMMU* C, *Calls* a and A, *Device sharing* C and D, *Interposition* A. Direct options do the reverse: DMA A, calls B and C, interrupt delivery b, device sharing A and B. The conflict is avoidable between guests if the interface offers both paths and per-guest controls (*Interposition* B and question 3); it is inherent for one guest that must be both recorded and fast.
- **S3 against S4: owning a device or sharing it.** *Device sharing* B helps S3 and rules out sharing for S4; A serves both only where SR-IOV, an IOMMU and interrupt identification exist, which is optional on two architectures (§3.5). Avoidable where the hardware exists, inherent elsewhere, since C and D put the core or a server on S3's path. *DMA and the IOMMU* B helps S3 and rules out S4 outright.
- **S3 against S4: sharing for speed or partitioning against leakage.** *Leakage and interference* C rules out shared frames, which S3's zero-copy rings use; *Physical names* A helps S3 and hinders S4; *Accounting* D helps S3 and rules out a bound for S4. Inherent: partitioning withholds the sharing S3 uses (Ge et al. §3.2).
- **S2 against S4.** Counters that place interrupts in a replay leak between guests (rr §2.4.2); confidential computing would protect a guest from the core that records it (*Alike cores*); *Revocation* D helps S2 and S3 and rules out S4. Partly avoidable by giving counters and recording only to guests that enable them; inherent where one guest must be both recorded and protected from the core.
- **S1 against S4: tolerance of a crashing guest or defence against a hostile one.** *Failure and restart* B trusts a guest's handler, which S4 cannot; *Calls* c runs guest code in the core. Avoidable: B's fallback is destruction (A), as in seL4 and Nemesis.
- **S2 against itself and S1.** Policies that depend on timing (budgets, revocation deadlines, polling) become inputs to record; inherent to timing, handled by recording them rather than avoiding them.

## 5. Measuring and verifying

What comparing two designs needs, and what keeps verification possible. The testing policy and the `unsafe` policy are #5's, and nothing here decides them ([ADR 0006](../adr/0006-test-strategy-and-unsafe-policy.md) did, later; it superseded [ADR 0002](../adr/0002-unsafe-policy-undecided.md)). Decided for this project (§1): no commitment to formal verification, while the design tries not to rule it out. Klein et al., SOSP 2009, already cited in §2, is now also cited for its §2.2 to §5.3. One source is new to this section: Nelson, Sigurbjarnarson, Zhang, Johnson, Bornholt, Torlak and Wang, ["Hyperkernel: Push-Button Verification of an OS Kernel"](https://unsat.cs.washington.edu/papers/nelson-hyperkernel.pdf), SOSP 2017, cited as "Hyperkernel" by section (log "Hyperkernel"). QEMU documentation is cited at tag v11.1.3 (log "QEMU documentation at tag v11.1.3", step 10 entry).

**What can be counted, and where.** *Reasoning:* comparing two designs on one workload needs counts the core can attribute to a guest: entries into the core by cause (call, fault, interrupt, timer), time and instructions per guest, and events delivered. What each platform can supply:

- *QEMU TCG* counts instructions, not time. Instruction counting (`-icount`) "should not be confused with cycle accurate emulation" and is "incompatible with multi-threaded TCG" (QEMU `docs/devel/tcg-icount.rst`); with `-accel tcg,thread=multi` QEMU refuses it with "No MTTCG when icount is enabled" (measured here, log "QEMU icount and plugins"). TCG plugins observe execution "down to an individual instruction granularity" but only "passively"; QEMU's examples include counting interrupts, exceptions and host calls per CPU, and an L1 and L2 cache model (`docs/about/emulation.rst`, "TCG Plugins", "Count traps", "Cache Modelling"). The Homebrew QEMU 11.1.3 on the M4 Pro accepts `-plugin` but ships no plugin libraries, so they would have to be built (measured here, same entry). `-trace` exposes QEMU's own trace events (5,151 lines of `-trace help` on `qemu-system-x86_64`, same entry).
- *QEMU HVF* runs the M4 Pro's own core, so wall time there is a real core's time, but only on aarch64 and without the features HVF refuses (§3.3, §3.5); `-icount` "is not allowed with hardware virtualization" (measured here, log "QEMU icount and plugins").
- *Real hardware* has performance counters with overflow interrupts on all three architectures (*Interposition*, interrupts row); which events count deterministically is unverified beyond rr's findings on Intel (rr §2.4.1).
- *What none of these show:* caches, timing, contention and memory ordering of real parts (§3.5). *Reasoning:* instruction and trap counts from TCG can rank two designs by work done in the core on one core; a claim about latency or multicore scaling needs a real machine and says which one.

Whether counters the core keeps are readable by guests is an interface question, since counters leak between guests (rr §2.4.2; *Interposition*, question 5 for #6).

**Repeatable runs.** Two different things:

- *A guest's run, repeated by the design* (S2): what must be captured and where is the *Interposition* entry, with its questions for #6. It is not repeated here.
- *A whole test machine, repeated by QEMU*, to debug the core itself. QEMU's record and replay saves "non-deterministic events" and replays them, for x86_64, AArch64 and RISC-V among others (`docs/system/replay.rst`); it is built on instruction counting (`tcg-icount.rst`, "an essential part of the record/replay support"), so it runs under TCG only and with one TCG thread (measured here, log "QEMU icount and plugins"), and block and network devices need its replay drivers (`replay.rst`, usage). *Reasoning:* this lets a failing test of the core be replayed without the core supporting S2, but it replays QEMU's devices and interleaving, not a real machine's, so a race that appears only on hardware is not caught.

**Keeping the core small and testable on the host.** Prior work kept the verified part small and pushed hardware behind a narrow interface:

- seL4's design was written first as a Haskell prototype, linked "with software (derived from QEMU) that simulates the hardware platform": user code ran on the simulator and traps were passed to the kernel model, which was enough to run a subset of an embedded OS (seL4 2009, §2.2). The hardware is reached through a short list of machine-interface functions (timer, page directory, TLB and cache maintenance, fault registers, interrupt masking), modelled with "maximal non-determinism"; cache and TLB flushes were checked by "traditional testing", not proof (§4.4).
- Sizes, each from its own source and date: seL4 8,700 lines of C and 600 of assembler (§2, seL4 costs); Barrelfish's x86-64 CPU driver 7,135 lines of C (§2); Hyperkernel 7,419 lines of C and assembly for the kernel (Hyperkernel §6.2, Figure 8); Theseus about 38,000 lines of Rust with 72 unsafe blocks (§2).

*Reasoning:* the analogue here is to keep the architecture-independent logic of the core (capability tables, accounting, revocation bookkeeping, scheduling decisions) in code with no hardware access, so it builds and runs as ordinary host tests, with each architecture behind a small interface like seL4's. That serves goal role 1's "testable on the host" (§1) as well as verification. Which code runs on the host, and with which tools, is #5's; [ADR 0006](../adr/0006-test-strategy-and-unsafe-policy.md) has since chosen (it superseded ADR 0002, which listed Miri, Kani and QEMU tests as candidates without choosing).

**What verification cost, and what it covered.**

- *seL4.* The proof is "200,000 lines of Isabelle script" (seL4 2009, §5.2), about 20 person-years against 2.2 for the kernel (§2, seL4 costs). Re-verification after local changes was low and roughly proportional to the change; adding interrupts, ARM page tables and address spaces "resulted in 1.5–2 py to re-verify", about 32% of the earlier verification time (§5.3). The proof assumes the compiler, assembly, boot code, cache management and hardware (§2), and is uniprocessor (2009, §3.3). Today's verified configurations cover AArch32, AArch64 with the kernel at EL2, RISC-V 64 and x86-64 (the last two without the fast path), and exclude the IOMMU or System MMU, debug interfaces and boot; the page does not mention multicore ([verified configurations](https://docs.sel4.systems/projects/sel4/verified-configurations.html), read 2026-12-04, log "seL4 verified-configurations page").
- *Hyperkernel.* Verified with the Z3 SMT solver, "a total of 50 system calls and other trap handlers" (Hyperkernel, abstract), in about 15 minutes on an eight-core machine (§6.3). It got there by design: a *finite* interface with no unbounded loops or recursion in a call; user space names the page to allocate and the kernel only checks it is free, which "avoids loops in the kernel" (§4.1); trap handlers run with interrupts disabled, and DMA is confined to dedicated pages by VT-d Protected Memory Regions or AMD's Device Exclusion Vector (§3.1); the kernel runs identity-mapped in its own address space through virtualization hardware (§4.1), at the price of larger trusted initialization code and hypercalls about an order of magnitude dearer than system calls on x86 (§4.4, §6.5). Limits it states: uniprocessor; guarantees at the LLVM IR level, not the binary; initialization and glue code trusted, not verified (§1, §2.5, §4.4); and seL4's revocation is "non-finite", so it would not fit this method (§4.4).
- *Multicore.* Neither proof covers it. Hyperkernel reports a concurrent kernel with multicore support verified in Coq in 2 person-years (§7, its reference 25); that paper was not read, so the figure is unverified here.

**What would make verification impossible or much dearer later.** *Reasoning*, each tied to an entry of section 4 and the source that shows the cost:

- *Shared mutable state with kernel-wide invariants* (seL4 2009, §3.1: such invariants must be proved "for the whole kernel"), multiplied by cores. Bears on *Multicore structure*: per-core state with explicit messages (Barrelfish) keeps each core's invariants local.
- *Preemption or interrupts at arbitrary points inside the core.* seL4 allows only a few chosen interrupt points (§3.3); Hyperkernel none (§3.1). Bears on *Calls, events and interrupt delivery*.
- *Unbounded work in one call.* Revocation over a derivation tree is the standard example (Hyperkernel §4.4). Bears on *Revocation*: work split into bounded, restartable steps keeps either proof style open.
- *Allocation policy inside the core.* Moving it out "also benefits verification" (seL4 2009, §3.2; Hyperkernel §4.1). Bears on *Accounting*.
- *Device DMA that can write the core's memory.* seL4's manual names DMA "a security risk because the CPU's MMU is bypassed" (manual §8.2.3), and its verified configurations leave the IOMMU out (above); Hyperkernel confines DMA to its own pages (§3.1) and lists the IOMMU among the hardware it trusts (§2.5). Confining DMA this way needs an IOMMU or similar, which x86_64 can require but aarch64 and riscv64 cannot as a rule (§3.5). Bears on *DMA and the IOMMU*.
- *Hardware access spread through the core* rather than behind one interface (seL4 2009, §4.4).

**Left for #5,** as questions, not answers: which of the core's logic must build and run as host tests; whether repeatable test runs use QEMU's record and replay, which ties them to single-threaded TCG; whether TCG plugins are built for counting; and which verification tools, if any, apply to code that runs on the host. M2's headless QEMU tests in CI (roadmap) are where the QEMU side would first run.

## 6. Room to experiment

Five candidate experiments, chosen for this project after the sections above were written. Each is **speculative**: it commits the project to nothing, and none is scheduled. Each gives the idea, the prior work found and how it was searched, what it needs from the core (tied to the entries of section 4 and the questions for #6), a cheap test, and the result that would count against it. No idea is called new: where a search found nothing, the entry says what was searched (searches made on 2026-12-04).

Sources new to this section (log, the "experiment sources" entries of 2026-12-04): Blackham, Shi and Heiser, ["Improving Interrupt Response Time in a Verifiable Protected Microkernel"](https://trustworthy.systems/publications/nictaabstracts/Blackham_SH_12.abstract), EuroSys 2012, cited as "Blackham 2012"; Nevill, ["An Evaluation of Capabilities for a Multikernel"](https://barrelfish.org/publications/nevill-master-capabilities.pdf), ETH Zurich Master's Thesis 46, 2012, cited as "Nevill"; Burtsev, Johnson, Hibler, Eide and Regehr, ["Abstractions for Practical Virtual Machine Replay"](https://users.cs.utah.edu/~aburtsev/doc/vee16-xentt.pdf), VEE 2016, cited as "XenTT"; Aviram, Weng, Hu and Ford, ["Efficient System-Enforced Deterministic Parallelism"](https://pdos.csail.mit.edu/6.828/2010/readings/determinator.pdf), OSDI 2010, cited as "Determinator"; the seL4 source at commit `1552ac299c50fa8eaa8a4cee5fec9ab0e5f8935b`; Linux documentation and man pages at the versions given below; QEMU's source and documentation at tag v11.1.3.

### Per-guest interposition: a recorded guest and a direct guest on one core

**Idea.** Run a guest whose time reads, CPUID and other trappable inputs are trapped for recording beside a guest with direct access, on the same core, and measure what the switch between them costs, in instructions counted by QEMU TCG. This tests *Interposition* option B: whether the cost of interposition stays with the guest that enables it.

**Prior work found.** Per-context trap controls loaded at switch time already exist in Linux: `PR_SET_TSC` makes RDTSC fault for one process (Linux man-pages 6.19, [PR_SET_TSC(2const)](https://man7.org/linux/man-pages/man2/PR_SET_TSC.2const.html), x86 only, since Linux 2.6.26), and `ARCH_SET_CPUID` makes CPUID fault "for the calling thread" where the hardware supports CPUID faulting ([arch_prctl(2)](https://man7.org/linux/man-pages/man2/arch_prctl.2.html), since Linux 4.12). rr traps RDTSC for each recorded process through the first and planned to use the second the same way (rr §2.6). That Linux writes CR4.TSD on switches into or out of such a task is implied by a KVM change that stopped trapping those writes, to avoid "a VM exit on context switches into or out of a PR_TSC_SIGSEGV task" ([Linux commit 52ce3c2](https://github.com/torvalds/linux/commit/52ce3c21aec30d9dd99a89662ae87c657636787b), 2014). At the level of whole guests, XenTT records one paravirtualized Xen guest while its logging daemons run in the privileged domain beside it (XenTT §4.1), and forcing exits on RDTSC cut an Apache benchmark to about 69% of unmodified Xen (§5.2); SMP-ReVirt measured whole recorded guests (§4.3). What differs here: these measure the recorded guest's slowdown; none found measures the switch cost borne by the *unrecorded* guest. Searched: web search for per-VM selective record and replay and its per-switch overhead, and for the cost of toggling CR4.TSD per task (search terms in log "experiment sources, interposition"); papers read: rr, SMP-ReVirt, XenTT.

**Needs from the core.** *Interposition* questions 1 and 2 for #6: which inputs a guest reaches without a core entry, whether each can be withdrawn for one guest, and whether the set is fixed at domain creation. The trap state must be per guest and loaded on switch; the *Interposition* entry lists the controls that allow it (CR4.TSD and CPUID faulting, CNTKCTL_EL1, `scounteren`, a VMCS or VMCB) and the two that need firmware (`mseccfg` in M-mode, SCR_EL3.TRNDR). It also needs the counts of §5 ("What can be counted"): entries into the core by cause, per guest.

**Cheap test.** Once the core switches between two guests on one core (M4's demonstration), run the pair under QEMU TCG on each architecture with `-icount` or a TCG plugin, and count the instructions in the switch path with per-guest trap state off, on for one guest, and on for both. *Reasoning:* TCG counts instructions, not cycles (§5), so this ranks designs by work in the switch path; what a CR4 or system-register write costs on a real core is not shown and stays unverified.

**Would count against it.** The direct guest's switch path grows with the number of controls the recorded guest enables (the cost does not stay per guest), or a control cannot be restored per switch on some architecture without firmware help, which would leave that architecture with option A or C only.

### A time and random-number page or call

**Idea.** Offer guests time and random numbers through a page or a core call, so that a cooperating guest kernel never executes the instructions a core cannot trap: RDRAND and RDSEED outside VMX on x86_64, and RNDR and RNDRRS at EL1 or EL2 on aarch64 (*Interposition*, hardware random numbers row). The test is whether two different guest kernels can run using only that.

**Prior work found.** Paravirtual clocks are established: KVM fills a per-VCPU `pvclock_vcpu_time_info` structure that the guest combines with a TSC read (Linux [`Documentation/virt/kvm/x86/msr.rst`](https://github.com/torvalds/linux/blob/0d72e70dfd66108a44c9b6a8bb7f04b3e9b07ae1/Documentation/virt/kvm/x86/msr.rst), MSR_KVM_SYSTEM_TIME_NEW), and Xen exports time in a shared page the guest interpolates with the TSC, whose updates XenTT records (XenTT §4.2). Both have standard devices: the virtio entropy device "supplies high-quality randomness for guest use" over one request queue (`virtio` 1.4 cs01, §5.4), and an RTC device, added to the specification since version 1.2 (Appendix E, "virtio-rtc: Add initial device specification", September 2025), offers clocks read by request (§5.23), naming the Arm virtual counter and the x86 TSC as counters it can relate to (§5.23.6.3.3). Two different kernels already drive both: Linux has `virtio-rng`, `kvmclock` and a virtio RTC driver (files in the Linux tree at commit `0d72e70`), and FreeBSD has [virtio_random(4)](https://man.freebsd.org/cgi/man.cgi?query=virtio_random&sektion=4&manpath=FreeBSD+15.0-RELEASE) and [kvmclock(4)](https://man.freebsd.org/cgi/man.cgi?query=kvmclock&sektion=4&manpath=FreeBSD+15.0-RELEASE), the latter "only implemented on i386 and amd64". Determinator denies user code "real-time clocks, cycle counters" and turns such inputs into explicit I/O a supervisor can log or replay (Determinator §1, §2.1); random-number instructions are not mentioned in it. rr patches the uses of RDRAND it found instead (rr §2.5, §2.6). Deterland, a hypervisor, already holds unmodified guest kernels to a time it controls: it presents guests "a deterministic internal notion of time based on instructions executed instead of real time" (Wu and Ford, ["Deterministically Deterring Timing Attacks in Deterland"](https://arxiv.org/abs/1504.07070), arXiv 1504.07070v2, May 2016, §1), intercepts `rdtsc` and returns the instruction count (§5.2), hides the performance counters by counterfeiting CPUID results and intercepting MSR accesses (§5.1), and was measured with an Ubuntu 14.04.2 server guest on an Intel Core i5 (§6); random-number instructions are not mentioned in it. What differs here: the page or call as the *only* source of randomness and time for a whole guest kernel, on aarch64 and riscv64 as well as x86_64. Deterland held an unmodified Linux guest to controlled time on x86 by emulating its clock hardware, not through a page or call, and did not cover randomness. Searched: the virtio specification, KVM and Linux documentation, FreeBSD manual pages, and web searches that found Determinator and Deterland (log "experiment sources, time and random numbers" and "§6 prior-work searches re-run"); papers read: XenTT, Determinator, rr, Deterland.

**Needs from the core.** *Interposition* question 4 (time and random numbers as core calls or a page) and question 1 (withdrawing counters and random-number instructions per guest); option C of that entry, and its limit that a guest ignoring a hidden CPUID or ID bit still runs the instruction. On aarch64 hiding RNDR from a guest *kernel* needs HCR_EL2.TID3, so a core at EL2 (*Interposition*, same row); which mode the core uses is #3's. A page needs the core to map one frame read-only into each guest and update it (*Physical names visible to guests*); a device needs a mediated path (*Direct and mediated paths per device class*, below).

**Cheap test.** Without any code of this project: boot Linux, and FreeBSD on x86_64, under QEMU TCG with a virtio entropy device and the random-number feature hidden, and count random-number instructions executed with a TCG plugin (to be built, §5). On x86_64 QEMU 11.1.3 lists `rdrand` and `rdseed` as CPU flags that can be turned off; on aarch64 the `max` CPU exposes no property for FEAT_RNG (measured here, log "QEMU random-number CPU properties"), so there the hiding must come from a layer at EL2. Later, with the core: two M4 guests using only the page.

**Would count against it.** A guest kernel that executes RDRAND, RNDR or `seed` despite the hidden feature bit (a non-zero plugin count), or one that cannot boot without them; or a time page that a guest can use only with counter reads the core must also trap, so the page saves nothing over trapping.

### Bounded, restartable revocation over a capability derivation tree

**Idea.** Revoke over a derivation tree (*Revocation* option C) in steps of bounded work, each leaving the tree consistent, so that a preempted revoke continues when re-issued; build it first as architecture-independent code tested on the host (§5, "Keeping the core small and testable on the host").

**Prior work found.** seL4 does this. Its revoke deletes one child at a time and calls a preemption point after each (`cteRevoke` in `src/object/cnode.c` at commit `1552ac2`), which returns "preempted" only after a configured number of work units and a pending interrupt (`preemptionPoint` in `src/model/preemption.c`, same commit); its reference manual states the two cases where a revoke completes only partly (manual §3.2) and does not describe the preemption. In seL4 "a preempted operation is effectively a restartable system call ... simply re-executing the original system call will continue the operation", which rests on "incremental consistency", composite objects built and torn down one component at a time; each added preemption point needs the proof updated, sometimes with a weakened invariant (Blackham 2012, §2.1, §2.2). Across cores, Barrelfish's capability design requires a started revoke to run to completion while allowing partial views that keep the invariants, and shows that a copy made between two steps of a revoke can survive it (Nevill §2.1 Figure 2.3, §2.4). Hyperkernel calls derivation-tree revocation "non-finite" and leaves it out (Hyperkernel §4.4). What differs here: nothing in the mechanism; the experiment is to rebuild it host-first in Rust and test its restartability directly. Searched: the seL4 manual and source, web searches for preemptible revoke and for Barrelfish's distributed revocation (log "§6 prior-work searches re-run"); papers read: Blackham 2012, Nevill.

**Needs from the core.** #6's choice of capability representation and revocation (*Revocation*, who decides), with option C; derivation links recorded from the first allocator (*Revocation*, what is costly to add later); a defined place where a preempted call resumes (*Calls, events and interrupt delivery*); and, for several cores, a rule for derivations made while a revoke runs (*Multicore structure*; Nevill §2.1). §5 lists unbounded work in one call as one of the things that would make verification dearer.

**Cheap test.** A host-only model before M3: a derivation tree, revoke with a work budget per step, and property tests that interleave derive, revoke steps and restarts at every budget, checking that the work per step is bounded and that the final tree equals an unbounded revoke's.

**Would count against it.** A step bound that holds only with an invariant the host tests cannot state, or a derive interleaved with revoke steps that survives the revoke or keeps it from finishing (the race of Nevill Figure 2.3) with no fix short of a lock over the whole tree.

### Direct and mediated paths per device class behind one interface

**Idea.** For each device class, offer one guest-facing interface with two backings: a direct one (the device's own queues, *Device sharing* A or B) for a fast guest, and a mediated one (a trusted driver or server, *Device sharing* C or D) through which every request passes, for a recorded guest. The two guests then share the interface and differ only in backing (*Where the scenarios conflict*, S2 against S3).

**Prior work found.** virtio already defines one interface for both: VIRTIO_F_ORDER_PLATFORM distinguishes "hardware PCI devices" from a device and driver "implemented in software", and VIRTIO_F_SR_IOV lets a virtio device have virtual functions (`virtio` 1.4 cs01, §6). vDPA devices use a datapath that "complies with the virtio specifications" and may be "physically located on the hardware or emulated by software" (QEMU v11.1.3, `docs/interop/vhost-vdpa.rst`); QEMU can interpose a "shadow virtqueue" on such a device (`qapi/net.json`, `x-svq`, experimental, since 7.1) and turns it on when it starts logging dirty pages for migration (`net/vhost-vdpa.c`, read, not run). Linux pairs a paravirtual virtio-net device with a passthrough virtual function of the same MAC address and fails over to the paravirtual path when the function is unplugged, for live migration ([`net_failover.rst`](https://github.com/torvalds/linux/blob/0d72e70dfd66108a44c9b6a8bb7f04b3e9b07ae1/Documentation/networking/net_failover.rst); VIRTIO_NET_F_STANDBY, `virtio` 1.4 cs01 §5.1.3). VFIO mediated devices give device access to guests for DMA devices without SR-IOV ([`vfio-mediated-device.rst`](https://github.com/torvalds/linux/blob/0d72e70dfd66108a44c9b6a8bb7f04b3e9b07ae1/Documentation/driver-api/vfio-mediated-device.rst)). In XenTT, "The device-interposition layer implements determinizing proxies for each logged and replayed Xen device" (XenTT §4.1; log "XenTT proxies recheck"). What differs here: prior work switches paths for migration, not to record one guest while another runs direct. Searched: the virtio specification, QEMU and Linux documentation, a web search for record and replay that switches a passthrough device to a paravirtual path (log "experiment sources, device paths"), which found live-migration work only.

**Needs from the core.** *Interposition* question 3 (a core-mediated path beside the direct one per device class) and question 8 (the permission check at bind time for direct work); *Device sharing*, which decides whether the unit given out is a device or a queue; *DMA and the IOMMU*, since the direct path is confined only where an IOMMU covers the device (option A), which on aarch64 and riscv64 is few devices (§3.5).

**Cheap test.** Under QEMU, one guest driver for virtio-net, backed once by a mediated software backend in a driver guest and once by a QEMU virtio-net device given to the guest directly (standing in for a hardware virtio device), counting core entries per packet with the core's counters (§5). *Reasoning:* QEMU's device stands for hardware only in interface; its speed and isolation say nothing about a real NIC.

**Would count against it.** A device class whose direct and mediated paths need different guest drivers (two interfaces, not one), or whose state cannot be moved from one backing to the other while the guest runs, so a guest must choose at creation.

### QEMU record and replay as the core's test harness

**Idea.** From M2's headless QEMU tests on (roadmap), record each failing run of a core test with QEMU's record and replay and replay it to debug the core, including reverse stepping in GDB. This is the second kind of repeatable run in §5, which needs nothing from the core's design for S2.

**Prior work found.** QEMU's record and replay saves the non-deterministic inputs (keyboard, mouse, network, audio and serial input, and host clocks) and re-simulates the rest (QEMU v11.1.3 `docs/system/replay.rst`, "Core idea"); it supports reverse debugging by loading a snapshot and replaying forward ("Reverse debugging"); it needs icount, so TCG with one thread (§5). Its developer documentation cites two papers by its authors on the design, one on reverse debugging of kernel drivers (`docs/devel/replay.rst`: Dovgalyuk et al., CSMR 2012, and "Don't panic: reverse debugging of kernel drivers", FSE 2015); neither was read (log, "experiment sources, QEMU record and replay"). QEMU tests the feature itself: its tree at v11.1.3 has replay tests for aarch64 and x86_64 among others and reverse-debugging tests for aarch64 and x86_64, and none for riscv64, though `replay.rst` lists RISC-V as supported (log "experiment sources, QEMU record and replay"). What differs here: using it as the routine harness for a kernel's own tests on three architectures was not found described; searched: QEMU's documentation and test tree and web searches for QEMU replay in kernel debugging and in a kernel project's own test suite, which found only QEMU's own replay tests, which boot Linux kernels (log "§6 prior-work searches re-run").

**Needs from the core.** Little: the core's tests must run under TCG with icount, and any device the tests use must be one QEMU can replay (block devices through its replay driver, network through its filter, `replay.rst` usage). §5 leaves to #5 whether repeatable test runs use it; M2 is where QEMU tests first run in CI (roadmap).

**Cheap test.** Possible now, with firmware only: under TCG, record and replay a boot to the firmware banner on each architecture (the EDK2 and OpenSBI images that already boot under QEMU here, [dev-environment §2](dev-environment.md#firmware-and-smoke-boots)), comparing serial output and the final instruction count between record and replay, and timing both against a plain TCG run.

**Would count against it.** A replay that diverges from its recording on any of the three architectures (riscv64 first, since QEMU's suite has no test for it), or a recording overhead that makes CI runs too slow to record every test; and in any case it cannot catch a fault that appears only on real hardware (§5, "Repeatable runs").
