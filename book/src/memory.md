# Memory

Status: Living (2026-12-24)

## Governing documents

- [ADR 0006: test strategy and unsafe policy](../../docs/adr/0006-test-strategy-and-unsafe-policy.md)
- [ADR 0007: exokernel interface](../../docs/adr/0007-exokernel-interface.md)
- [Chunk 033: frame allocator and x86_64 page tables](../../docs/chunks/033-frame-allocator-x86-page-tables/spec.md)

Physical memory management is safe code in `kernel::mem`, with no allocation and no lock. `hw` and `kernel-image` hold the parts that touch the processor.

The frame allocator hands out 4 KiB frames from one fixed arena inside the kernel image, tracked by a bitmap. It exists on all three architectures. Allocation fails with `Exhausted` when every frame is taken.

The x86_64 page-table code builds 4-level tables from that arena: 4 KiB pages only, with read, write and execute permissions. The mapper works over a trait for table memory, so the host tests run it without hardware.

With `boot-paging` the core builds tables for itself, mapping each segment with its own permissions, and writes CR3 to switch to them. After the switch only the `ActiveTables` wrapper can map, so no raw mapper reaches live tables. It refuses a user page in the upper half and refuses to map the frames of the live tables. A user page can be mapped and read back.

```mermaid
flowchart LR
  L[Limine tables] --> I[tables for the image]
  I --> S[write CR3]
  S --> A[ActiveTables]
  A --> M[map user page]
  A -.refuses.-> U[upper-half user page and live table frames]
```

aarch64 and riscv64 run with translation off and get the allocator only. There is no map system call and no per-domain address space yet. [ADR 0007](../../docs/adr/0007-exokernel-interface.md) defines the interface that will own them.
