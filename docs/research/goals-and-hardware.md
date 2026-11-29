# Goals and hardware baseline

Status: Draft (2026-11-29). Reference: not a decision.

> **Provenance.** Written on 2026-11-29 from primary sources: the specifications in [`reference/text/`](../../reference/README.md) (cited by document id, version and section), vendor and project documentation (cited by URL), and read-only QEMU 11.1.3 queries run on the maintainer's M4 Pro (each marked "measured here", with the command and output in the [M1.7 log](../chunks/m1.7-goals-hardware-baseline/log.md)). The goals, scenarios, M4 demonstration and exclusions in §1 are decisions made with the maintainer, stated here as "decided for this project". Statements of what a design must do that follow from those decisions, rather than from a source, are labelled *reasoning*. Nothing is taken from the seed conversation without an independent source.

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

Whatever boot path M1.2 chooses, code below the core falls into the roles below. Code in a role can read or change state the core relies on, so the core's guarantees to guests (isolation, preemption, crash containment) hold only if that code behaves; this is what "trusted" means here. Examples are named to show each role exists; which firmware and loader the project uses is M1.2's choice, and which CPU mode the core runs in is M1.1's.

| Role | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| **A. Boot code that ran before the core.** Builds the initial machine state, loads the core image and hands over the memory map and hardware description. Trusted for what it hands over; gone after hand-off unless it also fills role B or C. | UEFI firmware and an OS loader: after a successful `ExitBootServices()`, boot services are terminated and the loader is responsible for the system (`uefi` 2.11, §2.1.3 "UEFI OS Loaders"). Under QEMU, EDK2 (dev-environment [§2](dev-environment.md#firmware-and-smoke-boots)). | The same UEFI hand-off where UEFI is used (`uefi` 2.11, §2.1.3); before it, Trusted Firmware-A's cold-boot stages BL1 and BL2 ([TF-A firmware design, §5.4.1 "Cold boot"](https://tf-a.docs.trustedfirmware.org/en/latest/design/firmware-design.html), read 2026-11-29, release not stated on the page). | M-mode firmware, which starts the next stage in S-mode: OpenSBI under QEMU reports `Domain0 Next Mode : S-mode` (measured here, log "OpenSBI banner"); optionally a UEFI loader after it (EDK2 on riscv64, dev-environment [§2](dev-environment.md#firmware-and-smoke-boots)). |
| **B. Resident code with more privilege than the core,** which stays after boot and can run without the core's consent. | System Management Mode: entered only by an SMI, a nonmaskable interrupt independent of the OS's interrupt handling; runs firmware in a separate address space (SMRAM) "transparently to the operating system", with all interrupts disabled, then resumes the interrupted code with `RSM` (`intel-sdm` 325462-093, Vol. 3C §34.1, §34.2). QEMU's q35 machine has an `smm` property (measured here, log "QEMU machine properties"); whether the EDK2 image uses SMM was not checked. | EL3 runtime firmware: in TF-A, BL31 is the EL3 runtime software, which checks each SMC against the SMC Calling Convention before dispatching it and initializes runtime services including PSCI; as Secure Monitor it switches between the normal world (EL1/EL2) and a Secure-EL1 payload (BL32) "in response to SMCs" ([TF-A firmware design, §5.4.1.5, §5.4.2, §5.4.6](https://tf-a.docs.trustedfirmware.org/en/latest/design/firmware-design.html)). If the core runs at EL1, whatever holds EL2 is also in this role; that EL2 controls EL1 is from the Arm ARM and is unverified here (`arm-arm` is not in `reference/text/`, and the Arm documentation page returned no readable text on 2026-11-29). | The M-mode SBI implementation ("platform runtime firmware executing in machine-mode", `riscv-sbi` 3.0, Chapter 1). M-mode "has the highest privileges", and code in it "is usually inherently trusted" (`riscv-isa-manual` 20261127, Vol. II §1.2); it is "the first mode entered at reset" and can implement features "too difficult or expensive to implement in hardware directly" (Vol. II, Chapter 3). PMP lets M-mode hide regions from S and U modes (Vol. II §3.7): under QEMU, OpenSBI v1.8.1's own regions and the CLINT (at `0x2000000` in the devicetree) are listed `S/U: ()` (measured here, log "OpenSBI banner"). |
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
