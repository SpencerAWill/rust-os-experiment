# Testing and `unsafe`: how the core is checked, tested and debugged

Status: Draft (2026-12-06). Reference: not a decision.

> **Provenance.** Written on 2026-12-06 by `researcher` agents for [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5) from primary sources: the Rust project's own documentation (the rustc book, the Reference, the edition guide, the Cargo book, Clippy's lint explanations), each read on 2026-12-06, and the repositories and papers of the kernels compared, each cited at a pinned commit or by section. "Measured here" means a command was run on the maintainer's machine (Apple M4 Pro, `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `clippy 0.1.100`) and its output is in the chunk's [log.toml](../../chunks/013-test-strategy-unsafe-policy/log.toml) under 2026-12-06, named by the entry's first words. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. Nothing is taken from the seed conversation, and no code from the projects compared is reproduced. The note records options; the decision is an ADR's.

## Contents

| File | Sections | What it covers |
|---|---|---|
| [`1-unsafe-practice.md`](1-unsafe-practice.md) | §1 (1.1 to 1.5) | What a kernel must do in `unsafe`, how Asterinas, Tock, Theseus and Redox confine it, what rustc and Clippy offer, the lint shape (`deny` with `allow` or `forbid` per crate) |
| [`2-host-tests-and-tools.md`](2-host-tests-and-tools.md) | §2 (2.1 to 2.8) | Which kernel logic runs on the host, `no_std` crates under a `std` harness, what `cargo xtask test` and `ci` run, Miri, Kani, `loom`, and which check runs where |
| [`3-qemu-boot-tests.md`](3-qemu-boot-tests.md) | §3 (3.1 to 3.10) | How a QEMU run is driven and bounded, the exit mechanism per architecture, each ADR 0005 boot path booted headless, TCG and HVF, CI on all three architectures, QEMU's exit status |
| [`4-debugging.md`](4-debugging.md) | §4 (4.1 to 4.10) | Serial and panics, GDB through the gdbstub, addresses to lines, triple faults, record and replay, TCG plugins and logs, races and failure paths, what needs real hardware |
| [`5-items-and-fit.md`](5-items-and-fit.md) | §5 (5.1 to 5.4) | The open-questions rows that name #5, the claims left unverified and who verifies them, and the fit of the whole |

## Conventions

- Section labels are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
