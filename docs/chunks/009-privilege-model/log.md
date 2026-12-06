# 009 log: Where do the exokernel and the microkernels run?

- **Status:** Living (2026-12-06)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->
- 2026-12-06 done claimed chunk 009 for #3 on branch chunk/3-privilege-model; issue #3 was the lowest Order, unblocked, not in flight
- 2026-12-06 decision (maintainer) one ADR decides the privilege model, and a spike runs the options so the ADR rests on running code
- 2026-12-06 decision (maintainer) spike covers aarch64 and riscv64 only; x86_64 is research plus measured TCG facts. Reason: the runner boots only those two, TCG has no vmx, and PVH (QEMU's x86 direct-boot note) would pre-empt #4
- 2026-12-06 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, spikes/**, reference/** -> docs-1, docs-3, docs-4, docs-5, docs-6, specs-2, specs-4, specs-5, specs-6, specs-7, spikes-1, spikes-2, spikes-3
