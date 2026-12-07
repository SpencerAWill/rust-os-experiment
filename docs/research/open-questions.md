# Open questions

Status: Reference: not a decision (2026-11-17); amended by [M1.7](../chunks/005-goals-hardware-baseline/spec.md) (2026-12-04), which widened rows 1 to 5 and added the assignments below, and by [ADR 0004](../adr/0004-privilege-model.md) and [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (both 2026-12-06). The questions M1 answers, most blocking first. Each maps to a research chunk, a chunk issue in the [M1 milestone](https://github.com/SpencerAWill/rust-os-experiment/milestones) (goals in the [roadmap](../roadmap.md)).

| # | Question | Blocks | Chunk |
|---|---|---|---|
| 1 | **Where does each part run?** Exokernel in kernel mode (ring 0, EL1, S-mode) with the "microkernels" as user-mode library OSes that ask it for every mapping; or exokernel on the virtualization extensions (VMX root, EL2, HS-mode) with microkernels in guest kernel mode. For each: what each architecture offers, what QEMU on an M4 Pro supports (HVF and nested virtualization; TCG for x86_64 and riscv64), and what a microkernel can then still do itself; also which of the [goals-and-hardware](goals-and-hardware.md) §4 options each mode allows: virtualization-delivered interrupts, second-stage translation (*physical names*), virtualization exits for interposition, and which firmware calls the core can intercept (*authority at boot*) | Everything below | [#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3), settled by [ADR 0004](../adr/0004-privilege-model.md): the core in kernel mode, guests in user mode, on all three architectures; the note is [privilege-model](privilege-model.md) |
| 2 | **Boot path and toolchain.** Limine or another bootloader (licence, architectures, firmware needed under QEMU); target triples; stable or nightly; linker scripts; how images are built; also, from goals-and-hardware: whether firmware turns the IOMMU on, ACPI or devicetree, what firmware hands over at boot, whether the x86_64 EDK2 image uses SMM (§1), and how riscv64 arms its timer and sends inter-processor interrupts (Sstc, SBI TIME and IPI, ACLINT or IMSIC; §3.4, §3.5) | M2 | [#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4), settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (Accepted 2026-12-06): a core-owned boot-information structure; a bare ELF under QEMU on aarch64 and riscv64, Limine on x86_64 with UEFI directly as the fallback; stable Rust and bare-metal targets; "Limine boots here" is verified by M2's build-and-run tooling chunk |
| 3 | **How kernel code is tested and debugged**, and the **`unsafe` policy**: what runs on the host, what under QEMU in CI, which QEMU machines, GDB and serial; where `unsafe` may live and how it is checked; also goals-and-hardware §5's questions (which logic runs as host tests, QEMU record and replay for repeatable runs, TCG plugins, verification tools) and how concurrent code and failure paths are tested | M2, all code | [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5) |
| 4 | **The exokernel interface.** Which resources it multiplexes (frames, cores or time slices, interrupts, devices and DMA), how capabilities are represented and revoked, the call ABI per architecture, the shared event page or ring; also the goals-and-hardware §4 entries whose "who decides" names [#6](https://github.com/SpencerAWill/rust-os-experiment/issues/6), listed below, and the nine *Interposition* questions | M3 | #6 |
| 5 | **The shim.** Inside the exokernel at the trap boundary, or a separate layer below it; which first feature (replay, fault injection, firewall) and what it needs from questions 1 and 4; also where the shim sits relative to the *Interposition* options of goals-and-hardware §4 | M5 | [#7](https://github.com/SpencerAWill/rust-os-experiment/issues/7) |
| 6 | **Crate layout.** How the exokernel, the shared ABI, two kernels, the shim and spikes are organized for several binaries and targets | M2 | [#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8) |

Questions deliberately later: drivers on real hardware, the `std` port, compatibility adapters ([compatibility.md](compatibility.md)), and performance comparisons with Linux (the conversation's speedup estimates, 2x to 100x for I/O and latency-bound work, have no source and are not recorded as expectations).

## Assigned by M1.7

Every §4 entry and every other open question in [goals-and-hardware.md](goals-and-hardware.md), with who answers it. M2 to M4 depend only on M1 chunks already above, so no new M1 chunk was proposed. A later milestone named here is where the work is built or tested, not where the choice is made.

| Question in goals-and-hardware | Answered by |
|---|---|
| §4 *Multicore structure* | #6 (cores or time slices); #5 (testing concurrent code); built in M3 |
| §4 *DMA and the IOMMU* | #6; #4, settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (the standards, Limine and QEMU; real firmware needs a board); hardware checks in M3 or later |
| §4 *Revocation* | #6 (representation and revocation); built in M3 |
| §4 *Calls, events and interrupt delivery* | #6 (call ABI, event page or ring); #3, settled by [ADR 0004](../adr/0004-privilege-model.md) (virtualization-delivered interrupts exist only under option B, so they are not available under the chosen option A); #4, settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (SBI firmware); first timer interrupt in M4 |
| §4 *Leakage and interference* | #6 (resources multiplexed, frame colour); built in M3 and M4; measurement needs hardware, after M4 (no chunk scheduled) |
| §4 *Alike cores and memory, and newer protection features* | #3, settled by [ADR 0004](../adr/0004-privilege-model.md) (core in kernel mode; state saved per guest is in the note, §7.3); #6 (typed cores and frames); #4, settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (ACPI or devicetree); using a newer feature needs a later ADR |
| §4 *Accounting of kernel memory and CPU time* | #6; built in M3 and M4 |
| §4 *Device sharing* | #6 (unit and naming of devices); built in M3 or M4; hardware isolation checked after M4 |
| §4 *Authority at boot* | #4, settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (boot stack and the four firmware points: answered from the manuals, firmware practice deferred to boards); #3, settled by [ADR 0004](../adr/0004-privilege-model.md) (guests reach firmware only through the core; four firmware points deferred to #4); #6 (capabilities); built in M3 |
| §4 *Failure and restart* | #6 (fault delivery, restart); #5 (testing failure paths); built in M3, shown in M4 |
| §4 *Physical names visible to guests* | #6 (how frames are named); #3, settled by [ADR 0004](../adr/0004-privilege-model.md) (it does not exist under the chosen option A) |
| §4 *Interposition*, questions 1 to 9 | #6; #3, settled by [ADR 0004](../adr/0004-privilege-model.md) (they do not exist under the chosen option A); #7 (shim placement, first feature); built in M5 |
| §4 *Where the scenarios conflict* | each design chunk, through ADR 0003's rule for later work |
| §3.2: the timer calibration reference on AMD client machines | the first chunk that runs on an AMD machine (QEMU's q35 offers an HPET and PIT, so M4 does not depend on it) |
| §3.2: SVM guests under TCG | #3 chose an option that runs no guest with SVM ([ADR 0004](../adr/0004-privilege-model.md)); the chunk that adds option B on x86_64 runs an SVM guest under TCG first |
| §3.4, §3.5: riscv64 timer and inter-processor interrupts | #4, settled by [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (SBI `TIME`, `IPI`, `HSM` and Sstc ran; ACLINT and IMSIC deferred to the first chunk that brings up a second riscv64 hart on them) |
| §3.5: the provisional required features | the chunk §3.5 names for each, M4 at the latest for the timers and the aarch64 and riscv64 interrupt controllers; x86_64's I/O APIC and MSI delivery wait for the first chunk that takes a device interrupt, not yet scheduled |
| §3.5: which first board, and whether it can be bought | when a board is chosen; no milestone yet |
| §5: questions left for #5 | #5 |
| §6: the five experiments | none scheduled; an experiment becomes an issue when proposed |
