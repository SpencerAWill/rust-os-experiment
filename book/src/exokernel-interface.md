# Exokernel interface

Status: Living (2026-12-24)

## Governing documents

- [ADR 0007: exokernel interface](../../docs/adr/0007-exokernel-interface.md)
- [ADR 0009: interposition placement and first feature](../../docs/adr/0009-interposition-placement-and-first-feature.md)
- [ADR 0012: capability table serialisation](../../docs/adr/0012-capability-table-serialisation.md)
- [Chunk 031: capability table over memory ranges](../../docs/chunks/031-capability-table-memory-ranges/spec.md)

The core gives guests resources as capabilities: references held in a table, each with rights. A derive can only shrink rights or take part of a range. The `abi` crate holds what both sides share. `kernel::cap` holds the table.

Designed, in ADR 0007 (interface version 0): a call puts its number in one register and up to six arguments in others, with a status and a value coming back. The core reports interrupts, faults and notifications by writing records into a frame the guest supplied, and never by blocking a call inside the core. Version 0 promises no compatibility between its layouts.

Built so far: one kind of capability, the memory range, in a flat table of slots. A `CapRef` is a slot index and a generation, so a reused slot does not accept an old reference. Operations are `derive`, `delete` and `inspect`. A derive is refused for rights beyond the source, a range outside its unused space, an occupied slot, or a chain eight deep. A delete is refused for a capability with children.

Refusals are error words in `abi`. They include `BadReference`, `StaleReference`, `MissingRight`, `InvalidArgument`, `RightsExceedSource`, `OutsideSource`, `SlotOccupied`, `TooDeep` and `HasChildren`, plus `Retry`, which is assigned and not yet returned.

```mermaid
flowchart LR
  Guest[Guest] -.future.-> Entry[System-call entry]
  Entry -.future.-> Table[kernel::cap table]
  Table --> Derive[derive]
  Table --> Delete[delete]
  Table --> Inspect[inspect]
  Table --> Err[abi error words]
```

There is no system-call entry, event queue or interface version yet. Locking is deferred: the table takes `&mut self` on one core, and [ADR 0012](../../docs/adr/0012-capability-table-serialisation.md) says what the chunk that adds a second core must add.
