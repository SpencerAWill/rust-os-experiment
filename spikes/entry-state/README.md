# spikes/entry-state/

Status: Living (2026-11-28). What state the CPU is in when QEMU's `-kernel` enters a bare ELF at its entry point, on the `virt` machines of aarch64 and riscv64. Serves [M0.4](../../docs/chunks/m0.4-spike-runner/spec.md) (spec §4.1, §4.7) and is the template for M1.1's spikes.

## When this applies

- You are writing a spike that boots under QEMU and want a starting point: entry code, linker scripts, UART output and run metadata for both architectures.
- You need to know what registers and privilege level a bare ELF starts with under `-kernel`.

## Contents

- `Cargo.toml`: the package, the `nobios` feature (riscv64 only: link at the start of DRAM for `-bios none`) and the four runs in `[[package.metadata.spike.run]]`.
- `Cargo.lock`: committed; no dependencies.
- `build.rs`: picks the linker script from the target and `nobios`.
- `link-*.ld`: aarch64 at `0x4020_0000` (2 MiB into RAM, to stay clear of where QEMU may place the device tree; not measured); riscv64 at `0x8020_0000`, where OpenSBI jumps; riscv64 `nobios` at `0x8000_0000`, the start of DRAM.
- `src/`: `main.rs` (UART output, the marker, the panic handler), `aarch64.rs` and `riscv64.rs` (entry code: save the entry registers, set a stack, call Rust).

## How to run

By hand, from this directory (the repository's toolchain and targets):

```sh
cargo build --locked --target aarch64-unknown-none                         # aarch64 runs
cargo build --locked --target riscv64gc-unknown-none-elf                   # riscv64-opensbi
cargo build --locked --target riscv64gc-unknown-none-elf --features nobios # riscv64-nobios
qemu-system-<arch> -nographic -monitor none -no-reboot -m 256M -nic none <run's qemu args> -kernel <elf>
```

The guest prints its entry line and `SPIKE DONE`, then waits in `wfi`: QEMU does not exit on its own, so bound it with a process that kills it (a shell `alarm` does not; see the [log](../../docs/chunks/m0.4-spike-runner/log.md)). Use a separate `CARGO_TARGET_DIR` per build, since the `nobios` build overwrites the other riscv64 ELF.

## What it showed

QEMU 11.1.3 on an M4 Pro Mac, 2026-11-28, logged in the [M0.4 log](../../docs/chunks/m0.4-spike-runner/log.md) with the commands:

| Run | QEMU arguments | Entry line |
|---|---|---|
| `aarch64-tcg` | `-M virt -cpu max -accel tcg` | `arch=aarch64 CurrentEL=1 x0=0x0000000000000000` |
| `aarch64-hvf` | `-M virt -cpu host -accel hvf` | `arch=aarch64 CurrentEL=1 x0=0x0000000000000000` |
| `riscv64-opensbi` | `-M virt -bios default` | `arch=riscv64 mode=S a0=0x0000000000000000 a1=0x000000008fe00000` |
| `riscv64-nobios` | `-M virt -bios none` | `arch=riscv64 mode=M a0=0x0000000000000000 a1=0x000000008fe00000` |

- aarch64 enters a bare ELF at EL1 with `x0` = 0, under both TCG and HVF: no device-tree pointer is passed.
- riscv64 enters with `a0` = hart 0 and `a1` = the device tree at `0x8fe0_0000`, in S-mode behind OpenSBI v1.8.1 and in M-mode without firmware.
- x86_64 (a throwaway ELF64, not kept) is refused: `Error loading uncompressed kernel without PVH ELF Note`. A boot protocol is M1.2's question.
- Not measured: where QEMU puts the aarch64 device tree for a bare ELF, and `virtualization=on` or the H extension (M1.1).
