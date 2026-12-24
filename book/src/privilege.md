# Privilege

Status: Living (2026-12-24)

## What this is

Which part of the system runs with the processor's full powers and which part is held back, on each architecture. This is the line the whole design depends on.

## The idea

Every modern processor can run code in at least two states. In the privileged state the code may touch devices, change page tables and mask interrupts. In the unprivileged state it may not, and any attempt makes the processor jump into the privileged code instead. The core runs in the privileged state, called **kernel mode** here. Guests run in the unprivileged state, **user mode**. A guest that tries something forbidden produces a **fault**, and the core decides what happens next.

The names differ per architecture, but the choice is the same on all three. The alternative, running the core at the processor's virtualisation level with each guest in its own virtual machine, stays possible later as a second kind of guest. Nothing requires virtualisation hardware.

## How it works

```mermaid
flowchart LR
  subgraph user ["User mode: guests"]
    G["Guest code"]
  end
  subgraph kernel ["Kernel mode: the core"]
    C["Core"]
  end
  H["Hardware"]
  G -->|"system call"| C
  G -->|"fault, interrupt, timer tick"| C
  C -->|"return, or an event record"| G
  C -->|"the only code allowed to touch it"| H
```

1. The guest runs on its own. It can use the memory its capabilities cover and compute freely.
2. To ask for anything else it executes the architecture's one **system-call instruction**. That is the guest's only way into the core.
3. A fault, an interrupt or a timer tick also enters the core, whether the guest wants it to or not. The core always sees them first.
4. The core answers by returning to the guest, or by recording what happened for the guest to read. It reports events by writing a record, and never blocks inside the core.

The core assumes one level of address translation, owned by the core, and nothing about virtualisation features.

## Terms

| Term | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| Core runs in | ring 0 | EL1 | S-mode |
| Guests run in | ring 3 | EL0 | U-mode |
| Trap entry | an IDT, with a GDT and TSS the core installs | `VBAR_EL1` vector table | `stvec` in direct mode |

| Term | Meaning |
|---|---|
| Trap | a jump into the core caused by a fault, interrupt or system call |
| IDT, GDT, TSS | x86_64 tables that name the trap handlers, the segments and the trap stack |
| EL | exception level, the aarch64 name for a privilege level |
| `stvec` | the riscv64 register that holds the trap handler's address |

## Where it is in the code

Only the core side exists today. `kmain` installs the trap handler first on every architecture. A fault prints a report, and a test fault checks it under QEMU. No guest runs and nothing enters user mode yet. The next steps are x86_64 entry to ring 3 and the system-call entry on the [exokernel interface](exokernel-interface.md) page.

| Path | Holds |
|---|---|
| `crates/kernel/src/trap.rs` | trap frames, cause names and the fault report, for all three architectures |
| `crates/kernel-image/src/trap.rs` | the trap handler: reports over the serial port, then parks |
| `crates/hw/src/{x86_64,aarch64,riscv64}.rs` | the processor-specific parts, one module per architecture |

## Governing documents

- [ADR 0004: privilege model](../../docs/adr/0004-privilege-model.md)
- [ADR 0003: goals and minimum hardware](../../docs/adr/0003-goals-and-minimum-hardware.md)
- [Chunk 032: trap vectors and the fault report](../../docs/chunks/032-trap-vectors-fault-report/spec.md)
