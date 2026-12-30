# 049: aarch64 page tables (summary)

## What we are building

The aarch64 kernel now turns on address translation at boot. It runs in the upper half of the address space, with all of RAM mapped there and an unmapped guard page under its stack, and user programs run from their own pages in the lower half.

## Why

Before this chunk a user program could overwrite the kernel, including the capability table, so nothing the kernel recorded about ownership was enforced.

## Diagram

```mermaid
flowchart TB
  subgraph TTBR1["Upper half: kernel only"]
    DM["All RAM and the UART<br/>kernel image inside it"]
  end
  subgraph TTBR0["Lower half: user"]
    UC["program: read, execute"]
    US["stack: read, write"]
  end
  UC -. "touching the upper half faults" .-> DM
```

## What changes for a reader of the code

- `kernel-image` start stub and link script: builds early tables, turns the MMU on, jumps high.
- `kernel::mem::paging`: one walk, with an x86_64 and an aarch64 entry format.
- `hw::aarch64`: loads the tables; the test program runs from user pages and starts with zeroed registers.
- `ActiveTables::map`: adds user mappings of RAM only.
- `xtask`: `--paging` works on aarch64.

## What the maintainer needs to decide or understand

The one thing to explain afterwards: why the direct map gives the core every frame by adding a constant, and why the kernel sits inside it (one kernel address per page, so no writable copy of its own code).

The cost: a core bug can reach any guest's memory.
