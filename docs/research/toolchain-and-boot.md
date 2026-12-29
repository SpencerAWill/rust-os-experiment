# Toolchain, boot and test environment

Status: Reference: not a decision (2026-11-17); the boot path and toolchain are researched in [`boot-path/`](boot-path/README.md) and decided by [ADR 0005](../adr/0005-boot-path-and-toolchain.md), which supersede the claims here where they differ.

> **Provenance.** Distilled on 2026-11-17 from a conversation the maintainer had with an AI model (Google Gemini) in November 2026 ([transcript](sources/gemini-architecture-conversation.txt)), rewritten in our own words. Nothing here is verified unless a source is cited; the conversation cited none. Code from the conversation is not reused ([ADR 0001](../adr/0001-licence-and-originality.md)). Research chunks check these claims before a decision relies on them.

## Architectures and what the compiler does not cover

Targets: x86_64, aarch64 and riscv64. Rust's bare-metal targets (`x86_64-unknown-none`, `aarch64-unknown-none`, `riscv64gc-unknown-none-elf`) generate the instructions, but the ISA manuals are still needed for everything the compiler does not do: privilege levels and their registers, page-table formats, exception and interrupt entry, timers, interrupt controllers (APIC, GIC, PLIC/AIA), the system-call or trap instruction and its register conventions, and memory ordering. Also needed: the boot protocol, ACPI (x86, some aarch64) or device trees (aarch64, riscv64), UEFI, PCIe, VirtIO, and the RISC-V SBI (`riscv-sbi` 3.0 ch. 1).

## Bootloader

| Option | As described |
|---|---|
| Limine | A separate bootloader with one protocol on x86_64, aarch64 and riscv64 (and more): hands over a memory map, framebuffer, CPU list and modules (other ELF files to load, such as the domains' kernels) |
| The `bootloader` crate | Rust, x86_64 only, builds a disk image with the kernel |
| Our own | Possible, but a project of its own; most hobby kernels do not |

Bootloaders range from a 512-byte boot sector to tens of thousands of lines for UEFI loaders (unsourced). The conversation recommended Limine for three architectures. To verify in [#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4): Limine's licence, its architectures and their firmware requirements (UEFI on aarch64 and riscv64 under QEMU), and the stable-or-nightly question for our targets.

## How far down Rust reaches

All the software layers can be Rust: user space, microkernels, the exokernel, a hypervisor (VT-x, AMD-V, EL2, the H extension), and firmware (open-source UEFI work, oreboot, RustSBI). It stops at CPU microcode, which is vendor-signed. Each layer still needs a little inline assembly (context switches, trap entry) and linker scripts. A shared `#[repr(C)]` ABI crate imported by every layer lets the compiler catch layout mismatches between them.

## Testing on the M4 Pro

- QEMU runs all three architectures; aarch64 guests can use Apple's Hypervisor framework (`-accel hvf`) for near-native speed, the other two run under emulation (TCG). UTM is a front end to the same.
- Nothing touches the Mac's own boot; a crashed kernel only resets the VM.
- The usual pattern is `cargo xtask build/run --arch <arch>`: compile each binary for its target, build the boot image, start QEMU with the right flags. Headless tests exit QEMU with a status through a debug-exit device (`isa-debug-exit` on x86) or semihosting, so CI can run them.
- Debugging: serial logging from the first instruction, a panic handler with file and line, and QEMU's GDB stub.
- Whether QEMU with HVF exposes EL2 (nested virtualization) to a guest on an M4 Pro: QEMU starts with `-M virt,virtualization=on` ([dev-environment](dev-environment.md)) and the CPU then reports `has_el2` (queried on a stopped machine in M1.7, [goals-and-hardware](goals-and-hardware/3b-aarch64.md) §3.3), but no guest had run at EL2 then. Verified in [#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3): the privilege-model spike ran a core at EL2 with a guest at EL1 under HVF ([privilege-model §5](privilege-model/5-what-qemu-runs.md#5-what-qemu-on-the-m4-pro-runs)).

## Corrections

- The conversation's sizes and times (bootloader sizes, "days instead of years" for VirtIO drivers) are unsourced.
- "UTM is a front end to the same" does not mean that installing UTM gives QEMU: the UTM cask ships QEMU only as frameworks inside `UTM.app`, and no `qemu-system-*` was on `PATH` until `brew install qemu` (measured on 2026-11-27, [M0.1 log](../chunks/001-dev-environment/log.toml); [dev-environment §1](dev-environment.md#1-host-tools)).
- The x86_64 EDK2 image cannot be given with `-bios`: `qemu-system-x86_64 -bios /opt/homebrew/share/qemu/edk2-x86_64-code.fd` exits 1 with `could not load PC BIOS`, while `-M q35 -drive if=pflash,format=raw,readonly=on,file=<edk2-x86_64-code.fd>` reaches the UEFI shell (QEMU 11.1.3, measured on 2026-11-27, [M0.1 log](../chunks/001-dev-environment/log.toml); [dev-environment §2](dev-environment.md#the-x86-uefi-image-must-be-pflash)). The aarch64 image does boot with `-bios`.
- Checked in M1.7: the aarch64 interrupt controller is not always a GIC; Apple silicon uses its own AIC (Linux devicetrees; [goals-and-hardware](goals-and-hardware/3b-aarch64.md) §3.3).
- Checked in M1.7: microcode exists and is loaded by firmware (`intel-sdm` 325462-093 Vol. 3A §12.11); that it is vendor-signed was not checked.
- Checked in M1.7: "near-native speed" under HVF was not measured. QEMU's three architectures and HVF for aarch64 only were confirmed with `-accel help` ([goals-and-hardware](goals-and-hardware/README.md) §3.2 to §3.4).
- Checked in M1.7: semihosting "is only available using TCG emulation" (QEMU `docs/about/emulation.rst`, 11.1.3), so a test that exits through it cannot run under HVF.
