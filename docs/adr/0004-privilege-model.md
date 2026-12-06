# ADR 0004: The privilege model

Status: Accepted (2026-12-06), in [chunk 009](../chunks/009-privilege-model/spec.md) ([#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3)). Evidence: [privilege-model.md](../research/privilege-model.md) ("the note" below) and the spike [`spikes/privilege-model/`](../../spikes/privilege-model/README.md).

## In plain words

A processor has levels of privilege. The project's trusted *core* must sit at one of them, and the *guests* (microkernels and library operating systems) below it. There were two choices. **A:** the core runs at the ordinary kernel level, and each guest runs as a user-level program that asks the core for every memory mapping. **B:** the core runs at the extra level processors have for virtual machines, and each guest runs its own kernel inside its own virtual machine.

This ADR chooses **A on x86_64, aarch64 and riscv64**: the core runs in ring 0, at EL1 and in S-mode, and guests run in ring 3, at EL0 and in U-mode. Option B stays possible later as a second kind of guest, on machines that have the hardware for it. Nothing in this choice makes virtualization features required.

## Context

The choice shapes the call ABI ([#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6)), the shim's placement ([#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7)), the boot stack ([#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4)) and all M2 and M3 code. [ADR 0003](0003-goals-and-minimum-hardware.md) fixed the goals it is judged against (role 1, learning; role 2, not ruling out production use, hostile guests, multicore performance and where hardware is heading; scenarios S1 to S4) and made virtualization features optional on every architecture. The note assesses A and B (and variants of B) on each architecture; the spike ran both on aarch64 and riscv64 under QEMU 11.1.3.

## Decision

1. **The core runs in kernel mode and guests in user mode, on all three architectures:** ring 0 and ring 3 on x86_64; EL1 and EL0 on aarch64; S-mode and U-mode on riscv64. The choice does not differ by architecture.
2. **What the shared core may assume** (note §7.3): one stage of address translation, owned by the core; a guest entered in user mode, where it cannot mask the core's timer (on aarch64 the core clears `PSTATE.I` in the saved state on entry: measured); one system-call instruction per architecture as the guest's only way into the core; every fault, interrupt and timer tick reaching the core first; no virtualization feature.
3. **Virtualization features stay optional** (VMX with EPT, SVM with nested paging, EL2 with stage 2, the H extension). This ADR does not amend ADR 0003's minimum-CPU table.
4. **Option B is not given up.** A core in ring 0, EL1 or S-mode can later run guests in VMX non-root operation, at EL1 under its own EL2 or in VS-mode, with one move on aarch64 (the core has to relocate to EL2 first), and none on x86_64 and riscv64 (note §7.1). A later chunk that adds B decides it with its own ADR and tests it first: x86_64 B is untestable here (QEMU's TCG has no VMX, and an SVM guest under TCG is unverified).
5. **Constraints on later chunks** (reasoning, note §7.3):
   - #6: guests call the core by system call (SYSCALL, `SVC`, `ecall` from U-mode), not hypercall; faults and interrupts reach a guest only by an upcall or event, so the ABI defines them from the first version; call numbers and the register convention should not depend on the entry instruction, so a later B guest kind can share the ABI.
   - #7: the shim sits inside the core at the trap boundary, or as a less privileged component the core forwards events to. A layer below the core would need virtualization features and, on aarch64, EL2.
   - #4: on aarch64 boards that start at EL2, the boot path leaves EL2 to a stub or firmware, which the core then trusts; on riscv64 the same core runs in HS-mode on harts with the H extension (the spike's default-CPU run did).

## Consequences

- **Effect on the scenarios** (ADR 0003's rule; note §7.1): no scenario and no role-2 goal is ruled out. S1 (kernel lab) and S4 (untrusted tenants) are helped by containment, though a guest kernel written for kernel mode cannot run unchanged: each guest is a library OS written against the core's interface. S2 (record and replay) is helped: every mapping, fault, interrupt and call enters the core. S3 (fast server) is hindered: each page-table change is a core call and every device interrupt passes the core; a guest can still drive a device through an IOMMU or poll it, as Arrakis and IX did.
- **Given up, until B is added:** direct delivery of interrupts to a guest (APICv, AVIC, GICv4, AIA guest files), hardware translation of guest-physical addresses, virtualization exits as an interposition mechanism (including trapping RDRAND and RDSEED on x86_64), and running full virtual machines. Role 2's "where hardware is heading" is hindered for these, not ruled out.
- **Trust:** on aarch64 the core trusts whatever holds EL2, one more component than under B. ADR 0003's roles A to D hold as written.
- **Evidence limits:** x86_64 A has not run (no core exists); the spike covers one core and one guest on aarch64 and riscv64 and no GIC virtual interface, VHE or multiple harts (spike README). Four firmware points are unverified and deferred to #4 (Intel dual-monitor SMM setup, AMD SMMLOCK, `SCR_EL3.HCE`, vendor riscv64 delegation); SVM guests under TCG are deferred to the chunk that adopts B on x86_64.
- **Cost accepted:** a measured cost of B in prior work (Dune: `getpid` 138 against 895 cycles; a page walk 35.8 against 86.4) is not paid. The cost of A, a core call per mapping, is Xok's and Xen 2003's, and is #6's to reduce by batching (note §6, other systems' numbers).
- [ADR 0002](0002-unsafe-policy-undecided.md) stands: this ADR sets no `unsafe` policy.
