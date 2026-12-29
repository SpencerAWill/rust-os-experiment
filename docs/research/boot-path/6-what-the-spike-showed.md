# Boot path and toolchain: 6. What the spike showed

Status: Reference: not a decision (2026-12-06); the evidence for [ADR 0005](../../adr/0005-boot-path-and-toolchain.md), which decides. A part of [the boot path and toolchain note](README.md).

## 6. What the spike showed

The spike [`spikes/boot-path/`](../../../spikes/boot-path/README.md) is a small test program, not a core: it boots under QEMU with option C, runs a few checks on how the machine was handed over, and prints the result. It answers three questions the sections above could only read about: can a core entered at EL2 on aarch64 leave EL2 and still use it, can a riscv64 core arm its timer through firmware or directly, and can it start and interrupt a second hart. The five runs were made on QEMU 11.1.3 at commit `87f6319` and re-run at `4333b9d`, whose spike sources differ only in comments ([log](../../chunks/012-boot-path-toolchain/log.toml), 2026-12-06, the "final spike runs at 4333b9d" entry, which holds each run's output). The commands, checks and what each run does not set up are in the [spike README](../../../spikes/boot-path/README.md); this section keeps what the README does not say.

### 6.1 The five runs

| Run | QEMU options (and Cargo feature) | Result (measured here) |
|---|---|---|
| `aarch64-el2-tcg` | `-M virt,virtualization=on,gic-version=3 -cpu max -accel tcg` (`el2`) | runner `ok`: 1a and 1b passed, `SPIKE DONE` |
| `aarch64-el2-hvf` | `-M virt,virtualization=on,gic-version=3 -cpu host -accel hvf` (`el2`) | runner `ok`: 1a and 1b passed, `SPIKE DONE` |
| `riscv64-sbi-time` | `-M virt -cpu rv64,sstc=false,h=false -bios default` | runner `ok`: 2a and 2b passed, `SPIKE DONE` |
| `riscv64-sstc` | `-M virt -cpu rv64,sstc=true,h=false -bios default` (`sstc`) | runner `ok`: 2a, 2b and 2c passed, `SPIKE DONE` |
| `riscv64-smp` | `-M virt -cpu rv64,sstc=false,h=false -smp 2 -bios default` (`smp`) | runner `ok`: 2a, 2b and 3 passed, `SPIKE DONE` |

The options come from the spike's [`Cargo.toml`](../../../spikes/boot-path/Cargo.toml); the results from the "final spike runs at 4333b9d" entry. A failed check prints `FAIL` and halts before the marker ([`riscv64.rs`](../../../spikes/boot-path/src/riscv64.rs), `fail` and `fail_with`; [`aarch64.rs`](../../../spikes/boot-path/src/aarch64.rs), each `FAIL` followed by `halt`), so a run the runner reports `ok` passed every check it has. The firmware is QEMU 11.1.3's `-bios default`, OpenSBI v1.8.1, in every riscv64 run (the final-runs entry). Its banner printed `Runtime SBI Version : 3.0` and `Boot HART Base ISA : rv64imafdc`, and a HART count of 2 in `riscv64-smp` only (the final-runs entry; the base ISA in each of the three runs also in the riscv64 re-run entry, at `3a3691d`). The standard-extension list, with `time`, `ipi` and `hsm`, and `Platform HSM Device: ---` alongside the listed `hsm`, were logged only in the first riscv64 entries (the `riscv64-sbi-time` and `riscv64-smp` entries, which ran with H on).

What the runs establish, beyond §3.6 and §3.7: QEMU's `-kernel` entered at EL2 under both accelerators; the entry code wrote `HCR_EL2` with only `RW` set (so `E2H`, `TGE` and `IMO` are 0), set `CNTHCTL_EL2`, installed an EL2 vector table and returned to EL1 with `eret` ([`aarch64.rs`](../../../spikes/boot-path/src/aarch64.rs), `entry_rust`); this is a non-VHE EL2, and leaving an EL2 that Limine set up with VHE (§2.1) was not run. On riscv64, each run reads the `sstc` state from the devicetree OpenSBI passed in `a1` and fails on a mismatch with its feature, and the devicetree followed the `-cpu` option both ways (the log's entry on `-cpu rv64,sstc=false` dropping `sstc` from `riscv,isa`).

**The H extension is off in the riscv64 runs.** QEMU 11.1.3's default `rv64` CPU has the H extension: without `h=false`, the devicetree QEMU generates lists `riscv,isa = "rv64imafdch_..."` for every hart (measured here: `-M virt,dumpdtb=` with the runs' options minus `h=false`, read with `dtc`, [log](../../chunks/012-boot-path-toolchain/log.toml), 2026-12-06, the riscv64 H-extension entry), and the hypervisor extension "changes supervisor mode into hypervisor-extended supervisor mode (HS-mode ...)" (`riscv-isa-manual` 20261127 Vol. II, Chapter 5, introduction). The runs pass `h=false` in `-cpu` ([`Cargo.toml`](../../../spikes/boot-path/Cargo.toml)), and the spike fails a run whose devicetree `riscv,isa` base string contains `h` ([`riscv64.rs`](../../../spikes/boot-path/src/riscv64.rs), `dtb_has_h`; that check failed all three runs without `h=false`, the riscv64 re-run entry). So checks 2a to 3 ran in S-mode on harts without H. A core in HS-mode on a CPU with `h=true` is not run (§7.3).

### 6.2 What the runs do not set up

The full list per run is in the [spike README](../../../spikes/boot-path/README.md) and each source file's header. Beyond it: FP is turned on only so compiler-generated code cannot trap (§4.1), and on aarch64 late (§3.7); the GIC is driven at `virt`'s fixed addresses, not discovered from the devicetree, with no ITS; and only the dev profile runs (one aarch64 release build was booted by hand, the log's `hvc` clobber entry). None of the runs is a core: no page tables, no user mode, no guest, no memory map consumed. Option A and option B were not booted (§2.1, §2.2), and no x86_64 run exists (the runner boots aarch64 and riscv64 only; §2.3 has the measured x86_64 `-kernel` refusal).

### 6.3 Size and cut state

The sources are 546 lines at `4333b9d`, and no check was cut: each of 1a, 1b, 2a, 2b, 2c and 3 ran (the spike README; the final-runs entry).
