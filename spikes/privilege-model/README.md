# spikes/privilege-model/

Status: Living (2026-12-06). Runs two ways of placing the exokernel core on aarch64 and riscv64 under QEMU, so that the privilege-model note and ADR rest on running code. Serves [#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3) ([chunk 009](../../docs/chunks/009-privilege-model/spec.md), spec §4.3) and the note [privilege-model](../../docs/research/privilege-model/README.md). Throwaway: nothing is built on it.

## When this applies

- You want to repeat or extend the runs behind the privilege-model note.
- You need a working example of entering a lower mode, taking a call, a fault and a timer interrupt on aarch64 or riscv64 (a start for the boot path of #4 and the call ABI of #6).

## Contents

- `Cargo.toml`: the package, the `hext` (riscv64) and `el2` (aarch64) features that select option B, and six runs in `[[package.metadata.spike.run]]`.
- `Cargo.lock`: committed; no dependencies.
- `build.rs`: picks the linker script from the target.
- `link-*.ld` (one per architecture): the core, a 2 MiB guest block and a hole after it that is never mapped for the guest.
- `src/main.rs`: UART output, the `CHECK` line format, the `SPIKE DONE` marker (printed only if no check failed), the panic handler.
- `src/aarch64.rs`, `src/riscv64.rs`: entry code, the core's tables and trap handler, a guest of a few instructions, the four checks. Each module's header lists what it does not set up.

## How to run

```sh
cargo xtask spike run privilege-model                  # all six runs
cargo xtask spike run privilege-model --arch riscv64   # one architecture
```

Each run prints `CHECK <n> <name>: PASS`, `FAIL (<why>)` or `NOT RUN (<why>)` for four checks: the core's mode at entry; a guest calls the core; the guest touches memory the core did not map and the core takes the fault; a guest looping forever is preempted by the core's timer interrupt.

## What it showed

QEMU 11.1.3 on an Apple M4 Pro, 2026-12-06; each run's command and condensed output is in the [chunk log](../../docs/chunks/009-privilege-model/log.toml) (steps 2 and 3, and the re-runs after review).

| Run | Option | QEMU arguments | Result |
|---|---|---|---|
| `aarch64-a-tcg` | A: core EL1, guest EL0 | `-M virt,gic-version=3 -cpu max -accel tcg` | four checks pass |
| `aarch64-a-hvf` | A | `-M virt,gic-version=3 -cpu host -accel hvf` | four checks pass; option A also runs under HVF at EL1 |
| `aarch64-b-tcg` | B: core EL2, guest EL1, stage 2 | `-M virt,virtualization=on,gic-version=3 -cpu max -accel tcg` | four checks pass |
| `aarch64-b-hvf` | B | `-M virt,virtualization=on,gic-version=3 -cpu host -accel hvf` | four checks pass; output identical to TCG, so HVF gives the guest EL2 here |
| `riscv64-a-opensbi` | A: core S-mode, guest U-mode | `-M virt -cpu rv64,h=false -bios default` | four checks pass |
| `riscv64-b-opensbi` | B: core HS-mode, guest VS-mode, G-stage (feature `hext`) | `-M virt -cpu rv64,h=true -bios default` | four checks pass |

- Option A's timer only preempted the EL0 guest once the guest started with `PSTATE.I` clear; an IRQ routed to EL1 is masked by it from EL0.
- QEMU's default `rv64` CPU has the H extension, so option A needs `h=false` to enter in S-mode rather than HS-mode.
- The EL2 physical timer is delivered under HVF. The lost EL2 virtual timer in [dev-environment](../../docs/research/dev-environment.md#hvf-nested-virtualisation-el2) was not measured: the spike never arms it.

## What it does not set up

One core or hart, one guest, no `-smp`; no virtual interrupt controller beyond the timer (no GIC List registers, no AIA guest files); no VHE (aarch64 option C); no x86_64 (the runner boots only aarch64 and riscv64, and TCG has no VMX); no guest stage 1 in option B; no floating-point or vector state saved. Each source file's header has the full list. Whether SBI TIME ran through Sstc or the machine timer was not looked at.
