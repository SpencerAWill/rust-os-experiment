# ADR 0014: The core's address layout and mapping of physical memory on riscv64

Status: Proposed (2026-12-30), in [chunk 050](../chunks/050-riscv64-page-tables/spec.md) ([#293](https://github.com/SpencerAWill/rust-os-experiment/issues/293)).

## In plain words

The core lives in the upper half of the address space, where RAM appears at a fixed distance from its physical address. Guests get the whole lower half.

## Context

[ADR 0007](0007-exokernel-interface.md) leaves "the core's own mapping of physical memory" to M3. [ADR 0013](0013-aarch64-address-layout.md) settles it for aarch64. riscv64 has one root register, `satp`, for both halves, so whatever the core maps is part of every address space.

## Decision

1. **The core runs in the Sv39 upper half.** User mappings are in the lower half only.
2. **RAM above the firmware is mapped in the upper half**, at physical address plus a fixed offset, supervisor only, never executable except the core's own code. The firmware's 2 MiB are not mapped.
3. **The core's image is inside that mapping**, not mapped a second time.
4. **The upper-half root entries are fixed once built** and global, so a new address space copies them and never needs updating.
5. **The core does not set `sstatus.SUM`**: it reads guest memory through its own mapping.

## Replaces

Nothing. It settles the item of ADR 0007 that ADR 0013 settled for aarch64 (#95, item 20), for riscv64. x86_64 is [#311](https://github.com/SpencerAWill/rust-os-experiment/issues/311).

## Alternatives

- **Identity map in the lower half:** every guest's table carries the core's entries and guests lose part of the lower half.
- **A second mapping for the image:** two kernel addresses per image page.

## Consequences

- A domain switch writes `satp` with a root that already holds the core.
- A core bug or a speculative read can reach any guest's memory ([#312](https://github.com/SpencerAWill/rust-os-experiment/issues/312)).
- The offset is fixed, and Sv39 limits the direct map to 256 GiB.
- A later core operation that needs a new upper-half root entry must revisit decision 4.
