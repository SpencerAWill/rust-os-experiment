# 050: riscv64 page tables (summary)

## What we are building

The riscv64 kernel turns on address translation at boot. It runs in the upper half of the address space, with RAM mapped there and an unmapped guard page under its stack, and user programs run from their own pages in the lower half.

## Why

Before this, a user program on riscv64 could overwrite the kernel, so nothing the kernel recorded about ownership was enforced.

## Diagram

```mermaid
flowchart TB
  subgraph Root["One root table (satp)"]
    UP["Upper half: kernel only<br/>RAM above the firmware, and the UART"]
    LO["Lower half: user<br/>program and stack"]
  end
  LO -. "touching the upper half faults" .-> UP
  FW["OpenSBI firmware<br/>first 2 MiB of RAM"] -. "not mapped" .- UP
```

## What changes for a reader of the code

- `kernel-image` stub and link script: early table, translation on, jump high.
- `kernel::mem`: a riscv64 entry format; layout, mapping rules and checks shared with aarch64.
- `hw::riscv64`: loads the tables; the trap stub parks on a frame outside the stack; the test program runs from user pages.
- `xtask` and CI: `--paging` on all three architectures.

## What the maintainer needs to decide or understand

The one thing to explain: riscv64 has one root table, so every future address space carries the kernel's upper half, fixed at boot.

The cost: the chunk rearranges working aarch64 code, and a core bug can reach any guest's memory.
