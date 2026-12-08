# Realities checklist

Status: Reference: not a decision (2026-11-17).

> **Provenance.** Distilled on 2026-11-17 from a conversation the maintainer had with an AI model (Google Gemini) in November 2026 ([transcript](sources/gemini-architecture-conversation.txt)), rewritten in our own words. Nothing here is verified unless a source is cited; the conversation cited none. Code from the conversation is not reused ([ADR 0001](../adr/0001-licence-and-originality.md)). Research chunks check these claims before a decision relies on them.

Problems that commonly stall OS projects. A spec's §6 should say which ones it touches.

- **Drivers.** Under QEMU only VirtIO is needed. Real hardware needs a strategy: port drivers, reuse them through a shim (NetBSD rump kernels, DDEKit), or run Linux in a driver domain (Qubes, Xen).
- **Rust `std` and the ecosystem.** Everything starts `no_std`. Running ordinary crates needs a `std` port for this OS, or a WebAssembly runtime as the first user-space format ([compatibility](compatibility.md)).
- **Build and test.** Several binaries for several targets need the xtask pattern and headless QEMU tests in CI from the start.
- **`unsafe`.** Confine it to small, reviewed modules; check what can run on the host with Miri, Kani or Verus ([ADR 0006](../adr/0006-test-strategy-and-unsafe-policy.md) sets the rules).
- **Memory ordering and coherence.** Lock-free rings between domains need correct acquire and release ordering; DMA can bypass caches, so mappings need the right cache attributes (`devicetree` 0.4 §2.3.10; `riscv-isa-manual` Vol. I §4.20.3, §4.20.5; checked in M1.7); priority inversion around shared slots.
- **Time.** Timestamp counters can drift between cores or change with frequency; calibrate against a stable source (HPET, ACPI PM timer, the Arm generic timer).
- **Power and heat.** Without idle states and frequency scaling, every core runs flat out.
- **Display and input.** Framebuffer, compositor or GPU submission; fonts and Unicode; keyboard and USB HID.
- **Crashes and persistence.** Journaling or copy-on-write for any file system; memory quotas and revocation so one domain cannot starve another (consistent with seL4 manual §2.4 and Nemesis §6.2; [goals-and-hardware](goals-and-hardware/4b-leakage-to-authority.md) §4, *Accounting of kernel memory and CPU time*); a crash log that survives a warm reboot.
- **Security.** Speculative-execution mitigations at every privilege switch; entropy at boot (RDRAND/RDSEED, `intel-sdm` 325462-093 Vol. 2B; VirtIO-RNG, `virtio` 1.4 §5.4; jitter not checked); signed images.
- **Debugging.** Serial first, unwinding to file and line, a GDB stub; a triple fault resets without a message.
- **AI-specific.** Models invent register bit offsets and mix old BIOS behaviour with UEFI; keep registers in typed definitions cited to the manual, and pin the toolchain and QEMU flags.
- **Scope.** Keep milestones small and visible (text on screen, a keypress, a second task) rather than designing every layer first; define "done" for each milestone.

## Corrections

- Checked in M1.7: the Arm generic timer and the RISC-V machine timer are not calibrated against something else; their frequency is given (CNTFRQ on aarch64; `timebase-frequency` and `riscv-isa-manual` Vol. II §3.2.1 on riscv64), so they are the reference. Calibration is an x86_64 problem, and which reference an AMD client machine offers is open ([goals-and-hardware](goals-and-hardware/README.md) §3.2 to §3.4).
