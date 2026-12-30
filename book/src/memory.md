# Memory

Status: Living (2026-12-30)

## What this is

How the core hands out physical memory and builds page tables. The frame allocator and mapper are portable code with host tests. The images of the three architectures use them; the `paging` boot scenario (`BOOT_SCENARIO=paging`) tests them.

## The idea

Memory arrives as raw bytes at physical addresses. A **frame** is a 4 KiB piece of it. Two jobs follow. First, track which frames are in use: the **allocator**. Second, decide which **virtual** addresses a program sees and with what permissions: the **mapper**, which writes the processor's page tables.

The mapper refuses by default. It will not make a page both writable and executable (**W^X**). It will not map a user page in the kernel half of the address space. It checks every request before it changes any table, so a refused request leaves nothing behind ([ADR 0006](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0006-test-strategy-and-unsafe-policy.md)).

## How it works

The allocator is an array with one flag per frame. `alloc` returns the lowest free frame. `free` refuses an address outside the arena or a frame that is not allocated. A frame is not cleared on return. The arena is 1 MiB inside the image, so there are no pages to ask for from anyone else.

Follow one request, the `--paging` run on x86_64 (aarch64 and riscv64 are below):

```mermaid
sequenceDiagram
  participant K as kmain
  participant M as Mapper
  participant A as Allocator
  K->>M: new
  M->>A: alloc root table
  K->>M: map 0x4000_0000 to a frame
  M->>A: alloc 3 table frames
  K->>M: map 0xffff_8000_0000_0000
  M-->>K: refused UpperHalf
```

1. `Mapper::new` takes a frame for the top-level table and zeroes it.
2. The image maps its own code, data and arena with their real permissions, then loads the new tables into `CR3`. The `CR3` load is `unsafe`. It first checks that every image page translates to where it runs.
3. `map(virt, phys, perms)` checks the request in a fixed order: readable, not both writable and executable, aligned, in range, canonical, not in the upper half for a user page, not already mapped. Only then does it walk the levels (four, or three on riscv64), allocating missing tables.
4. The test maps a user page, writes a pattern and reads it back. It then tries the upper half, the table frames themselves, and mappings of kernel image frames (a text frame, a data frame and the last frame before the arena). A user mapping, a writable mapping and an executable mapping of an image frame are all refused, so the image has no writable or executable alias. A read-only supervisor mapping of an image frame is allowed. The test data frame, the one frame the user page maps, is allowed non-executable and refused when the mapping is executable.

Real output:

```text
mm: arena phys=0x0000000009a3b000 frames=255
mm: tables switched cr3=0x0000000009a3b000
mm: user page 0x0000000040000000 -> 0x0000000009b3a000 read back 0xa5a5a5a5a5a5a5a5
mm: refused 0xffff800000000000 UpperHalf
mm: refused 0x0000000009a3b000 TableFrame
mm: refused 0x0000000009a42000 TableFrame
mm: refused 0x0000000009a19000 ImageFrame user=true w=true x=false
mm: refused 0x0000000009a19000 ImageFrame user=false w=true x=false
mm: refused 0x0000000009a19000 ImageFrame user=false w=false x=true
mm: refused 0x0000000009a19000 ImageFrame user=false w=true x=true
mm: refused 0x0000000009a2e000 ImageFrame user=true w=true x=false
mm: refused 0x0000000009a2e000 ImageFrame user=false w=true x=false
mm: refused 0x0000000009a2e000 ImageFrame user=false w=false x=true
mm: refused 0x0000000009a2e000 ImageFrame user=false w=true x=true
mm: refused 0x0000000009a3a000 ImageFrame user=true w=true x=false
mm: refused 0x0000000009a3a000 ImageFrame user=false w=true x=false
mm: refused 0x0000000009a3a000 ImageFrame user=false w=false x=true
mm: refused 0x0000000009a3a000 ImageFrame user=false w=true x=true
mm: allowed 0x0000000009a19000 read-only supervisor
mm: refused 0x0000000009b3a000 ImageFrame user=false w=false x=true
mm: refused 0x0000000009b3a000 ImageFrame user=true w=false x=true
mm: all checks passed
```

The intermediate tables are permissive, and the leaf page carries the real permissions. `translate` returns the effective permissions, the AND of all the levels.

### aarch64 and riscv64

The kernel runs in the high half of the address space and user programs in the low half ([ADR 0013](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0013-aarch64-address-layout.md), [ADR 0014](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0014-riscv64-address-layout.md)). RAM is mapped at a fixed offset, the **direct map**, so the core can reach any frame. Every boot builds these tables: code is read and execute, constants are read only, the rest is read and write, and one unmapped **guard page** sits below the stack. User mappings are the only ones that can be added afterwards, and only of RAM: the UART and other device pages are refused (`NotRam`). Its `--paging` run also tries that mapping of the UART page.

On riscv64 the first 2 MiB of RAM hold the firmware (OpenSBI). The core neither maps nor hands them out. The core also never lets itself read user pages (`sstatus.SUM` stays clear): it reaches a user's frame through the direct map.

## Terms

| Term | Meaning |
|---|---|
| Frame | a 4 KiB piece of physical memory |
| Arena | the 1 MiB region the allocator manages; 255 frames are allocatable |
| Page table | the structure the processor walks to translate addresses |
| Direct map | every RAM frame at a fixed virtual offset |
| Guard page | an unmapped page that catches an overflow |
| W^X | no page is both writable and executable |
| `CR3` | the x86_64 register holding the top table's address |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/kernel/src/mem/frame/` | the allocator |
| `crates/kernel/src/mem/paging.rs`, `paging/` | the mapper, its checks, the three entry formats |
| `crates/kernel/src/mem/layout.rs` | the aarch64 and riscv64 kernel map |
| `crates/kernel/src/mem/image.rs` | what may be mapped |
| `crates/kernel-image/src/entry/paging_high.rs` | aarch64 and riscv64 tables and switch |
| `crates/kernel-image/src/boot/paging_checks_high.rs` | their `paging` checks |
| `crates/hw/src/{aarch64,riscv64}.rs` | table memory, switch |
| `crates/hw/src/x86_64.rs` | `CR3` load, table memory |
| `crates/kernel-image/src/entry/paging.rs` | image tables, switch, test page |
| `crates/kernel-image/src/entry/limine.rs` | the Limine request for the image's base address |
| `crates/kernel-image/src/boot/paging_checks.rs` | the x86_64 `paging` checks |

## Governing documents

- [ADR 0006: test strategy and unsafe policy](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0006-test-strategy-and-unsafe-policy.md)
- [ADR 0007: exokernel interface](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0007-exokernel-interface.md)
- [ADR 0010: crate and workspace layout](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0010-crate-and-workspace-layout.md)
- [crates/kernel/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/crates/kernel/README.md)
