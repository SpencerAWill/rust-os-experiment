# Open questions

Status: Reference: not a decision (2026-11-17); amended by [M1.7](../chunks/m1.7-goals-hardware-baseline/spec.md) (2026-12-04), which widened rows 1 to 5 and added the assignments below. The questions M1 answers, most blocking first. Each maps to a research chunk, a chunk issue in the [M1 milestone](https://github.com/SpencerAWill/rust-os-experiment/milestones) (goals in the [roadmap](../roadmap.md)).

| # | Question | Blocks | Chunk |
|---|---|---|---|
| 1 | **Where does each part run?** Exokernel in kernel mode (ring 0, EL1, S-mode) with the "microkernels" as user-mode library OSes that ask it for every mapping; or exokernel on the virtualization extensions (VMX root, EL2, HS-mode) with microkernels in guest kernel mode. For each: what each architecture offers, what QEMU on an M4 Pro supports (HVF and nested virtualization; TCG for x86_64 and riscv64), and what a microkernel can then still do itself ; also which of the [goals-and-hardware](goals-and-hardware.md) §4 options each mode allows: virtualization-delivered interrupts, second-stage translation (*physical names*), virtualization exits for interposition, and which firmware calls the core can intercept (*authority at boot*) | Everything below | M1.1 |
| 2 | **Boot path and toolchain.** Limine or another bootloader (licence, architectures, firmware needed under QEMU); target triples; stable or nightly; linker scripts; how images are built ; also, from goals-and-hardware: whether firmware turns the IOMMU on, ACPI or devicetree, what firmware hands over at boot, whether the x86_64 EDK2 image uses SMM (§1), and how riscv64 arms its timer and sends inter-processor interrupts (Sstc, SBI TIME and IPI, ACLINT or IMSIC; §3.4, §3.5) | M2 | M1.2 |
| 3 | **How kernel code is tested and debugged**, and the **`unsafe` policy**: what runs on the host, what under QEMU in CI, which QEMU machines, GDB and serial; where `unsafe` may live and how it is checked ; also goals-and-hardware §5's questions (which logic runs as host tests, QEMU record and replay for repeatable runs, TCG plugins, verification tools) and how concurrent code and failure paths are tested | M2, all code | M1.3 |
| 4 | **The exokernel interface.** Which resources it multiplexes (frames, cores or time slices, interrupts, devices and DMA), how capabilities are represented and revoked, the call ABI per architecture, the shared event page or ring ; also the goals-and-hardware §4 entries whose "who decides" names M1.4, listed below, and the nine *Interposition* questions | M3 | M1.4 |
| 5 | **The shim.** Inside the exokernel at the trap boundary, or a separate layer below it; which first feature (replay, fault injection, firewall) and what it needs from questions 1 and 4 ; also where the shim sits relative to the *Interposition* options of goals-and-hardware §4 | M5 | M1.5 |
| 6 | **Crate layout.** How the exokernel, the shared ABI, two kernels, the shim and spikes are organized for several binaries and targets | M2 | M1.6 |

Questions deliberately later: drivers on real hardware, the `std` port, compatibility adapters ([compatibility.md](compatibility.md)), and performance comparisons with Linux (the conversation's speedup estimates, 2x to 100x for I/O and latency-bound work, have no source and are not recorded as expectations).

## Assigned by M1.7

Every §4 entry and every other open question in [goals-and-hardware.md](goals-and-hardware.md), with who answers it. M2 to M4 depend only on M1 chunks already above, so no new M1 chunk was proposed. A later milestone named here is where the work is built or tested, not where the choice is made.

| Question in goals-and-hardware | Answered by |
|---|---|
| §4 *Multicore structure* | M1.4 (cores or time slices); M1.3 (testing concurrent code); built in M3 |
| §4 *DMA and the IOMMU* | M1.4; M1.2 (firmware and the IOMMU); hardware checks in M3 or later |
| §4 *Revocation* | M1.4 (representation and revocation); built in M3 |
| §4 *Calls, events and interrupt delivery* | M1.4 (call ABI, event page or ring); M1.1 (virtualization-delivered interrupts); M1.2 (SBI firmware); first timer interrupt in M4 |
| §4 *Leakage and interference* | M1.4 (resources multiplexed, frame colour); built in M3 and M4; measurement needs hardware, after M4 (no chunk scheduled) |
| §4 *Alike cores and memory, and newer protection features* | M1.1 (core mode and saved state); M1.4 (typed cores and frames); M1.2 (ACPI or devicetree); using a newer feature needs a later ADR |
| §4 *Accounting of kernel memory and CPU time* | M1.4; built in M3 and M4 |
| §4 *Device sharing* | M1.4 (unit and naming of devices); built in M3 or M4; hardware isolation checked after M4 |
| §4 *Authority at boot* | M1.2 (boot stack); M1.1 (interceptable firmware calls); M1.4 (capabilities); built in M3 |
| §4 *Failure and restart* | M1.4 (fault delivery, restart); M1.3 (testing failure paths); built in M3, shown in M4 |
| §4 *Physical names visible to guests* | M1.4 (how frames are named); M1.1 (whether second-stage translation exists) |
| §4 *Interposition*, questions 1 to 9 | M1.4; M1.1 (whether virtualization exits exist); M1.5 (shim placement, first feature); built in M5 |
| §4 *Where the scenarios conflict* | each design chunk, through ADR 0003's rule for later work |
| §3.2: the timer calibration reference on AMD client machines | the first chunk that runs on an AMD machine (QEMU's q35 offers an HPET and PIT, so M4 does not depend on it) |
| §3.2: SVM guests under TCG | M1.1, if it chooses an option that runs guests with SVM |
| §3.4, §3.5: riscv64 timer and inter-processor interrupts | M1.2 |
| §3.5: the provisional required features | the chunk §3.5 names for each, M4 at the latest for the timers and the aarch64 and riscv64 interrupt controllers; x86_64's I/O APIC and MSI delivery wait for the first chunk that takes a device interrupt, not yet scheduled |
| §3.5: which first board, and whether it can be bought | when a board is chosen; no milestone yet |
| §5: questions left for M1.3 | M1.3 |
| §6: the five experiments | none scheduled; an experiment becomes an issue when proposed |
