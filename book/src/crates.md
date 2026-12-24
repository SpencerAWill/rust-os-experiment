# Crates and unsafe

Status: Living (2026-12-24)

## What this is

How the code is split into four crates, and where `unsafe` is allowed. The split exists so that nearly all rules can be tested on the host, and the risky code sits in a few named places.

## The idea

Kernel bugs hurt most where code touches hardware. So the workspace puts hardware access in as little code as possible, and puts everything else in crates where the compiler forbids `unsafe`. A rule is checked by `cargo xtask check-unsafe`, so it cannot drift ([ADR 0006](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0006-test-strategy-and-unsafe-policy.md), [ADR 0010](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0010-crate-and-workspace-layout.md)).

## How it works

A crate may depend on any crate below it in the chain. `cargo deny` rejects any other dependency on `kernel` or `hw`.

```mermaid
flowchart TD
  I[kernel-image: entry stubs, kmain] --> H[hw: processor access]
  H --> K[kernel: rules]
  K --> A[abi: shared types]
```

| Crate | `unsafe` | Holds |
|---|---|---|
| `abi` | forbidden | `CapRef`, rights, error words: what a guest also needs |
| `kernel` | forbidden | capability table, frame allocator, mapper, trap report |
| `hw` | denied, with named modules | per-architecture registers, vectors, `CR3` |
| `kernel-image` | denied, with the `entry` module | stubs, linker scripts, `kmain` |

Where `unsafe` is allowed it needs a `SAFETY` comment saying why it holds. The `kernel` crate cannot touch a register, so it talks to hardware through traits (`TableMemory`, `Frame`) that `hw` or the image implement. Host tests implement the same traits with plain memory. That is how the mapper's refusals get tested without a processor, and why a Kani proof can check the allocator's invariant.

Guests, when they exist, will depend only on `abi` and a guest runtime.

## Terms

| Term | Meaning |
|---|---|
| Host test | a test run by `cargo test` on the developer's machine |
| `forbid` / `deny` | lint levels; `forbid` cannot be overridden |
| `SAFETY` comment | the reason one `unsafe` block is sound |
| Kani | a model checker used on the allocator |

## Where it is in the code

| Path | Holds |
|---|---|
| `crates/README.md` | the crate list and attribute rules |
| `deny.toml` | the dependency edges |
| `xtask/src/check_unsafe.rs` | the check |

## Governing documents

- [ADR 0006: test strategy and unsafe policy](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0006-test-strategy-and-unsafe-policy.md)
- [ADR 0010: crate and workspace layout](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0010-crate-and-workspace-layout.md)
- [crates/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/crates/README.md)
