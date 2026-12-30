# Boot

Status: Living (2026-12-30)

## What this is

How the machine gets from power-on to the core's first Rust function, and what the core does first. Each architecture starts differently. All three reach the same `rust_entry`, then run the same `kmain`.

## The idea

When the processor hands over control it gives you almost nothing. There is no usable stack, the statics that must start at zero (**`.bss`**) hold garbage, and Rust cannot run safely. So each architecture has a **stub**: a few lines of assembly that does only what Rust cannot do for itself. It sets the stack pointer, clears `.bss` and jumps to `rust_entry`. After that the code is shared.

Someone must also load the image. On riscv64 and aarch64, QEMU loads it directly. On x86_64 QEMU will not load a 64-bit kernel directly, so the **Limine** bootloader does it ([ADR 0005](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0005-boot-path-and-toolchain.md)). The three arrive in different states:

| | riscv64 | aarch64 | x86_64 |
|---|---|---|---|
| Loaded by | OpenSBI, via QEMU | QEMU | Limine |
| Image at | `0xffff_ffc0_8020_0000` (loaded at `0x8020_0000`) | `0xffff_0000_4020_0000` (loaded at `0x4020_0000`) | `0xffff_ffff_8020_0000` |
| Mode on entry | S-mode | EL1 | ring 0, long mode |
| Translation | off; the stub turns it on | presumed off (not read back); the stub turns it on | on, Limine's tables |

## How it works

Follow one boot on riscv64. The others differ only in the first two steps.

```mermaid
sequenceDiagram
  participant L as Loader
  participant S as Entry stub
  participant K as kmain
  participant U as Serial port
  L->>S: jump to _start
  S->>K: stack set, bss cleared, via rust_entry
  K->>K: install trap vectors
  K->>U: banner, capability demo
```

1. **The loader** copies the image into memory (on riscv64 to `0x8020_0000` and on aarch64 to `0x4020_0000`, both below the link address) and jumps to `_start`. OpenSBI passes the hart id and device-tree address in registers.
2. **The stub** clears `.bss`, sets `sp` and jumps to `rust_entry`. The riscv64 stub first builds an early table, turns translation on and moves to high addresses. The aarch64 stub does the same with two early tables, after parking the processor unless it is at EL1. On both, `kmain` replaces the early tables with the real ones ([memory](memory.md)). The x86_64 stub moves from Limine's stack to the image's own and calls `rust_entry(0, 0)`: hart 0, no device tree.
3. **`kmain` installs the trap vectors first.** Until it does, no trap handler exists, so a fault produces no report. Afterwards any fault prints a report ([privilege](privilege.md)).
4. **It prints a banner and runs the capability demo,** then parks. The device-tree address is passed in and not read yet.

The first line you see:

```text
kernel-image: riscv64 booted, hart 0, image at 0xffffffc080200000
```

### Tests read the same log

The build variable `BOOT_SCENARIO` picks one behaviour after the demo: `normal` (the default) parks, `panic` panics, `fault` loads from an unmapped address, and `paging` runs the [memory](memory.md) sequence; `entry` drops to user mode and makes two calls into the core (see [privilege](privilege.md)), and `hext` (riscv64 only) probes the H extension from S-mode (see [running](running.md)). An unknown name is a compile error. The `xtask` runner boots each under QEMU and passes if a marker line appears in the serial log before a deadline.

## Terms

| Term | Meaning |
|---|---|
| Stub | assembly that runs before Rust can |
| `.bss` | statics that start as zero; the stub clears them |
| Hart | a riscv64 hardware thread |
| Device tree | the loader's description of the machine's devices |
| Limine | the x86_64 bootloader |
| Trap vector | where the processor jumps on a fault |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/kernel-image/src/entry/start.rs` | one stub per architecture, `rust_entry` |
| `crates/kernel-image/src/entry/arch.rs` | the per-architecture console, park and user-mode glue |
| `crates/kernel-image/src/boot.rs` | `kmain` and the small boot scenarios |
| `crates/kernel-image/src/boot/` | the `paging` checks and the user-mode setup |
| `crates/kernel-image/link/*.ld` | where each image is linked |
| `crates/kernel/src/report.rs` | the banner and panic report |

## Governing documents

- [ADR 0005: boot path and toolchain](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0005-boot-path-and-toolchain.md)
- [ADR 0010: crate and workspace layout](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0010-crate-and-workspace-layout.md)
- [crates/kernel-image/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/crates/kernel-image/README.md)
