# spikes/boot-path/

Status: Draft (2026-12-06). Runs the boot-path points that ADR 0004 and the privilege-model note assign to [#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4) ([chunk 012](../../docs/chunks/012-boot-path-toolchain/spec.md), spec §4.3) on QEMU. Throwaway: nothing is built on it. So far: aarch64 only.

## When this applies

- You want to repeat the runs behind the boot-path note, or need a working example of entering EL2, dropping to EL1 with an EL2 stub, and taking an `hvc` and a timer interrupt at EL1.

## Contents

- `Cargo.toml`: the package, feature `el2` (the run's option: the entry code fails the run unless `CurrentEL` is 2), and the runs.
- `Cargo.lock`: committed; no dependencies.
- `build.rs`, `link-aarch64.ld`: the linker script (one load segment; the stack is an output section in it).
- `src/main.rs`: serial output, the panic handler. `src/aarch64.rs`: entry code, the EL2 setup, vectors, the checks; its header lists what it does not set up.

## How to run

```sh
cargo xtask spike run boot-path --arch aarch64
```

## Checks

| Check | What it shows | State |
|---|---|---|
| 1a | `CurrentEL` is 2; `HCR_EL2`/`CNTHCTL_EL2` set; `eret` to EL1; an EL2 stub takes an `hvc` from EL1 (EC 0x16, x0 passed) | kept |
| 1b | EL1 takes its physical timer interrupt (needs `CNTHCTL_EL2`, `HCR_EL2.IMO` clear; GICv2, `virt`'s default, not pinned) | kept |
| 2, 3 (riscv64) | not written yet | |

## What it showed

See the [chunk log](../../docs/chunks/012-boot-path-toolchain/log.md) for each run's command and output. Builder's first runs (QEMU on this Mac, uncommitted code): `aarch64-el2-tcg` passes 1a and 1b; `aarch64-el2-hvf` enters at EL2 and passes 1a, and 1b fails: the timer's `ISTATUS` is set but no interrupt reaches EL1 (the same with the virtual timer, PPI 27, tried once by hand). Cause not established.
