# Privilege model: where the core and the guests run

Status: Reference: not a decision (2026-12-06); the decision is [ADR 0004](../../adr/0004-privilege-model.md).

> **Provenance.** Written on 2026-12-06 from primary sources: the specifications in [`reference/text/`](../../../reference/README.md), cited by document id, version and section (`intel-sdm` 325462-093; `amd-apm` 4.11, whose Volume 2 is revision 3.46 of October 2026), and QEMU's own source where a manual cannot say what QEMU does. "Measured here" points to a command and its output in a chunk log: [M0.1](../../chunks/001-dev-environment/log.toml), [M1.7](../../chunks/005-goals-hardware-baseline/log.toml) or [this note's log](../../chunks/009-privilege-model/log.toml), each by date and entry name. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. Nothing is taken from the seed conversation. The note records options; the decision is an ADR's.

## Contents

| File | Sections | What it covers |
|---|---|---|
| [`1-in-plain-words.md`](1-in-plain-words.md) | §1 | The question and options A (kernel mode), B (virtualization mode) and C (variants of B), without jargon |
| [`2-x86-64.md`](2-x86-64.md) | §2 | x86_64: option A (core in ring 0, guests in ring 3) and option B (VMX or SVM), and what QEMU shows |
| [`3-aarch64.md`](3-aarch64.md) | §3 | aarch64: option A (EL1 and EL0) and option B (EL2), and what QEMU shows |
| [`4-riscv64.md`](4-riscv64.md) | §4 | riscv64: option A (S-mode and U-mode) and option B (the H extension), and what QEMU shows |
| [`5-what-qemu-runs.md`](5-what-qemu-runs.md) | §5 | Which option runs under QEMU on the M4 Pro, per architecture and accelerator, and who tests what is left open |
| [`6-prior-work.md`](6-prior-work.md) | §6 | Prior work: the MIT exokernel, Xen, seL4, NOVA, Dune, IX and Arrakis, and what they show for this choice |
| [`7-fit-against-the-goals.md`](7-fit-against-the-goals.md) | §7 (7.1 to 7.3) | The options against the scenarios, the items assigned to the note, and the decision criteria applied |

## Conventions

- Section labels are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
