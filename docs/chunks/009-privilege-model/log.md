# 009 log: Where do the exokernel and the microkernels run?

- **Status:** Living (2026-12-06)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->
- 2026-12-06 done claimed chunk 009 for #3 on branch chunk/3-privilege-model; issue #3 was the lowest Order, unblocked, not in flight
- 2026-12-06 decision (maintainer) one ADR decides the privilege model, and a spike runs the options so the ADR rests on running code
- 2026-12-06 decision (maintainer) spike covers aarch64 and riscv64 only; x86_64 is research plus measured TCG facts. Reason: the runner boots only those two, TCG has no vmx, and PVH (QEMU's x86 direct-boot note) would pre-empt #4
- 2026-12-06 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, spikes/**, reference/** -> docs-1, docs-3, docs-4, docs-5, docs-6, specs-2, specs-4, specs-5, specs-6, specs-7, spikes-1, spikes-2, spikes-3
- 2026-12-06 decision (main session's calls, grill cold read) decision criteria order (spec 4.4); riscv64 spike uses OpenSBI with h=true; HVF run arms the physical timer and logs the lost EL2 virtual timer as a finding; C assessed in the note, spiked only if cheap; spike cut order B-aarch64, A-aarch64, B-riscv64, A-riscv64 kept first; R7 reworded; R9 added; text extraction of arm-arm and amd-apm is plan step 1 (PDFs exist, text does not)
- 2026-12-06 decision (maintainer) if the evidence points to an option needing virtualization features required, stop and ask before writing ADR 0004; it does not amend ADR 0003 on its own (spec 4.5)
- 2026-12-06 decision (maintainer) after a plain-language walkthrough of the chunk, said "lets continue": taken as spec approval. Asked for a plain-language summary at the top of the note and the ADR (the maintainer is new to OS development)
- 2026-12-06 done plan written; lessons list unchanged (all paths already covered by the stage 1 list)
