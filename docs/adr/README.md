# Architecture decision records

Status: Living (2026-11-17). One short file per decision that would be expensive to reverse: its context, the decision and its consequences.

## When this applies

- A change would touch one of the decisions below, or make a new decision that is hard to reverse: it needs an ADR (or one that supersedes an old one) in the same pull request.
- A research chunk decides something: its ADR is part of its spec and is accepted with it.

Accepted ADRs are not rewritten to change the decision; a new ADR supersedes the old one ([conventions](../README.md#conventions)).

## Contents

| ADR | Decision | Status |
|---|---|---|
| [`0001-licence-and-originality.md`](0001-licence-and-originality.md) | `MIT OR Apache-2.0`; no copied code; AI conversations are sources of ideas, not code; allowed dependency licences | Accepted |
| [`0002-unsafe-policy-undecided.md`](0002-unsafe-policy-undecided.md) | The `unsafe` policy is set by an M1 chunk before any kernel code | Superseded by 0006 |
| [`0003-goals-and-minimum-hardware.md`](0003-goals-and-minimum-hardware.md) | Goal roles, reference scenarios S1 to S4 as tests, the minimum CPU rule and minimum per architecture, trusted components as roles; a design that rules out a role-2 goal or scenario needs a new ADR | Amended by 0008 |
| [`0004-privilege-model.md`](0004-privilege-model.md) | The core runs in kernel mode (ring 0, EL1, S-mode) and guests in user mode on all three architectures; virtualization features stay optional and a B guest kind is left open | Accepted |
| [`0005-boot-path-and-toolchain.md`](0005-boot-path-and-toolchain.md) | One core-owned boot-information structure with an adapter per boot path; a bare ELF under QEMU on aarch64 and riscv64, Limine on x86_64 (UEFI directly as the fallback); stable Rust, prebuilt `core`, bare-metal targets | Accepted |
| [`0006-test-strategy-and-unsafe-policy.md`](0006-test-strategy-and-unsafe-policy.md) | `unsafe` confined to named modules with `SAFETY` comments, `deny` at the crate root and `allow` per module (`forbid` where a crate has none); host tests, Miri on a pinned nightly; headless TCG boots on three architectures judged by a serial marker; supersedes 0002 | Accepted |
| [`0007-exokernel-interface.md`](0007-exokernel-interface.md) | The exokernel interface, version 0: frames by physical address with an `address` right; a domain is one address space with a context per core; time grants; a flat capability table per domain with slot-and-generation references; a domain tree with ancestor handlers; stepped revoke with derives refused below it; one system call per architecture with a number in a register, no blocking call and batching; events in a guest ring; no message call; devices, DMA and interposition shaped, with named deferrals | Accepted |
| [`0008-riscv64-atomics.md`](0008-riscv64-atomics.md) | The riscv64 minimum gains the A extension (Zaamo and Zalrsc), measured in QEMU's devicetree and listed for StarFive JH7110 and SpacemiT K1; amends 0003's riscv64 row only | Accepted |
| [`0009-interposition-placement-and-first-feature.md`](0009-interposition-placement-and-first-feature.md) | The interposition point sits inside the core at the trap boundary; the first feature is a trace of crossings with fault injection recorded in it; five additive interface items; no new right; M3 reserves five hook sites and a settings field; the name becomes "interposition" | Accepted |
| [`0010-crate-and-workspace-layout.md`](0010-crate-and-workspace-layout.md) | One workspace, a handful of crates by target and trust (`abi`, `kernel`, `hw`, `kernel-image`, `xtask`, later `guest-rt` and the guests); guests depend only on `abi`; `forbid` on crates with no `unsafe`, `deny` plus named `allow` modules elsewhere; the seam is traits in `kernel` implemented in `hw`; what M2's first chunk creates | Accepted |
| [`0011-external-crate-dependencies.md`](0011-external-crate-dependencies.md) | Default no external crate in core or guest crates; a standing allowlist of one row in `docs/dependencies.md` plus one entry in a second `deny.toml` per crate, added by the chunk that needs it; a dependency's `unsafe` counted in its row; build scripts and proc-macros named or denied; exact-version pins and `--locked`; host tools and dev-dependencies exempt | Accepted |
| [`0012-capability-table-serialisation.md`](0012-capability-table-serialisation.md) | One lock over all capability tables (structure A; a starvation-free lock is an obligation on the chunk that adds the lock (annotation of 2026-12-23), not a tested result) and quiescent reclamation for M3, from interleaving checks on 2 and 3 cores within stated bounds; B2 the fallback; amends ADR 0007 items 7 and 11 only | Accepted |
| [`0013-aarch64-address-layout.md`](0013-aarch64-address-layout.md) | On aarch64 the core runs in the high half inside a map of all RAM, never executable outside its code, with one kernel address per image page; the low half is user only | Accepted |
| [`0014-riscv64-address-layout.md`](0014-riscv64-address-layout.md) | On riscv64 the core runs in the Sv39 upper half inside a map of RAM above the firmware, fixed once built; the low half is user only | Accepted |
