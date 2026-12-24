# The system

Status: Living (2026-12-24)

## Governing documents

- [ADR 0003: goals and minimum hardware](../../docs/adr/0003-goals-and-minimum-hardware.md)
- [ADR 0004: privilege model](../../docs/adr/0004-privilege-model.md)
- [ADR 0007: exokernel interface](../../docs/adr/0007-exokernel-interface.md)
- [ADR 0010: crate and workspace layout](../../docs/adr/0010-crate-and-workspace-layout.md)
- [crates/README.md](../../crates/README.md)

An exokernel with guests on top. The core is a small trusted program in kernel mode. It hands out physical memory, processor time, interrupts and device registers as capabilities and does not decide how a guest uses them. A guest is a microkernel, a library OS or a program. It runs in user mode and asks the core by system call.

The core runs in ring 0 on x86_64, at EL1 on aarch64 and in S-mode on riscv64. Guests run in ring 3, at EL0 and in U-mode. The core builds for three bare-metal targets: `x86_64-unknown-none`, `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf`.

```mermaid
C4Context
  Person(m, "Maintainer", "builds and runs the system")
  System(os, "The OS", "core plus guests on three architectures")
  System_Ext(q, "QEMU", "emulated machine")
  Rel(m, os, "builds with cargo xtask")
  Rel(os, q, "boots in")
```

The code is one Cargo workspace split by where it runs and how far it is trusted. Dependencies point one way: `abi`, then `kernel`, then `hw`, then `kernel-image`. A guest depends on `abi` and nothing else of the core.

```mermaid
C4Container
  Container(abi, "abi", "Rust, forbid unsafe", "interface layouts and constants")
  Container(kernel, "kernel", "Rust, forbid unsafe", "logic: capabilities, frames, page tables")
  Container(hw, "hw", "Rust, deny unsafe", "hardware access, one module per architecture")
  Container(img, "kernel-image", "Rust, no_main", "the bootable binary")
  Container(guest, "guests", "Rust, user mode", "planned: library OSes and microkernels")
  Rel(kernel, abi, "uses")
  Rel(hw, kernel, "implements its traits")
  Rel(img, hw, "wires")
  Rel(guest, abi, "uses")
```

Only `hw` and `kernel-image` may contain `unsafe`, in named modules. `cargo xtask check-unsafe` enforces this. Guests do not exist yet.
