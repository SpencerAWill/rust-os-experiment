# ADR 0005: The boot path and toolchain

Status: Accepted (2026-12-06), in [chunk 012](../chunks/012-boot-path-toolchain/spec.md) ([#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4)). Evidence: [boot-path.md](../research/boot-path.md) ("the note" below) and the spike [`spikes/boot-path/`](../../spikes/boot-path/README.md).

## In plain words

Before the core runs, firmware and sometimes a bootloader run. This ADR says how the core gets control on each architecture, and which compiler targets build it. On aarch64 and riscv64 the core is a plain executable started by QEMU, which is what runs here today. On x86_64 the choice is the Limine bootloader. Limine has not been booted in this project yet, so that choice is unverified, and a fallback is named. The core never depends on one bootloader: it defines its own boot-information structure, and a small adapter per boot path fills it. Everything is built with stable Rust.

## Context

M2 (the boot skeleton) cannot start without this, and #6 and #7 inherit what firmware hands over. The core runs in ring 0, at EL1 and in S-mode ([ADR 0004](0004-privilege-model.md)). The goals, scenarios and minimum hardware are [ADR 0003](0003-goals-and-minimum-hardware.md)'s. The note compares four ways to get control (A: Limine, B: UEFI directly, C: a bare executable started by QEMU or firmware, D: others) on all three architectures, and the spike ran five runs on aarch64 and riscv64 (note §6).

## Decision

1. **One boot-information structure, owned by the core** (memory map, hardware-description pointer, boot core id, how to start the other cores, module list), filled by a small adapter per boot path (note §7.2). The boot path can then differ per architecture and change later without touching the core.
2. **aarch64 and riscv64: option C for M2's test boots**, a bare ELF started by QEMU `-kernel` (on riscv64 with OpenSBI, `-bios default`). It is the path measured here (note §6).
3. **x86_64: option A, Limine**, started from UEFI or BIOS. QEMU's `-kernel` refuses a 64-bit ELF without a 32-bit entry stub that serves no real machine (note §2.3).
4. **Fallback if Limine does not boot here: option B**, a small loader of our own as a UEFI program on `x86_64-unknown-uefi`, on stable (note §2.2, §4.1). Option C is not the fallback on x86_64.
5. **Limine on aarch64 and riscv64 is a candidate for real UEFI machines, not decided.** Limine's aarch64 revision 6 can enter at EL2 with VHE on, where ADR 0004 puts the core at EL1; leaving EL2 from that state has not been run (note §2.1).
6. **Toolchain.** Stable Rust, the prebuilt `core`, no `build-std`; no nightly feature is needed by these paths. Targets: `x86_64-unknown-none`, `aarch64-unknown-none`, `riscv64gc-unknown-none-elf` (the ones the spike ran), plus `x86_64-unknown-uefi` if option B is used. The entry code of an aarch64 or riscv64 core enables floating point before the first Rust function, as the spike does. Moving to the `-softfloat` or `riscv64imac` targets later is a target change, not a design change (note §4.1, §4.2).
7. **Linking.** The core is linked in the higher half with physical load addresses and an entry stub that runs before paging, so one source tree serves options A and C (note §5.1); the `-kernel` load addresses measured are `0x4020_0000` (aarch64) and `0x8020_0000` (riscv64). Whether QEMU's `-kernel` loader places segments by physical or virtual address is unverified and is checked by M2's first boot chunk per architecture.
8. **Images.** Option C needs none. For A and B, a FAT volume with `/EFI/BOOT/BOOT*.EFI`, `limine.conf` and the core, built with macOS tools (`hdiutil`, `newfs_msdos`) or QEMU's `fat:` directory; `cargo xtask` must pass drives and pflash to QEMU, which it does not yet (note §5.4, §5.5).
9. **Verification owed.** "Limine boots here" is verified by M2's build-and-run tooling chunk, the first that passes drives and pflash to QEMU. If it fails, decision 4 applies.

## Consequences

- **Effect on the scenarios** (ADR 0003's rule; note §7.1): no scenario and no role-2 goal is ruled out. The trusted roles A to D hold as written; a bootloader adds one trusted component under option A, firmware alone under B (note §2.6).
- **ADR 0004's constraints hold.** No virtualization feature is required. The aarch64 EL2 handover (drop to EL1 below a stub) ran under TCG and HVF; the EL1 timer interrupt after it passed under TCG and failed under HVF, cause unmeasured (note §6.1).
- **Open, with a named place:** a core in HS-mode with the H extension (M2's first riscv64 boot chunk); the HVF timer failure (a run with `gic-version=3`); firmware practice on real boards (the first real-hardware chunk, not scheduled). The full list is note §7.3.
- **Given up:** one boot protocol on every architecture from the start. It would depend on the unverified Limine boot, and on runner changes, on three architectures at once (note §7.2).
- [ADR 0002](0002-unsafe-policy-undecided.md) stands: this ADR sets no `unsafe` policy and writes no kernel code.
