# Boot path and toolchain: 1. In plain words

Status: Reference: not a decision (2026-12-06); the evidence for [ADR 0005](../../adr/0005-boot-path-and-toolchain.md), which decides. A part of [the boot path and toolchain note](README.md).

## 1. In plain words

When a computer is switched on, the processor starts running code from a fixed place, and that code is not ours. *Firmware* (BIOS or UEFI on a PC, often UEFI or U-Boot on Arm boards, OpenSBI on RISC-V) wakes the hardware up, finds out how much memory there is and which devices exist, and then loads the next program. Somewhere along that chain the project's *core* (the exokernel) has to get control of the machine.

Getting control is not only a jump to the core's first instruction. The core needs to be told things it cannot easily find out by itself: which ranges of memory are free and which belong to firmware, where the devices are (the *hardware description*: ACPI tables on PCs, a *devicetree* on most Arm and RISC-V machines), which processor core it is running on and how to start the others. It also inherits a machine *state*: which privilege level it is at, whether address translation is already on, which interrupts are masked. The agreement about what is handed over, where, and in which state, is a *boot protocol*. The program that loads the core and honours that agreement is the *bootloader*; sometimes the firmware itself is the bootloader.

This note compares four ways for the core to get control, on each of the three architectures (x86_64, aarch64, riscv64):

- **A. Limine,** a separate bootloader with one boot protocol for all three: the core is an ordinary executable that asks Limine for what it needs.
- **B. UEFI directly:** the core, or a small loader of our own, is a UEFI program that the firmware starts and that then takes over the machine.
- **C. A bare executable started by QEMU or by firmware:** QEMU's `-kernel` option loads the core straight into memory, with whatever little the emulated machine hands over. This is how the project's test programs ("spikes") run today.
- **D. Others:** a Rust bootloader for x86_64, older PC boot protocols, U-Boot, or a bootloader of our own.

Whatever is chosen, some code runs before the core and some stays behind with more privilege than the core; the core has to trust both (the trusted roles A to D of [goals-and-hardware §1](../goals-and-hardware/1-goals-and-trust.md#1-goals-and-trust)). The options differ in how much code that is, in what the core is told, and in which machines they can boot.
