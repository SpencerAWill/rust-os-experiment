# 012 plan: Which boot path and toolchain?

- **Status:** Historical: executed in PR #84 (2026-12-06); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The spike comes before the note, so the note can cite measured runs. It starts from [`spikes/privilege-model/`](../../../spikes/privilege-model/README.md) (its aarch64 EL2 entry, UART, trap and timer code are the nearest thing; the builder writes new code and takes none from other projects, ADR 0001). The note is written in three `researcher` steps by topic, then a closing step that ties the parts together; the main session writes the ADR and indexes.

**Spike design (fixed here).** One binary per architecture. aarch64: feature `el2` is the run's option name; with it the entry code requires `CurrentEL` = EL2 and fails the run otherwise ([lesson spikes-4](../../lessons/spikes.md)). riscv64: features `sstc` and `smp`; each run checks `sstc` in the `riscv,isa` string of the realised devicetree (dumped, [lesson spikes-3](../../lessons/spikes.md)) and fails on a mismatch. Runs: `aarch64-el2-tcg` (`-M virt,virtualization=on -cpu max -accel tcg`), `aarch64-el2-hvf` (`-M virt,virtualization=on -cpu host -accel hvf`; a refusal is a finding), `riscv64-sbi-time` (`-M virt -cpu rv64,sstc=false -bios default`), `riscv64-sstc` (`-M virt -cpu rv64,sstc=true -bios default`, feature `sstc`), `riscv64-smp` (`-M virt -cpu rv64,sstc=false -smp 2 -bios default`, feature `smp`). The marker is `SPIKE DONE`; each check prints a `CHECK <n> ok` line. The spike's README states, for each run, what it does not set up ([lesson spikes-2](../../lessons/spikes.md)): FP enable, `sstatus.FS`, secondary harts, borrowed trap vectors, the stack section.

**For every `researcher` step:**

- **Test first:** the evidence column of spec §4.2 for that part is what would settle its questions.
- **Verify:** `cargo xtask check-docs` and `typos docs` pass; the step's headings exist (`grep -n '^##' docs/research/boot-path/*.md`); the main session reads the diff; every factual claim has a citation (document id, version, section; quotes found verbatim with `rg` in `reference/text/`, [lesson docs-7](../../lessons/docs.md)) or a logged command, or is marked unverified or reasoning ([docs-6](../../lessons/docs.md)); for each "measured here" the main session finds the `log.md` entry holding the output ([docs-3](../../lessons/docs.md)).
- **Notes for the brief:** the note cites no plan step or chunk decision; plain words first, each section starting with two or three sentences a reader new to operating systems can follow; a bootloader claim cites the document and version it came from; a claim about a known board is labelled an assumption (spec §2); "Limine boots here" is not claimed, since no Limine image is booted (spec §2); a logged cause says how it is known ([specs-5](../../lessons/specs.md)).

The note's headings: `## 1. In plain words`, `## 2. Bootloaders` (options A to D, per architecture), `## 3. Firmware handover and hardware description`, `## 4. Targets and channel`, `## 5. Linker scripts and images`, `## 6. What the spike showed`, `## 7. Fit and open items` (S1 to S4, role 2, roles A to D; the §4.4 table), `## 8. Sources`.

## 2. Steps

### Step 1: spike, aarch64 (R5, R8)

- [x] **Who:** builder
- **Files:** `spikes/boot-path/{Cargo.toml,Cargo.lock,build.rs,link-aarch64.ld,src/main.rs,src/aarch64.rs,README.md}`
- **Test first:** with only the skeleton (entry code, UART, the `CurrentEL` line) `cargo xtask spike run boot-path --arch aarch64` prints the EL and no `CHECK` lines and no `SPIKE DONE`: the run fails on the marker for that reason. Then add check 1(a), then 1(b).
- **Change:** runs `aarch64-el2-tcg` and `aarch64-el2-hvf` as in the Approach: EL2 entry code, `HCR_EL2` and `CNTHCTL_EL2` setup, `eret` to EL1, an EL2 vector table whose stub handles `hvc` from EL1, and at EL1 an `hvc` and a physical timer interrupt. The README records each check's cut state.
- **Verify:** `cargo xtask spike check` passes; `cargo xtask spike run boot-path --arch aarch64` prints the checks. The main session re-runs it. If the code is past about 200 lines of Rust and assembly, cut 1(b) first and say so.
- **Commit:** `feat(spikes): boot-path spike on aarch64 (#4)`

### Step 2: spike, riscv64 (R5, R8)

- [x] **Who:** builder
- **Files:** `spikes/boot-path/{link-riscv64.ld,src/riscv64.rs}`, `Cargo.toml` (features `sstc`, `smp`, riscv64 runs), `build.rs`, `src/main.rs`, `README.md`
- **Test first:** as step 1 for riscv64: the skeleton prints the hart id and the `sstc` state read from the devicetree, no checks, no marker.
- **Change:** runs `riscv64-sbi-time`, `riscv64-sstc`, `riscv64-smp` as in the Approach: SBI `sbi_probe_extension` then `TIME`, and with `sstc` `stimecmp`, and the interrupt; with `smp`, SBI `HSM` `hart_start` and SBI `IPI`, and the second hart reports it. Cut check 3 first if over budget (spec §4.3).
- **Verify:** as step 1 for riscv64; `cargo xtask spike check` passes for all runs; the whole spike is under about 400 lines of Rust and assembly (`wc -l spikes/boot-path/src/*`).
- **Commit:** `feat(spikes): boot-path spike on riscv64 (#4)`

### Step 3: log the spike runs (R5, R6)

- [x] **Who:** main session
- **Files:** `log.md`
- **Test first:** `grep -c 'cargo xtask spike run boot-path' log.md` is 0.
- **Change:** re-run `cargo xtask spike run boot-path` (both architectures; a bounded run, [spikes-1](../../lessons/spikes.md)); log each run's command, commit hash, settings state ([specs-4](../../lessons/specs.md)) and full output, including a refusal or a cut; one `done` line per check naming what it does not set up.
- **Verify:** each of the five runs has an entry; `cargo xtask check-docs` passes.
- **Commit:** `docs: log the boot-path spike runs (#4)`

### Step 4: note, plain words and bootloaders (R1, R4)

- [x] **Who:** researcher
- **Files:** `docs/research/boot-path/` (new: title, status line, §1, §2)
- **Change:** options A to D per architecture, from the bootloaders' own protocol documents, licence files and QEMU documentation (fetched with citations: document, version, section); EDK2's and OpenSBI's boots already measured in [dev-environment §2](../../research/dev-environment.md) are cited as such.
- **Commit:** `docs(research): boot path, plain words and bootloaders (#4)`

### Step 5: note, firmware handover and hardware description (R1, R3)

- [x] **Who:** researcher
- **Files:** the note (§3)
- **Change:** ACPI or devicetree per architecture, what firmware hands over, whether firmware turns the IOMMU on, SMM in the x86_64 EDK2 image, the four firmware points ADR 0004 deferred, riscv64 timer and inter-processor interrupts (SBI, Sstc, ACLINT, IMSIC) and the aarch64 EL2 handover, citing `reference/text/` (`acpi`, `devicetree`, `uefi`, `riscv-sbi`, `arm-arm`, `intel-sdm`, `amd-apm`) and the spike's logged runs; unverified points are marked.
- **Commit:** `docs(research): boot path, firmware handover and hardware description (#4)`

### Step 6: note, targets, channel, linker scripts and images (R2)

- [x] **Who:** researcher
- **Files:** the note (§4, §5)
- **Change:** target triples, stable or nightly with each nightly feature named and its tracking issue, `build-std` or prebuilt `core`, link addresses and layout per architecture and bootloader, a raw image from ELF, disk image assembly on macOS, what `cargo xtask` must run. Commands run are logged in `log.md` by the researcher with their output (read-only `rustc` and `llvm-*` queries).
- **Commit:** `docs(research): boot path, targets, channel, linker scripts and images (#4)`

### Step 7: note, spike results, fit and open items (R1, R3, R4, R6)

- [x] **Who:** researcher
- **Files:** the note (§6, §7, §8)
- **Change:** what each spike run showed and did not set up, each option against S1 to S4, role 2 and roles A to D, a recommendation labelled reasoning, the table of every §4.4 item with *answered*, or *deferred* with a reason and a named chunk (HS-mode core: M2's first riscv64 boot chunk), and the sources list.
- **Verify:** every item of spec §4.4 appears in the table (`rg` for each); each "measured here" has a `log.md` entry.
- **Commit:** `docs(research): boot path, fit and open items (#4)`

### Step 8: ADR 0005 and indexes (R7)

- [x] **Who:** main session
- **Files:** `docs/adr/0005-boot-path-and-toolchain.md`, `docs/adr/README.md`, `docs/research/open-questions.md` (row 2 and the assignments-table rows naming #4), `docs/research/toolchain-and-boot.md` (status line pointing to the note), `docs/research/README.md`, `spikes/README.md`
- **Test first:** `rg -n '0005' docs/adr/README.md` prints nothing.
- **Change:** ADR `Accepted (<date>)` with the decision, options given up and why, targets, channel and image steps per architecture, what it means for ADR 0003's scenarios and ADR 0004's constraints, the M2 chunk that verifies "Limine boots here" (if Limine is chosen) and the fallback; it does not touch ADR 0002 and makes no virtualization feature required, else stop and ask (spec §4.6). `git grep` every document citing the changed rows ([docs-5](../../lessons/docs.md)).
- **Verify:** `cargo xtask check-docs` passes; `git diff --stat main...HEAD -- xtask` prints nothing (R8).
- **Commit:** `docs(adr): ADR 0005, the boot path and toolchain (#4)`

## 3. Final verification

`typos docs spikes` ([docs-4](../../lessons/docs.md)), then `cargo xtask ci`, and the spec's Done-when checklist.

## 4. Lessons

- docs-3, docs-4, docs-5, docs-6, docs-7: followed (steps 3 to 8).
- spikes-1, spikes-2, spikes-3, spikes-4: followed (Approach, steps 1 to 3).
- specs-4, specs-5: followed (step 3, researcher brief). specs-6, specs-7: followed (a spec sentence found wrong, or a review fix beyond a spec rule, is amended in the same commit).
- xtask-6, xtask-7, xtask-9, xtask-10: none of `xtask/` changes (R8); followed by leaving the runner alone.

## 5. Deviations

- Step 1: `aarch64-el2-hvf` first passed check 1a but failed 1b (the EL1 timer PPI never arrived under HVF). Resolved in review (below): the spike drove a GICv2 where HVF realises a GICv3; with `gic-version=3` pinned and a GICv3 driver both aarch64 runs pass.
- Step 2: the spike was 438 lines of Rust and asm at step 2 and is 543 after the review fixes (`aarch64.rs` 205, `main.rs` 54, `riscv64.rs` 284; rustfmt applied, comments included). Spec §4.3 says over about 400 lines "is a reason to cut, not to continue"; nothing was cut. Continuing was accepted because the growth is the review fixes (the GICv3 driver and the timer checks that fail without arming), which make the kept checks valid; cutting a check would have removed evidence ADR 0005 relies on.
- Steps 2 and 3, found while writing step 7: the riscv64 runs set no `h`, and QEMU 11.1.3's default `rv64` has the H extension, so the first three riscv64 runs (step 3's entries) ran in HS-mode. Fixed in `3a3691d`: the runs pass `h=false` and the spike fails a run whose devicetree shows H; the three runs were re-run and re-logged; spec §4.3 items 2 and 3 amended in the same commit as this note (specs-6, specs-7).
- Review fixes to the spike (commit `87f6319`, logged 2026-12-06): aarch64 pins `gic-version=3` and drives a GICv3, checked through `GICD_PIDR2` (the GICv2 reading was taken under TCG only); the `hvc` asm declares the registers the EL2 stub overwrites (a release build failed 1a without it); the riscv64 timer checks clear a stale deadline, require `sip.STIP` clear before arming and the trap at or after the deadline (2b had passed under Sstc on an interrupt pending from reset). All five runs re-run and logged.
- ADR 0005 picks the softfloat core targets (`aarch64-unknown-none-softfloat`, `riscv64imac-unknown-none-elf`; maintainer's decision), but the spike runs only on the hardfloat targets: the runner's target list is fixed in `xtask/` and R8 forbids changing it. The softfloat build is unverified and owed by M2's first boot chunk per architecture, which also makes the runner's target list per spike or per build.
