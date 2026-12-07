# ADR 0005: The boot path and toolchain

Status: Accepted (2026-12-06), in [chunk 012](../chunks/012-boot-path-toolchain/spec.md) ([#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4)). Evidence: [boot-path.md](../research/boot-path.md) ("the note" below) and the spike [`spikes/boot-path/`](../../spikes/boot-path/README.md).

## In plain words

Before the core runs, firmware and sometimes a bootloader run. This ADR says how the core gets control on each architecture, and which compiler targets build it. On aarch64 and riscv64 the core is a plain executable started by QEMU, which is what runs here today. On x86_64 the choice is the Limine bootloader. Limine has not been booted in this project yet, so that choice is unverified, and a fallback is named. The core never depends on one bootloader: it defines its own boot-information structure, and a small adapter per boot path fills it. Everything is built with stable Rust.

## Context

M2 (the boot skeleton) cannot start without this, and #6 and #7 inherit what firmware hands over. The core runs in ring 0, at EL1 and in S-mode ([ADR 0004](0004-privilege-model.md)). The goals, scenarios and minimum hardware are [ADR 0003](0003-goals-and-minimum-hardware.md)'s. The note compares four ways to get control (A: Limine, B: UEFI directly, C: a bare executable started by QEMU or firmware, D: others) on all three architectures, and the spike ran five runs on aarch64 and riscv64 (note §6).

## Decision

1. **One boot-information structure, owned by the core,** filled by a small adapter per boot path, so the path can differ per architecture and change later without touching the core. Its minimum contents, and what changes if a separate loader ever fills it (a `#[repr(C)]` layout, a version or magic field, a stated entry calling convention), are in note §7.2 item 2; while the adapters are linked into the core it is internal and unstable. The crate layout (#8) decides where the structure and the adapters live; the test strategy (#5) decides how each boot path is booted headless in tests.
2. **aarch64 and riscv64: option C for M2's test boots**, a bare ELF started by QEMU `-kernel` (on riscv64 with OpenSBI, `-bios default`; on aarch64 with `gic-version=3`, the GIC ADR 0003 requires provisionally, which TCG otherwise does not realise). It is the path measured here (note §3.7, §6).
3. **x86_64: option A, Limine**, started from UEFI or BIOS. QEMU's `-kernel` refuses a 64-bit ELF without a 32-bit entry stub that serves no real machine (note §2.3).
4. **Fallback if Limine does not boot here: option B**, a small loader of our own as a UEFI program on `x86_64-unknown-uefi`, on stable (note §2.2, §4.1). Option C is not the fallback on x86_64.
5. **Limine on aarch64 and riscv64 is a candidate for real UEFI machines, not decided.** Its aarch64 revision 6 can enter at EL2 with VHE on, and leaving EL2 from that state has not been run (note §2.1).
6. **Toolchain.** Stable Rust, the prebuilt `core`, no `build-std`, no nightly feature (note §4.2). Core targets: `x86_64-unknown-none`, `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf`, plus `x86_64-unknown-uefi` if option B is used. The softfloat targets need no FP enable at entry and keep FP out of the minimum hardware (ADR 0003's minimum CPU lists none); `aarch64-unknown-none` would make the core require FEAT_FP (`ID_AA64PFR0_EL1.FP`, note §4.1). Evidence limit: the spike ran on `aarch64-unknown-none` and `riscv64gc-unknown-none-elf` with FP enabled at entry, because the spike runner's target list is fixed to those triples; `x86_64-unknown-none` was built once and refused by QEMU's `-kernel`, never run ([M0.4 log](../chunks/004-spike-runner/log.md), 2026-11-28, the x86_64 entry). A softfloat build and boot is unverified; M2's first boot chunk per architecture verifies it and makes the runner's target list per spike or per build.
7. **Linking.** The core is linked in the higher half with physical load addresses and an entry stub that runs before paging, so one source tree serves options A and C (note §5.1). The spike's ELFs booted under `-kernel` linked at `0x4020_0000` (aarch64) and `0x8020_0000` (riscv64); where QEMU placed them was not read back. Unverified, and checked by M2's first boot chunk per architecture: whether `-kernel` places segments by physical or virtual address, and how one ELF's `e_entry` serves `-kernel` (MMU off) and Limine (a higher-half virtual address).
8. **Images.** Option C needs none. For A and B, a FAT volume with `/EFI/BOOT/BOOT*.EFI`, `limine.conf` and the core, and `cargo xtask` passing drives and pflash to QEMU, which it does not yet (note §5.4, §5.5). How the volume is built (`hdiutil` and `newfs_msdos`, `mtools`, or QEMU's `fat:` directory) is untried, and is settled by the chunk of decision 9.
9. **Verification owed.** "Limine boots here" is verified by M2's build-and-run tooling chunk, the first that passes drives and pflash to QEMU. If it fails, decision 4 applies.

## Consequences

- **Effect on the scenarios** (ADR 0003's rule; note §7.1): no scenario and no role-2 goal is ruled out. The trusted roles A to D hold as written; a bootloader adds one trusted component under option A, firmware alone under B (note §2.6).
- **ADR 0004's constraints hold.** No virtualization feature is required. The aarch64 EL2 handover (drop to EL1 below a stub) and the EL1 timer interrupt after it ran under TCG and HVF with a GICv3 (note §3.7, §6.1).
- **Open, with a named place:** a core in HS-mode with the H extension (M2's first riscv64 boot chunk); the softfloat build and the `-kernel` load and entry questions (M2's first boot chunk per architecture, decisions 6 and 7); firmware practice on real boards (the first real-hardware chunk, not scheduled). The full list is note §7.3.
- **Given up:** one boot protocol on every architecture from the start. It would depend on the unverified Limine boot, and on runner changes, on three architectures at once (note §7.2).
- [ADR 0002](0002-unsafe-policy-undecided.md) stands: this ADR sets no `unsafe` policy and writes no kernel code.
