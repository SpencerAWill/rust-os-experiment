# Goals and hardware baseline

Status: Draft (2026-11-29). Reference: not a decision.

> **Provenance.** Written from 2026-11-29 to 2026-12-04 from primary sources: the specifications in [`reference/text/`](../../../reference/README.md) (cited by document id, version and section), vendor and project documentation (cited by URL), and read-only QEMU 11.1.3 queries run on the maintainer's M4 Pro (each marked "measured here", with the command and output in the [M1.7 log](../../chunks/005-goals-hardware-baseline/log.toml)). The goals, scenarios, M4 demonstration and exclusions in §1 are decisions made with the maintainer, stated here as "decided for this project". Statements of what a design must do that follow from those decisions, rather than from a source, are labelled *reasoning*. Nothing is taken from the seed conversation without an independent source.

## How to read it

Section 4 is three files, because it is large; its subsections have no numbers, so the table names the first and last subsection in each. A citation of a §4 subsection (*Revocation*, *Interposition*) is in the file whose range holds it; a citation of §4 as a whole starts here.

## Contents

| File | Sections | What it covers |
|---|---|---|
| [`1-goals-and-trust.md`](1-goals-and-trust.md) | §1, 1.1 | The goal roles, what each asks of the design, the trusted roles, and the reference scenarios S1 to S4 |
| [`2-prior-work.md`](2-prior-work.md) | §2 | Ten prior systems (the MIT exokernel, seL4, Barrelfish, Dune, Arrakis, IX, Nemesis, Xen, Theseus, CHERI) and the findings §4 uses |
| [`3a-labels-and-x86-64.md`](3a-labels-and-x86-64.md) | §3, 3.1 to 3.2 | How hardware features are labelled and checked; x86_64 |
| [`3b-aarch64.md`](3b-aarch64.md) | §3.3 | aarch64 |
| [`3c-riscv64.md`](3c-riscv64.md) | §3.4 | riscv64 |
| [`3d-minimum-cpu.md`](3d-minimum-cpu.md) | §3.5 | The minimum CPU, testing, and the first boards |
| [`4a-multicore-to-interrupts.md`](4a-multicore-to-interrupts.md) | §4: Multicore structure to Calls, events and interrupt delivery | The §4 introduction; multicore structure, DMA and the IOMMU, revocation, calls, events and interrupt delivery |
| [`4b-leakage-to-authority.md`](4b-leakage-to-authority.md) | §4: Leakage and interference to Authority at boot | Leakage and interference, alike cores and memory, accounting of kernel memory and CPU time, device sharing, authority at boot |
| [`4c-failure-to-conflicts.md`](4c-failure-to-conflicts.md) | §4: Failure and restart to Where the scenarios conflict | Failure and restart, physical names visible to guests, interposition, and where the scenarios conflict |
| [`5-measuring-and-verifying.md`](5-measuring-and-verifying.md) | §5 | What can be counted, repeatable runs, keeping the core small and testable on the host, verification cost, and what is left for #5 |
| [`6-room-to-experiment.md`](6-room-to-experiment.md) | §6 | Five experiments the design should leave room for, from per-guest interposition to QEMU record and replay as a test harness |

## Conventions

- Section labels are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
