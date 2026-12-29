# Boot path and toolchain

Status: Reference: not a decision (2026-12-06); the evidence for [ADR 0005](../../adr/0005-boot-path-and-toolchain.md), which decides.

> **Provenance.** Written on 2026-12-06 from primary sources: the specifications in [`reference/text/`](../../../reference/README.md), cited by document id, version and section (`uefi` 2.11); the Limine release archive pinned in [`reference/manifest.toml`](../../../reference/manifest.toml) (`limine` 12.11.2, whose checksum matched the manifest, measured here), cited by file and heading; and the project documents of QEMU (tag `v11.1.3`), OpenSBI (`v1.8.1`), EDK2 (`edk2-stable202408`), U-Boot (`v2026.10`), Xen (`RELEASE-4.20.0`) and the `bootloader` crate (`v0.11.17`), cited by URL at that tag. "Measured here" points to a command and its output in a chunk log: [M0.1](../../chunks/001-dev-environment/log.toml) (through [dev-environment §2](../dev-environment.md#2-qemu-on-this-mac)), [M0.4](../../chunks/004-spike-runner/log.toml) or [this note's log](../../chunks/012-boot-path-toolchain/log.toml), each by date and entry. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. A statement about a particular board is labelled an *assumption*: no board was researched. Nothing is taken from the seed conversation. The note records options; the decision is an ADR's.

## Contents

| File | Sections | What it covers |
|---|---|---|
| [`1-in-plain-words.md`](1-in-plain-words.md) | §1 | What runs before the core and what the core must be told, and the four ways to get control (A to D), without jargon |
| [`2-bootloaders.md`](2-bootloaders.md) | §2 (2.1 to 2.6) | Options A to D (Limine, UEFI directly, a bare ELF under QEMU `-kernel`, others), per architecture, and what each adds to the trusted roles |
| [`3-firmware-handover.md`](3-firmware-handover.md) | §3 (3.1 to 3.7) | ACPI or devicetree, what firmware hands over, the IOMMU and SMM at handover, the points ADR 0004 left open, the riscv64 timer and IPIs, aarch64 entered at EL2 |
| [`4-targets-and-channel.md`](4-targets-and-channel.md) | §4 (4.1 to 4.4) | Target triples, stable or nightly, `build-std` or the prebuilt `core`, code model and relocation for a higher-half core |
| [`5-linker-scripts-and-images.md`](5-linker-scripts-and-images.md) | §5 (5.1 to 5.5) | Link addresses and layout, raw and PE images, disk images on macOS, and what `cargo xtask` would have to run |
| [`6-what-the-spike-showed.md`](6-what-the-spike-showed.md) | §6 (6.1 to 6.3) | The five spike runs, what they do not set up, and the spike's size and cut state |
| [`7-fit-and-open-items.md`](7-fit-and-open-items.md) | §7 (7.1 to 7.3) | The options against the scenarios, role 2 and the trusted roles; the recommendation; every item the note was asked to settle |
| [`8-sources.md`](8-sources.md) | §8 | The specifications, archives and documentation cited, with the dates read |

## Conventions

- Section labels are stable: other documents cite them, so a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
