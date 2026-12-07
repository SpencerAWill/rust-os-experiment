# ADR 0002: The `unsafe` policy is undecided

Status: Superseded by [ADR 0006](0006-test-strategy-and-unsafe-policy.md) (2026-12-06). Accepted (2026-11-17), in [M0.0](../chunks/000-foundations/spec.md), as a placeholder; [chunk 013](../chunks/013-test-strategy-unsafe-policy/spec.md) ([#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5)) set the policy.

## Context

A kernel cannot be written without `unsafe`: inline assembly, page tables, memory-mapped I/O and context switches need it. How much of it to allow, where, and how it is checked (`SAFETY` comments, confinement to named modules, Miri or Kani on code that can run on the host, tests under QEMU) is a decision that shapes every later crate. The policy of an earlier project does not carry over.

## Decision

- No policy is set yet. Until an M1 chunk supersedes this ADR, the only crate, `xtask`, has `#![forbid(unsafe_code)]` as a property of that tool, and no kernel code is written.
- Spike code under `spikes/` may use `unsafe` to answer a research question; it is never built on.

## Consequences

- The first kernel code waits for the policy, so the policy is designed from the research rather than retrofitted.
