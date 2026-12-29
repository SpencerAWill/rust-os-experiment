# spikes/entry-state/

Status: Living (2026-11-28). What state the CPU is in when QEMU's `-kernel` enters a bare ELF at its entry point, on the `virt` machines of aarch64 and riscv64. Serves [M0.4](../../docs/chunks/004-spike-runner/spec.md) (spec §4.1, §4.7) and is the template for [#3](https://github.com/SpencerAWill/rust-os-experiment/issues/3)'s spikes.

## When this applies

- You are writing a spike that boots under QEMU and want a starting point: entry code, linker scripts, UART output and run metadata for both architectures.
- You need to know what registers and privilege level a bare ELF starts with under `-kernel`.

## Contents

- `Cargo.toml`: the package, the `nobios` feature (riscv64 only: link at the start of DRAM for `-bios none`) and the four runs in `[[package.metadata.spike.run]]`.
- `Cargo.lock`: committed; no dependencies.
- `build.rs`: picks the linker script from the target and `nobios`.
- `link-*.ld`: each reserves a 16 KiB stack in a `.stack` section; aarch64 at `0x4020_0000` (2 MiB into RAM, to stay clear of where QEMU may place the device tree; not measured); riscv64 at `0x8020_0000`, where OpenSBI jumps; riscv64 `nobios` at `0x8000_0000`, the start of DRAM.
- `src/`: `main.rs` (UART output, the marker, the panic handler), `aarch64.rs` and `riscv64.rs` (entry code: save the entry registers, set a stack, call Rust). As a template it assumes one core: without firmware (`nobios`) every riscv64 hart enters `_start` on one stack, while under OpenSBI only the boot hart enters. It does not turn FP/SIMD on (aarch64 `CPACR_EL1.FPEN`, riscv64 `sstatus.FS`), though the compiler may emit it (`neon` on `aarch64-unknown-none`); see the entry files.

## How to run

```sh
cargo xtask spike run entry-state                 # all four runs
cargo xtask spike run entry-state --arch riscv64  # the riscv64 runs only
```

The guest prints its entry line and `SPIKE DONE`, then waits in `wfi`. QEMU does not exit on its own, so the runner stops it once the marker appears. If you boot it by hand, bound QEMU with a process that kills it: `perl -e 'alarm …; exec …'` does not stop it ([log](../../docs/chunks/004-spike-runner/log.toml)).

## What it showed

QEMU 11.1.3 on an Apple M4 Pro (macOS 26.6.2, [M0.1 log](../../docs/chunks/001-dev-environment/log.toml)), 2026-11-28, by hand and then through `cargo xtask spike run entry-state` (the same lines both ways), logged with the commands in the [M0.4 log](../../docs/chunks/004-spike-runner/log.toml):

| Run | QEMU arguments | Entry line |
|---|---|---|
| `aarch64-tcg` | `-M virt -cpu max -accel tcg` | `arch=aarch64 CurrentEL=1 x0=0x0000000000000000` |
| `aarch64-hvf` | `-M virt -cpu host -accel hvf` | `arch=aarch64 CurrentEL=1 x0=0x0000000000000000` |
| `riscv64-opensbi` | `-M virt -bios default` | `arch=riscv64 mode=S a0=0x0000000000000000 a1=0x000000008fe00000` |
| `riscv64-nobios` | `-M virt -bios none` | `arch=riscv64 mode=M a0=0x0000000000000000 a1=0x000000008fe00000` |

- aarch64 enters a bare ELF at EL1 with `x0` = 0, under both TCG and HVF: no device-tree pointer is passed.
- riscv64 enters with `a0` = hart 0 and `a1` = the device tree at `0x8fe0_0000`, in S-mode behind OpenSBI v1.8.1 and in M-mode without firmware.
- x86_64 (a throwaway ELF64, not kept) is refused: `Error loading uncompressed kernel without PVH ELF Note`. A boot protocol is [#4](https://github.com/SpencerAWill/rust-os-experiment/issues/4)'s question.
- Not measured: where QEMU puts the aarch64 device tree for a bare ELF, and `virtualization=on` or the H extension (#3).
