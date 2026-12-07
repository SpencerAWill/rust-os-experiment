# 012 log: Which boot path and toolchain?

- **Status:** Historical: PR #84 (2026-12-06)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-06 done claimed chunk 012 for #4 (branch chunk/4-boot-path-toolchain); dispatched via the registered agent types.
- 2026-12-06 decision spike scope: the maintainer chose a spike on the existing runner only (no runner extension, no `xtask/` change); Limine/UEFI image boots are researched and hand-run, not in the runner.
- 2026-12-06 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, spikes/**, xtask/src/spike/**, reference/** -> docs-3, docs-4, docs-5, docs-6, docs-7, spikes-1, spikes-2, spikes-3, spikes-4, specs-4, specs-5, specs-6, specs-7, xtask-6, xtask-7, xtask-9, xtask-10
- 2026-12-06 done drafted spec.md; marked my own calls (options A to D, spike checks and cut order, decision criteria); two open questions left for the grill.

- 2026-12-06 decision grill, my own calls from the cold read: cut order made explicit (3, then 1, then 2 kept last); riscv64 timer runs with `sstc=false` and `sstc=true`, IPI by SBI only; check 1 adds an EL1 timer interrupt (cut before the `hvc`); riscv64 HS-mode core deferred to M2's first riscv64 boot chunk; the decision may differ per architecture, "one binary" read as one source tree and one boot-info structure.

- 2026-12-06 decision grill, maintainer's answers: (1) no hand boot of a Limine or UEFI image; claims from documents, "boots here" marked unverified, ADR 0005 names the M2 chunk that verifies it; (2) stable Rust is a preference, nightly allowed if each feature is named and justified; (3) real hardware is a labelled assumption, no per-board research.

- 2026-12-06 decision the maintainer approved the spec; status Accepted.

- 2026-12-06 done plan written (8 steps); lessons unchanged: the plan names no path beyond the spec's list except `docs/research/README.md` and `spikes/README.md`, both under paths already searched.

- 2026-12-06 done step 1: aarch64 spike, 197 lines of Rust and asm, built by a builder; I re-ran it: `aarch64-el2-tcg` passes 1a and 1b and prints SPIKE DONE.
- 2026-12-06 surprise `aarch64-el2-hvf` enters EL2 and passes 1a, but 1b fails: `CHECK 1b FAIL: no interrupt; CNTP_CTL_EL0 = 0x5` (timer fired, PPI 30 never reached EL1); the virtual timer (PPI 27) failed the same way once by hand. Cause unmeasured: HVF routing or GICv2 (`-M virt,virtualization=on` realises `arm,cortex-a15-gic`, read from the dtb); GICv3 not tried.
- 2026-12-06 lesson? `virt` with `virtualization=on` gets a GICv2 by default on this QEMU; read the dtb before assuming GICv3.

- 2026-12-06 done step 3 runs on HEAD e204692 (spike code committed; `.claude/settings.json` last changed in bc6b6ff), QEMU emulator version 11.1.3, each bounded by the runner's 20 s deadline (spikes-1). Commands: `cargo xtask spike run boot-path --arch aarch64` (exit 1, one of two failed) and `cargo xtask spike run boot-path --arch riscv64` (exit 0, three ok). The spike is 438 lines of Rust and asm.
- 2026-12-06 done `aarch64-el2-tcg` (`-M virt,virtualization=on -cpu max -accel tcg`, feature `el2`) full output: `CurrentEL = EL2 / now at EL1 / CHECK 1a ok: the EL2 stub took an hvc from EL1 / CHECK 1b ok: EL1 took its physical timer interrupt / SPIKE DONE`. Does not set up: secondary cores, stage-2 translation, the virtual timer, caches, most vector slots, FP enable beyond what the entry code does.
- 2026-12-06 done `aarch64-el2-hvf` (`-M virt,virtualization=on -cpu host -accel hvf`) full output, a refusal of one check, not of the run: `CurrentEL = EL2 / now at EL1 / CHECK 1a ok: the EL2 stub took an hvc from EL1 / CHECK 1b FAIL: no interrupt; CNTP_CTL_EL0 = 0x0000000000000005`, then the runner's `FAIL ... no "SPIKE DONE" within 20 s`. HVF gives the guest EL2 and the `hvc` path works; the physical timer fires (ISTATUS set) but PPI 30 never reaches EL1. Cause unmeasured (HVF routing or the GICv2 `virt` realises with `virtualization=on`; GICv3 not tried; the virtual timer, PPI 27, tried once by hand with the same result, not logged as a run).
- 2026-12-06 done `riscv64-sbi-time` (`-M virt -cpu rv64,sstc=false -bios default`) full output after the OpenSBI v1.8.1 banner (`Boot HART ISA Extensions: zicntr,zihpm,zicboz,zicbom,sdtrig,svadu`, `Runtime SBI Version: 3.0`, `Standard SBI Extensions: time,rfnc,ipi,base,hsm,srst,pmu,dbcn,fwft,legacy,dbtr,sse`): `hart id = 0x0 / sstc in the devicetree: no / CHECK 2a ok: sbi_probe_extension finds TIME / CHECK 2b ok: SBI TIME set_timer, supervisor timer interrupt / SPIKE DONE` (hart id printed zero padded in the log). Does not set up: `stimecmp`, a second hart, SSWI/ACLINT, the H extension, the PLIC and AIA, the MMU.
- 2026-12-06 done `riscv64-sstc` (`-M virt -cpu rv64,sstc=true -bios default`, feature `sstc`): banner extensions gain `sstc`; `hart id = 0x0 / sstc in the devicetree: yes / CHECK 2a ok / CHECK 2b ok / CHECK 2c ok: stimecmp written directly, supervisor timer interrupt / SPIKE DONE`. Does not set up: a second hart, SSWI/ACLINT, the H extension, the PLIC and AIA, the MMU.
- 2026-12-06 done `riscv64-smp` (`-M virt -cpu rv64,sstc=false -smp 2 -bios default`, feature `smp`): banner `Platform HART Count: 2`, `Domain0 HARTs: 0*,1*`, `Platform HSM Device: ---` (HSM is still in the standard extensions list); `hart id = 0x0 / sstc in the devicetree: no / CHECK 2a ok / CHECK 2b ok / hart 0x1 took the IPI (scause supervisor software interrupt) / CHECK 3 ok: HSM started hart 0x1, it took an SBI IPI / SPIKE DONE`. Does not set up: `stimecmp`, SSWI/ACLINT, the H extension, hart ids other than 0 and 1 (the second hart is assumed to be `1 - boot hart`), the PLIC and AIA, the MMU.
- 2026-12-06 done step 4 (researcher): `docs/research/boot-path.md` title, status, §1 In plain words, §2 Bootloaders (options A to D, per-architecture table, trusted roles).
- 2026-12-06 done Limine archive checked: `shasum -a 256 reference/files/limine.tar.gz` gives `985341dec2e51e91e5c0ea8717a705b51ed2a4f694091bbad4fb64731d522aaf`, matching the manifest's `limine` 12.11.2; read `COPYING`, `3RDPARTY.md`, `INSTALL.md`, `USAGE.md`, `CONFIG.md`, `ChangeLog`, `limine-protocol/PROTOCOL.md` and `limine-protocol/LICENSE` from it.
- 2026-12-06 done Limine releases: `gh api repos/Limine-Bootloader/Limine/releases` lists v12.11.3 2026-11-28, v12.11.2 2026-11-27, v12.11.1 and v12.11.0 2026-11-21, v12.10.0 2026-11-14; README read at tag v12.11.2 (`gh api` raw), not in the archive.
- 2026-12-06 done target list: `rustc --print target-list | grep -E 'uefi|unknown-none'` on rustc 1.100.0 (0ef1bc386 2026-11-09) lists `x86_64-unknown-uefi`, `aarch64-unknown-uefi`, `i686-unknown-uefi` and no riscv64 UEFI target; bare-metal `x86_64-unknown-none`, `aarch64-unknown-none`, `riscv64gc-unknown-none-elf`.
- 2026-12-06 done `bootloader` crate: crates.io API gives 0.11.17, MIT OR Apache-2.0, published 2026-07-27; README read at tag v0.11.17.
- 2026-12-06 done sources read at tags: QEMU v11.1.3 (`qemu-options.hx`, `hw/i386/multiboot.c`, `hw/i386/x86-common.c`, `docs/system/riscv/virt.rst`, `docs/system/arm/virt.rst`), OpenSBI v1.8.1 (`README.md`, `docs/firmware/fw.md`, `fw_dynamic.md`), U-Boot v2026.10 (`Licenses/README`, `doc/develop/uefi/uefi.rst`), EDK2 edk2-stable202408 (`License.txt`), Xen RELEASE-4.20.0 (`docs/misc/pvh.pandoc`); `uefi` 2.11 from `reference/text/`, quotes checked with `rg`.
- 2026-12-06 surprise Limine base revision 6 enters aarch64 at EL2 with VHE when firmware runs at EL2 and VHE exists (`PROTOCOL.md`, "Machine State at Entry"); revisions 0 to 5 are deprecated. Known from the protocol text only; no Limine image was booted.
- 2026-12-06 surprise Limine disables VT-d and AMD-Vi IOMMUs on x86_64 unless the "Keep IOMMU" request is made (`PROTOCOL.md`, base revision 5 and "x86-64 Keep IOMMU Feature"); known from the protocol text only.
- 2026-12-06 dead-end Multiboot 2 specification not read; its entry state is left unverified in §2.4.

- 2026-12-06 done step 5 (researcher): appended §3 "Firmware handover and hardware description" to docs/research/boot-path.md (3.1 to 3.7).
- 2026-12-06 decision fixed one sentence in boot-path §2.2: `uefi` 2.11 §2.3.4 (x64) says "Uniprocessor", not "During boot services only a single processor is used for execution" (that wording is §2.3.6 and §2.3.7 only; checked with rg).
- 2026-12-06 done firmware descriptors: `cat /opt/homebrew/share/qemu/firmware/*.json`. `60-edk2-x86_64.json` -> edk2-x86_64-code.fd, "UEFI firmware for x86_64", features acpi-s3, amd-sev, amd-sev-es, verbose-dynamic, no requires-smm; `50-edk2-x86_64-secure.json` -> edk2-x86_64-secure-code.fd, "UEFI firmware for x86_64, with Secure Boot and SMM", q35 only, features acpi-s3, amd-sev, requires-smm, secure-boot, verbose-dynamic. QEMU v11.1.3 docs/interop/firmware.json @requires-smm read.
- 2026-12-06 dead-end `strings` over the EDK2 x86_64 code images finds nothing readable about SMM (compressed volumes; only noise such as "sMm("). `strings -el` is not supported by macOS strings. Whether the plain image uses SMM stays unverified.
- 2026-12-06 done realised machines: `printf 'info qtree\nquit\n' | perl -e 'alarm 20; exec @ARGV' qemu-system-<arch> <machine> -S -display none -monitor stdio -serial null` for `-M q35`, aarch64 `-M virt,virtualization=on -cpu max`, riscv64 `-M virt`: no IOMMU or SMMU device in any (only `bypass-iommu = false` properties). qom-get: q35 smm auto, acpi auto; aarch64 virt iommu none, acpi auto; riscv64 virt iommu-sys auto, acpi auto, aclint false, aia none.
- 2026-12-06 done devicetrees: `qemu-system-aarch64 -M virt[,virtualization=on],dumpdtb=F -cpu max -smp 2` and `qemu-system-riscv64 -M virt,dumpdtb=F -smp 2`, read with `dtc -I dtb -O dts`. aarch64: psci method "smc" with virtualization=on, "hvc" without; cpus enable-method "psci"; GIC arm,cortex-a15-gic plus gic-v2m; timer arm,armv8-timer; chosen stdout-path. riscv64: timebase-frequency 0x989680; default riscv,isa includes h and sstc; clint@2000000 sifive,clint0 interrupts-extended causes 3 and 7 only; PLIC sifive,plic-1.0.0 causes 11 and 9; chosen stdout-path and rng-seed.
- 2026-12-06 done QEMU docs at v11.1.3 read: docs/interop/firmware.json, docs/system/arm/virt.rst (iommu default none, acpi on/off/auto), docs/system/riscv/virt.rst (aclint off by default and TCG only, acpi default on via fw_cfg, aia default none = PLIC, iommu-sys defaults off).
- 2026-12-06 done ACLINT: GitHub API shows riscvarchive/riscv-aclint archived, last push 2022-01-14, last tag v1.0-rc4; riscv-aclint.adoc at v1.0-rc4 has revdate January 10, 2022, revremark "This document is in Draft state.  Change should be expected."; SSWI "provides supervisor-level IPI functionality".
- 2026-12-06 done Limine IOMMU: `tar -xzOf reference/files/limine.tar.gz limine-12.11.2/limine-protocol/PROTOCOL.md | grep -n -i 'smmu\|iommu\|VT-d'`: matches only the x86-64 VT-d/AMD-Vi disable lines (316, 546) and the Keep IOMMU feature; no SMMU or RISC-V IOMMU.
- 2026-12-06 done reference/text read for §3: uefi 2.11 §2.3.4 to §2.3.7, §2.6.2, §4.6.1.1, §4.6.1.3, §7.2.3, §9.1.1; devicetree 0.4 §3.4 to §3.8.1, §5.3; acpi 6.6 Tables 5.5, 5.6, 5.12, 5.36, §5.2.12, §5.2.33, §5.2.37; intel-sdm 325462-093 Vol. 3A §11.4.4.1, Vol. 3C §34.1, §34.15.5, §34.15.6; amd-apm 4.11 Vol. 2 §15.13.3, §15.22.3, §15.30.3; arm-arm DDI 0487 M.d §C6.2.175, §D24.2.61, §D24.2.168, §D24.10.2, §D24.10.22; riscv-sbi 3.0 §4.4, Ch. 6, 7, 9, 18; riscv-isa-manual 20261127 Vol. II §3.1.8, §3.1.15, §3.1.18, §8.8, Vol. III §5.2.2; riscv-aia 1.0 Ch. 7. Quotes checked verbatim with a whitespace-collapsing python3 -I script.
- 2026-12-06 surprise QEMU aarch64 virt switches the devicetree's PSCI conduit from hvc to smc when virtualization=on.
- 2026-12-06 surprise riscv64 virt's `iommu-sys` reads "auto" through qom-get, while virt.rst says it defaults to off; no IOMMU device is realised either way.
- 2026-12-06 dead-end the spike runner's machine-key allowlist (xtask/src/spike/metadata.rs) accepts `aia` but not `aclint`, so the ACLINT SSWI IPI path was not run.
- 2026-12-06 surprise not in reference/text/: arm-psci and arm-gic (PDFs are in reference/files/ but not extracted), the ACLINT, the RISC-V IOMMU spec, Intel VT-d, AMD IOMMU and AMD BKDG/PPR. Claims that need them are marked unverified in boot-path §3.
- 2026-12-06 lesson? a reference PDF that sits in reference/files/ without a text extraction (arm-psci, arm-gic) cannot be cited under the local-first rule; extract it when a note first needs it.

- 2026-12-06 done step 6 (researcher) started: §4 Targets and channel, §5 Linker scripts and images of boot-path.md.
- 2026-12-06 done toolchain: `rustc -vV` gives rustc 1.100.0 (0ef1bc386 2026-11-09), host aarch64-apple-darwin, LLVM 23.1.5; `rustup show active-toolchain` gives 1.100.0 (overridden by rust-toolchain.toml); `cargo --version` cargo 1.100.0 (3acc79c0c 2026-11-05). `rustup toolchain list` also shows nightly and nightly-2026-11-12 installed.
- 2026-12-06 done target list: `rustc --print target-list | grep -E 'unknown-none|uefi|none-elf'` lists for the three architectures `x86_64-unknown-none`, `aarch64-unknown-none`, `aarch64-unknown-none-softfloat`, `riscv64gc-unknown-none-elf`, `riscv64imac-unknown-none-elf`, `riscv64im-unknown-none-elf`, and UEFI `x86_64-unknown-uefi`, `aarch64-unknown-uefi`, `i686-unknown-uefi` (no riscv64 UEFI).
- 2026-12-06 surprise `rustc -Z unstable-options --print target-spec-json --target aarch64-unknown-none` on 1.100.0 fails: "the option `Z` is only accepted on the nightly compiler". Specs printed with `rustc +nightly-2026-11-12` (1.102.0-nightly 3ef0c22cd 2026-11-11) instead; whether 1.100.0's built-in specs match it is not checked.
- 2026-12-06 done target specs (`RUSTUP_AUTO_INSTALL=0 rustc +nightly-2026-11-12 -Z unstable-options --print target-spec-json --target <t>`, selected keys): x86_64-unknown-none: code-model kernel, no relocation-model key, position-independent-executables true, static-position-independent-executables true, features `-mmx,-sse,-sse2,-sse3,-ssse3,-sse4.1,-sse4.2,-avx,-avx2,+soft-float`, rustc-abi softfloat, disable-redzone true, linker rust-lld gnu-lld, panic abort, metadata "Freestanding/bare-metal x86_64 softfloat" tier 2 std false. aarch64-unknown-none: relocation-model static, no code-model key, features `+v8a,+strict-align,+neon`, "Bare ARM64, hardfloat". aarch64-unknown-none-softfloat: abi softfloat, static, `+v8a,+strict-align,-neon`, rustc-abi softfloat. riscv64gc-unknown-none-elf: llvm-abiname lp64d, code-model medium, static, `+m,+a,+f,+d,+c,+zicsr,+zifencei`. riscv64imac-unknown-none-elf: lp64, medium, static, `+m,+a,+c`. x86_64-unknown-uefi: binary-format coff, linker-flavor msvc-lld, entry-name efi_main, entry-abi win64, `-mmx,-sse,+soft-float`, rustc-abi softfloat. aarch64-unknown-uefi: coff, msvc-lld, efi_main, `+v8a`.
- 2026-12-06 done code and relocation models: `rustc --print code-models` lists tiny, small, kernel, medium, large; `rustc --print relocation-models` lists static, pic, pie, dynamic-no-pic, ropi, rwpi, ropi-rwpi, default.
- 2026-12-06 done components: `rustup component list --toolchain 1.100.0` offers rust-std for x86_64-unknown-none (installed), x86_64-unknown-uefi, aarch64-unknown-none (installed), aarch64-unknown-none-softfloat, aarch64-unknown-uefi, riscv64gc-unknown-none-elf (installed), riscv64imac-unknown-none-elf; rust-src and llvm-tools installed. `ls $(rustc --print sysroot)/lib/rustlib/<t>/lib` for the three installed bare-metal targets: liballoc, libcompiler_builtins, libcore (rlib and rmeta) each.
- 2026-12-06 done custom target on stable: `rustc +nightly-2026-11-12 -Z unstable-options --print target-spec-json --target riscv64gc-unknown-none-elf > rv-custom.json` (scratch directory), then `rustc +1.100.0 --target rv-custom.json --print cfg` fails: "error loading target specification: custom targets are unstable and require `-Zunstable-options`"; the same with `+nightly-2026-11-12 -Z unstable-options` prints the cfg list.
- 2026-12-06 done Cargo flags: `cargo +nightly-2026-11-12 -Z help` (cargo 1.102.0-nightly c07ac2c4d 2026-11-06) lists `-Z build-std`, `-Z build-std-features`, `-Z bindeps`, `-Z json-target-spec` ("Enable `.json` target spec files"), `-Z unstable-options`.
- 2026-12-06 done tracking issues (each `gh api`, run alone): rust-lang/rust#151528 "Tracking Issue for target-spec-json (flexible target specifications)" open; rust-lang/rust PR #150151 "Destabilise `target-spec-json`" merged 2026-01-13, milestone 1.94.0; PR #151534 "target: fix destabilising target-spec-json" merged 2026-02-04, milestone 1.95.0; rust-lang/compiler-team#944 "Destabilise target-spec-json" closed 2025-12-18; rust-lang/rust#40180 "Tracking issue for the `x86-interrupt` calling convention" open; rust-lang/cargo#9096 artifact dependencies (RFC 3028) open; rust-lang/wg-cargo-std-aware not archived, last push 2026-07-07. PRs #150151 and #151534 and compiler-team#944 came from a web search (terms: `rust "custom targets are unstable and require" -Zunstable-options target spec json tracking issue`, the WebSearch tool's standard mode; it named those three and no tracking issue) and were then read from the GitHub API; #151528 is the tracking issue Cargo's `unstable.md` names.
- 2026-12-06 done docs read at the toolchain's versions: rust-lang/rust tag 1.100.0 `src/doc/rustc/src/platform-support.md` ("Tier 2 without Host Tools" table and text), `platform-support/aarch64-unknown-none.md`, `platform-support/x86_64-unknown-none.md`, `platform-support/unknown-uefi.md`, `codegen-options/index.md` (code-model, relocation-model); no `riscv64gc-unknown-none-elf` page exists at that tag (listed the directory). Cargo at commit 3acc79c0c841844675bc53a605922dbfc441e750 (cargo 1.100.0): `doc/book/src/reference/unstable.md`, sections build-std, build-std-features, json-target-spec, artifact-dependencies. QEMU v11.1.3 `docs/system/qemu-block-drivers.rst.inc`, "Virtual FAT disk images".
- 2026-12-06 done spike ELFs (built by the step 3 runs): `llvm-readobj --elf-output-style=GNU -h -l` (sysroot llvm-tools) on `target/spike/build/boot-path/aarch64+el2/aarch64-unknown-none/debug/boot-path`: EXEC, AArch64, entry 0x40200000, one LOAD at 0x40200000 filesz 0x22cc memsz 0x62e0 RWE align 0x10000; on `.../riscv64+smp/riscv64gc-unknown-none-elf/debug/boot-path`: EXEC, RISC-V, flags 0x5 RVC double-float ABI, entry 0x80200000, one LOAD at 0x80200000 filesz 0x2a05 memsz 0xaa40 RWE.
- 2026-12-06 done raw image: `llvm-objcopy -O binary <spike ELF> <scratch>/bp-<arch>.bin` gives 8908 bytes (aarch64) and 10757 bytes (riscv64), equal to each LOAD's filesz; `.bss` and the NOLOAD `.stack` are not in the file. `llvm-objcopy -O pei-riscv64-little` and `-O efi-app-riscv64` both fail: "invalid output format".
- 2026-12-06 done llvm tools: `ls $(rustc --print sysroot)/lib/rustlib/aarch64-apple-darwin/bin` lists llvm-objcopy, rust-objcopy, llvm-readobj, llvm-objdump, llvm-nm, llvm-size, llvm-strip, llvm-ar, rust-lld, gcc-ld and others; `command -v llvm-objcopy rust-objcopy rust-lld ld.lld` finds none on PATH.
- 2026-12-06 done image tools: `command -v` finds /usr/bin/hdiutil, /bin/dd, /sbin/newfs_msdos, /usr/sbin/diskutil, /usr/sbin/fdisk, /usr/bin/truncate, /opt/homebrew/bin/qemu-img, /usr/bin/make, /usr/bin/clang; none for mtools, mformat, mcopy, mmd, xorriso, mkisofs, mkfs.fat, mkfs.vfat, mkfs.msdos, sgdisk, gdisk, nasm, gmake.
- 2026-12-06 dead-end `/usr/bin/make --version` fails in the sandbox ("couldn't create cache file ... Operation not permitted", from xcrun), so whether it is GNU make is not known; `hdiutil create -help` and `brew info` for limine, mtools and xorriso were refused by the permission check, so hdiutil's FAT options and Homebrew's formulae stay unread.
- 2026-12-06 done Limine 12.11.2 read for §5 (`tar -xzOf reference/files/limine.tar.gz`): `PROTOCOL.md` "General Notes", "Requests Delimiters", "Memory Layout at Entry", "Machine State at Entry" (aarch64, riscv64), "Request"; `USAGE.md` "UEFI", "BIOS/MBR", "BIOS/UEFI hybrid ISO creation"; `INSTALL.md` "Prerequisites", "Configure". reference/text checked with a whitespace-collapsing `python3 -I` script: x86-64-psabi 1.0 §3.5.1, riscv-psabi 1.0 §5.1 and §5.2, arm-arm DDI 0487 M.d §D24.2.35 (CPACR_EL1.FPEN), riscv-isa-manual 20261127 Vol. II §3.1.6.7, uefi 2.11 §3.5.1.1 and Table 3.4.
- 2026-12-06 done unstable features in spikes: `grep -rn 'feature(' spikes/*/src` prints nothing (exit 1): no spike uses a `#![feature]`. Runner allowlist read: `QEMU_FLAGS` in xtask/src/spike/metadata.rs is `-M`, `-machine`, `-cpu`, `-accel`, `-smp`, `-m`, `-bios`; `MACHINE_KEYS` virtualization, secure, gic-version, aia; no `-drive` or pflash.
- 2026-12-06 decision the psABI kernel-model range is paraphrased with its first sentence quoted, since the extracted text lost the superscripts ("264 − 231").
- 2026-12-06 surprise custom target JSON files no longer load on stable (measured on 1.100.0; destabilised by PRs with milestones 1.94.0 and 1.95.0, the first refusing release not checked), so a riscv64 UEFI build (no built-in target) needs nightly for two features at once (custom target and `build-std`); known from the measured stable error and the PR's milestone.
- 2026-12-06 done step 6 (researcher): appended §4 (4.1 to 4.4) and §5 (5.1 to 5.5) to boot-path.md; §1 to §3 unchanged. `typos docs` clean; `cargo xtask check-docs` reports only docs/research/README.md not listing boot-path.md.

- 2026-12-06 done step 2 (builder): riscv64 spike. Test first: skeleton printed `hart id = 0x0`, `sstc in the devicetree: no` (yes under `rv64,sstc=true`) and no `CHECK`/`SPIKE DONE`; all three runs failed on the marker. Then checks 2a, 2b, 2c (feature `sstc`), 3 (feature `smp`): `riscv64-sbi-time`, `riscv64-sstc`, `riscv64-smp` all print their checks and `SPIKE DONE` (QEMU 11.1.3, OpenSBI default); check 3's second hart is hart 1, started through HSM, took the SBI IPI. `cargo xtask spike check` passes. Nothing cut. Spike is 423 lines in `src/*` (comments included).
- 2026-12-06 done aarch64 `CurrentEL` line fixed (`EL2`, was `EL0x...2`); tcg still passes, hvf still fails 1b as before.
- 2026-12-06 surprise `-cpu rv64,sstc=false` really drops `sstc` from the dtb `riscv,isa`, and `sstc=true` adds it (read from OpenSBI's "ISA Extensions" line and the spike's own dtb scan); the scan matches `_sstc` then `_` or end of the string.
- 2026-12-06 lesson? A riscv64 trap vector that returns with `sret` must not clobber registers: swap `t0` through `sscratch`, and skip a faulting instruction, or a bad CSR write (an `stimecmp` write without `menvcfg.STCE`) loops forever.
- 2026-12-06 done step 7 (researcher) started: §6 What the spike showed, §7 Fit and open items, §8 Sources of boot-path.md.
- 2026-12-06 done spike size at HEAD 5f7d6eb (spike code unchanged since e204692): `wc -l spikes/boot-path/src/*` gives aarch64.rs 160, main.rs 54, riscv64.rs 224, total 438 (comments and blank lines included); with `build.rs` (16) and the two linker scripts (14, 18) 486. Nothing cut: checks 1a, 1b, 2a, 2b, 2c and 3 are all in the code (spike README, "Checks").
- 2026-12-06 surprise the riscv64 runs had the H extension: `qemu-system-riscv64 -M virt,dumpdtb=runN.dtb <run's -cpu/-smp/-bios options> -display none`, read with `dtc -I dtb -O dts | grep 'riscv,isa = '`, gives `riscv,isa = "rv64imafdch_..."` (with `h`) for all three runs' options (`-cpu rv64,sstc=false -bios default`; `-cpu rv64,sstc=true -bios default`, which adds `_sstc`; `-cpu rv64,sstc=false -smp 2 -bios default`, two harts, both with `h`); QEMU 11.1.3. So the core's checks 2a to 3 ran in S-mode on harts with H, which `riscv-isa-manual` 20261127 Vol. II Ch. 5 intro calls HS-mode; spec §4.3's "The H extension is off in both runs" and the spike's "the H extension is off in every run" (riscv64.rs header, README) do not match the realised machine. Known from the dtb dump (QEMU's description of the realised CPU), not from reading `misa` at run time. Not changed by me (spec, spike: out of this step's scope); boot-path §6 and §7 state the measured fact.
- 2026-12-06 decision boot-path §4.1 fixed: it said the riscv64 spike does not set `sstatus.FS`; the entry code sets it at both entries (`li t0, 0x6000; csrs sstatus, t0`, `spikes/boot-path/src/riscv64.rs` lines 33-34 and 44, the same at e204692, and its header says so). §3.5's pointer "recorded in §8" changed to §7 (the §4.4 table is in §7).
- 2026-12-06 done step 7 (researcher): appended §6 What the spike showed (6.1 runs and checks, 6.2 not set up, 6.3 size and cut state), §7 Fit and open items (7.1 options against S1 to S4, role 2, roles A to D, M2/M4 under QEMU; 7.2 recommendation, reasoning; 7.3 table of every spec §4.4 item), §8 Sources to boot-path.md. Checks: `rg -c` of each §4.4 key phrase over §7.3 (all 21 found, plus "Limine boots here" and the HVF `gic-version=3` follow-up); every new "measured here" names a run entry, the spike-size entry or the riscv64 H-extension entry, each present above; `typos docs` clean; `cargo xtask check-docs` reports only docs/research/README.md not listing boot-path.md.
- 2026-12-06 decision recommendation written as reasoning in boot-path §7.2: option C on aarch64 and riscv64 for M2's test boots (measured), option A (Limine) on x86_64 with option B on `x86_64-unknown-uefi` as fallback, one core-owned boot-information structure, core linked in the higher half with physical load addresses; Limine on aarch64 as the UEFI-machine candidate once verified.
- 2026-12-06 lesson? a spike that says a CPU feature is "off" should check it in the realised machine like any other feature (spikes-3/spikes-4): `-cpu rv64,...` keeps `h`, so "H off" in the spec and spike README described the code, not the machine.
- 2026-12-06 done RE-RUN of the riscv64 runs on HEAD 3a3691d (`.claude/settings.json` last changed in bc6b6ff), QEMU 11.1.3, `cargo xtask spike run boot-path --arch riscv64` exit 0, three ok; these replace the three riscv64 entries above, which ran with the H extension on. Test first (builder, old Cargo.toml, new check): each of the three runs printed `H extension in the devicetree: yes / CHECK 2 (the devicetree's riscv,isa has the H extension) FAIL` and the runner's `no "SPIKE DONE" within 20 s`. Now `-cpu` carries `,h=false`: `riscv64-sbi-time` (`-M virt -cpu rv64,sstc=false,h=false -bios default`): OpenSBI banner `Boot HART Base ISA: rv64imafdc`, extensions `zicntr,zihpm,zicboz,zicbom,sdtrig,svadu`, `sstc in the devicetree: no`, CHECK 2a ok, CHECK 2b ok, SPIKE DONE. `riscv64-sstc` (`rv64,sstc=true,h=false`): base ISA `rv64imafdc`, extensions gain `sstc`, `sstc in the devicetree: yes`, CHECK 2a, 2b, 2c ok, SPIKE DONE. `riscv64-smp` (`rv64,sstc=false,h=false -smp 2`): `Platform HART Count: 2`, base ISA `rv64imafdc`, CHECK 2a, 2b ok, `hart 0x1 took the IPI (scause supervisor software interrupt)`, CHECK 3 ok, SPIKE DONE. Same "does not set up" lists as the entries above. aarch64 re-run on the same HEAD: `aarch64-el2-tcg` ok, `aarch64-el2-hvf` 1b FAIL as before. The spike is 466 lines of Rust and asm (`wc -l spikes/boot-path/src/*`).
- 2026-12-06 decision spec §4.3 items 2 and 3 amended (`h=false` in the runs, the check that fails on H); the HS-mode core stays deferred (§4.4). The step 7 researcher's "answered in part" HS-mode wording is to be corrected to match the re-run.
- 2026-12-06 done boot-path update after the riscv64 re-run (researcher): §6.1 table gains `h=false`, results and §3.6, §2.3 riscv64 cite the riscv64 re-run entry (banner `Runtime SBI Version` and `hsm` lines still cite the first entries, which the re-run entry does not repeat); the H paragraph now says the first runs had H on and were replaced, and the spike fails a run whose devicetree shows H; §6.2 "H off (`h=false`)"; §6.3 size `wc -l spikes/boot-path/src/* spikes/boot-path/build.rs spikes/boot-path/link-*.ld` gives aarch64.rs 160, main.rs 54, riscv64.rs 252 (466), with build.rs 16 and linker scripts 14, 18 total 514, `git diff --quiet 3a3691d` on those files exit 0; §7.3 HS-mode row "deferred" (no longer "answered in part"). §4.1, §7.1, §7.2, §8 needed no change. `typos docs` clean; `cargo xtask check-docs` reports only docs/research/README.md not listing boot-path.md.

- 2026-12-06 decision ADR 0005 written (Accepted): the recommendation of note §7.2 as the decision (core-owned boot-information structure; C on aarch64 and riscv64, Limine on x86_64 with B as the fallback; stable, prebuilt `core`; the targets the spike ran, hardfloat with FP enabled at entry); it does not touch ADR 0002 and requires no virtualization feature (spec §4.6). The floating-point target choice, left open in the note, is decided as the spike ran it and is cheap to change.
- 2026-12-06 done step 8: indexes (adr README, research README, open-questions row 2 and the five assignment rows naming #4, toolchain-and-boot status line, spikes README earlier). `git grep` for "#4 decides/chooses" finds only ADR 0003 line 58 and dev-environment lines 125 and 167, historical statements left as they are (as chunk 009 decided). `git diff --stat main...HEAD -- xtask` prints nothing (R8). `cargo xtask check-docs`: 0 problems.

- 2026-12-06 done simplify over spikes/boot-path (builder): the duplicated devicetree-blob slice in riscv64.rs became `dtb_blob`; behaviour unchanged; `cargo xtask spike check` and the riscv64 runs pass.

- 2026-12-06 decision review fixes to the spike (builder, from review-code and review-security; maintainer chose softfloat core targets for ADR 0005, see below).
- 2026-12-06 done spike: aarch64 drives a GICv3 (`gic-version=3` pinned in both runs; GICD_PIDR2 ArchRev checked at EL2 before any ICC_* access, fails on a mismatch). Measured: `-M virt,virtualization=on` realises `arm,gic-v3` under HVF, and HVF refuses `gic-version=2`; `aarch64-el2-hvf` now passes 1a and 1b (before: 1b failed, CNTP_CTL_EL0 = 0x5). Not set up: more than one redistributor, priorities beyond PMR 0xff, EOI, GICv2, ITS. The note's "GICv2 under `virtualization=on`" was read under TCG only.
- 2026-12-06 done spike: the `hvc` asm! declares x9 and x10 clobbered (the EL2 stub overwrites them); a release build under TCG printed CHECK 1a FAIL before the fix and passes under TCG and HVF after, booted by hand (the runner builds the dev profile only). The 1b wait is a 200 ms counter wait, not an instruction count. Not set up: a release profile in the runner.
- 2026-12-06 done spike: riscv64 timer checks clear a stale deadline, fail if `sip.STIP` is set before arming and require the trap time at or after the deadline. Before: with `sstc=true` STIP was pending from reset (stimecmp = 0) and 2b passed with the arming removed. After: removing the arming fails 2b in all three runs and 2c in the sstc run.
- 2026-12-06 surprise softfloat targets cannot be run here: `Arch::triple()` in xtask/src/spike/metadata.rs hardcodes `aarch64-unknown-none` and `riscv64gc-unknown-none-elf`, the softfloat targets are not installed, and spec R8 forbids changing xtask/. The spike therefore still runs on the hardfloat targets and keeps its FP-enable code.
- 2026-12-06 done re-run at the spike fixes (uncommitted tree on b7d8ea4, then committed): `cargo xtask spike check` ok; `cargo xtask spike run boot-path --arch riscv64` sbi-time, sstc, smp ok; `--arch aarch64` aarch64-el2-tcg and aarch64-el2-hvf ok, each printing `SPIKE DONE`; spike is 543 lines (aarch64.rs 205, main.rs 54, riscv64.rs 284).

- 2026-12-06 done GIC per accelerator (QEMU 11.1.3): `qemu-system-aarch64 -M virt,virtualization=on[,gic-version=N],dumpdtb=F` read with `dtc`: HVF (`-cpu host`) default and gic-version=3 give `arm,gic-v3`, reg 0x8000000/0x10000 and 0x80a0000/0xf60000; gic-version=2 refused "HVF does not support GICv2 emulation"; TCG (`-cpu max`) default and gic-version=2 give `arm,cortex-a15-gic`, gic-version=3 gives `arm,gic-v3` at the same addresses.
- 2026-12-06 decision note §7.2 item 6 and ADR decision 6 pick the softfloat core targets (maintainer, after review-conditional); the spike's hardfloat runs are stated as an evidence limit, and the first M2 build chunk verifies the softfloat build.
- 2026-12-06 surprise the "GICv2 under virtualization=on" reading came from a TCG devicetree dump; under HVF the default is GICv3 (found by review-code).
- 2026-12-06 done review fixes to boot-path.md, ADR 0005, the spike README and the plan's Deviations (researcher); `STIP` added to `_typos.toml` as a field name, like `sie` and `TGE`.
- 2026-12-06 lesson? read the realised devicetree under each accelerator a run uses; QEMU's defaults differ by accelerator (specs spikes-3 covers one dump, not one per accelerator).
- 2026-12-06 lesson? inline asm that traps into our own stub declares every register the stub changes, and the spike is also booted once in release; an interrupt check asserts the pending bit is clear before unmasking and is mutation-tested by removing the arming step.

- 2026-12-06 done final spike runs at commit 4333b9d (tree clean; settings unchanged; `cargo xtask spike run boot-path --arch aarch64` then `--arch riscv64`, QEMU 11.1.3, OpenSBI v1.8.1, toolchain 1.100.0; both exit 0; the full OpenSBI banner is not reproduced here: it printed `OpenSBI v1.8.1`, `Runtime SBI Version : 3.0`, `Boot HART Base ISA : rv64imafdc`, HART count 2 in the smp run only, and ISA extension `sstc` in the sstc run only). The spike sources differ from 87f6319 only in comments (`git diff 87f6319 4333b9d -- spikes/` touches Cargo.toml, README.md and aarch64.rs comments), so the earlier entries of this round (GICv3, hvc clobbers, timer guards, "re-run at the spike fixes") describe the same code and this entry carries the hash. Output:
  - aarch64-el2-tcg: `CurrentEL = EL2`, `GIC = v3 (GICD_PIDR2.ArchRev = 3)`, `now at EL1`, `CHECK 1a ok: the EL2 stub took an hvc from EL1`, `CHECK 1b ok: EL1 took its physical timer interrupt`, `SPIKE DONE` (0.1 s).
  - aarch64-el2-hvf: the same lines, `SPIKE DONE` (0.0 s).
  - riscv64-sbi-time: `sstc in the devicetree: no`, `CHECK 2a ok`, `CHECK 2b ok: SBI TIME set_timer, supervisor timer interrupt`, `SPIKE DONE` (0.1 s).
  - riscv64-sstc: `sstc in the devicetree: yes`, `CHECK 2a ok`, `CHECK 2b ok`, `CHECK 2c ok: stimecmp written directly, supervisor timer interrupt`, `SPIKE DONE` (0.1 s).
  - riscv64-smp: `sstc in the devicetree: no`, `CHECK 2a ok`, `CHECK 2b ok`, `hart 0x0000000000000001 took the IPI (scause supervisor software interrupt)`, `CHECK 3 ok: HSM started hart 0x0000000000000001, it took an SBI IPI`, `SPIKE DONE` (0.1 s).
  - `wc -l spikes/boot-path/src/*`: aarch64.rs 208, main.rs 54, riscv64.rs 284, total 546 (the spike fixes' 543 plus three comment lines).
- 2026-12-06 done round-2 reviews (code, security, docs, spec, sources, conditional, all fresh, at a6a8435): no blocker; the spike comment nits fixed in 4333b9d (the `el2` feature comment, the late `CPTR_EL2` write); docs, sources, conditional and spec findings go to a researcher and to this log (spec §4.3 item 1 amended for `gic-version=3`, specs-6/7).

- 2026-12-06 done checks cited by the note, run at 5908335 (sources round 2): `grep -rn '#!\[feature' spikes/*/src` prints nothing, exit 1 (no unstable feature in any spike); `rustup component list --toolchain 1.100.0 | grep riscv64` lists no `rust-std` for `riscv64im-unknown-none-elf` (so `riscv64im` would need `build-std`).
- 2026-12-06 lesson? a log entry that omits its output ("banner omitted") cannot later be cited for that output; and when a target is chosen, check its assumed extensions against ADR 0003's minimum-CPU table (riscv64imac assumes M, A, C; ADR 0005 now records the deviation for the maintainer).

- 2026-12-06 done disassembly check at 27c6696 (researcher): `cd spikes/boot-path && CARGO_TARGET_DIR=$TMPDIR/disasm-check/target cargo build --locked --target aarch64-unknown-none --features el2` (dev, then with `--release`), then `$(rustc --print sysroot)/lib/rustlib/aarch64-apple-darwin/bin/llvm-objdump -d --no-show-raw-insn <elf>` and a regex for v/q/d/s/b/h register operands and FP mnemonics (checked first to match `stp q0,q1`, `fmov d0`, `ldr s3`, `mov v0.16b`). Debug: 1188 instructions, `.text` 0x1bbc, 0 FP/SIMD, `CPTR_EL2` write at 0x40201700. Release: 1152 instructions, `.text` 0x2064, 0 FP/SIMD, write at 0x40201c54. No FP/SIMD instruction anywhere in `.text`, so none runs before the write.
- 2026-12-06 done round-3 reviews (docs, sources, conditional, fresh, at 27c6696): no blocker. Fixed in the next commits: the log citations and hashes in the note, the disassembly claim (above), stale `privilege-model.md` rows, `VPIDR_EL2`/`VMPIDR_EL2`/`SCTLR_EL1` in the EL2 list, the explicit-ABI handover clause, the HHDM pointer-fields-only rule, ADR decision 6 cut to its reasons, rustc source citations for `-neon`, the GIC §12.2.24 citation. Not run again: a further round, since the third-round findings were citation and wording fixes the author checked against the logged commands (no disagreement outstanding).
- 2026-12-06 lesson? a code comment or note that says a check was done needs a log entry with the command and hash (docs-3 pattern); cite log entries by their real title and hash, grep the log before committing (sources r3); a list of EL2 registers to set before the drop covers every EL2 register that changes what EL1 sees (`VPIDR_EL2`, `VMPIDR_EL2`, `CNTVOFF_EL2`, `SCTLR_EL1`); a handover between binaries built for different targets names its ABI explicitly.

- 2026-12-06 decision stage 6: recurred: docs-3 (log entries cited by ordinal or by a hash the log did not hold; a claimed check with no entry), comment posted on follow-up #56; recurred: specs-4 (spike runs logged without a commit hash; a grep's hash differing from the cited one), comment posted on #53; recurred: spikes-2 (copyable EL2 entry code did not say what it leaves unset, `VPIDR_EL2`/`VMPIDR_EL2`/`SCTLR_EL1`, and set `CPTR_EL2` late), wording sharpened, no enforcement field needed at one entry. Dropped `lesson?` lines: explicit ABI for a loader/core handover and the riscv64imac-versus-ADR 0003 check (both now recorded in ADR 0005 and the note, so the repository already holds them; one-off); "a note cites a log entry by its real title and hash" is docs-3. No AGENTS.md, `.claude/`, `.github/` or `xtask/` file touched.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 2
docs = 3
spec = 2
conditional = 3
sources = 3
trial_replay = 0

[simplify]
files = 1
lines = 21

[tokens."builder"."claude-sonnet-5-5"]
input = 160
output = 65832
cache_read = 4180123
cache_create = 358238

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 12
output = 4068
cache_read = 62498
cache_create = 25041

[tokens."main"."claude-sonnet-5-5"]
input = 394
output = 107201
cache_read = 16726490
cache_create = 685677

[tokens."researcher"."claude-opus-5-5"]
input = 864
output = 281182
cache_read = 38506635
cache_create = 1219972

[tokens."review-code"."claude-opus-5-5"]
input = 104
output = 55129
cache_read = 2778160
cache_create = 160415

[tokens."review-conditional"."claude-opus-5-5"]
input = 118
output = 35122
cache_read = 2607793
cache_create = 230957

[tokens."review-docs"."claude-sonnet-5-5"]
input = 108
output = 30703
cache_read = 2785882
cache_create = 269175

[tokens."review-security"."claude-opus-5-5"]
input = 30
output = 10410
cache_read = 430221
cache_create = 94908

[tokens."review-sources"."claude-opus-5-5"]
input = 332
output = 80490
cache_read = 16734249
cache_create = 399131

[tokens."review-spec"."claude-sonnet-5-5"]
input = 46
output = 12309
cache_read = 778949
cache_create = 132284

[tokens."spec-reader"."claude-opus-5-5"]
input = 10
output = 4259
cache_read = 95162
cache_create = 38358
```
