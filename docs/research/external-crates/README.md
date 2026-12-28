# Dependencies from outside the workspace

Status: Reference: not a decision (2026-12-14); the decision is [ADR 0011](../../adr/0011-external-crate-dependencies.md).

> **Provenance.** Written on 2026-12-14 by `researcher` agents for [#109](https://github.com/SpencerAWill/rust-os-experiment/issues/109) from primary sources: the public repositories of the projects compared, each read at a named tag or commit and cited by repository path and line at that commit (manifests and documents only; no code is reproduced, [ADR 0001](../../adr/0001-licence-and-originality.md)); the crates examined, at pinned versions; and the documentation of the tools measured. "Measured here" and "(log ...)" point to a command and its output in [the log of chunk 018 (#109)](../../chunks/018-kernel-external-crates/log.toml), named by the date and the entry's first words. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. Nothing is taken from the seed conversation. The note records options; the decision is an ADR's.

## Contents

| File | Part | What it covers |
|---|---|---|
| [`a-practice.md`](a-practice.md) | A (A.1 to A.4) | How Tock, Hubris, Asterinas, Theseus, Redox and Hermit treat crates from outside their repository: none, a short list or open; how one is admitted and pinned; what their authors report as the cost |
| [`b-candidates.md`](b-candidates.md) | B (B.1 to B.12) | `limine`, `bitflags`, `spin` and the serial-port crates (16550 and PL011) at pinned versions: licence against `deny.toml`, `unsafe` counted, builds on each target, MSRV, transitive dependencies, build-time code, maintenance, `spin`'s riscv64 atomics, what writing each ourselves involves, and a verdict |
| [`c-mechanism.md`](c-mechanism.md) | C (C.1 to C.7) | What `cargo deny` 0.20.2 enforces, measured on a scratch workspace: a crate allowlist, `wrappers`, dev-dependencies, `reason` links, exempting `xtask` and the spikes, three ways to scope the list that keep ADR 0010's layout; what lints reach in a dependency, `--locked`, build scripts and procedural macros |
| [`d-rule.md`](d-rule.md) | D (D.1 to D.11) | The decision criteria applied to each candidate; the proposed admission criteria, the columns of `docs/dependencies.md`, the `deny.toml` shape (a second file for the allowlist) and who applies it, how a dependency's `unsafe` is counted, build-time code and dev-dependencies, pinning and bumps, `abi`, what the rule does not do, and the points left to the maintainer |
| [`e-fit.md`](e-fit.md) | E (E.1 to E.7) | The rule against ADR 0003's goals, S1 to S4 and role 2's audit; the sentences of ADRs 0001, 0006 and 0010 and of the crate-layout note that change or need an annotation, each quoted; what the chunk that creates the crates ([#111](https://github.com/SpencerAWill/rust-os-experiment/issues/111)) must do, the link to record, and which of D.11's open points come before ADR 0011 |

## Conventions

- Part labels (A to E) and section labels (A.1, A.2, ...) are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
- A repository is cited by its URL at the full commit read, plus the path and line; the tag, where there is one, is named in [A.1](a-practice.md#a1-what-was-read).
