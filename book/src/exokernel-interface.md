# Exokernel interface

Status: Living (2026-12-24)

## What this is

The contract between the core and a guest: how a guest names a resource, what it may do with one, and how the core says no. Only the capability table is built. The system-call entry that lets a guest reach it is designed and not yet written.

## The idea

A guest never holds a raw address or device. It holds a **capability**: a reference to an entry in a table the core keeps, with a set of **rights**. The core checks the entry on every use. A guest can share part of what it holds by **deriving** a new capability, and a derive can only shrink: fewer rights, or a smaller range. So authority only ever shrinks as it is passed down.

The rest of the contract is the call convention. ADR 0007 designs interface version 0: a call puts its number in one register and up to six arguments in others, and gets a status and a value back. Interrupts, faults and notifications are reported by writing records into a frame the guest supplied, and never by blocking a call inside the core. Version 0 promises no compatibility between its layouts.

## How it works

Today there is one kind of capability, a memory range, in a flat table of slots. The diagram shows a guest asking to derive a smaller range. The table and its checks are built. The guest and the system-call entry are designed and not yet written.

```mermaid
sequenceDiagram
  participant G as Guest
  participant E as System-call entry
  participant T as kernel::cap table
  Note over G,E: designed, not built
  G->>E: call: derive(source, sub-range, rights)
  E->>T: derive
  T->>T: check source, rights, range, slot
  alt all checks pass
    T-->>E: new CapRef
  else refused
    T-->>E: an abi error word
  end
  E-->>G: status and value
```

1. A **`CapRef`** names a capability by slot index and generation. A reused slot gets a new generation, so an old reference is refused as stale instead of landing on the wrong capability.
2. `derive` makes a child from a source. It is refused if the child asks for rights the source lacks, for a range outside the source's unused space, for an occupied slot, or for a chain more than eight deep.
3. `delete` removes a capability. It is refused if the capability has children.
4. `inspect` reads one back.
5. Every refusal is a named **error word** in `abi`: `BadReference`, `StaleReference`, `MissingRight`, `InvalidArgument`, `RightsExceedSource`, `OutsideSource`, `SlotOccupied`, `TooDeep` and `HasChildren`. `Retry` is assigned and not yet returned.

There is no system-call entry, event queue or interface version yet. Locking is deferred: the table takes `&mut self` on one core, and [ADR 0012](../../docs/adr/0012-capability-table-serialisation.md) says what the chunk that adds a second core must add.

## Terms

| Term | Meaning |
|---|---|
| Capability | a table entry granting rights over one resource |
| Rights | what the holder may do: read, write and so on |
| Derive | make a child capability with equal or fewer rights over equal or less |
| `CapRef` | slot index plus generation; how a guest names a capability |
| Generation | a counter that changes when a slot is reused |
| Error word | the named number the core returns for a refusal |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/abi` | the shared layouts, constants and error words |
| `crates/kernel/src/cap` | the capability table and its operations |

## Governing documents

- [ADR 0007: exokernel interface](../../docs/adr/0007-exokernel-interface.md)
- [ADR 0009: interposition placement and first feature](../../docs/adr/0009-interposition-placement-and-first-feature.md)
- [ADR 0012: capability table serialisation](../../docs/adr/0012-capability-table-serialisation.md)
- [Chunk 031: capability table over memory ranges](../../docs/chunks/031-capability-table-memory-ranges/spec.md)
