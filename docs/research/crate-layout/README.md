# Crate and workspace layout

Status: Reference: not a decision (2026-12-13); the decision is [ADR 0010](../../adr/0010-crate-and-workspace-layout.md).

> **Provenance.** Written on 2026-12-13 by `researcher` agents for [#8](https://github.com/SpencerAWill/rust-os-experiment/issues/8) from primary sources: the public repositories of the projects compared, each read at a named tag or commit and cited by repository path at that commit (structure and manifests only; no code is reproduced, [ADR 0001](../../adr/0001-licence-and-originality.md)); and the Cargo reference at the version shipped with Rust 1.100.0 (`doc.rust-lang.org/1.100.0/cargo/`), cited by page and section. "Measured here" points to a command and its output in [this chunk's log](../../chunks/017-crate-workspace-layout/log.toml), named by the date and the entry's first words; the spike it measured is [`spikes/crate-layout/`](../../../spikes/crate-layout/README.md). Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. Nothing is taken from the seed conversation. The note records options; the decision is an ADR's.

## Contents

| File | Part | What it covers |
|---|---|---|
| [`a-practice.md`](a-practice.md) | A (A.1 to A.4) | How Asterinas, Tock, Theseus, Redox, Hubris and the `bootloader` crate divide into crates: workspace members, targets, where `unsafe` is confined, how host tests run, and what each division costs or buys |
| [`e-workspace.md`](e-workspace.md) | E (E.1 to E.9) | Workspace mechanics: one workspace or several, `default-members`, a target per crate without `per-package-target`, profiles, feature unification, what `cargo xtask` commands do with a bare-metal member, `rust-analyzer` |
| [`b-units.md`](b-units.md) | B | The crates this project needs: target, what each owns, dependencies, whether it may contain `unsafe` |
| [`f-guests.md`](f-guests.md) | F | How the guest library OSes are built: target, one crate per guest or not, what they share with the core through the interface crate only |
| [`c-seam.md`](c-seam.md) | C (C.1 to C.8) | The seam between host-testable logic and hardware access, per architecture, and what a host test can reach |
| [`d-confinement.md`](d-confinement.md) | D (D.1 to D.7) | Which crates are `forbid`, which `deny` with named `allow` modules, and how a later `allow` shows in review |
| [`g-fit-and-m2.md`](g-fit-and-m2.md) | G (G.1 to G.9) | The layout against the goals and scenarios, how each check runs on it, the rules for adding a crate, and what M2's first chunk creates |

The rows follow reading order, not label order: Part E's workspace mechanics come second because Part B's crates rely on them, and Part F is written with Part B and sits beside it.

## Conventions

- Part labels (A to G) and section labels (A.1, A.2, ...) are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
- A repository is cited by its URL at the full commit read, plus the path; the tag, where there is one, is named in [A.1](a-practice.md#a1-what-was-read).
