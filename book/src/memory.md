# Memory

Status: Living (2026-12-24)

## What this is

How the core owns physical memory and builds the page tables that decide what code may read, write or run. Frame allocation exists on all three architectures. Page tables exist on x86_64 only.

## The idea

Physical memory is cut into 4 KiB **frames**. A **frame allocator** hands them out and takes them back. **Page tables** map the addresses a program uses onto frames, with permissions: read, write, execute. Whoever controls the tables controls what a program can reach, so the core must be the only one that edits live tables, and must refuse any mapping that would let a user page reach kernel memory.

The memory code is safe Rust in `kernel::mem`, with no allocation and no lock. Only the instruction that switches tables needs `unsafe`, and it lives in `hw`.

## How it works

The allocator hands out frames from one fixed arena inside the kernel image and tracks them in a bitmap. It fails with `Exhausted` when every frame is taken. The x86_64 mapper builds 4-level tables out of those frames, with 4 KiB pages only. It works through a trait for table memory, so host tests run it without hardware.

With the `boot-paging` feature the core builds tables for itself and switches to them:

```mermaid
flowchart TD
  L["Limine's tables are active"] --> I["core builds its own tables, one mapping per image segment"]
  I --> S["write CR3: the new tables go live"]
  S --> A["ActiveTables: the only way to edit live tables"]
  A -->|"allowed"| M["map a user page, read it back"]
  A -.->|"refused"| U["a user page in the upper half"]
  A -.->|"refused"| T["a mapping of a live table frame"]
```

1. Limine leaves its own tables active when it hands over.
2. The core builds tables that map each segment of the image with its own permissions: code executable, data not.
3. It writes **CR3**, the register that points at the live top-level table.
4. From then on only the `ActiveTables` wrapper can map, so no raw mapper reaches the live tables.
5. `ActiveTables` maps a user page and the test reads it back. It refuses a user page in the upper half, which is kernel space, and it refuses to map the frames that hold the live tables.

aarch64 and riscv64 run with translation off and get the allocator only. There is no map system call and no per-domain address space yet. [ADR 0007](../../docs/adr/0007-exokernel-interface.md) defines the interface that will own both.

## Terms

| Term | Meaning |
|---|---|
| Frame | a 4 KiB piece of physical memory |
| Arena | the fixed block of frames the allocator draws from |
| Page table | the structure mapping addresses to frames, with permissions |
| CR3 | the x86_64 register that points at the live top-level table |
| Upper half | the high addresses reserved for the kernel |
| `ActiveTables` | the only type that can edit the live tables |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/kernel/src/mem` | the frame allocator (`frame`) and the page-table mapper (`paging.rs`) |
| `crates/hw/src/x86_64.rs` | `load_cr3`, the write that switches tables |
| `crates/kernel-image/src/entry.rs` | `ActiveTables` and the `boot-paging` sequence on x86_64 |

## Governing documents

- [ADR 0006: test strategy and unsafe policy](../../docs/adr/0006-test-strategy-and-unsafe-policy.md)
- [ADR 0007: exokernel interface](../../docs/adr/0007-exokernel-interface.md)
- [Chunk 033: frame allocator and x86_64 page tables](../../docs/chunks/033-frame-allocator-x86-page-tables/spec.md)
