---
applies_to:
  - "spikes/**"
  - "docs/research/**"
---
# Lessons: spikes

- Status: Living (2026-12-06)

- **spikes-1.** Bound a hand-started QEMU with a process that kills it and waits for it (fork, poll `waitpid`, `SIGKILL`), or use `cargo xtask spike run`; `perl -e 'alarm N; exec qemu-system-…'` does not stop QEMU. *Why:* QEMU handles `SIGALRM` itself, so in M0.4's first hand boot the guest, waiting in `wfi`, ran until the tool's 120 s timeout; a pipe into `head` also held it open. *From:* M0.4 · *Confirmed:* 2026-11-29
- **spikes-2.** Entry code meant to be copied states what it does not set up, and the remedy has to work through the runner: aarch64 `CPACR_EL1.FPEN` (the `aarch64-unknown-none` target enables `neon`, so the compiler may emit FP/SIMD anywhere; set it then `isb` at EL1, `CPTR_EL2` at EL2), riscv64 `sstatus.FS`, and secondary harts (without firmware every hart enters `_start`, under OpenSBI only the boot hart, whose id need not be 0). It restores any trap vector it borrowed, and keeps its stack in an output section (check the program headers, not only the symbol's address). *Why:* M0.4's review found all of these in `entry-state`, the template for M1's spikes, and its first FP note offered a softfloat build that `spike run` cannot make, since it fixes the target. *From:* M0.4 · *Confirmed:* 2026-11-29
- **spikes-3.** To learn what QEMU supports, read the realised machine (`qom-get` on a machine started with `-S`, `query-cpu-model-expansion`, or the generated devicetree), not the flags it accepted: under TCG a `+feature` QEMU does not implement only warns. On riscv64 read extensions one by one and the devicetree's `mmu-type`, not a profile or `sv*` property. `dumpdtb` leaves an earlier file in place when QEMU fails, so delete the file first and check QEMU's exit status. *Why:* M1.7 met all three while measuring the minimum CPU. *From:* M1.7 · *Confirmed:* 2026-12-04
- **spikes-4.** A spike that compares options names the intended option to the binary by a Cargo feature, and a check fails when the machine's state (CurrentEL, hstatus) differs from it; each option runs under every accelerator any option ran under (TCG and HVF), and a run's CPU is set explicitly (QEMU 11.1.3's default riscv64 `rv64` has the H extension on, so S-mode needs `-cpu rv64,h=false`). *Why:* in 009 the aarch64 check 1 passed for the wrong option when a run was started at the other exception level, and option A had no HVF run until a reviewer did one by hand. *From:* 009 · *Confirmed:* 2026-12-06
