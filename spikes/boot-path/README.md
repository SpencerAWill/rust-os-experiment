# spikes/boot-path/

Status: Living (2026-12-06). Runs the boot-path points that ADR 0004 and the privilege-model note assign to [#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4) ([chunk 012](../../docs/chunks/012-boot-path-toolchain/spec.md), spec §4.3) on QEMU. Throwaway: nothing is built on it. aarch64 and riscv64.

## When this applies

- You want to repeat the runs behind the boot-path note, or need a working example of entering EL2, dropping to EL1 with an EL2 stub, and taking an `hvc` and a timer interrupt at EL1, or of arming a timer through SBI and `stimecmp`, and starting a second hart and interrupting it through SBI on riscv64.

## Contents

- `Cargo.toml`: the package, features `el2` (aarch64: the entry code fails the run unless `CurrentEL` is 2), `sstc` and `smp` (riscv64: `sstc` is the expected state, the run fails when the devicetree's `riscv,isa` disagrees; it adds check 2c; `smp` adds check 3), and the five runs.
- `Cargo.lock`: committed; no dependencies.
- `build.rs`: picks the linker script from the target.
- `link-aarch64.ld`: the aarch64 linker script (one load segment; the stack is an output section in it).
- `link-riscv64.ld`: the riscv64 one (the same; two stacks, boot hart and second hart).
- `src/main.rs`: serial output, the panic handler. `src/aarch64.rs`, `src/riscv64.rs`: entry code, setup, vectors, the checks; each header lists what it does not set up.

## How to run

```sh
cargo xtask spike run boot-path --arch aarch64
cargo xtask spike run boot-path --arch riscv64
```

## Checks

| Check | What it shows | State |
|---|---|---|
| 1a | `CurrentEL` is 2; `HCR_EL2`/`CNTHCTL_EL2` set; `eret` to EL1; an EL2 stub takes an `hvc` from EL1 (EC 0x16, x0 passed) | kept |
| 1b | EL1 takes its physical timer interrupt (needs `CNTHCTL_EL2`, `HCR_EL2.IMO` clear, `ICC_SRE_EL2`; GICv3, pinned with `gic-version=3`, and the run fails unless `GICD_PIDR2` says v3) | kept |
| 2a | the firmware's `sbi_probe_extension` finds `TIME` | kept |
| 2b | `sbi_set_timer` arms a timer and S-mode takes the supervisor timer interrupt (OpenSBI); a stale deadline is cleared first, `sip.STIP` must be clear before arming, and `time` at the trap must be at or after the deadline | kept |
| 2c | with `sstc`, S-mode writes `stimecmp` and takes the interrupt (same guards as 2b) | kept |
| 3 | `HSM` `hart_start` brings up hart 1, SBI `IPI` interrupts it, it reports the supervisor software interrupt | kept |

Not set up, per run (the whole list is in each source file's header): every run: the MMU (satp 0 / MMU off), the PLIC and AIA, the stack guard, `.bss` zeroing (QEMU's loader does it), restoring `stvec`/`sscratch`, FP beyond turning on `sstatus.FS`. `aarch64-el2-tcg` and `aarch64-el2-hvf`: secondary cores, stage-2 translation, the virtual timer, caches, most vector slots, more than one GIC redistributor, GIC priorities beyond `ICC_PMR_EL1`, end of interrupt, GICv2. `riscv64-sbi-time`: `stimecmp` (SBI is the only path), a second hart, SSWI/ACLINT, the H extension. `riscv64-sstc`: a second hart, SSWI/ACLINT, the H extension; checks 2a and 2b run too. `riscv64-smp`: `stimecmp`, SSWI/ACLINT, the H extension, any hart id but 0 and 1 (the other hart is assumed to be `1 - boot hart`).

## What it showed

All five runs pass at commit `4333b9d` (QEMU 11.1.3, OpenSBI v1.8.1); the sources are 546 lines (`aarch64.rs` 208, `main.rs` 54, `riscv64.rs` 284). Each run's command and output are in the [chunk log](../../docs/chunks/012-boot-path-toolchain/log.toml), the "final spike runs at 4333b9d" entry; what earlier versions got wrong (a GICv2 driver under HVF, a timer check that passed on a pending interrupt, the H extension left on) is in the entries before it, and what the runs mean is in the [boot-path note](../../docs/research/boot-path/README.md), §3.6, §3.7 and §6. The runs use `aarch64-unknown-none` and `riscv64gc-unknown-none-elf`, the two targets the runner builds, not the softfloat targets ADR 0005 picks for the core; the runner builds the dev profile only.
