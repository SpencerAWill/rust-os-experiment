# Privilege

Status: Living (2026-12-24)

## Governing documents

- [ADR 0004: privilege model](../../docs/adr/0004-privilege-model.md)
- [ADR 0003: goals and minimum hardware](../../docs/adr/0003-goals-and-minimum-hardware.md)
- [Chunk 032: trap vectors and the fault report](../../docs/chunks/032-trap-vectors-fault-report/spec.md)

The core runs in kernel mode and guests in user mode, on all three architectures. The choice does not differ by architecture.

| Architecture | Core | Guests | Core's trap entry |
|---|---|---|---|
| x86_64 | ring 0 | ring 3 | an IDT, with a GDT and TSS the core installs |
| aarch64 | EL1 | EL0 | `VBAR_EL1` vector table |
| riscv64 | S-mode | U-mode | `stvec` in direct mode |

The alternative, the core at the virtualization level and each guest in its own virtual machine, stays possible later as a second kind of guest. Virtualization features are not required.

What the core may assume: one stage of address translation, owned by the core, and one system-call instruction per architecture as a guest's only way in. Every fault, interrupt and timer tick reaches the core first.

```mermaid
flowchart TD
  G[Guest in user mode] -- system call --> C[Core in kernel mode]
  G -- fault, interrupt, tick --> C
  C -- upcall or event record --> G
  C --> H[Hardware]
```

Today only the core side exists. `kmain` installs the trap handler first on every architecture. A fault prints a report, and a test fault checks it under QEMU. No guest runs and no code enters user mode yet. The next steps are x86_64 ring 3 entry and the system-call entry described on the [exokernel interface](exokernel-interface.md) page.
