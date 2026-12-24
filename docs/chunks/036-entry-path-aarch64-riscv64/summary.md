# 036: Entry path on aarch64 and riscv64: a user-mode call into the core (summary)

## What we are building

A small program runs in user mode (EL0 on aarch64, U-mode on riscv64), makes a call with the entry instruction (`SVC #0` or `ECALL`), and the kernel core receives it, reads the call number and six arguments from the registers [ADR 0007](../../adr/0007-exokernel-interface.md) F.1 names, returns two results and resumes the program after the call. The core and the program each check their side. The trap stubs gain the return path they lacked, and the empty [hook](../../glossary.md) functions of [ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md) are added.

## Why

F.1's register convention rests on the manuals alone. Until a real user-mode call crosses into the core, a wrong register or a missing hook site would only appear once guests depend on it. Both architectures can do this with translation off, so it needs no paging work.

## Diagram

```mermaid
flowchart LR
  P[user program] -- "SVC / ECALL" --> S[trap stub: save frame]
  S --> H[kernel::call::handle]
  H --> K1[hook: call made]
  K1 --> K2[hook: call result]
  K2 --> K3[hook: return to domain]
  K3 --> R[stub: restore, eret / sret]
  R --> P
```

## What changes for a reader of the code

- `crates/kernel/src/call.rs` (new): frame access, dispatch, the two test call numbers.
- `crates/kernel/src/hook.rs` (new): five empty functions.
- `crates/hw/src/aarch64.rs`, `riscv64.rs`: the stubs' restore path, `enter_user`, the test program (`unsafe`, already approved modules).
- `crates/kernel-image`: the `boot-entry` feature; `xtask`: `run --entry`.

## What the maintainer needs to decide or understand

- The user program shares the kernel's memory: this proves the register convention, not isolation.
- Hooks 3 and 5 are defined but not called, because no event writer or interrupt entry exists yet; this narrows the issue's "five sites".
- The call numbers `0x7e570001` and `0x7e570002` are test numbers, not the interface.
