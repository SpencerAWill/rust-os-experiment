# The system

Status: Living (2026-12-24)

## What this is

A small operating system core, written in Rust, that runs on x86_64, aarch64 and riscv64. It does not try to be a complete operating system. It manages the machine's raw resources and leaves every policy to programs that run on top of it. Today the core boots, handles faults, hands out memory frames and tracks capabilities. No guest program runs yet.

## The idea

Most kernels decide how you use the hardware: they give you files, processes and sockets. This one is an **exokernel**: it only protects and hands out the hardware itself, as **capabilities**. A guest that holds a capability for a range of memory may use that range and nothing else. How it uses the range is the guest's business.

A guest can be a microkernel, a library OS or a plain program. They run in user mode, where the processor stops them touching hardware directly. The core runs in kernel mode and is the only code that can. Keeping the core small keeps the trusted part small enough to check.

## How it works

The workspace is split by where code runs and how far it is trusted. Each box below is one crate, and an arrow means "depends on".

```mermaid
C4Container
  Container(abi, "abi", "Rust, forbid unsafe", "the shared language: layouts, constants, error words")
  Container(kernel, "kernel", "Rust, forbid unsafe", "the logic: capabilities, frames, page tables")
  Container(hw, "hw", "Rust, deny unsafe", "the only code that touches the processor")
  Container(img, "kernel-image", "Rust, no_main", "the binary that boots")
  Container(guest, "guests", "Rust, user mode", "planned")
  Rel(kernel, abi, "speaks")
  Rel(hw, kernel, "implements its traits")
  Rel(img, hw, "wires together")
  Rel(guest, abi, "calls the core using")
```

1. `abi` defines what a guest and the core both need to agree on. It has no logic.
2. `kernel` holds the rules, such as which capability may be derived from which. It is safe Rust and runs on the host, so ordinary tests cover it.
3. `hw` implements the parts of `kernel` that need the real processor, one module per architecture. Only `hw` and `kernel-image` may contain `unsafe`, in named modules, and `cargo xtask check-unsafe` enforces that.
4. `kernel-image` links it all into the bootable program. The [boot](boot.md) page follows it from power-on.

The system as a whole sits in one place: a maintainer builds it with `cargo xtask` and runs it under an emulator.

```mermaid
C4Context
  Person(m, "Maintainer", "builds and runs the system")
  System(os, "The OS", "the core, and later guests, on three architectures")
  System_Ext(q, "QEMU", "emulated machine used for every run")
  Rel(m, os, "builds with cargo xtask")
  Rel(os, q, "boots inside")
```

## Terms

| Term | Meaning |
|---|---|
| Core | the trusted kernel-mode program in this repository |
| Guest | anything that runs in user mode on top of the core |
| Capability | an entry in a table that grants one right over one resource |
| Exokernel | a kernel that hands out hardware and leaves policy to guests |
| Kernel mode, user mode | the processor's privileged and unprivileged states; see [privilege](privilege.md) |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/abi` | interface layouts and error words, see [exokernel interface](exokernel-interface.md) |
| `crates/kernel` | `cap` (capabilities), `mem` (frames and page tables), `trap` |
| `crates/hw` | processor access, one module per architecture |
| `crates/kernel-image` | entry stubs and `kmain` |
| `xtask` | every build, test and CI command |

## Governing documents

- [ADR 0003: goals and minimum hardware](../../docs/adr/0003-goals-and-minimum-hardware.md)
- [ADR 0004: privilege model](../../docs/adr/0004-privilege-model.md)
- [ADR 0007: exokernel interface](../../docs/adr/0007-exokernel-interface.md)
- [ADR 0010: crate and workspace layout](../../docs/adr/0010-crate-and-workspace-layout.md)
- [crates/README.md](../../crates/README.md)
