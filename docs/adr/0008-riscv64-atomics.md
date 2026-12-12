# ADR 0008: The A extension in the riscv64 minimum

Status: Accepted (2026-12-08), in chore [#99](https://github.com/SpencerAWill/rust-os-experiment/issues/99). Amends [ADR 0003](0003-goals-and-minimum-hardware.md) in part: its riscv64 minimum row only.

## Context

[ADR 0007](0007-exokernel-interface.md)'s event protocol ([G.3](../research/exokernel-interface/g2-event-queue.md#g3-the-event-queue-and-the-event-record), item 3) needs an atomic swap and an atomic OR on memory the core and a guest share. On riscv64 those are `AMOSWAP` and `AMOOR`, which belong to the Zaamo extension (`riscv-isa-manual` 20261127, Vol. I §5.6). "The A extension comprises the Zalrsc and Zaamo extensions" (Vol. I §5.1), and the RVA20U64 profile lists "A Atomic instructions" among its mandatory extensions (Vol. III §3.1.2). ADR 0003's riscv64 minimum names no atomics, so ADR 0007 recorded the A extension as an assumption that disagreed with ADR 0003 until this ADR.

Zalrsc alone gives an OR only as an LR/SC loop. The manual guarantees eventual success only for a *constrained* LR/SC loop in a memory region with the "LR/SC eventuality property", which the "execution environment is responsible for communicating"; unconstrained sequences "might never succeed on other implementations" (Vol. I §5.2.1). An AMO needs no loop.

## Decision

The riscv64 row of ADR 0003's minimum CPU gains one **Required** entry: **the A extension** (Zaamo and Zalrsc). The rest of ADR 0003, its other rows and its other riscv64 entries are unchanged. The shared design's riscv64 code relies on Zaamo; Zalrsc is required because every source below reports the two together as `a`, and no part with Zaamo but not Zalrsc was looked for.

Evidence for ADR 0003's minimum CPU rule:

- **(a) QEMU.** QEMU 11.1.3 under TCG on the M4 Pro, DTC 1.8.1, 2026-12-08: `qemu-system-riscv64 -machine virt,dumpdtb=$TMPDIR/virt-<cpu>.dtb -cpu <cpu> -nographic -display none` (each exit status 0; the default CPU without `-cpu`), then `dtc -I dtb -O dts` and the `riscv,isa-extensions` property read one extension at a time. The generated devicetree is what ADR 0003 counts as measured, so the entry is not provisional.

  | CPU | `a` | `zaamo` | `zalrsc` |
  |---|---|---|---|
  | default | listed | listed | listed |
  | `rv64` | listed | listed | listed |
  | `rva22s64` | listed | listed | listed |
  | `rva23s64` | listed | listed | listed |
  | `rv64i` (a control) | absent | absent | absent |

  The `rva22s64` line, for instance, begins `riscv,isa-extensions = "i", "m", "a", "f", "d", "c", ...` and holds `"zaamo", "zalrsc"`; `rv64i` lists only `"i", "sdtrig"`, so the property follows the CPU model rather than being fixed by the machine. No code of ours has executed an AMO yet.

- **(b) Two SoC vendors outside server hardware.** The Linux kernel's device trees at commit [`a881f0a88e12fc971c84ea699875540ecc3681e0`](https://github.com/torvalds/linux/tree/a881f0a88e12fc971c84ea699875540ecc3681e0) (master on 2026-12-08), read 2026-12-08, the evidence first gathered in [#99's comment](https://github.com/SpencerAWill/rust-os-experiment/issues/99#issuecomment-7525082091):
  - **StarFive JH7110** (VisionFive 2, Milk-V Mars): each of the four U74 application cores lists `"a"` in `riscv,isa-extensions`, with `mmu-type = "riscv,sv39"` ([`arch/riscv/boot/dts/starfive/jh7110.dtsi`](https://github.com/torvalds/linux/blob/a881f0a88e12fc971c84ea699875540ecc3681e0/arch/riscv/boot/dts/starfive/jh7110.dtsi)).
  - **SpacemiT K1** (Orange Pi RV2, Banana Pi BPI-F3): each of the eight X60 cores lists `"a"`, with `mmu-type = "riscv,sv39"` ([`arch/riscv/boot/dts/spacemit/k1.dtsi`](https://github.com/torvalds/linux/blob/a881f0a88e12fc971c84ea699875540ecc3681e0/arch/riscv/boot/dts/spacemit/k1.dtsi)).

  A device tree is the SoC description's claim, not a measurement on silicon; no board was booted, and the vendors' own datasheets were not read.

## Consequences

- ADR 0003's status line points here; its text is otherwise unchanged. ADR 0007's assumption and [J.8](../research/exokernel-interface/j-devices.md) no longer disagree with the minimum.
- A riscv64 part without the A extension is outside the minimum. The other parts in [`goals-and-hardware/`](../research/goals-and-hardware/3c-riscv64.md) §3.4 were not re-read for it.
- Whether the shared memory of G.3 lies in a region whose PMAs support AMOs (the Ziccamoa extension, Vol. I §4.12) on a given board is not checked here; the four QEMU CPUs above list `ziccamoa`. The first chunk that runs the protocol on riscv64 exercises the AMOs under QEMU.
