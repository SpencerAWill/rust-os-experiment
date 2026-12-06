# 012 log: Which boot path and toolchain?

- **Status:** Living (2026-12-06)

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

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
- 2026-12-06 done step 2 (builder): riscv64 spike. Test first: skeleton printed `hart id = 0x0`, `sstc in the devicetree: no` (yes under `rv64,sstc=true`) and no `CHECK`/`SPIKE DONE`; all three runs failed on the marker. Then checks 2a, 2b, 2c (feature `sstc`), 3 (feature `smp`): `riscv64-sbi-time`, `riscv64-sstc`, `riscv64-smp` all print their checks and `SPIKE DONE` (QEMU 11.1.3, OpenSBI default); check 3's second hart is hart 1, started through HSM, took the SBI IPI. `cargo xtask spike check` passes. Nothing cut. Spike is 423 lines in `src/*` (comments included).
- 2026-12-06 done aarch64 `CurrentEL` line fixed (`EL2`, was `EL0x...2`); tcg still passes, hvf still fails 1b as before.
- 2026-12-06 surprise `-cpu rv64,sstc=false` really drops `sstc` from the dtb `riscv,isa`, and `sstc=true` adds it (read from OpenSBI's "ISA Extensions" line and the spike's own dtb scan); the scan matches `_sstc` then `_` or end of the string.
- 2026-12-06 lesson? A riscv64 trap vector that returns with `sret` must not clobber registers: swap `t0` through `sscratch`, and skip a faulting instruction, or a bad CSR write (an `stimecmp` write without `menvcfg.STCE`) loops forever.
