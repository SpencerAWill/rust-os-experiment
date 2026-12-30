# The system

Status: Living (2026-12-30)

## What this is

A small operating-system core in Rust for x86_64, aarch64 and riscv64. It is an **exokernel**: it protects and hands out raw hardware and leaves every policy (files, scheduling, processes) to programs on top. Today it boots under QEMU, reports faults, tracks memory ranges as capabilities and, on x86_64 and aarch64, builds its own page tables. No program runs on top of it yet.

## The idea

An ordinary kernel decides how you use the machine: it gives you files, sockets and processes. An exokernel gives you the machine, fenced. The core's job is to say who may touch which memory, device or slice of time, and to refuse everything else. Anything cleverer is a **guest**: a microkernel, a library OS or a plain program, running in user mode. The core itself runs in kernel mode and is the only code that may touch hardware.

The fence is a **capability**: an entry in a table the core keeps, naming one resource and the rights its holder has over it. A guest holds capabilities, never raw addresses. Because the core stays small, the part you must trust stays small enough to read.

Two goals shape the code. It is built to teach its author, so each rule is written down with its reason. It also must not rule out hostile guests or real multicore machines later ([ADR 0003](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0003-goals-and-minimum-hardware.md)).

## How it works

Everything you can observe goes through one door: the serial port. You run a command, QEMU boots the image, and the image prints lines that `xtask` reads.

```mermaid
flowchart LR
  A[cargo xtask run] --> B[QEMU]
  B --> C[Core image]
  C --> D[Serial log]
```

This is the real log of one riscv64 run, with the firmware banner removed. Each line comes from a different part of the core, and the next pages explain them in order:

```text
kernel-image: riscv64 booted, hart 0, image at 0x80200000
cap: insert root 0x1000+0x1000 -> ok
cap: derive offset 0x200+0x100 (overlap) -> range outside the source
cap: all checks passed
```

1. The first line is the [boot](boot.md) path reaching Rust.
2. The `cap:` lines are the [capability table](exokernel-interface.md) refusing and allowing requests. The full demo has nine steps; three are shown.
3. A deliberate fault (`--fault`) adds a `trap:` report; see [privilege](privilege.md).
4. On x86_64 and aarch64, `--paging` adds `mm:` lines from the [memory](memory.md) code.
5. With `--entry`, the run adds `entry:` lines from the first user-mode call; see [privilege](privilege.md).
6. On riscv64, `--hext` adds `hext:` lines from a probe of the H extension; see [running](running.md).
7. `--release` boots the optimized (release-profile) image instead of the dev one; see [running](running.md).

The code is four crates. An arrow means "depends on", so a crate may use only what is below it:

```mermaid
flowchart TD
  A[kernel-image: the bootable program] --> B[hw: processor access, unsafe]
  B --> C[kernel: rules, safe Rust]
  C --> D[abi: types shared with guests]
```

The split puts the risky code in one place. `abi` and `kernel` forbid `unsafe`, so ordinary host tests cover them. Only named modules of `hw` and `kernel-image` may use it, and `cargo xtask check-unsafe` enforces that.

> [!NOTE]
> Guests, system calls and user mode are designed, not built. Each page says which of its parts exist.

## Terms

| Term | Meaning |
|---|---|
| Core | the trusted kernel-mode program in this repository |
| Guest | a program in user mode that the core serves |
| Capability | a table entry: one resource, one set of rights |
| Exokernel | a kernel that hands out hardware and leaves policy to guests |
| Image | the bootable file `kernel-image` builds |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/abi` | the types and error words shared with guests |
| `crates/kernel` | capability table, memory, trap reports |
| `crates/hw` | one module per architecture; the only `unsafe` besides the entry stub |
| `crates/kernel-image` | entry stubs, `kmain`, panic handler |
| `xtask` | every build, run and check command |

## Governing documents

- [ADR 0003: goals and minimum hardware](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0003-goals-and-minimum-hardware.md)
- [ADR 0004: privilege model](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0004-privilege-model.md)
- [ADR 0007: exokernel interface](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0007-exokernel-interface.md)
- [ADR 0010: crate and workspace layout](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0010-crate-and-workspace-layout.md)
- [crates/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/crates/README.md)
