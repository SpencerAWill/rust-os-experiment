# Planned work

Status: Living (2026-12-24)

## What this is

What is designed or scheduled and does not exist yet. Nothing on this page runs. Each item links to its issue, so the page can say what the other pages must not.

## The idea

The design is ahead of the code. ADR 0007 describes an interface that guests will use. Milestone M3 builds the part of it the core needs, M4 runs two guest designs side by side ([ADR 0003](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0003-goals-and-minimum-hardware.md)), and M5 adds interposition. A reader should know which parts to trust as built, and these are not.

## How it works

The order of the next steps, each depending on the one before:

```mermaid
flowchart TD
  A[Traps and tables, built] --> B[User-mode call into the core: built on aarch64 and riscv64, planned on x86_64]
  B --> C[Domains and loading a guest]
  C --> D[Two guests, one message]
  D --> E[Interposition]
```

| Step | Issue | Status |
|---|---|---|
| User-mode call into the core, all architectures | [#183](https://github.com/SpencerAWill/rust-os-experiment/issues/183) | open |
| x86_64 `SYSCALL` entry | [#197](https://github.com/SpencerAWill/rust-os-experiment/issues/197) | open |
| aarch64 and riscv64 entry (built on the chunk branch; the table keeps it open until merged) | [#196](https://github.com/SpencerAWill/rust-os-experiment/issues/196) | open |
| Refuse user mappings of image frames | [#211](https://github.com/SpencerAWill/rust-os-experiment/issues/211) | open |
| ADR 0007's open items given to chunks | [#95](https://github.com/SpencerAWill/rust-os-experiment/issues/95) | open |
| Measure the cost of crossings | [#94](https://github.com/SpencerAWill/rust-os-experiment/issues/94) | open |
| A virtual-machine guest kind | [#90](https://github.com/SpencerAWill/rust-os-experiment/issues/90) | open |

The milestone goals are in [the roadmap](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/roadmap.md).

## Terms

| Term | Meaning |
|---|---|
| Domain | a guest's protection unit; designed in ADR 0007 |
| M3, M4, M5 | milestones: core, two guests, interposition |
| Interposition | observing or changing calls at the trap boundary |

## Where it is in the code

Nowhere yet. The pages [Capabilities](exokernel-interface.md) and [Privilege](privilege.md) say what exists.

## Governing documents

- [ADR 0007: exokernel interface](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0007-exokernel-interface.md)
- [ADR 0009: interposition placement](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0009-interposition-placement-and-first-feature.md)
- [ADR 0003: goals and minimum hardware](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0003-goals-and-minimum-hardware.md)
- [Roadmap](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/roadmap.md)
