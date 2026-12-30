# ADR 0013: The core's address layout and mapping of physical memory on aarch64

Status: Accepted (2026-12-30), in [chunk 049](../chunks/049-aarch64-page-tables/spec.md) ([#292](https://github.com/SpencerAWill/rust-os-experiment/issues/292)).

## In plain words

The core lives in the upper half of the address space, where all of RAM appears at a fixed distance from its physical address. Guests get the whole lower half.

## Context

[ADR 0007](0007-exokernel-interface.md) leaves "the core's own mapping of physical memory" to M3: the core reads guest buffers through its own mapping and never follows a guest's page tables. aarch64 has two translation table roots, `TTBR0_EL1` for low addresses and `TTBR1_EL1` for high ones.

## Decision

1. **The core runs in the high half** (`TTBR1_EL1`). The low half (`TTBR0_EL1`) holds user mappings only.
2. **All of RAM is mapped in the high half**, at physical address plus a fixed offset, for the core only and never executable except the core's own code.
3. **The core's image is inside that mapping**, not mapped a second time, so each of its pages has one kernel address and its code has no writable kernel alias.

## Replaces

Nothing. It settles one item ADR 0007 left open, on aarch64 only (#95, item 20). x86_64 is [#311](https://github.com/SpencerAWill/rust-os-experiment/issues/311); riscv64 is [#293](https://github.com/SpencerAWill/rust-os-experiment/issues/293), which may follow this.

## Alternatives

- **Identity map under `TTBR0_EL1`:** less boot work, but every guest's table would carry the core's entries and guests would lose part of the low half.
- **Image at its own address, plus a direct map:** two kernel addresses per image page, kept consistent by rules that must be tested.
- **No mapping beyond the image:** guest memory could only come from a fixed arena inside the image.

## Consequences

- The core reaches any frame by adding the offset, and a domain switch changes `TTBR0_EL1` only.
- A core bug or a speculative read can reach any guest's memory. Hardening is left open ([#312](https://github.com/SpencerAWill/rust-os-experiment/issues/312)).
- The offset is fixed, which rules out randomizing the core's address until changed.
- The core needs the RAM size. Chunk 049 has the runner fix it; reading the devicetree is later work.
- The boot stub must enable translation and move to high addresses before normal Rust runs.
