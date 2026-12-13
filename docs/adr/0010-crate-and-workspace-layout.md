# ADR 0010: Crate and workspace layout

Status: Accepted (2026-12-13), in [chunk 017](../chunks/017-crate-workspace-layout/spec.md) ([#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8)). Evidence: [crate-layout/](../research/crate-layout/README.md) ("the note" below, parts A to G, one file per part) and the spike [`spikes/crate-layout/`](../../spikes/crate-layout/README.md). Fills what [ADR 0005](0005-boot-path-and-toolchain.md), [ADR 0006](0006-test-strategy-and-unsafe-policy.md), [ADR 0007](0007-exokernel-interface.md) and [ADR 0009](0009-interposition-placement-and-first-feature.md) left to #8. It changes no decision of ADRs 0003 to 0009.

## In plain words

The project is one Cargo workspace with a handful of crates, split by where the code runs and how far it is trusted: a crate of shared interface types, a crate of core logic with no `unsafe`, a crate of the confined hardware modules, the core's bare-metal binary, and later a runtime and one crate for each guest. Guests depend on the interface crate and on nothing else of the core. This ADR names the crates, fixes the direction of their dependencies and the lint of each, says how the logic reaches hardware, and lists what M2's first chunk creates. It creates no crate itself.

## Context

The four ADRs above each deferred part of the layout to #8: the boot-information structure's crate ([ADR 0005](0005-boot-path-and-toolchain.md) decisions 1 and 4), where the confined modules sit and the lint shape per crate ([ADR 0006](0006-test-strategy-and-unsafe-policy.md) decisions 1, 2 and 6), the interface crate's name ([ADR 0007](0007-exokernel-interface.md), "What is left open") and the home of the interposition hook module and features ([ADR 0009](0009-interposition-placement-and-first-feature.md)). Today the workspace has one member, `xtask`; spikes are outside it. The note read six projects' layouts (Part A), measured the workspace behaviour that matters for a `no_main` binary and several targets on the spike (Part E and the spike's log), and weighed four candidate layouts against five criteria, in this order: it fits ADR 0003's goals and S1 to S4, losing none; every ADR 0006 check runs with existing `cargo xtask` commands or a named small change; `unsafe` is confined by crate or by named module, and a new `allow(unsafe_code)` shows in review; adding a guest, an architecture or an interposition feature adds a crate or module and changes no existing one; fewest crates that meet the first four.

## Decision

1. **One workspace, a handful of crates split by target and trust** ([B.3](../research/crate-layout/b-units.md#b3-the-crates-one-row-each), [B.5](../research/crate-layout/b-units.md#b5-the-candidate-layouts-against-the-criteria)). The crates, with the lint shape of ADR 0006 decision 2:

   | Crate | Target | Owns | `unsafe`, lint |
   |---|---|---|---|
   | **`abi`** | host and every triple | ADR 0007's version-0 layouts and constants; types and constants only. Depends on nothing | none; `forbid` |
   | **`kernel`** | host and the core's triples | The core's logic (ADR 0006 decision 6's list), the boot-information structure and one parser module per boot path, the interposition hook module and its features. Depends on `abi` | none; `forbid` |
   | **`hw`** | host (assembly configured out) and the core's triples | Every confined `unsafe` module of the core, per-architecture code included. Depends on `abi` and `kernel` | named modules; `deny` plus `allow` on each named module |
   | **`kernel-image`** | the core's three triples, one build each | The `no_main` entry, panic handler and link layout, wiring `kernel` to `hw`. Depends on `abi`, `kernel`, `hw` | the entry module; `deny` plus one named `allow` |
   | **`xtask`** | host | Build commands. Depends on no kernel crate | none; `forbid`, as today |
   | **`guest-rt`**, one crate per guest | user mode | The guests' runtime (entry, call stubs, event-queue access), and each guest's library OS. `guest-rt` depends on `abi` only; a guest on `abi` and `guest-rt` | `guest-rt`: named modules, `deny` plus `allow`; a guest: none of its own, `forbid`. Created in M4 |
   | **`loader`**, **`boot-handover`** | `x86_64-unknown-uefi`; host and bare metal | Only if ADR 0005 decision 9's check fails and decision 4 applies: the UEFI loader, and the boot-information structure moved out of `kernel` into a `#[repr(C)]` crate both binaries use. Not created otherwise | `loader`: `deny` plus named modules; `boot-handover`: `forbid` |

   Spikes stay outside the workspace (`exclude = ["spikes"]`, ADR 0006 decision 5). The workspace's `[workspace.lints]` stays; every member inherits it with `[lints] workspace = true`.
2. **The shared interface crate is named `abi`** (ADR 0007's own phrase is "the ABI crate"). It is the only crate on both sides of the core and guest boundary.
3. **Direction of dependencies** ([B.4](../research/crate-layout/b-units.md#b4-dependency-direction)): `abi` ← `kernel` ← `hw` ← `kernel-image`, and `abi` ← `guest-rt` ← each guest. A guest never depends on `kernel`, `hw` or `kernel-image`, and no crate depends on `kernel-image` or on a guest; a guest image reaches the core through `xtask`, not a Cargo edge. Cargo rejects a cycle but not a wrong edge, so `deny.toml` bans `kernel` and `hw` with their allowed dependents as `wrappers`, added with the crates.
4. **The seam between logic and hardware** (Part C). `kernel` defines the traits through which it reaches hardware; `hw` implements them; `kernel-image` instantiates them. Per-architecture code is modules of `hw`, each gated `cfg(all(target_os = "none", target_arch = …))`, with a host stand-in gated `not(target_os = "none")`; gating by `target_arch` alone measurably puts a bare-metal module into a host test run. A crate per architecture reaches the same in host tests and costs more manifests, so it is an option kept for when one architecture's code grows large ([G.5](../research/crate-layout/g-fit-and-m2.md#g5-rules-for-adding-a-crate) rule 1).
5. **`unsafe` confinement** (Part D). `abi`, `kernel`, every guest and `xtask` are `forbid`, so a later `allow` there is a compile error. `hw`, `kernel-image`, `guest-rt` and `loader` are `deny` with `#[allow(unsafe_code)]` on each named module; a reviewer finds a relaxed `deny` by grepping for `unsafe_code`, not for `allow(unsafe_code)`, which misses `#[allow(dead_code, unsafe_code)]` and `#[expect(unsafe_code)]` (measured in the note). ADR 0006 decision 1's "kernel crate" is applied to guest crates too, which ADR 0006 does not say.
6. **Interposition** ([B.4](../research/crate-layout/b-units.md#b4-dependency-direction)): the hook module is a module of `kernel`; recording, the sink binding, the record writer and the injection schedule are Cargo features of `kernel` named for what they do, with an `interpose-` prefix. Features unify per Cargo invocation, so each configuration is its own `kernel-image` build.
7. **Targets.** The core's triples are ADR 0005 decision 6's. They are built one `-p <crate> --target <triple>` invocation each; no unstable per-package target is relied on. Where the crate-to-triple table lives is open (below).
8. **Adding a crate** follows the eight rules of [G.5](../research/crate-layout/g-fit-and-m2.md#g5-rules-for-adding-a-crate): a crate only for a new target or binary, a new trust level, or an edge that must not exist; otherwise a module.
9. **The layout assumes no crate from outside the workspace** in any kernel or guest crate. Whether one may be used is not decided here; if one is, it lands as a `[workspace.dependencies]` entry used by the one crate that needs it, under `cargo xtask deny`.

## What M2's first chunk creates

In order ([G.6](../research/crate-layout/g-fit-and-m2.md#g6-what-m2s-first-chunk-creates-in-order)): the missing triples in `rust-toolchain.toml`; the root `Cargo.toml`'s `members`; the empty `abi` and `kernel` roots, `hw` with one allowed module per architecture and its host stand-in, and `kernel-image` with one allowed `entry` module; the `xtask` changes (host `test` and `clippy` exclude each `no_main` package, a bare-metal clippy per crate and triple, ADR 0006 decision 15's allow-list check, and the `unsafe_code` inheritance check ADR 0006 decision 2 leaves to that chunk); the `deny.toml` bans. Not in it: Miri, `cargo xtask build/run --arch` and the boot jobs, each owned as ADR 0006 decision 15 says; `guest-rt` and the guests (M4).

## Alternatives rejected

- **One crate with modules per part.** Guests cannot share it with the core without linking its internals, so the interface and guests are separate crates anyway; its `no_main` binary target breaks host test and `clippy --all-targets` runs; every module is a place an `allow` may appear.
- **A crate per concept** (Theseus has 160 kernel crates). Meets the same edges with more manifests to keep consistent, for no criterion the handful misses.
- **All `unsafe` in one low-level crate** (Asterinas OSTD). ADR 0006 chose against a mandatory safe-wrapper crate. The guests' call stubs need `unsafe` too, so a second such crate exists regardless, and the one large crate holds all architectures with its dependency rule kept in comments.
- **A separate interposition crate.** It would need the domain object's settings field, which is `kernel`'s internals, so it would depend on `kernel` while `kernel`'s trap path calls it.
- **Several workspaces.** One workspace shares lints, the lock file and `cargo xtask` commands; the spike measured no behaviour that several would fix ([E.6](../research/crate-layout/e-workspace.md#e6-one-workspace-or-several)).

## Consequences

- Five workspace crates exist when M2 starts, eight with `guest-rt` and two guests by M4. The audit of role 2 starts from the `deny` roots (`hw`, `kernel-image`, `guest-rt`, `loader`) and skips the `forbid` crates.
- A package is not named `core`, `alloc` or `std`, nor with the retired term of ADR 0009 decision 9.
- `cargo xtask test` passes `--all-features`, so host tests run with every interposition feature on and never test them off. Not a problem before M5; it is an open item.
- A new guest adds a crate, a new architecture adds modules to `hw` and `kernel-image`, a new interposition feature adds a module and a feature to `kernel`; none changes an existing crate's interface.

## Cost of changing later

Cheap now, since no crate exists and nothing depends on a name: any name here, the directory layout and the table's place. Cheap later: splitting `hw` into one crate per architecture (a mechanical move with no interface change, as host tests reach the same either way) and moving the boot-information structure to `boot-handover` (already planned under ADR 0005 decision 4). Expensive later: the rule that a guest depends only on `abi` (after M4 every guest and `guest-rt` rely on it) and the `forbid` versus `deny` split (changing a `forbid` crate to `deny` is a policy change, as `allow` stops being a compile error). A change to any of these needs a new ADR that supersedes this one.

## What stays open

| Item | Named place |
|---|---|
| Where the crates sit on disk, and `check-docs` requiring a README for each new directory | M2's first chunk |
| Where the crate-to-triple table lives (`[package.metadata]` read by `xtask`, or a table in `xtask`) | M2's tooling chunk, which reads it |
| `hw` as modules or a crate per architecture; `kernel-image` as one crate or per architecture | M2's boot chunks, once the link layout per architecture (ADR 0005 decision 7) is written |
| Host tests and `--all-features` | M2's tooling chunk; matters from M5's first interposition feature |
| Which chunk is "M2's first" and carries ADR 0006 decision 15's first item | M2's planning |
| How guest images reach the core on aarch64 and riscv64 (built in, or `-initrd`) | M2 or M3 |
| Whether kernel crates may use crates from outside the workspace | a follow-up issue opened at this chunk's close-out |
| The rest of the note's open questions and unverified items | [G.7](../research/crate-layout/g-fit-and-m2.md#g7-open-questions-for-adr-0010), [G.8](../research/crate-layout/g-fit-and-m2.md#g8-conflicts-checked-and-what-is-unverified) |

## Effect on ADR 0003

Role 1 is unaffected. S1 (two very different guest kernels side by side) is what separate guest crates serve: each guest is built by its own invocation, so neither's features reach the other or the core. S2 (record and replay) is served by building interposition features into the core per configuration. S3 and S4 are unchanged. No goal or scenario is lost ([G.4](../research/crate-layout/g-fit-and-m2.md#g4-effect-on-adr-0003s-goals-and-scenarios)).
