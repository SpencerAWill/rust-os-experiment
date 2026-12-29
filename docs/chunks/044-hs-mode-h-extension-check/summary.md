# 044: check HS-mode and the H extension on the riscv64 boot hart (summary)

## What we are building

A boot-time test that reads the [H extension](../../glossary.md)'s `hstatus` and `hgatp` registers from where OpenSBI enters the kernel, and prints what it finds. `cargo xtask run --arch riscv64 --hext` runs it on QEMU's default CPU; adding `--no-h` runs it on a CPU with H off, where the read must trap as an illegal instruction at the probe's own address. The answer goes into ADR 0005.

## Why

ADR 0005 left open whether the riscv64 core can use H, and the exokernel and hypervisor design depends on it. OpenSBI's banner said `h`, but nothing had run an H instruction. With H on, the kernel's S-mode already is HS-mode, so the real question is whether the H registers work from there.

## Diagram

```mermaid
flowchart LR
  A[xtask run --hext] --> B[image boots, prints probe address]
  B --> C{csrr hstatus}
  C -->|H on| D[read hgatp modes, print hext: present]
  C -->|H off| E[illegal instruction trap, report, park]
```

## What changes for a reader of the code

`hw::riscv64` gets one probe routine behind `test-hext`; `kernel::hext` formats its lines; `kernel-image` gets the `boot-hext` step; `xtask/src/image.rs` gets the mode, the flag and two verdicts, and `targets.rs` a refusal for the other architectures. ADR 0005 gets an annotation.

## What the maintainer needs to decide or understand

QEMU reporting H is not hardware reporting it, and the minimum CPU in ADR 0003 does not change. The kernel traps and parks without H; surviving that needs the device-tree route, later. Be able to explain why there is no mode switch to HS-mode.
