# Boot

Status: Living (2026-12-24)

## What this is

How the machine gets from power-on to the core's first line of Rust, on each of the three architectures. The three paths differ at the start and meet in one shared function.

## The idea

A processor starts in a fixed, awkward state: no stack, no memory protection, no Rust. Something has to load the core, point the stack at memory and jump into compiled code. Each architecture does this differently, so each gets a few lines of assembly, a **stub**. The stub does only what Rust cannot do for itself, then calls `rust_entry`, which is the same on all three. After that the code is architecture-neutral again.

## How it works

```mermaid
flowchart TD
  R["riscv64: QEMU loads the ELF at 0x8020_0000"] --> RS["stub: clear .bss, set stack"]
  A["aarch64: QEMU loads the ELF at 0x4020_0000"] --> AS["stub: park unless EL1, clear .bss, set stack"]
  X["x86_64: Limine loads the image in the higher half"] --> XS["stub: switch to the image's stack"]
  RS --> E["rust_entry: shared by all three"]
  AS --> E
  XS --> E
  E --> K["kmain: install trap vectors, print banner and capability demo"]
  K --> P["park, or run a test feature"]
```

1. **riscv64 and aarch64.** QEMU's `virt` machine loads the ELF straight into memory, at `0x8020_0000` on riscv64 and `0x4020_0000` on aarch64, with the MMU off. The stub clears `.bss`, sets the stack and jumps to `rust_entry`. On riscv64 the hart id and the device-tree address pass through untouched. On aarch64 the stub parks the processor unless it runs at EL1, and passes the device-tree address on without reading it.
2. **x86_64.** The Limine bootloader loads the image in the higher half, from `0xffff_ffff_8020_0000`. The image asks Limine for one thing, its own physical and virtual base. The stub switches to the image's own stack and calls `rust_entry(0, 0)`.
3. **`kmain`.** It installs the trap vectors first, so a fault later in boot is reported instead of lost. It then prints a banner and a demonstration of the capability table on the serial port.
4. **Park.** Without a test feature the core parks. The features `boot-panic`, `boot-fault` and `boot-paging` each run one deliberate failure, or the paging sequence described on the [memory](memory.md) page, so the test harness can check what happens.

## Terms

| Term | Meaning |
|---|---|
| Stub | a few lines of assembly that run before Rust can |
| `.bss` | the memory for zero-initialised statics; the stub must clear it |
| Hart | a riscv64 hardware thread, one processor core |
| EL1 | the aarch64 privilege level the core runs at; see [privilege](privilege.md) |
| Device tree | a description of the machine's devices, passed in by the loader |
| Limine | the bootloader the x86_64 build uses |
| Trap vector | the address the processor jumps to on a fault or interrupt |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/kernel-image/src/entry.rs` | the three assembly stubs (one `global_asm!` per architecture) and `rust_entry` |
| `crates/kernel-image/src/boot.rs` | `kmain`, the banner and the test features |
| `crates/kernel-image/README.md` | how the image is built and run |

## Governing documents

- [ADR 0005: boot path and toolchain](../../docs/adr/0005-boot-path-and-toolchain.md)
- [ADR 0010: crate and workspace layout](../../docs/adr/0010-crate-and-workspace-layout.md)
- [crates/kernel-image/README.md](../../crates/kernel-image/README.md)
