# 012: Which boot path and toolchain?

- **Status:** Implemented (PR #84, 2026-12-06)
- **Kind:** research · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (judged against [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md); constrained by [ADR 0004](../../adr/0004-privilege-model.md)) · **Decides:** ADR 0005 (boot path and toolchain)
- **Issue:** #4, the chunk issue (the pull request closes it)
- **Estimated size:** about 700 changed lines of documents and about 400 lines of spike code (estimates, not limits)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

The question: how does the core (ring 0, EL1, S-mode, [ADR 0004](../../adr/0004-privilege-model.md)) get control on x86_64, aarch64 and riscv64, and with which compiler targets, channel, linker scripts and image format is it built? M2 (boot skeleton) cannot start without it, and #6 and #7 inherit what firmware hands over. The chunk produces a cited research note, a small spike on aarch64 and riscv64 that runs the points ADR 0004 deferred here, and ADR 0005.

## 2. Goals and non-goals

**Goals:** each boot option assessed per architecture against ADR 0003's goal roles, scenarios S1 to S4 and trusted roles A to D; the toolchain questions answered (§4.2); every item ADR 0003, ADR 0004 and [open-questions.md](../../research/open-questions.md) assign to #4 answered or deferred with a reason and a named chunk (§4.4); a decision.

**Non-goals:**

- kernel code, the call ABI (#6), the shim (#7), the `unsafe` policy and test strategy (#5), the crate layout (#8). *(main session's call)* The decision names what the boot path needs from the crate layout and the test strategy, and leaves their choice to #8 and #5;
- extending the spike runner: *decided by the maintainer (2026-12-06):* the spike uses the runner as it is (`-kernel`, and the allowlisted flags in [xtask/src/spike/metadata.rs](../../../xtask/src/spike/metadata.rs), which include `-smp`, `-bios`, `secure`, `gic-version`, `aia`). *Decided by the maintainer (2026-12-06):* no Limine or UEFI image is booted by hand either. Bootloader claims come from the bootloader's protocol documents and licence file, and from the boots already measured ([dev-environment §2](../../research/dev-environment.md): QEMU's EDK2 and OpenSBI images); "Limine boots here" is marked unverified, and ADR 0005 says which M2 chunk verifies it and what the fallback is. A flag or machine key the runner lacks is recorded as a limit;
- real-hardware research per board: *decided by the maintainer (2026-12-06):* the note covers what the standard firmware interfaces (UEFI, devicetree and ACPI, SBI) guarantee and labels each statement about a known board (Raspberry Pi 5, Rockchip and U-Boot, UEFI laptops) an assumption; U-Boot (option D) is assessed only as firmware that could precede the chosen path;
- an x86_64 spike (the runner boots only aarch64 and riscv64); x86_64 boot is researched from manuals, bootloader documents and measured QEMU facts.

## 4. Reference-level design

### 4.1 Options assessed

*(main session's call, from the issue and [toolchain-and-boot](../../research/toolchain-and-boot.md))* The note assesses at least, per architecture:

- **A. Limine** (one boot protocol for the three architectures, per its documentation): licence, versions, protocol, what it hands over, how an image is built and booted under QEMU.
- **B. UEFI directly:** the core is a UEFI application or is loaded by a small own stub, using the EDK2 images QEMU ships ([dev-environment §2](../../research/dev-environment.md)).
- **C. Bare ELF with firmware and QEMU `-kernel`:** what the spikes already use; on riscv64 with OpenSBI as M-mode firmware. Assessed as the test-boot path, and for real hardware where it applies.
- **D. Others,** if the evidence shows one matters (the `bootloader` crate on x86_64, PVH or multiboot2, U-Boot, an own bootloader), with the reason it is dropped.

### 4.2 The research note: `docs/research/boot-path.md`

| Part | Sub-questions | Read first | Evidence that settles it |
|---|---|---|---|
| Bootloader per architecture | Licence and its fit with ADR 0001's licence; supported architectures and firmware under QEMU (UEFI on aarch64 and riscv64); what it hands over (memory map, hardware description, modules, framebuffer, SMP info); how a guest kernel ELF is loaded as a module; maintenance state | toolchain-and-boot; dev-environment §2; the bootloaders' own protocol documents | A cited primary document per claim; a QEMU command logged for each "boots here" claim |
| Hardware description and firmware handover | ACPI or devicetree per architecture; what firmware hands over; whether firmware turns the IOMMU on (goals-and-hardware §3.2, §3.5); whether EDK2's x86_64 image uses SMM (§1) | goals-and-hardware; `reference/text/` (`acpi`, `devicetree`, `uefi`, `riscv-sbi`) | A cited section or a logged dump of the realised machine ([lesson spikes-3](../../lessons/spikes.md)) |
| Targets and channel | Target triples; stable or nightly (*decided by the maintainer, 2026-12-06:* stable is a preference, not a requirement: nightly is allowed where it clearly pays, the note names each nightly feature with its tracking issue, and the ADR picks stable unless a named feature is needed, pinning a nightly date if so); `build-std` or the prebuilt `core`; code model and relocation for a higher-half kernel; what the spike code needs | dev-environment (toolchain, `build-std`, `llvm-tools`) | `rustc` documentation and a command run; each nightly feature named with its tracking issue |
| Linker scripts and images | Link address and layout per architecture and bootloader; raw image from ELF; disk image assembly on a Mac without a Linux loop device; what `cargo xtask` must run | dev-environment (image tools) | A cited document or a command run |
| Fit | Each option against S1 to S4, role 2 and the trusted roles A to D; the cost of changing the choice later | the parts above | Cited, or labelled reasoning |

### 4.3 The spike: `spikes/boot-path/`

*(main session's call)* Started from [`spikes/entry-state/`](../../../spikes/entry-state/README.md) and [`spikes/privilege-model/`](../../../spikes/privilege-model/README.md). It runs the points ADR 0004 and the note [privilege-model](../../research/privilege-model/5-what-qemu-runs.md) §5 assign to #4, on the runner as it is:

1. **aarch64, entered from EL2:** `-M virt,virtualization=on,gic-version=3` (amended: without `gic-version`, QEMU 11.1.3 realises a GICv3 under HVF and a GICv2 under TCG, and HVF refuses `gic-version=2`; ADR 0003 requires GICv3; log, 2026-12-06, the GIC-per-accelerator entry): the entry code reads `CurrentEL` (EL2), configures `HCR_EL2` and `CNTHCTL_EL2`, drops to EL1 with `eret` and leaves an EL2 stub (the boot path of boards that start at EL2, [ADR 0004](../../adr/0004-privilege-model.md) decision 5). At EL1 the check shows (a) that the stub took an `hvc`, and (b) that EL1 takes a physical timer interrupt, which depends on the EL2 configuration; (b) is cut before (a). Under TCG, and under HVF if it starts ([lesson spikes-4](../../lessons/spikes.md): each option is named by a Cargo feature and the run checks the exception level it is in). *(main session's call)*
2. **riscv64, timer:** `-bios default`: the core probes with `sbi_probe_extension` (`riscv-sbi` 3.0 §4.4), arms a timer through SBI `TIME` and takes the interrupt, in one run with `-cpu rv64,sstc=false,h=false` (SBI is the only path) and one with `sstc=true,h=false`, where it also arms `stimecmp` directly. *(main session's call)* The default CPU's setting is not relied on ([lesson spikes-4](../../lessons/spikes.md)); each run checks the `sstc` state it reads from the realised machine, and fails if the realised machine has the H extension (QEMU 11.1.3's default `rv64` has it, found while writing the note; log, 2026-12-06). The H extension is off in both runs: a core in HS-mode on a CPU with `h=true` is not run here and is deferred (§4.4).
3. **riscv64, second hart and inter-processor interrupt:** `-smp 2` (with `h=false`): the core starts a hart through SBI `HSM` and sends it an inter-processor interrupt through SBI `IPI`, and the hart reports it received it. *(main session's call)* The SSWI/ACLINT path and AIA (`aia=`) are not run; the note covers them from documents.

Cut order, first cut first: check 3, then check 1, then check 2 (check 2 is the last kept: ADR 0003 leaves the riscv64 timer open). Each cut is logged and states what it does not set up ([lesson spikes-2](../../lessons/spikes.md)). Each run's command and output go in `log.md`. Over about 400 lines of Rust and assembly is a reason to cut, not to continue. It stays in the repository after the chunk. *(main session's call)*

### 4.4 Items assigned to #4

The note answers or defers, with a reason and a named chunk, each of: open-questions row 2's list (Limine or another bootloader, target triples, stable or nightly, linker scripts, images, whether firmware turns the IOMMU on, ACPI or devicetree, what firmware hands over, SMM in the x86_64 EDK2 image, riscv64 timer and inter-processor interrupts); the assignments-table rows naming #4 (*DMA and the IOMMU*, *Calls, events and interrupt delivery*, *Alike cores and memory*, *Authority at boot*, §3.4 and §3.5 riscv64 timer and inter-processor interrupts); the four firmware points ADR 0004 deferred (Intel dual-monitor SMM setup, AMD SMMLOCK, `SCR_EL3.HCE`, vendor riscv64 delegation); aarch64 A entered from EL2 (check 1); and riscv64 with the core in HS-mode on a CPU with the H extension ([ADR 0004](../../adr/0004-privilege-model.md) decision 5), which the spike does not run and the note defers to the first chunk that boots riscv64 in M2, with the reason. *(main session's call)*

### 4.5 Decision criteria

*(main session's call)* In this order: (1) whether the option rules out a role-2 goal or a scenario of ADR 0003, and what is given up; (2) whether M2's exit (one binary boots on all three architectures under QEMU and is tested headless in CI) and M4's demonstrations can be met with it on each architecture; (3) what the core must trust beyond ADR 0003's roles A to D; (4) simplicity and licence fit, since role 1 is learning. The decision may differ per architecture if the note states what the shared core can assume across them: *(main session's call)* M2's "one binary" is read as one source tree with one boot-information structure the core consumes, not one boot protocol on every architecture.

### 4.6 ADR 0005

Records the decision, the options given up and why, the targets and channel, and what the decision means for ADR 0003's scenarios and ADR 0004's constraints. It MUST NOT amend ADR 0002 (the `unsafe` policy, #5) or make a virtualization feature required. If the evidence needs either, the chunk stops and asks the maintainer.

## 5. Requirements

- **012-R1** The note MUST cover options A, B and C for each of x86_64, aarch64 and riscv64, and each claim MUST cite a source or a logged command, or be marked unverified or reasoning.
- **012-R2** The note MUST answer the toolchain questions of §4.2 (targets, channel, linker scripts, images), naming each nightly feature it relies on, if any.
- **012-R3** The note MUST answer or defer each item of §4.4, with a reason and a named chunk.
- **012-R4** The note MUST assess each option against S1 to S4, role 2 and ADR 0003's trusted roles.
- **012-R5** The spike MUST run §4.3's checks 1 to 3 or log why a check cannot run, and its `README.md` MUST say what each run showed and what it does not set up.
- **012-R6** Every "measured here" claim MUST point to a `log.md` entry with the command and output.
- **012-R7** ADR 0005 MUST be `Accepted` in the same pull request, `docs/adr/README.md` MUST list it, and `open-questions.md` row 2 and the assignments-table rows naming #4 MUST say what it settled. The roadmap changes only if an M-goal changes.
- **012-R8** The spike MUST follow [spikes/README](../../../spikes/README.md) (own directory with a README, `cargo xtask spike check` passes, no code copied from other projects), and no file under `xtask/` changes.

## 6. Cross-cutting concerns

- **`unsafe`:** spike code only (inline assembly, system registers, SBI calls), as [ADR 0002](../../adr/0002-unsafe-policy-undecided.md) allows. The ADR sets no `unsafe` policy.
- **Privilege and trust boundaries:** the boot path is trusted role A (and may add B and C): the note says which each option adds.
- **Architecture portability:** the note's main output: what is shared (a boot-information structure the core consumes) and what is per architecture.
- **Concurrency and memory ordering:** the spike starts a second hart on riscv64; the note says how secondary cores are brought up per architecture. No ordering claim beyond that.
- **Interfaces and ABI:** none frozen. The boot handover (registers, structures) is an interface between boot code and the core; the ADR says whether it is the bootloader's or our own.
- **Goals and scenarios (ADR 0003):** each option is assessed (§4.2, Fit); the ADR follows the "rules out" rule.
- **Hardware and specification assumptions:** manuals in `reference/text/`, cited by id, version and section ([reference/README](../../../reference/README.md#citing-a-specification)); bootloader documents cited by version; QEMU at the version `cargo xtask doctor` reports.
- **Testing level:** QEMU only; no CI change (the spike is built, not run, by `cargo xtask ci`). No real hardware.
- **Performance:** none measured.
- **Documentation:** the note, the ADR, the spike README, updates to the three indexes.
- **Policy changes:** none.

## 7. Alternatives considered

- **Note only.** Rejected by the maintainer: the deferred points are cheap to run and otherwise stay unverified.
- **Spike plus a runner extension, to boot a Limine or UEFI image.** Rejected by the maintainer (2026-12-06): it changes a CI-enforced tool and widens the chunk; a later chunk (M2's build and run tooling) can do it.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 012-R1 to R4 | Review (`review-sources`, `review-spec`) of the note against its sources |
| 012-R5 | `cargo xtask spike run boot-path` output, logged |
| 012-R6 | `review-docs` and lesson docs-3 |
| 012-R7 | ADR and index diffs; `cargo xtask check-docs` |
| 012-R8 | `cargo xtask spike check`, `cargo xtask ci`, `git diff --stat` shows nothing under `xtask/` |

## 9. Done when

- [x] Note, spike, ADR 0005 and index updates are in the chunk's pull request (#84), merged on the go-ahead (pending: the merge).
- [x] `cargo xtask ci` passes (exit 0 at 50b444c; log.md, final spike runs entry, and the PR).
- [x] M2 can start from the ADR (ADR 0005 decisions 1 to 9): it names the bootloader or boot path, targets, channel and image steps per architecture.

## 10. Open questions

None. Decided by the maintainer in the grill (2026-12-06): see §2 (hand boots and real hardware) and §4.2 (channel).

## 11. Prior art and sources

Starting points, to be verified: Limine's protocol and licence; the UEFI, ACPI and devicetree specifications and the RISC-V SBI in `reference/text/`; OpenSBI; EDK2 for QEMU. Never code copied from other projects (ADR 0001).
