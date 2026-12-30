# Privilege and faults

Status: Living (2026-12-30)

## What this is

Which code runs with which authority, and what happens when something goes wrong. The core runs in kernel mode and installs a trap handler that reports faults. Guests in user mode are designed ([ADR 0004](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0004-privilege-model.md)); on every architecture a test program already enters user mode once and calls into the core, and nothing else does yet.

## The idea

A processor has privilege levels. Code at the high level can touch any register, device and page table. Code at the low level cannot, and the processor stops it when it tries. This wall keeps a guest from taking the machine.

| | Core (kernel mode) | Guest (user mode) |
|---|---|---|
| x86_64 | ring 0 | ring 3 |
| aarch64 | EL1 | EL0 |
| riscv64 | S-mode | U-mode |

The alternative was to run each guest as a virtual machine, with the hardware's virtualisation support. ADR 0004 chose user-mode guests first and keeps virtual-machine guests possible later. User mode is simpler and works on all three architectures under QEMU.

When the wall is hit, the processor makes a **trap**: it saves where it was and jumps to a handler the core registered. Faults, interrupts and system calls all arrive this way.

## How it works

Follow one fault. The `--fault` run loads from an unmapped address:

```mermaid
flowchart TD
  A[Load from unmapped address] --> B[Processor traps]
  B --> C[Assembly stub saves registers]
  C --> D[Rust handler builds a report]
  D --> E[Serial line, then park]
```

1. **Setup, in `kmain`.** `install` points the processor at the stub: `stvec` on riscv64, `VBAR_EL1` on aarch64, an IDT with a GDT and TSS on x86_64. The x86_64 double-fault, debug, NMI and machine-check gates each have their own stack, so a stack fault can still be reported and none of them pushes on a stack a guest chose.
2. **The stub** pushes every register into a `#[repr(C)]` frame laid out per architecture and calls the handler.
3. **The handler** reads the frame through a `Frame` trait: cause, program counter, fault address. It prints one line, the registers four to a line, then `trap: stopped`.
4. **It parks.** There is nothing to return to. A guard counts traps, so a fault inside the handler prints `trap: nested` once and then stays silent.

Real output on riscv64:

```text
fault test: trigger at 0xffffffc080204da8
trap: riscv64 load page fault cause=0x000000000000000d pc=0xffffffc080204da8 addr=0x0000000008000000
trap: stopped
```

The cause name differs per architecture: `load page fault` on riscv64, `data abort current` on aarch64, `page fault` on x86_64. CI checks for the right one. The user-mode call into the core is below.

### The first user call

On riscv64 the `--entry` run drops to user mode and runs a small test program. The program fills its registers with known values and makes a call (`ECALL`). The trap handler decodes it as a call, checks that the arguments, the saved registers and the return address survived, sets the results and returns to user mode. The program checks its own registers and results and makes a second call that reports a pass. It runs from its own user pages, read and execute only, with a separate stack page, and starts with its general registers zeroed. After the pass it reads a kernel address, so the run ends in a load page fault from U-mode. The call goes through five hook functions that do nothing yet ([ADR 0009](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0009-interposition-placement-and-first-feature.md)).

On aarch64 the program makes the same two calls with `SVC`, from pages set up the same way, and its run ends in a data abort from EL0.

On x86_64 the call is `SYSCALL`. The stub swaps in the kernel's per-core record with `swapgs`, switches to the kernel stack and saves the registers. The first call returns by `SYSRET`. The second is sent back by `IRETQ`, the slower path that also restores `cs`, `ss` and the flags, as the core does for a return address `SYSRET` cannot take. Both leave interrupts off. The program then reports a pass and reads a kernel address, so the run ends in the ordinary ring-3 page-fault report, which `xtask` checks (`cs` is the user code selector). The program is a page of its own, mapped user, read and execute only.

## Terms

| Term | Meaning |
|---|---|
| Trap | the processor's jump to the handler, for a fault, interrupt or call |
| Frame | the saved registers of the code that trapped |
| Park | stop forever in a low-power loop |
| Double fault | a fault while handling a fault; x86_64 only |
| TSS | x86_64 table that holds the trap stacks |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/kernel/src/trap.rs` | `Frame` trait, report, nested-trap guard |
| `crates/kernel-image/src/trap.rs` | the handler the image installs |
| `crates/hw/src/{x86_64,aarch64,riscv64}.rs` | vectors, stubs, frame layouts |

## Governing documents

- [ADR 0004: privilege model](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0004-privilege-model.md)
- [ADR 0009: interposition placement](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0009-interposition-placement-and-first-feature.md)
- [crates/hw/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/crates/hw/README.md)
