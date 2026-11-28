# M0.4 log: A runner for spikes (cargo xtask spike)

- **Status:** Living (2026-11-28). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->
- 2026-11-28 done `/chunk next`: M0 is the current milestone; #12 (M0.4, Order 30) is the only Scheduled candidate, open, authored by the maintainer, unblocked, not in flight; no scheduled chores (#15, #16 are in the Inbox). Branch `m0.4-spike-runner` pushed.
- 2026-11-28 decision Maintainer: a spike declares its runs in `[package.metadata.spike]` of its Cargo.toml (named runs: arch, extra QEMU args, marker, deadline); extra QEMU args come from an allowlist (-M/-machine, -cpu, -accel, -smp, -m, -bios) so CONTRIBUTING QEMU rules 1-6 hold by construction; `--arch` filters runs; one log per run under `target/spike/<topic>/`.
- 2026-11-28 decision Maintainer: x86_64 is measured only (what `qemu-system-x86_64 -kernel` does with a bare ELF64; PVH and multiboot noted as routes) and recorded for M1.2; the runner accepts aarch64 and riscv64 only.
- 2026-11-28 decision Maintainer: `cargo xtask spike check` runs as a second step of the required `deny` job in `ci.yml` (no ruleset change, no `pulumi up`), and as a step of the full `cargo xtask ci`.
- 2026-11-28 decision Maintainer: the example spike is `spikes/entry-state/`, kept after the chunk: it prints its entry state over the UART (aarch64 CurrentEL and x0; riscv64 a privilege probe, a0, a1) then a marker; it is the first-step measurement vehicle, the template for M1.1, and the fixture `spike check` builds in CI. Default `-M virt` runs only; virtualization=on and the H extension stay M1.1 questions.
- 2026-11-28 done Spec drafted. Main session calls in it: build from the spike dir with inherited toolchain/flag variables removed (checked as §4.1 item 4), root `exclude = ["spikes"]`, `MACHINE_KEYS` and no `/`, `\`, `..` in QEMU values, QEMU cwd under `target/`, the sweep's pgrep-pattern tests change, shared module `xtask/src/qemu.rs`, debug builds, log printed after each run (last 64 KiB), every spike must declare runs, no clippy/fmt on spikes, no toolchain install by xtask.
