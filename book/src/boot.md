# Boot

Status: Living (2026-12-24)

## Governing documents

- [ADR 0005: boot path and toolchain](../../docs/adr/0005-boot-path-and-toolchain.md)
- [ADR 0010: crate and workspace layout](../../docs/adr/0010-crate-and-workspace-layout.md)
- [crates/kernel-image/README.md](../../crates/kernel-image/README.md)

The core is the `kernel-image` binary. Each architecture has an assembly stub in its `entry` module. Each stub sets the stack and ends in the shared Rust function `rust_entry`, which calls `kmain`.

On riscv64 and aarch64 QEMU `virt` loads the ELF directly: at `0x8020_0000` on riscv64 and `0x4020_0000` on aarch64, with the MMU off. The stub clears `.bss` and jumps to `rust_entry`. The riscv64 hart id and device-tree address pass through untouched. The aarch64 stub also parks unless it runs at EL1. The device-tree address is passed on, not read.

On x86_64 the Limine bootloader loads the image in the higher half, from `0xffff_ffff_8020_0000`. It requests base revision 6, and the stub switches to the image's own stack and calls `rust_entry(0, 0)`. The image makes one Limine request, for its own physical and virtual base.

```mermaid
flowchart TD
  Q[QEMU loads ELF] --> R[riscv64 stub]
  Q --> A[aarch64 stub]
  L[Limine] --> X[x86_64 stub]
  R --> E[rust_entry]
  A --> E
  X --> E
  E --> K[kmain]
  K --> T[install trap vectors]
  T --> B[banner and capability demo]
  B --> P[park, or a test fault, panic or paging run]
```

`kmain` installs the trap vectors first, so a fault later in boot is reported. It then prints the banner and the capability table's boot demo on the serial port. Without a test feature it parks. The features `boot-panic`, `boot-fault` and `boot-paging` run one deliberate failure or the paging sequence of the [memory](memory.md) page.
