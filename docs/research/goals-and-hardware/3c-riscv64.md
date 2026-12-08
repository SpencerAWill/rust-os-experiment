# Goals and hardware baseline: 3.4 riscv64

Status: Draft (2026-11-29). Reference: not a decision. A part of [the goals and hardware baseline note](README.md).

### 3.4 riscv64

**Setup.** On the M4 Pro, QEMU 11.1.3 runs riscv64 under TCG only (`-accel help` lists only `tcg`; measured here, log "step 5 (riscv64 hardware) resumed"). The `virt` machine is the reference below. Its default CPU has the hypervisor extension on (QEMU v11.1.3 `docs/system/riscv/virt.rst`; `h` true, measured, log "riscv64 TCG hart properties"). Two kinds of CPU were checked (log "riscv64 TCG hart properties"):

- `max`, which turns on most extensions TCG implements;
- the profile CPUs `rva22s64` and `rva23s64`.

The checks themselves are of three kinds:

- *Hart properties.* Unlike on aarch64, QMP exposes one property per extension on the hart object `/machine/soc0/harts[0]` (331 properties, read with `qom-get`).
- *Devicetree.* The devicetree QEMU generates lists the realised extensions in `riscv,isa-extensions` and the paging mode in `mmu-type` (log "riscv64 TCG devicetrees").
- *What TCG accepts.* Under TCG, QEMU rejects an extension property it does not know, and one whose dependency is missing (`zicfiss` without `zimop`). It accepts a profile CPU with a mandatory extension turned off, though. With `-cpu rva23s64,h=off`, the `rva23s64` property still reads true, although RVA23S64 requires H (`riscv-isa-manual` 20261127, Vol. III §5.2, Vol. II §9.7). The sv39, sv48 and sv57 properties show only what was set on the command line; the devicetree's `mmu-type` shows the mode realised. So the extensions are checked one by one, not through the profile property, and paging through `mmu-type` (measured here, log "riscv64 TCG checks of flags" and the two "surprise" entries).

`riscv-isa-manual`, `riscv-aia` and `riscv-sbi` are in `reference/text/`. The RISC-V IOMMU specification is cited from its publisher's release, v1.0.1, "2024-09-11: Ratified" ([riscv-non-isa/riscv-iommu](https://github.com/riscv-non-isa/riscv-iommu/releases/tag/v1.0.1)). No PLIC specification was read; the PLIC is described through devicetrees and QEMU.

**Products used for the two-vendor test.** Here "independent" means different SoC vendors, as on aarch64. Core designs are shared across them:

- SiFive cores are in StarFive's JH7110 (U74), ESWIN's EIC7700 (P550), Microchip's PolarFire SoC (U54) and Tenstorrent's Blackhole (X280).
- T-Head cores are in Sophgo's SG2042 and SG2044 (C920), T-Head's TH1520 (C910), Canaan's K230 (C908) and Allwinner's D1s (C906).

Sources, from most to least trusted:

1. *Vendor and board-maker pages* (log "vendor and board pages", "SBI firmware on products"). They name few ISA extensions:
   - Milk-V Jupiter 2, SpacemiT K3: "The First RVA23-Compliant RISC-V SBC"; "Supports RV Hypervisor 1.0, AIA, and RV IOMMU extensions" ([milkv.io/jupiter2](https://milkv.io/jupiter2)). The page lists an "8-Core X100™ CPU" and an "8-Core A100™ AI CPU"; the A100 cores were not assessed (see "Cores that are not alike" below).
   - Milk-V Titan, UltraRISC UR-DP1000, a Mini-ITX board: "Fully Compliant with RVA22" and "Supports Hardware Virtualization, RISC-V RV64 ISA H(v1.0) Extension" ([milkv.io/titan](https://milkv.io/titan)).
   - StarFive's JH-7110 Boot User Guide for the VisionFive 2 (Version 1.4, 2024/12/11, [PDF](https://doc-en.rvspace.org/VisionFive2/PDF/JH7110_Boot_UG.pdf)), §1.6: OpenSBI is there to "Provide basic system calls for Linux" and "Switch the mode from M mode to S mode".
   - Milk-V Jupiter (SpacemiT K1): its flashing steps write `fw_dynamic.itb` to an `opensbi` partition ([milkv.io](https://milkv.io/docs/jupiter/getting-started/boot)).

   Both Milk-V boards are sold through ARACE and JD, per their pages.
2. *Mainline Linux devicetrees* at commit fe6ff8d5d675 ([`arch/riscv/boot/dts/`](https://github.com/torvalds/linux/tree/fe6ff8d5d675c01793b9f051d16055dd4aa75244/arch/riscv/boot/dts), fetched 2026-11-29 and 2026-12-04). They list each hart's `riscv,isa-extensions`, `mmu-type`, interrupt controllers and `timebase-frequency`, but only what Linux uses (log "Linux devicetrees at torvalds/linux" and "riscv devicetree recheck"). The SoC files used, with board files that name them:
   - `spacemit/k3.dtsi` (SpacemiT K3, 8 X100): boards "SpacemiT K3 Pico-ITX" and "DeepComputing FML13V05";
   - `spacemit/k1.dtsi` (SpacemiT K1, 8 X60): boards "Banana Pi BPI-F3" and "Milk-V Jupiter (K1)";
   - `eswin/eic7700.dtsi` (ESWIN EIC7700, 4 P550): board "SiFive HiFive Premier P550";
   - `starfive/jh7110.dtsi` (StarFive JH7110, U74): board files for the VisionFive 2;
   - `canaan/k230.dtsi` (Canaan K230, C908): board "Canaan CanMV-K230";
   - `sophgo/sg2044-cpus.dtsi` (Sophgo SG2044, 64 C920): board "Sophgo SG2044 SRD3-10". No source found here says whether that board is a server, so SG2044 is not counted as a second vendor below.

   The board files show that boards exist. That each is buyable is sourced only for the Milk-V boards.
3. *A devicetree patch not yet merged*, for the UltraRISC DP1000: posted to the linux-riscv list on 2026-05-14 ([PATCH 5/9](https://lists.infradead.org/pipermail/linux-riscv/2026-May/091403.html); log "UltraRISC DP1000 devicetree patch"). It is marked "(patch)" where used.

No third-party boot logs or compiler models were needed.

**Features.** "dts" means the mainline devicetrees above.

The QEMU (TCG) column's "measured" entries come from the log entries "riscv64 lists", "riscv64 TCG max model", "riscv64 TCG hart properties", "riscv64 TCG devicetrees", "riscv64 devices", "riscv64 TCG checks of flags", the `sv48` surprise after "riscv64 TCG devicetrees", and "OpenSBI banner".

| Feature | Label | Products (two vendors) | QEMU (TCG) | For the design | Requiring it excludes |
|---|---|---|---|---|---|
| RV64 with M-, S- and U-mode | available | every SoC listed (dts `riscv,isa-base = "rv64i"` and an `mmu-type`) | measured: dtb `riscv,isa-base = "rv64i"`, `mmu` true | the target itself, the core in S-mode | nothing beyond the choice of riscv64 |
| M-mode SBI firmware below S-mode | available | StarFive (JH-7110 Boot User Guide §1.6, OpenSBI); SpacemiT K1 (Milk-V Jupiter flashing steps, `opensbi` partition) | measured: OpenSBI v1.8.1 hands over in S-mode (log "OpenSBI banner") | timers, IPIs and hart start go through SBI calls unless hardware extensions replace them (`riscv-sbi` 3.0, Chapters 6, 7, 9); the firmware stays resident (role B, §1) | nothing found; which SBI extensions each vendor build implements was not checked |
| Sv39 paging | available | every SoC listed (dts `mmu-type` sv39, sv48 or sv57) | measured: `mmu-type` sv39 on `rva23s64`, sv57 on the default CPU | three-level page tables for every domain. Sv48 and Sv57 implementations must also support Sv39 (`riscv-isa-manual` 20261127, Vol. II §4.5, §4.6) | nothing found |
| Sv48 | available | ESWIN EIC7700 (dts); UltraRISC DP1000 (patch); also SG2044 (dts) | measured: `mmu-type` sv48 with `-cpu rv64,sv48=on`; the default CPU realises sv57 | 48-bit virtual addresses | SpacemiT K1, K3, StarFive, Canaan, T-Head TH1520, Microchip (dts sv39) |
| R, W, X page bits; SUM and MXR | available | part of Sv39 in the privileged specification, so every product above: Sv39's PTE bits 9-0 "have the same meaning as for Sv32", whose R, W and X give read, write and execute permission (`riscv-isa-manual` 20261127, Vol. II §4.4.1, §4.3.1); SUM and MXR are `sstatus` bits (Vol. II §4.1.1.2), each "read-only 0 if S-mode is not supported or if satp.MODE is read-only 0; otherwise, it must be writable" (Vol. II §3.1.6.4), so a hart with Sv39 has them | part of the measured Sv39 `mmu-type` (log "riscv64 TCG devicetrees"); R, W, X, SUM and MXR were not queried as separate properties | no-execute per page; with SUM=0, S-mode accesses to user pages fault, and "S-mode can never execute instructions from user pages" (Vol. II §4.1.1.2): the counterparts of SMAP and SMEP | nothing |
| Svpbmt (page-based memory types) | available | SpacemiT K1, K3 (dts); Canaan K230 (dts) | measured: true on `max`, `rva22s64` and `rva23s64`; false on the default CPU | memory types per page for device mappings (Vol. II §7.2) | StarFive JH7110, ESWIN EIC7700, UltraRISC DP1000 (patch): not listed there |
| Svinval, Svnapot | available (one vendor outside servers) | SpacemiT K1, K3 (dts); SG2044 (dts, server status unknown) | measured: true on `max` and `rva23s64` | finer TLB invalidation; larger TLB entries for 64 KB runs (Vol. II §7.1, §7.4) | the parts not listing them |
| Sstc (S-mode timer compare) | available (one vendor outside servers) | SpacemiT K1, K3 (dts); SG2044 (dts, server status unknown); not listed for ESWIN EIC7700 (dts), StarFive JH7110 (dts) or UltraRISC DP1000 (patch) | measured: `sstc` true on the default CPU, `max`, `rva23s64`; false on `rva22s64` | S-mode programs `stimecmp` without an SBI call (Vol. II §8.8), if M-mode firmware has set `menvcfg.STCE` (Vol. II §3.1.18) | the parts not listing it, StarFive and ESWIN among them |
| Machine timer (CLINT or ACLINT mtimer) | available | SpacemiT K1 (`spacemit,k1-clint`, `sifive,clint0`), K3 (`spacemit,k3-aclint-mtimer`), ESWIN EIC7700 (`sifive,clint0`), StarFive JH7110 (`sifive,clint0`) (dts) | measured: `clint@2000000` in the default dtb, ACLINT nodes with `aclint=on`; not programmed | the time base every hart shares: `mtime` "must increment at constant frequency" with a platform-given period (Vol. II §3.2.1), given as `timebase-frequency` | nothing found |
| PLIC | available | SpacemiT K1, ESWIN EIC7700, StarFive JH7110: `sifive,plic-1.0.0` (dts); other variants: `thead,c900-plic` (Sophgo, T-Head, Canaan), `ultrarisc,dp1000-plic` (patch) | measured: `sifive,plic-1.0.0` at `0xc000000` in the default dtb; no interrupt taken | wired device interrupts routed to harts; *device sharing*, *calls and events* | SpacemiT K3, which has an APLIC and no PLIC (dts) |
| AIA (APLIC, IMSIC; Smaia, Ssaia) | available (one vendor) | SpacemiT K3: `riscv,aplic`, `riscv,imsics`, `ssaia`, `smaia` (dts); Milk-V Jupiter 2 page "AIA". None of the other SoCs lists it | measured: APLIC and IMSIC nodes with `aia=aplic-imsic`; `ssaia`, `smaia` true on `max` only | message-signalled interrupts per hart and per guest; with IMSICs an IPI is an MSI write instead of an SBI call (`riscv-aia` 1.0, Chapter 7) | every SoC above except K3 |
| IPIs without SBI (ACLINT SSWI or IMSIC) | available (one vendor outside servers) | SpacemiT K3 (`spacemit,k3-aclint-sswi` and IMSIC, dts; log "K3 compatibles recheck"); SG2044 (ACLINT, dts) | measured: `riscv,aclint-sswi` with `aclint=on` | S-mode sends IPIs itself; otherwise through SBI IPI (`riscv-sbi` 3.0, Chapter 7) | the parts with a CLINT only |
| IOMMU | available (one vendor, page only) | SpacemiT K3: Milk-V Jupiter 2 page "RV IOMMU"; no mainline riscv devicetree has an IOMMU node (`grep -i -E 'iommu|smmu'`, log) | measured: `riscv-iommu-pci` realised on `virt` (log "riscv64 devices"), `iommu-sys=on` adds `riscv,iommu`; translation not exercised | DMA confined to a domain's frames: *DMA and IOMMU*, *device sharing*, *revocation*. The IOMMU uses the CPU's page-table formats and has two stages (IOMMU spec v1.0.1 §2.4) | every SoC above, as far as the sources show |
| PMP | specified; not checked on products | no product source found: no devicetree lists PMP | measured: `pmp` true, 16 regions, on the default CPU and `max`; **false** on `rva22s64` and `rva23s64` | the means by which M-mode firmware hides its memory from S-mode (Vol. II §3.7; role B in §1); the core does not program it | not checked |
| Sscofpmf (counter overflow) | available | SpacemiT K1, K3; ESWIN EIC7700 (dts) | measured: true on `max` and `rva23s64` | sampling performance counters for *accounting* and §5's measurements | StarFive JH7110, UltraRISC DP1000 (patch): not listed |

**Timers and calibration.** The RISC-V timer needs no calibration against a second clock. `mtime` increments at a constant frequency, and the platform must provide a way to find its period (`riscv-isa-manual` 20261127, Vol. II §3.2.1), which the devicetree gives as `timebase-frequency`. The rate differs between platforms, so the core must read it:

| Platform | timebase-frequency |
|---|---|
| QEMU `virt` (measured) | 10 MHz |
| SpacemiT K1, K3 | 24 MHz |
| Canaan K230 | 27 MHz |
| Sophgo SG2044 | 50 MHz |
| T-Head TH1520 | 3 MHz |
| ESWIN EIC7700, Microchip PolarFire SoC | 1 MHz |

These are from the dts, apart from QEMU. How S-mode sets a timer interrupt depends on the part:

- With Sstc, through `stimecmp` (Vol. II §4.1.12, §8.8), and only once M-mode has set `menvcfg.STCE`; otherwise access raises an illegal-instruction exception (Vol. II §3.1.18).
- Without it, through the SBI call `sbi_set_timer` (`riscv-sbi` 3.0, §6.1), which M-mode multiplexes onto its own timer (Vol. II §8.8).

Of the parts that can be bought outside servers here, only SpacemiT's list Sstc (dts), so the design needs the SBI path, and Sstc is optional. No product source names the SBI extensions a vendor's firmware implements. A core can find out at boot with `sbi_probe_extension` (`riscv-sbi` 3.0, §4.4). Under QEMU, OpenSBI v1.8.1 runs with `sstc` on (log "OpenSBI banner"). Drift and accuracy are not shown by any source here. How the platform describes the timer is #4's question.

**Cores that are not alike.** Each SoC file lists one type of application core (8 X100 on K3, 8 X60 on K1, 4 P550 on EIC7700, 64 C920 on SG2044; `grep` of the core compatibles, log "riscv devicetree recheck" and earlier entries). StarFive's JH7110 also lists a SiFive S7 core next to its U74 cores (dts); its role was not checked. Milk-V's Jupiter 2 page lists an "8-Core A100™ AI CPU" besides the "8-Core X100™ CPU" ([milkv.io/jupiter2](https://milkv.io/jupiter2), read 2026-12-04, log "Jupiter 2 cores recheck"); the A100 cores were not assessed, and whether they are a second core type the devicetree omits is unverified. The devicetree format gives `riscv,isa-extensions` per hart, so harts that differ can be described. *Reasoning:* as on the other architectures, the *alike cores and features* entry should assume one common extension set. TCG gives every hart the same model unless told otherwise.

**Virtualization, for each option of #3.**

- *Core in S-mode, library OSes in U-mode:* requires none of the features below. The SBI firmware is still resident in M-mode below the core (§1).
- *Core in HS-mode, microkernels in VS-mode:* needs the H extension, with two-stage translation (`hgatp`, Vol. II §5.2.10, §5.5). M-mode's PMP applies "regardless of virtualization mode" (Vol. II §5.5).
  - Products: SpacemiT K3 (dts `h`, `sha`; Milk-V Jupiter 2 page "RV Hypervisor 1.0") and UltraRISC DP1000 (Milk-V Titan page "H(v1.0)"; patch `h`). These are two SoC vendors outside servers.
  - ESWIN's EIC7700 lists `h` (dts). Which hypervisor version its silicon implements was not checked, so it is not counted.
  - QEMU: `h` true on the default CPU, `max` and `rva23s64` (measured, log "riscv64 TCG hart properties"), and the `riscv-iommu-pci` device has `g-stage` on (measured, log "riscv64 devices"). Whether guests run correctly is unverified, to be tested by the first chunk that runs one.
  - Optional for this option:
    - AIA guest interrupt files: K3 only (dts); `aia-guests` 0 to 7 in QEMU, measured (log "riscv64 lists"). They let a guest receive device interrupts without exits (`riscv-aia` 1.0, Chapter 1, §1.2).
    - Sstc's `vstimecmp`: the same parts as Sstc.
- *Confidential computing* for S4: a search of the ISA manual release in `reference/text/` for "Smmtt" and "supervisor domain" found only a mention, in the Ssqosid chapter, that the ID of the originating supervisor domain may accompany a request (log "riscv64 confidential computing search"). QEMU rejects `smmtt=on` ("not found", measured, log "riscv64 TCG checks of flags"). Whether a supervisor-domain or memory-tracking extension has been published was not checked: speculative here.
- *QoS identifiers* for *leakage and interference*: Ssqosid is in the ISA manual (Ssqosid 1.0, listed as ratified) and in the IOMMU specification (v1.0.1 §9.1). QEMU rejects `ssqosid=on` (measured, log "riscv64 TCG checks of flags"), so it fails (a), and no product source was found.

**Newer protection features**, in summary:

- *Zicfiss and Zicfilp* (shadow stack and landing pads; Vol. II §6.9): meet (a), true on `max` (measured, log "riscv64 TCG hart properties"). No product source was found, so (b) is unmet.
- *Pointer masking* (Ssnpm; Vol. II §6.10): true on `max` and `rva23s64` (measured, log "riscv64 TCG max model" and "riscv64 TCG devicetrees"). Only SpacemiT K3 lists it (dts), so (b) has one vendor.
- *Smepmp* (Vol. II §6.3): true on `max` (measured, log "riscv64 TCG hart properties"); no product source was found. It concerns M-mode's own protection, so it is firmware's choice, not the core's.
- *Svukte*: QEMU has only the experimental `x-svukte` property (measured, logs "riscv64 TCG max model" and "riscv64 TCG checks of flags"); not assessed further.

**What QEMU does not show for riscv64.**

- *Vendor interrupt controllers.* `virt` emulates the SiFive-compatible PLIC, the CLINT or ACLINT, and the APLIC and IMSIC (measured, log "riscv64 TCG devicetrees"). Whether the `thead,c900-plic`, `ultrarisc,dp1000-plic` and Andes PLICs behave like it was not checked. `-machine help` lists `k230` and `microchip-icicle-kit` machines, which were not examined.
- *Vendor firmware.* Which SBI extensions it implements, whether it sets `menvcfg.STCE`, and how it uses PMP. The profile CPUs report `pmp` false (measured, log "riscv64 TCG hart properties"); what that changes for firmware was not tested.
- *Profiles.* A profile property is not evidence that the profile holds (above), so the extension list is checked instead.
- *Behaviour.* Whether the timer, the PLIC, the APLIC and IMSIC, IOMMU translation or H-mode guests behave as specified: devices and properties were present, but no code of ours ran.
- *Real hardware.* Timing, caches, contention and the memory ordering of real parts (RVWMO, or Ztso, which `max` reports).
- *Vendor extensions* such as T-Head's vector extension (`xtheadvector` in the TH1520, SG2042 and D1s dts). QEMU's `thead-c906` and `thead-c908` CPUs were not examined.

**Proposed lists.**

- **Required:**
  - RV64 with S- and U-mode, the core in S-mode on M-mode SBI firmware. Every product, with StarFive and SpacemiT sources for the firmware; measured (logs "riscv64 TCG devicetrees", "riscv64 TCG max model" and "OpenSBI banner").
  - Sv39 with the R, W and X bits, SUM and MXR. Every product; Sv39 measured as the realised `mmu-type` (log "riscv64 TCG devicetrees"). R, W, X, SUM and MXR are part of Sv39 and S-mode in the privileged specification (Vol. II §4.4.1, §4.3.1, §3.1.6.4) and were not queried as separate properties.
  - *(Annotation, 2026-12-08: [ADR 0008](../../adr/0008-riscv64-atomics.md) has since added the A extension to this list, with its QEMU and two-vendor evidence; this note is unchanged otherwise.)*
- **Required, provisional:**
  - The machine timer and its `timebase-frequency`. SpacemiT, ESWIN and StarFive devicetrees; measured as a dtb node (log "riscv64 TCG devicetrees"), but not programmed. M4, which needs a timer interrupt for scheduling between domains, should be the first chunk to use it.
  - A PLIC. SpacemiT K1, ESWIN and StarFive devicetrees, and measured in QEMU's default dtb (log "riscv64 TCG devicetrees"), but no code of ours has taken an interrupt through it; M4 should. It excludes the SpacemiT K3, which has only an APLIC; supporting it needs a second interrupt-controller driver, as does any vendor PLIC variant that behaves differently (not checked).
- **Not settled:** how S-mode reaches the timer and sends IPIs. The SBI TIME and IPI calls work on every part with SBI firmware that implements them (`riscv-sbi` 3.0, Chapters 6, 7), but no product source names the extensions a vendor build implements, so this half is unverified. Probing with `sbi_probe_extension` on a real board would settle it. Under QEMU, OpenSBI ran (measured, log "OpenSBI banner"), but the calls were not made.
- **Optional, meet both conditions but not needed by the core:** Sv48 (ESWIN; UltraRISC from the patch); Svpbmt (SpacemiT, Canaan); Sscofpmf (SpacemiT, ESWIN).
- **Optional, other:**
  - Sstc, Svinval, Svnapot and ACLINT SSWI: the second vendor outside servers is unverified.
  - AIA: SpacemiT K3 only.
  - IOMMU: SpacemiT K3, from a board page only, with no devicetree node. *Reasoning:* the design cannot assume a riscv64 board has an IOMMU, which bears on *DMA and IOMMU*.
  - Zicfiss, Zicfilp and Smepmp: no product source.
  - Ssnpm: one vendor.
  - Ssqosid: fails (a).
- **Assessed, not required:**
  - H with two-stage translation, for the HS-mode option. SpacemiT K3 and UltraRISC DP1000; measured in QEMU (log "riscv64 TCG hart properties").
  - AIA guest files.
  - Confidential computing: no mechanism found.
