# ADR 0003: Goals, reference scenarios and minimum hardware

Status: Amended (2026-12-08) by [ADR 0008](0008-riscv64-atomics.md), which adds the A extension to the riscv64 minimum. Accepted (2026-12-04), in [M1.7](../chunks/005-goals-hardware-baseline/spec.md). Evidence and sources: [`goals-and-hardware/`](../research/goals-and-hardware/README.md) ("the note" below).

## Context

The project builds an exokernel, library OSes or other kernels on it, and an interposition point. Before the privilege model ([#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3)), the boot stack ([#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4)), the testing and `unsafe` policy ([#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5)) and the interface ([#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6)) are chosen, they need fixed goals to be judged against, a stated minimum CPU per architecture, and a statement of what any design has to trust.

## Decision

**Goal roles.**

1. **Optimized for now:** experimenting with the exokernel, library OSes, other kernels and the interposition point; learning. The maintainer can explain how the code works.
2. **Not to be ruled out:** production use, hostile guests, performance on real multicore hardware, where hardware is heading.
3. **Tie-break:** experimentation wins, but closes off nothing in role 2 without an ADR saying what is given up and why.

**Reference scenarios**, used as tests of a design, not features the project commits to build. They pull against each other on purpose (the note, §4, "Where the scenarios conflict").

- **S1, kernel lab:** two very different guest kernels run side by side; one keeps crashing or misbehaving without affecting the other.
- **S2, record and replay:** one guest's run is recorded and replayed with the same behaviour, to track down a bug.
- **S3, fast server:** one guest drives a network card with as little core involvement as possible, on several CPU cores.
- **S4, untrusted tenants:** guests actively hostile to each other share a machine, including one of its devices.

**Real hardware.** The design targets real machines and runs only on QEMU for now. No board or date is committed, and no target hardware is assumed to be owned. What QEMU cannot show is marked unverified.

**What M4 must show,** on one CPU core, tested automatically on all three architectures under QEMU:

- two meaningfully different guest designs run at once;
- the hardware blocks each from reading or writing the other's memory, except what is explicitly shared;
- the core takes the CPU back from a guest that loops forever;
- they exchange a typed message using only permissions they were given;
- one guest's crash leaves the other running.

Multicore, forced revocation of memory and shared devices are designed for, not demonstrated. This chooses no CPU mode (#3) and does not stop a guest from isolating its own programs with the compiler.

**Not attempted,** until a later ADR says otherwise: 32-bit; compatibility with existing software in the core (a guest or a layer above may provide it); stable interfaces; a daily-use desktop; a commitment to formal verification or security certification (the design tries not to rule verification out); defence against physical attacks. Confidential computing, full virtual machines and GPUs or accelerators stay open options.

**Minimum CPU rule.** A recent feature is required when it makes the core simpler or safer, or keeps a role-2 option open, and only if (a) it works in a QEMU setup this project can run, on the M4 Pro or in CI (TCG counts), and (b) processors that can be bought have it from at least two independent vendors outside server hardware (desktop, laptop, phone, development board or other), on each architecture that requires it. For x86_64 that means Intel and AMD; on aarch64 and riscv64, independent means two SoC vendors, even if they license the same core designs. A server-only or single-vendor feature stays optional. A required feature is *provisional* when its QEMU check is documentation only, or when it is a device or timer QEMU provides that no code of ours has programmed; it stays so until the chunk the note names exercises it. A CPU feature or mode that QEMU's realised CPU or generated devicetree reports present counts as measured, as does a property the architecture manual makes mandatory for such a mode. This differs from the M1.7 spec (§4.2), which makes only documentation-only checks provisional: it adds unprogrammed devices and timers, and it reads a property the manual makes mandatory for a measured mode as covered by that measurement, which the spec does not address (the note, §3.1). The shared design depends on no feature unless each architecture has it or a stated alternative.

**Minimum CPU** (the note, §3.5; each feature sourced in §3.2 to §3.4):

| Architecture | Required | Required, provisional | Optional, worth naming |
|---|---|---|---|
| x86_64 | long mode with 4-level paging; NX; SMEP and SMAP | the local APIC timer; the I/O APIC and MSI delivery; an IOMMU (VT-d or AMD-Vi) | 1 GB pages, UMIP, PKU, RDRAND and RDSEED; invariant TSC, TSC-deadline, PCID, INVPCID, CET, PKS, LASS; x2APIC, interrupt remapping, LA57 |
| aarch64 | AArch64 at EL1 and EL0; a 48-bit virtual address space; execute-never and privileged execute-never | GICv3 with its system-register CPU interface; the generic timer; PAN | VHE, LSE, the GIC ITS, MTE; SMMUv3, PAuth, BTI, LPA2, GCS |
| riscv64 | RV64 with S- and U-mode, the core in S-mode on M-mode SBI firmware; Sv39 with the R, W and X bits, SUM and MXR | the machine timer and its `timebase-frequency`; a PLIC | Sv48, Svpbmt, Sscofpmf; Sstc, Svinval, Svnapot, ACLINT SSWI, AIA, the RISC-V IOMMU, Zicfiss, Zicfilp, Ssnpm |

Virtualization features (VMX with EPT, SVM with nested paging, EL2 with stage 2, the H extension) are required on no architecture; they are assessed for each option of #3. The weaker evidence is stated, not hidden:

- AMD's SMEP and SMAP rest on third-party CPUID dumps, and its I/O APIC and MSI delivery on its manual and one laptop's boot log. How the core calibrates its timer on an AMD client machine is open, for the first chunk that takes a timer interrupt.
- On aarch64, execute-never and the 48-bit address space rest on the architecture manual, not product sources; whether products implement the 4 KB translation granule was not checked.
- Requiring GICv3 excludes the Raspberry Pi 5, and Apple M1 and M2 running bare-metal (later Apple chips were not checked).
- Requiring a PLIC excludes the SpacemiT K3, the one part found with RVA23, the H extension, AIA and an IOMMU. The PLIC is revisited when AIA has a second vendor.
- How riscv64 arms its timer and sends inter-processor interrupts (Sstc, SBI TIME, SBI IPI, ACLINT or IMSIC) is not settled: no product source names the SBI extensions vendor firmware implements. The shared design depends on "arm a timer on this core" and "interrupt core N", chosen at boot; the boot stack is #4's.

What the shared design may depend on, and what it may not, is the note's §3.5 table. In particular it may not assume an IOMMU, which is optional on aarch64 and riscv64, or interrupts a device cannot forge, which are optional on all three.

**Trusted components**, stated as roles that hold whatever boot path #4 chooses (the note, §1; examples there):

- **A. Boot code that ran before the core:** trusted for the memory map, hardware description and machine state it hands over.
- **B. Code that stays resident with more privilege than the core** (for example SMM on x86_64, EL3 firmware on aarch64, M-mode SBI firmware on riscv64): trusted for everything, since it can read or change any state the core relies on, and its running time is invisible to the core.
- **C. Firmware services the core calls** (for example UEFI runtime services, ACPI AML, PSCI, SBI): trusted for what they touch.
- **D. Other processors and code below the instruction set** (for example microcode, and the AMD Secure Processor): trusted with the hardware.

So no isolation the core offers guests, S4's included, can exclude these roles, and no recording, S2's included, can see time spent in role B.

**How later work uses this ADR.** A design that **rules out** a role-2 goal or a reference scenario needs a new ADR saying what is given up and why. A design that **hinders** one states the reason in its spec. This applies to a chunk's own ADR as well as its spec.

## Consequences

- Specs for later chunks are checked against the goal roles and S1 to S4, through the spec template and the spec conformance review item in [CONTRIBUTING.md](../../CONTRIBUTING.md).
- The provisional features are confirmed or dropped by the chunks the note names; dropping a required feature, or making an optional one required, supersedes this ADR.
- The options for #3, #4, #5, #6 and [#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7) are in the note's §4 and §5. Where the evidence leans, the note says so; this ADR decides none of them.
- [ADR 0002](0002-unsafe-policy-undecided.md) stands: this ADR sets no `unsafe` or testing policy. *(Annotation, 2026-12-06: [ADR 0006](0006-test-strategy-and-unsafe-policy.md) has since superseded ADR 0002 and set the policy.)*
