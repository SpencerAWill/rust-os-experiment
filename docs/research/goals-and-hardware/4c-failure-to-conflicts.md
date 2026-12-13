# Goals and hardware baseline: 4. Decisions expensive to reverse, Failure and restart to Where the scenarios conflict

Status: Draft (2026-11-29). Reference: not a decision. A part of [the goals and hardware baseline note](README.md).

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

What the interposition point must be able to observe, control or block, per architecture, and at what cost. Decided for this project: no guest is required to be replayable, and where the interposition point sits and which feature comes first are not decided here. Two sources are new to this entry: O'Callahan, Jones, Froyd, Huey, Noll and Partush, ["Engineering Record And Replay For Deployability: Extended Technical Report"](https://arxiv.org/abs/1705.05937), arXiv 1705.05937v1, 2017, cited as "rr" by section; and Dunlap, Lucchetti, Fetterman and Chen, ["Execution Replay for Multiprocessor Virtual Machines"](https://web.eecs.umich.edu/~pmchen/papers/dunlap08.pdf), VEE 2008, cited as "SMP-ReVirt" by section (log "rr report", "SMP-ReVirt paper"). rr records Linux processes in user space; SMP-ReVirt records whole guests in a modified Xen (SMP-ReVirt §3).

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

**Who decides.** #6 (the questions below); #3 (whether D exists); [#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7) (where the interposition point sits and which feature comes first); M5 builds the first features, enabled per domain (roadmap). *Reasoning, where the evidence leans:* B traps time reads on all three architectures; random numbers are the gap on aarch64 and, outside VMX, on x86_64, where C can only hide them.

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
