# 033: Frame allocator and x86_64 page tables with user pages (summary)

<!-- Written after the merge as the trial of chunk 034's summary rule; not enforced for chunks before 034. -->

## What we are building

A frame allocator over a fixed 1 MiB arena inside the kernel image, and on x86_64 a set of 4-level page tables built from that arena. The core switches to them, keeps mapping itself with its segment permissions, and maps one user page. aarch64 and riscv64 get the allocator only, with the MMU still off.

## Why

The next chunk (#197) enters ring 3 on x86_64. Limine's tables mark the core supervisor-only, so user mode could not run without tables the core owns.

## Diagram

```mermaid
flowchart LR
  L[Limine tables] --> I[image_tables: allocator + mapper, maps the image]
  I --> S[switch_tables: write CR3]
  S --> A[ActiveTables wrapper]
  A --> M[map user page]
  A -.refuses.-> U[upper-half user page, arena table frames]
```

## What changes for a reader of the code

`kernel` holds the safe allocator and page-table logic over a table-memory accessor trait, tested on the host. `hw` holds the x86_64 pieces that touch the CPU. `kernel-image` owns the mapper through an `ActiveTables` wrapper after the switch. `cargo xtask run --arch x86_64 --paging` checks the result.

## What the maintainer needs to decide or understand

Only `ActiveTables` can map after CR3 is written, so a raw mapper cannot reach live tables. No `map` core call and no per-domain address spaces exist yet; ADR 0007 and ADR 0012 still own those.
