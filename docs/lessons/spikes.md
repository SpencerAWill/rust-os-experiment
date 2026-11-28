---
applies_to:
  - "spikes/**"
---
# Lessons: spikes

- Status: Living (2026-11-28)

- **spikes-1.** Bound a hand-started QEMU with a process that kills it and waits for it (fork, poll `waitpid`, `SIGKILL`), or use `cargo xtask spike run`; `perl -e 'alarm N; exec qemu-system-…'` does not stop QEMU. *Why:* QEMU handles `SIGALRM` itself, so in M0.4's first hand boot the guest, waiting in `wfi`, ran until the tool's 120 s timeout; a pipe into `head` also held it open. *From:* M0.4 · *Confirmed:* 2026-11-28
- **spikes-2.** Entry code meant to be copied states what it does not set up, and the remedy has to work through the runner: aarch64 `CPACR_EL1.FPEN` (the `aarch64-unknown-none` target enables `neon`, so the compiler may emit FP/SIMD anywhere; set it then `isb` at EL1, `CPTR_EL2` at EL2), riscv64 `sstatus.FS`, and secondary harts (without firmware every hart enters `_start`, under OpenSBI only the boot hart, whose id need not be 0). It restores any trap vector it borrowed, and keeps its stack in an output section (check the program headers, not only the symbol's address). *Why:* M0.4's review found all of these in `entry-state`, the template for M1's spikes, and its first FP note offered a softfloat build that `spike run` cannot make, since it fixes the target. *From:* M0.4 · *Confirmed:* 2026-11-28
