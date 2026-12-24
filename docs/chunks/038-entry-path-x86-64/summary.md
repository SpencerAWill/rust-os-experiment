# 038: Entry path on x86_64: a SYSCALL call into the core (summary)

## What we are building

A small program running in ring 3 on x86_64 makes a `SYSCALL` into the core. The core reads the call number and arguments, sends back two results and resumes the program after the call. Both returns (`SYSRET`, `IRETQ`) are exercised; the program then touches a kernel page and is stopped by the page-fault report.

## Why

Chunk 036 ran the first user-mode call on aarch64 and riscv64. x86_64 has not yet run [ADR 0007](../../adr/0007-exokernel-interface.md)'s register convention (F.1), and `SYSCALL` overwrites `RCX` and `R11`.

## Diagram

```mermaid
flowchart LR
  U[Ring 3 program] -- SYSCALL --> S[Entry stub: swap stack, build frame]
  S --> H[kernel::call::handle]
  H -- results, hooks --> S
  S -- SYSRET or IRETQ --> U
  U -- load from kernel page --> F[Page fault report]
```

## What changes for a reader of the code

- `hw::x86_64`: user segments in the GDT, the `SYSCALL` setup, the entry stub, `enter_user`, the test program.
- `kernel::trap` and `kernel::call`: `X86Frame` as a call frame, the flags rule, the canonical check and a third `Resume` value.
- `kernel-image` and `xtask`: the user pages and `run --arch x86_64 --entry`.
- Review round 1 added: the stub checks `rip` itself before `SYSRET`, `enter_user` zeroes the general registers, and vectors 1, 2 and 18 get their own `ist` stacks.
- Later rounds added a guest check of zeroed registers and a boot self-test of the stub's canonical test.

## What the maintainer needs to decide or understand

Decided: `SYSRET` with an `IRETQ` fallback; the user fault ends in the ordinary report; the program sits in its own `.user_text` section, mapped user read-execute by one narrow exemption. My calls to check: the `swapgs` per-core record, the TSS in slots 5 and 6, the third `Resume` value, and the extra call that forces the `IRETQ` path. The one thing to be able to explain: why a non-canonical return address must not go through `SYSRET`.
