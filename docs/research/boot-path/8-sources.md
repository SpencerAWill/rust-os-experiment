# Boot path and toolchain: 8. Sources

Status: Reference: not a decision (2026-12-06); the evidence for [ADR 0005](../../adr/0005-boot-path-and-toolchain.md), which decides. A part of [the boot path and toolchain note](README.md).

## 8. Sources

Read on 2026-12-06 unless stated. Specifications are cited by their `reference/text/` id and the version in [`reference/manifest.toml`](../../../reference/manifest.toml); project documents at the tag or commit given.

**Specifications in `reference/text/`.**

- `uefi` 2.11 (December 2024): §2.1.1, §2.3.4 to §2.3.7 (§2.3.6.2), §2.6.2 items 34 and 36, §3.5.1.1 and Table 3.4, §4.6.1.1, §4.6.1.3, §7.2.3, §7.4.6, §9.1.1, Appendix N (searched).
- `acpi` 6.6 (May 2025): Tables 5.6, 5.12, 5.36; §5.2.12.2, §5.2.12.3, §5.2.12.12, §5.2.12.14 to §5.2.12.19, §5.2.12.27 to §5.2.12.30, §5.2.33 (§5.2.33.5, §5.2.33.6), §5.2.37.
- `devicetree` 0.4 (2023-06-28): §3.4 (§3.4.1), §3.5, §3.6, §3.8.1 and Table 3.9, §5.3 (§5.3.1).
- `riscv-sbi` 3.0 (ratified 2025-07-16): §4.4, Chapter 6 (§6.1), Chapter 7 (§7.1), Chapter 9 (§9.1, Table 18), Chapter 18 (Tables 91, 93).
- `riscv-isa-manual` 20261127: Vol. II §3.1.6.7, §3.1.8, §3.1.15 (Table 105), §3.1.18, Chapter 5 (introduction), §8.8; Vol. III §3.1.2, §5.2.2.
- `riscv-aia` 1.0 (revised 20250312): Chapter 7.
- `riscv-psabi` 1.0: §5.1, §5.2.
- `arm-arm` DDI 0487, issue M.d as cited in the project's notes (the manifest records the issue letter as not confirmed): §A2.2.1 (FEAT_FP), §C6.2.175, §D24.2.35, §D24.2.37, §D24.2.61, §D24.2.92, §D24.2.168, §D24.10.2, §D24.10.22.
- `intel-sdm` 325462-093: Vol. 3A §11.4.4.1; Vol. 3C §34.1, §34.15.5, §34.15.6.
- `amd-apm` 4.11 (2026-10-29): Vol. 2 §15.13.3, §15.22.3, §15.30.3.
- `x86-64-psabi` 1.0 (March 12, 2025): §3.5.1.

**Limine, `limine` 12.11.2** (the release archive pinned in the manifest, checksum matched): `COPYING`, `3RDPARTY.md`, `ChangeLog`, `INSTALL.md` ("Prerequisites", "Configure", "Check prerequisites", "Running the checks"), `USAGE.md` ("UEFI", "BIOS/MBR", "BIOS/UEFI hybrid ISO creation"), `CONFIG.md` ("protocol", paging mode), `limine-protocol/LICENSE`, `limine-protocol/PROTOCOL.md` ("General Notes", "Base Revisions", "Features", "Request", "Requests Delimiters", "Memory Layout at Entry", "Machine State at Entry", "MP (Multiprocessor) Feature", "x86-64 Keep IOMMU Feature", "File Structure"); and the [README at v12.11.2](https://github.com/Limine-Bootloader/Limine/blob/v12.11.2/README.md) ("Supported architectures", "Supported boot protocols", "Minimum system requirements", "Unsupported environments", "Supported filesystems", "Packaging status", "Binary releases", "Build and Install Instructions").

**QEMU, tag `v11.1.3`:** [`qemu-options.hx`](https://github.com/qemu/qemu/blob/v11.1.3/qemu-options.hx) (`-kernel`); [`hw/i386/multiboot.c`](https://github.com/qemu/qemu/blob/v11.1.3/hw/i386/multiboot.c) (lines 168-180, 193-200); [`hw/i386/x86-common.c`](https://github.com/qemu/qemu/blob/v11.1.3/hw/i386/x86-common.c) (lines 540-547, 633); [`docs/system/arm/virt.rst`](https://github.com/qemu/qemu/blob/v11.1.3/docs/system/arm/virt.rst) ("Machine-specific options", "Hardware configuration information for bare-metal programming"); [`docs/system/riscv/virt.rst`](https://github.com/qemu/qemu/blob/v11.1.3/docs/system/riscv/virt.rst) ("Boot options", "Using flash devices", "Machine-specific options", "riscv-iommu support"); [`docs/interop/firmware.json`](https://github.com/qemu/qemu/blob/v11.1.3/docs/interop/firmware.json) (`FirmwareFeature`); [`docs/system/qemu-block-drivers.rst.inc`](https://github.com/qemu/qemu/blob/v11.1.3/docs/system/qemu-block-drivers.rst.inc) ("Virtual FAT disk images").

**Firmware and other loaders.**

- OpenSBI `v1.8.1`: [README](https://github.com/riscv-software-src/opensbi/blob/v1.8.1/README.md) ("Copyright and License").
- EDK2 `edk2-stable202408`: [License.txt](https://github.com/tianocore/edk2/blob/edk2-stable202408/License.txt).
- U-Boot `v2026.10`: [`Licenses/README`](https://github.com/u-boot/u-boot/blob/v2026.10/Licenses/README); [`doc/develop/uefi/uefi.rst`](https://github.com/u-boot/u-boot/blob/v2026.10/doc/develop/uefi/uefi.rst) ("Development target").
- Xen `RELEASE-4.20.0`: [`docs/misc/pvh.pandoc`](https://github.com/xen-project/xen/blob/RELEASE-4.20.0/docs/misc/pvh.pandoc).
- `bootloader` crate `v0.11.17`: [README](https://github.com/rust-osdev/bootloader/blob/v0.11.17/README.md) ("Requirements", "Creating a bootable image"); crates.io API for version, licence and date.
- RISC-V ACLINT `v1.0-rc4` (draft, January 10, 2022; repository archived): [`riscv-aclint.adoc`](https://github.com/riscvarchive/riscv-aclint/blob/v1.0-rc4/riscv-aclint.adoc) ("Supervisor-level Software Interrupt Device (SSWI)").

**Rust toolchain.**

- rust-lang/rust tag `1.100.0`: [`platform-support.md`](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support.md) ("Tier 2 without Host Tools"); [`platform-support/aarch64-unknown-none.md`](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/aarch64-unknown-none.md); [`platform-support/x86_64-unknown-none.md`](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/x86_64-unknown-none.md); [`platform-support/unknown-uefi.md`](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/unknown-uefi.md); [`codegen-options/index.md`](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/codegen-options/index.md) ("code-model", "relocation-model").
- Cargo at commit `3acc79c0c841844675bc53a605922dbfc441e750` (Cargo 1.100.0): [`doc/book/src/reference/unstable.md`](https://github.com/rust-lang/cargo/blob/3acc79c0c841844675bc53a605922dbfc441e750/doc/book/src/reference/unstable.md) ("build-std", "Requirements", "json-target-spec", "artifact-dependencies").
- Tracking issues and pull requests, states read 2026-12-06: [rust-lang/wg-cargo-std-aware](https://github.com/rust-lang/wg-cargo-std-aware); [rust-lang/rust#151528](https://github.com/rust-lang/rust/issues/151528); [rust-lang/rust#40180](https://github.com/rust-lang/rust/issues/40180); [rust-lang/cargo#9096](https://github.com/rust-lang/cargo/issues/9096); [rust-lang/cargo#9406](https://github.com/rust-lang/cargo/issues/9406) (state read 2026-11-27, M0.1); [rust-lang/rust#150151](https://github.com/rust-lang/rust/pull/150151); [rust-lang/rust#151534](https://github.com/rust-lang/rust/pull/151534); [rust-lang/compiler-team#944](https://github.com/rust-lang/compiler-team/issues/944).

**This repository.**

- Decisions and plans: [ADR 0001](../../adr/0001-licence-and-originality.md), [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md), [ADR 0004](../../adr/0004-privilege-model.md), [roadmap](../../roadmap.md).
- Research notes: [goals-and-hardware](../goals-and-hardware/README.md) (§1, §3.4), [dev-environment](../dev-environment.md) (§2, §4, §6), [privilege-model](../privilege-model/4-riscv64.md) (§4), [open-questions](../open-questions.md).
- Code and configuration: [`spikes/boot-path/`](../../../spikes/boot-path/README.md) (`Cargo.toml`, `build.rs`, `link-aarch64.ld`, `link-riscv64.ld`, `src/aarch64.rs`, `src/riscv64.rs`); [`rust-toolchain.toml`](../../../rust-toolchain.toml); [`xtask/src/spike/metadata.rs`](../../../xtask/src/spike/metadata.rs) (`Arch::triple`, `QEMU_FLAGS`, `MACHINE_KEYS`, the `disallowed_flags` test); [`xtask/src/spike/compile.rs`](../../../xtask/src/spike/compile.rs).
- Measurements: the logs of [M0.1](../../chunks/001-dev-environment/log.toml), [M0.4](../../chunks/004-spike-runner/log.toml) and [this note's chunk](../../chunks/012-boot-path-toolchain/log.toml), by date and entry as cited in each section.
