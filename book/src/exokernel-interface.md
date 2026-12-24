# Capabilities and the interface

Status: Living (2026-12-24)

## What this is

How the core lets a guest name a resource and what it may do with it. Built today: the **capability table** for memory ranges, with its error words. Designed, not built: the system-call entry, events and time ([ADR 0007](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0007-exokernel-interface.md)).

## The idea

A guest never says "give me address 0x1000". It says "use capability 3". A **capability** is a slot in a table the core owns. The slot records the resource, the rights and the parent it was cut from. The guest holds only a reference to the slot.

Three rules make it safe. A guest can only make a capability smaller: it **derives** a child with a subset of the range and the rights. A reference carries a **generation**, so after a slot is deleted and reused, the old reference fails instead of reaching someone else's resource. And a refused request changes nothing.

The five rights are read, write, execute, derive and address. Only a capability with `derive` can have children. Only one with `address` can see its own base address.

## How it works

The table is a flat array of slots, with no lock and no allocation. The boot demo follows one root capability through nine steps (the diagram shows seven; the two `inspect root` steps are left out). The root covers `0x1000..0x2000`:

```mermaid
sequenceDiagram
  participant D as Demo
  participant T as Table
  D->>T: insert root
  T-->>D: ok
  D->>T: derive child, 0x400 bytes
  T-->>D: ok
  D->>T: derive overlapping range
  T-->>D: OutsideSource
  D->>T: derive with execute
  T-->>D: RightsExceedSource
  D->>T: delete root
  T-->>D: HasChildren
  D->>T: delete child
  T-->>D: ok
  D->>T: inspect child
  T-->>D: StaleReference
```

The log lines for the refusals:

```text
cap: derive offset 0x200+0x100 (overlap) -> range outside the source
cap: derive offset 0+0x100 execute (rights) -> rights exceed source
cap: delete root -> capability has children
cap: inspect child (stale) -> stale reference
```

`derive` takes an **offset** into the source, never an absolute address. It checks in a fixed order: the reference, the `derive` right, the arguments, the rights subset, the range, the target slot, the depth limit of 8. `delete` returns the range to its parent and bumps the slot's generation.

Each refusal is a numbered word in `abi::Error`, so a guest can match on it. A future lock over all tables is specified in [ADR 0012](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0012-capability-table-serialisation.md).

> [!NOTE]
> Not built: the system-call entry (`SYSCALL`, `SVC`, `ECALL`), the event queue, time grants, and revoking a whole tree. Only the boot demo reaches the table. See [Planned work](planned.md).

## Terms

| Term | Meaning |
|---|---|
| Capability | a table slot: resource, rights, parent |
| Derive | cut a smaller child from a capability |
| Generation | a counter that makes old references stale |
| Carved | how much of a capability its children hold |
| Rights | read, write, execute, derive, address |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/abi/src/{cap,error}.rs` | `CapRef`, rights, `Error` |
| `crates/kernel/src/cap/table.rs` | the table and its operations |
| `crates/kernel/src/cap/demo.rs` | the boot demo |

## Governing documents

- [ADR 0007: exokernel interface](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0007-exokernel-interface.md)
- [ADR 0012: capability table serialisation](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0012-capability-table-serialisation.md)
- [ADR 0009: interposition placement and first feature](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0009-interposition-placement-and-first-feature.md)
- [ADR 0003: goals and minimum hardware](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0003-goals-and-minimum-hardware.md)
- [crates/abi/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/crates/abi/README.md)
