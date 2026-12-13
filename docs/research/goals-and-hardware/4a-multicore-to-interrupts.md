# Goals and hardware baseline: 4. Decisions expensive to reverse, Multicore structure to Calls, events and interrupt delivery

Status: Draft (2026-11-29). Reference: not a decision. A part of [the goals and hardware baseline note](README.md).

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

**What is costly to add later.** *Reasoning:* the call ABI and the layout of the event page or ring are what every guest and the interposition point are built against; changing them breaks all of them. Whether interrupts reach guests through the core decides whether the core sees, and can record, every interrupt (S2).

**Who decides.** #6 (the call ABI, the event page or ring); #3 (whether b exists under the chosen privilege model); #4 (the SBI firmware); M4 takes the first timer interrupt. *Reasoning, where the evidence leans:* c is the one option its own authors reported against (Xok §9.3).

| Option | S1, kernel lab | S2, record and replay | S3, fast server | S4, hostile tenants |
|---|---|---|---|---|
| A. synchronous calls | neutral: containment does not depend on the call style | helps: each call is an ordered entry the core sees | hinders: one entry per operation | neutral: a donated time slice must still be charged (*accounting*) |
| B. events and rings | neutral: as A | hinders: ring contents change without core entries, so recording needs the notifications and ring state | helps: batches without entries (Xen §3.2) | helps: guest-supplied buffers charge work to the guest (Xen §3.2) |
| C. polling | neutral: as A | hinders: what a poll sees depends on timing | helps: no interrupt cost (IX §3) | hinders: a polling guest holds its core; needs a backstop timeout (IX §4.5) |
| a. via the core | helps: the core can mask or drop a crashing guest's interrupts | helps: every interrupt passes the core | hinders: an entry per interrupt | helps: the core can rate-limit interrupts |
| b. direct by hardware | neutral: the core still routes interrupts while the guest is descheduled | hinders: interrupts reach a running guest unseen | helps: no core entry while running (Arrakis §3.6) | neutral: depends on the confinement in *DMA and the IOMMU* |
| c. downloaded handlers | hinders: guest code runs in the core | neutral: handlers are code the core runs, so loggable, but add a path | neutral: speed came from upcalls instead (Xok §9.3) | hinders: hostile code in the core needs checking or sandboxing |
