# Goals and hardware baseline: 3.3 aarch64

Status: Draft (2026-11-29). Reference: not a decision. A part of [the goals and hardware baseline note](README.md).

### 3.3 aarch64

**Setup.** On the M4 Pro, QEMU 11.1.3 runs aarch64 under both HVF and TCG (`-accel help` lists both; measured here, log "step 4 (aarch64 hardware) started"). They differ, so both were checked:

- *TCG* emulates many CPU models; `-cpu max` "enables all features" TCG implements, and a named CPU emulates only the features its hardware has (QEMU v11.1.3 `docs/system/arm/emulation.rst`). TCG's `virt` machine defaults to GICv2 and no IOMMU (measured here, log "aarch64 TCG devicetrees" and "aarch64 TCG CPU").
- *HVF* runs `-cpu host`, the M4 Pro's own core (MIDR implementer 0x61, Apple; measured here, log "aarch64 HVF"), and accepts only `cortex-a53`, `cortex-a57`, `host` and `max` (log "aarch64 HVF refusals"). Its `virt` machine realises a GICv3 model named `hvf-arm-gicv3`, and it refuses GICv2, GICv4, the ITS, MTE and TrustZone (`secure=on`) (measured, same entries). What interrupt hardware lies under that model was not checked. These refusals limit what can be tested quickly on the M4 Pro. They do not fail condition (a), which TCG on the same machine meets.

QMP shows a few named CPU properties (`pauth`, `has_el2`, `has_el3`, `x-rme`, `lpa2`, the Scalable Matrix Extension, `cntfrq`, `midr`) but no ID register (measured here, log "aarch64 TCG CPU"). Every other CPU feature below is therefore checked through QEMU's documentation only. The Arm Architecture Reference Manual (`arm-arm`), the GIC (`arm-gic`) and PSCI (`arm-psci`) specifications are in `reference/files/` as PDFs, with no text extract in `reference/text/`, and `reference/manifest.toml` does not yet record their versions. The versions cited here are read from the PDFs themselves (`arm-arm` DDI 0487 M.d; `arm-gic` IHI 0069H.b), through `pdftotext` (log "Arm ARM read", "GIC spec read"). Most rows below were written before those PDFs were read and cite QEMU's documentation, Linux's devicetree bindings or LLVM; the execute-never and address-width rows cite the Arm ARM.

**Products used for the two-vendor test.** Arm licenses its cores to many SoC vendors. Here "independent" means different SoC vendors, even when they use the same Arm core design; Rockchip and Broadcom below both use Cortex-A76. No source here is a vendor's feature listing for a CPU feature, so three other kinds of source are used, from most to least trusted:

1. *Mainline Linux devicetrees* at commit fe6ff8d5d675 ([`arch/arm64/boot/dts/`](https://github.com/torvalds/linux/tree/fe6ff8d5d675c01793b9f051d16055dd4aa75244/arch/arm64/boot/dts), fetched 2026-11-29). They name the interrupt controller, IOMMUs and timer, but only what Linux drives, not every silicon feature (log "Linux devicetrees"). The SoCs used:
   - Rockchip RK3588: `rockchip/rk3588-base.dtsi`, 4 Cortex-A76 and 4 Cortex-A55;
   - Qualcomm X1E80100 (Snapdragon X Elite): `qcom/hamoa.dtsi`, 12 Oryon cores;
   - NXP i.MX 95: `freescale/imx95.dtsi`, 6 Cortex-A55; NXP's [product page](https://www.nxp.com/products/i.MX95) says "6x Arm Cortex-A55";
   - MediaTek MT8195: `mediatek/mt8195.dtsi`;
   - Nvidia Tegra234: `nvidia/tegra234.dtsi`;
   - Broadcom BCM2712 (Raspberry Pi 5): `broadcom/bcm2712.dtsi`;
   - Apple M1 and M2: `apple/t8103.dtsi`, `apple/t8112.dtsi`.
2. *Third-party Linux boot logs* of named boards (the kernel's "CPU features: detected" lines). Each is one machine and one kernel version, and the logs are not reproducible here (log "boot logs"):
   - Radxa ROCK 5B and Edgeble NCM6A, both RK3588 ([gist](https://gist.github.com/jrstarke/c77899f53418075121733ae385f1c7f9), [gist](https://gist.github.com/openedev/39be4351dd736994a2929faa626df568));
   - Radxa ROCK 3A, RK3568 ([gist](https://gist.github.com/moonlinux/bb56c787031226fbb9f69121564e76a2));
   - Raspberry Pi 5, BCM2712 ([Arch Linux ARM forum](https://archlinuxarm.org/forum/viewtopic.php?p=72220)).
3. *LLVM's processor models* (llvmorg-23.1.6, `llvm/lib/Target/AArch64/AArch64Processors.td`). This is the compiler's view of a core, not hardware evidence, and is used only where nothing better was found (log "LLVM").

Vendor pages were used where they name a feature: Google's [MTE guide](https://developer.android.com/ndk/guides/arm-mte), Apple's [pointer authentication guide](https://developer.apple.com/documentation/security/preparing-your-app-to-work-with-pointer-authentication) and Apple's [Memory Integrity Enforcement](https://security.apple.com/blog/memory-integrity-enforcement/) post (September 2025) (log "vendor pages"). No feature list could be read for the M4 Pro host: `sysctl hw.optional.arm` is blocked in the sandbox (log "sysctl").

**Features.** "dts" means the devicetree files above and "boot log" the logs above.

The QEMU columns' "measured" and "refused" entries come from the log entries "aarch64 lists", "aarch64 TCG devicetrees", "aarch64 TCG CPU", "aarch64 TCG named CPUs", "aarch64 HVF" and "aarch64 HVF refusals"; "documentation only" entries come from "QEMU documentation at tag v11.1.3" and "QEMU docs". "Covered by the AArch64 measurement" marks a property the manual makes part of the measured AArch64 mode, which §3.1 counts as measured.

| Feature | Label | Products (two vendors) | QEMU (TCG) | QEMU (HVF) | For the design | Requiring it excludes |
|---|---|---|---|---|---|---|
| AArch64 at EL1 and EL0 | available | every SoC listed (dts) | measured: `aarch64` true | measured: runs `host` | the target itself | nothing beyond the choice of aarch64 |
| Execute-never (XN, UXN) | available, by architectural argument | no product source was sought. *Argument from the manual:* in the VMSAv8-64 stage 1 Block and Page descriptors, bit [54] is XN in a regime with one privilege level and UXN in one with two (`arm-arm` DDI 0487 M.d, §D8.3.1.2), defined in §D8.4.1.2.3 with no FEAT_ condition, unlike PAN (FEAT_PAN) or stage 2's FEAT_XNX (§A2.2). So every AArch64 part with stage 1 translation has it, which covers every SoC listed | covered by the AArch64 measurement (§3.1); QEMU's feature list names FEAT_XNX but no entry for the base fields, and QMP has no property for them (QEMU v11.1.3 `docs/system/arm/emulation.rst`) | covered by the AArch64 measurement (§3.1) | W^X for every domain's mappings | nothing, if the argument holds |
| Privileged execute-never (PXN) on user pages | available, by architectural argument | as above: bit [53] is PXN (§D8.3.1.2), and "if UnprivWrite is present, then PrivExecute is removed" for two-level stage 1 regimes (§D8.4.1.2.3), with no FEAT_ condition. *Reasoning:* the core must set PXN on its EL0 mappings itself, since the rule removes privileged execution only from EL0-writable pages | covered by the AArch64 measurement, as above | covered by the AArch64 measurement, as above | the core cannot run EL0 pages, like SMEP on x86_64 | nothing, if the argument holds |
| Virtual address width | available, by architectural argument | *argument from the manual:* the VMSAv8-64 maximum VA is 48 bits, or 52 with TCR_ELx.DS = 1 (4 KB and 16 KB granules) or FEAT_LVA (64 KB) (§D8.1.8, rule RHYPNC); FEAT_LVA is "OPTIONAL from Armv8.1" and FEAT_LVA3 (56 bits) "OPTIONAL from Armv9.3" (§A2.2); ID_AA64MMFR2_EL1.VARange 0b0000 means "supports 48-bit VAs" (§D24.2). The products' own VA sizes were not sourced. Which granules exist is "IMPLEMENTATION DEFINED" (§D8.1.1, rule RJZCBC; ID_AA64MMFR0_EL1.TGran4 can read "4KB granule not supported", §D24.2.87), and no product's granules were checked | measured: `lpa2` true on `max` (52 bits possible); 48 bits covered by the AArch64 measurement (§3.1); FEAT_LVA documented | 48 bits covered by the AArch64 measurement (§3.1); VARange not read | a 48-bit VA on every part the argument covers; more only where DS or FEAT_LVA is available | requiring more than 48 bits excludes parts without LPA2 or LVA, which were not checked |
| GICv3 (system-register CPU interface) | available | RK3588, X1E80100, i.MX 95, MT8195, Tegra234: `arm,gic-v3` (dts); RK3588 boot log "GICv3: 480 SPIs implemented" and "GIC system register CPU interface" | measured: `arm-gicv3` realised with `gic-version=3`; the default is GICv2 (`arm_gic`) | measured: `hvf-arm-gicv3`; GICv2 and GICv4 refused | per-core interrupts, inter-processor interrupts and the timer's PPIs, which M4's scheduling needs; *multicore*, *calls and events* | Raspberry Pi 5 (`arm,gic-400`, which Linux's binding lists under "GIC v1 and v2"), and Apple silicon, which uses its own AIC (`apple,t8103-aic`, `apple,aic2`) |
| GICv3 ITS (MSI translation) | available | RK3588, X1E80100, i.MX 95 (dts) | measured: `arm-gicv3-its` | refused: "ITS not supported on HVF when using the hardware vGIC" (measured) | message-signalled interrupts routed per device: *device sharing* | not checked for MT8195 and Tegra234; on Snapdragon X, Linux's EL2 overlay says Gunyah's ITS emulation "is broken" for some PCIe controllers (`qcom/x1-el2.dtso`) |
| GICv4 (direct virtual interrupt injection) | specified | not checked on any product | measured: accepted only with `virtualization=on`; without it, "tcg does not support GICv4 emulation" | refused (measured) | fewer exits for a core at EL2 that delivers guest interrupts | no product source was found for it, so (b) is unmet on the evidence here; (a) is met under TCG |
| Arm generic timer | available | every dts listed has `arm,armv8-timer`, Apple's included; boot logs: RK3588 and RK3568 at 24.00 MHz, Raspberry Pi 5 at 54.00 MHz | measured: timer node in the dtb, `cntfrq` 1000000000 | measured: `cntfrq` 24000000 | a per-core counter and comparator with its rate in CNTFRQ: the tick for M4, and *accounting* | nothing found. On Apple silicon its interrupts reach the CPU through the AIC as FIQs (`t8103.dtsi`), not as GIC PPIs |
| SMMUv3 | available, partly | RK3588: `arm,smmu-v3` for PCIe only (`mmu600_pcie`; `mmu600_php` disabled); i.MX 95: `arm,smmu-v3`, status "disabled" in the SoC file, not enabled by the EVK board file; X1E80100: PCIe SMMUv3 `status = "reserved"`, "Controlled by Gunyah" (dts) | measured: `arm-smmuv3` with `iommu=smmuv3`; stage 1 unless `stage=2` or `nested` (QEMU v11.1.3 `hw/arm/smmuv3.c`, documentation only); translation not exercised | measured: `arm-smmuv3` realised | DMA confined to a domain's frames: *DMA and IOMMU*, *device sharing*, *revocation* | most DMA-capable devices on the parts examined, whose IOMMUs are other designs: Apple DART, Broadcom's own, Rockchip's own (log "boot logs"), and Qualcomm's and Nvidia's MMU-500-compatible SMMUs (`arm,mmu-500`, `nvidia,smmu-500`); MT8195 has no Arm SMMU node. QEMU emulates none of these |
| PAN (privileged access never) | available (boot log) | RK3588 and RK3568 (Rockchip), Raspberry Pi 5 (Broadcom): "Privileged Access Never" (boot log) | documentation only: FEAT_PAN, PAN2, PAN3 | not checked | the core cannot read EL0 pages by accident, like SMAP on x86_64; hardens *revocation* and *calls and events* | Armv8.0 cores such as Cortex-A53 (LLVM lists it at v8.0, while PAN is added at v8.1; Cortex-A72's level was not checked). Which boards that rules out was not checked |
| VHE | available (boot log) | RK3588, RK3568, Raspberry Pi 5 (boot log) | documentation only: FEAT_VHE | not checked | lets a kernel run at EL2 without changing its page tables; matters only for a core at EL2 | not required |
| LSE atomics | available (boot log) | RK3568, Raspberry Pi 5 (boot log); not in the RK3588 logs, although LLVM lists LSE for Cortex-A76 and A55 | documentation only: FEAT_LSE | not checked | single-instruction atomics for *multicore* locks and counters | v8.0 cores; atomics then use exclusive load and store |
| PAuth | available (Apple); second vendor LLVM only | Apple: arm64e on "Mac and iPads with Apple silicon" (Apple guide); Qualcomm Oryon: LLVM model only | measured: `pauth` true on `max`, cortex-a710 and neoverse-n2; no `pauth` property on cortex-a76 or a53 | measured: `pauth` true | signed return addresses and pointers in the core and guests | Cortex-A76 and A55 parts (RK3588, Raspberry Pi 5, i.MX 95): no `pauth` property on QEMU's cortex-a76 model, and LLVM places A76 and A55 at v8.2, below PAuth's v8.3 |
| BTI | specified (no product source) | LLVM only: Apple M1 excludes BTI; Apple M4 and Cortex-A710 include it by architecture level | documentation only: FEAT_BTI | not checked | indirect-branch targets checked, like CET IBT | every part, as far as sources here show: no product source was found |
| MTE | available (phones) | Google: Pixel 8, 8 Pro, 8a, 9 and 10 series are "known to support MTE" (Google's guide, which names the phones, not their processor); Apple: "A19 and A19 Pro" in iPhone 17 and iPhone Air have EMTE, which Apple calls an enhanced MTE specification made with Arm (Apple's post, which names no Mac chip). Whether EMTE includes every part of FEAT_MTE2 was not checked | measured: `mte=on` realised on `virt`; FEAT_MTE, MTE2, MTE3 documented | refused: "HVF does not support providing MTE" (measured) | memory tags to catch use-after-free in domains | the boards and laptop parts above: no product source was found for MTE on any of them |
| LPA2 (52-bit addresses, 4 KB pages) | specified | not checked | measured: `lpa2` true | not checked | larger physical address space | not checked |
| RME (Realm Management) | specified | none found; not searched further | measured: `x-rme` property, off by default; "experimental" (documentation) | not available: HVF refuses EL3 (`secure=on`) | Arm CCA realms for S4 | everything: no product source was found for RME |
| GCS (guarded control stack) | specified | not checked | documentation only: FEAT_GCS | not checked | shadow stack | not checked |

**Timers and calibration.** The generic timer does not need a second clock to calibrate it: its counter rate is in CNTFRQ, which firmware sets. Linux's timer binding says the devicetree `clock-frequency` should be present "only where necessary to work around broken firmware which does not configure CNTFRQ" (`timer/arm,arch_timer.yaml`, log "Linux devicetrees"). Of the SoC files examined, only i.MX 95 sets it (24 MHz). The rate differs between platforms (24 MHz on Rockchip boards and under HVF, 54 MHz on Raspberry Pi 5, 1 GHz under TCG; logs "boot logs", "aarch64 HVF", "aarch64 TCG CPU"), so the core must read it rather than assume it. The binding lists up to five timer interrupts: secure and non-secure EL1 physical, EL1 virtual, EL2 physical and EL2 virtual. QEMU's dtb lists four by default and a fifth with GICv4 and EL2 (measured, log "aarch64 TCG devicetrees"). Drift and accuracy against real time are not shown by any source here. How the platform describes the timer (devicetree or ACPI GTDT) is #4's question.

**Cores that are not alike.** Several of the client SoCs mix core types:

- RK3588: Cortex-A76 and A55 (dts);
- MT8195: Cortex-A78 and A55 (dts);
- Apple M1: Firestorm and Icestorm (`t8103.dtsi`).

X1E80100 has 12 cores of one type, Oryon (dts). LLVM places Cortex-A76 and A55 at the same architecture level (v8.2). Whether their ID registers report the same optional features was not checked: unverified. *Reasoning:* as on x86_64, the *alike cores and features* entry should assume one common feature set. TCG gives every core the same model unless told otherwise; whether it can mix models in one `virt` machine was not checked.

**Virtualization, for each option of #3.**

- *Core at EL1, library OSes at EL0:* requires none of the features below. Firmware or a hypervisor may still run at EL2:
  - On the Rockchip and Raspberry Pi 5 boards, Linux reports "All CPU(s) started at EL2" (boot log).
  - On Snapdragon X, Qualcomm's Gunyah hypervisor holds EL2. Linux needs an overlay "to boot in EL2", and the PCIe SMMUv3 is "Controlled by Gunyah" otherwise (`qcom/x1-el2.dtso`, `qcom/hamoa.dtsi`).
  - What runs at EL2 on Apple silicon was not checked.
  - QEMU's `virt` advertises PSCI through `hvc` by default and through `smc` with `virtualization=on` (measured here, log "aarch64 TCG devicetrees").
- *Core at EL2, microkernels at EL1:* needs EL2 at boot and stage-2 translation:
  - EL2 at boot: the Rockchip and Raspberry Pi 5 boot logs above. On Snapdragon X only through the EL2 overlay, which also notes ITS problems.
  - QEMU: the realised CPU reports `has_el2` true under TCG with `virtualization=on` (measured, log "aarch64 TCG CPU") and under HVF with `virtualization=on` on the M4 Pro (measured, log "aarch64 HVF"), each read with `qom-get` on a machine stopped with `-S`. M0.1 measured only that QEMU starts with `-M virt,virtualization=on -accel hvf -cpu host` ([dev-environment](../dev-environment.md#hvf-nested-virtualisation-el2)). No code of ours has run at EL2 under either accelerator, and whether EDK2 ran at EL2 in M0.1's boots was not checked (same section). Under HVF, the Scalable Matrix Extension property turns false with `virtualization=on` (measured, log "aarch64 HVF").
  - Stage-2 translation was not queried: it is unverified here, beyond EL2 being present. VHE (available, above) matters only if the EL2 core runs a host OS. GICv4 works only under TCG.
- *Confidential computing* for S4: Arm CCA needs RME. RME is specified, and its QEMU support (`x-rme`, TCG only) is "experimental" per QEMU's documentation and was not exercised, so (a) is met at most experimentally. No product with it was found, so it fails (b) on the evidence here. HVF refuses EL3, which only limits testing on the M4 Pro.

**Newer protection features**, in summary:

- MTE: meets both conditions. Two vendors' phones (Google Pixel 8 onwards, Apple A19) are sources for (b), and TCG realises `mte=on` for (a). HVF refuses it, so MTE can be tested on the M4 Pro only under TCG.
- PAuth: meets (a), measured on TCG and HVF (logs "aarch64 TCG CPU", "aarch64 TCG named CPUs" and "aarch64 HVF"). For (b), Apple's half is sourced, but Qualcomm's rests on a compiler model, so (b) is half unverified.
- BTI and GCS: (a) is documentation only, and no product source was found, so (b) is unmet.
- RME: (a) experimental, (b) unmet (above).

**What QEMU does not show for aarch64.**

- CPU ID registers: QMP exposes none, so PAN, VHE, LSE, BTI and GCS under QEMU rest on its documentation. A guest reading ID_AA64MMFR1_EL1 and ID_AA64ISAR registers would settle them.
- Execute-never and privileged execute-never: no ID field reports them, so only a guest that maps a page XN or PXN and takes the expected fault shows QEMU enforces them; they count as measured under §3.1, but enforcement by QEMU is unverified. The VA width of HVF's host CPU (ID_AA64MMFR2_EL1.VARange) was not read either.
- Apple's AIC and DART, and Arm MMU-500-style SMMUs: `-device help` lists `arm-smmuv3`, `virtio-iommu-pci`, `virtio-iommu-device` and `iommu-testdev`, and no AIC, DART or MMU-500 device (measured, log "aarch64 lists"). `virt`'s `gic-version` accepts 2, 3, 4, x-5, host and max (measured, same entry). Whether QEMU can stand in for Gunyah was not checked. Apple silicon itself is used only as HVF's host.
- Under HVF: GICv2, the ITS, GICv4, MTE and EL3 (all refused, measured, log "aarch64 HVF refusals"), so these are tested on the M4 Pro under TCG only. The CPU is the host's, so features cannot be removed to imitate a smaller part.
- Whether the GIC, the timer, SMMUv3 translation or EL2 guests behave as specified: devices and properties were present, but no code of ours ran.
- Real firmware (TF-A, PSCI implementations), what firmware leaves at EL2, timing, caches, contention and memory ordering of real parts.

**Proposed lists.**

- **Required:**
  - AArch64 at EL1 and EL0 (every product; measured on both accelerators).
  - A 48-bit virtual address space: the architectural maximum without DS or FEAT_LVA (`arm-arm` M.d §D8.1.8), so every part has it by the manual, not by product sources. Under TCG, the realised `max` CPU reports `lpa2` true (measured, log "aarch64 TCG CPU"), which by the same rule allows 52 bits with DS = 1. The 48-bit width follows from the manual for any AArch64 CPU QEMU reports, so it counts as measured (§3.1); HVF's host CPU VARange was not read. The first chunk that enables the MMU sets TCR_EL1 for 48 bits.
  - Execute-never (XN, UXN) and privileged execute-never (PXN). Every AArch64 part by architectural argument (no FEAT_ gate in `arm-arm` M.d §D8.3.1.2, §D8.4.1.2.3), not by product sources; they are part of the AArch64 mode QEMU reports, so they count as measured (§3.1). The first chunk that runs EL0 code (M4 at the latest) should map a page XN and one PXN and take the faults under TCG and HVF.
- **Required, provisional:**
  - GICv3 with its system-register CPU interface. Five SoC vendors' devicetrees, and measured on TCG (`gic-version=3`) and HVF (logs "aarch64 TCG CPU" and "aarch64 HVF"), but no code of ours has taken an interrupt through it. M4, which needs a timer interrupt for scheduling between domains, should be the first chunk to do so. This excludes Raspberry Pi 5 (GICv2) and Apple M1 and M2 running bare-metal (AIC; later Apple chips were not checked); supporting either would need a second interrupt-controller driver.
  - The Arm generic timer. Every product examined; measured as a dtb node and as `cntfrq` on both accelerators (logs "aarch64 TCG devicetrees", "aarch64 TCG CPU" and "aarch64 HVF"), but not programmed. M4 should be the first to program it. Its rate comes from CNTFRQ.
  - PAN. Rockchip and Broadcom boot logs. The QEMU check is documentation only, so the first chunk that runs EL0 code (M4 at the latest) should read ID_AA64MMFR1_EL1 under TCG and HVF. It excludes v8.0 cores.
- **Optional, meet both conditions but not needed by the core:**
  - VHE and LSE: Rockchip and Broadcom; QEMU documentation only.
  - The ITS: Rockchip, Qualcomm and NXP devicetrees; measured under TCG (logs "aarch64 TCG devicetrees", "aarch64 TCG CPU"), refused under HVF (log "aarch64 HVF refusals").
  - MTE: Google and Apple phones; measured under TCG (log "aarch64 TCG CPU"), refused under HVF (log "aarch64 HVF refusals").
- **Optional, other:**
  - SMMUv3: two vendors, but covering few devices; on Snapdragon X it is held by Gunyah. *Reasoning:* on aarch64 the design cannot assume every DMA-capable device sits behind one IOMMU model, which bears on *DMA and IOMMU*.
  - PAuth: second vendor from LLVM only.
  - BTI, LPA2, GCS: no product source, so (b) is unmet or unchecked.
- **Assessed, not required:**
  - EL2 with stage-2 translation and VHE, for the EL2 option;
  - GICv4: (a) under TCG with `virtualization=on`, no product source;
  - RME and Arm CCA: no product found.
