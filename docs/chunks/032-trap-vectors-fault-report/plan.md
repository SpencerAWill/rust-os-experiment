# 032 plan: Trap vectors and a fault report on all three architectures

- **Status:** Historical: executed in PR #206 (2026-12-23); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Shared safe code first (host-tested), then a measuring step so the expected causes are facts before the runner is written, then the runner, the wiring, and one architecture per step, simplest first. Every step is one commit that builds on all three targets.

`xtask` runs clippy, nextest and docs with `--all-features`, so `boot-panic`, `boot-fault` and `hw/test-fault` are on together there: `boot-fault` wins in `kmain`, and `--fault` with `--panic` is rejected only in `xtask`. Interrupts are masked at boot on all three architectures, so only synchronous faults are expected. The `unsafe` is in the existing `hw` modules only (R9); each block carries a `SAFETY` comment. No ADR for the frame layout (spec header: Decides none): nothing consumes it until #196 and #197.

## 2. Steps

### Step 1: Frames and report in `kernel::trap` (R2, R3)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/trap.rs` (new), `crates/kernel/src/lib.rs`
- **Test first:** Host tests in the module: one `offset_of!` and `size_of` assertion per frame (const assertions too, lesson interfaces-6); one test per cause-table row (specs-3) for each architecture; `report` with `addr` present and `none`. They fail first because the module does not exist (compile error), then on wrong names or offsets.
- **Change:** `X86Frame`, `Aarch64Frame`, `Riscv64Frame` (`#[repr(C)]`, `u64` fields, §4.2 order), the `Frame` trait (`ARCH`, `cause`, `cause_name`, `pc`, `fault_addr`, `registers(&self, &mut dyn FnMut(&'static str, u64))`), `report(&mut dyn Write, &impl Frame) -> fmt::Result` in the §4.3 format.
- **Verify:** `cargo xtask test` passes the new tests; `cargo xtask check-unsafe` unchanged.
- **Commit:** `feat(kernel): trap frames, cause names and fault report (#198)`

### Step 2: Nested-trap guard in `kernel::trap` (R4)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/trap.rs`
- **Test first:** Tests: `enter()` returns true once, then false; the nested path writes `trap: nested` on a recording writer and writes no frame. Fail first: no `Guard`.
- **Change:** `Guard` over an `AtomicBool`, `enter() -> bool` (superseded by the three-state guard, §5), `report_nested(&mut dyn Write)`.
- **Verify:** `cargo xtask test` passes.
- **Commit:** `feat(kernel): nested-trap guard (#198)`

### Step 3: x86_64 descriptor encoders in `kernel::trap` (R5)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/trap.rs`
- **Test first:** Tests field by field: kernel code, data and TSS descriptors; the TSS bytes with `rsp0` and `ist1`; an IDT gate with and without an IST index; `ist1` set on vector 8 only. Fail first: encoders absent.
- **Change:** Pure functions returning `u64` or byte arrays; no statics and no `unsafe`.
- **Verify:** `cargo xtask test` passes.
- **Commit:** `feat(kernel): x86_64 GDT, TSS and IDT encoders (#198)`

### Step 4: Measure the fault on each architecture (R6, R7)

- [x] **Who:** builder
- **Files:** none committed (throwaway edits, reverted); `log.md`
- **Test first:** The evidence that settles each expected cause: boot a deliberate faulting load at a candidate unmapped address on each architecture with a temporary stvec/VBAR/IDT stub that prints the cause registers. riscv64: scause and stval under OpenSBI. aarch64: ESR class and FAR with the MMU off. x86_64: that Limine leaves the address unmapped, and that the IDT and GDT base addresses are mapped.
- **Change:** Record each result with `cargo xtask log` (command and output via `--attach`): the cause value, its name, `addr` value or `none`, and the chosen address. If an architecture cannot give an addressed fault, record the instruction-trap fallback (§4.6) as a Deviation. Revert the throwaway code.
- **Verify:** `git status` shows only `log.md` changed; the log holds three measurements.
- **Commit:** `docs: measure the test fault on three architectures (#198)`

### Step 5: `xtask run --fault` (R7)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`, `xtask/src/main.rs` if the flag is parsed there, `xtask/README.md`
- **Test first:** Unit tests: `parse_flags` accepts `--fault`, rejects `--fault --panic`; `verdict` passes a log with banner, `cap: all checks passed`, trigger line, matching report and `trap: stopped`, and has one failing case per rejection reason (missing banner, missing cap line, no trigger line, wrong arch, wrong cause name, wrong `pc`, wrong `addr` form, missing `trap: stopped`, `trap: nested`); a plain run and `--panic` fail early on a line starting `trap: ` (superseded: the wait ends on the whole `trap: stopped`/`trap: nested` lines, spec §4.7); a test reads `crates/kernel/src/trap.rs` and fails if a table cause name is not a string literal there (xtask-15). Fail first: no flag.
- **Change:** The flag, the `boot-fault` feature pass-through, the architecture-table entries from step 4 (cause name, `addr` form), the wait that ends on `trap: stopped` or early on `cap: FAIL`/`trap: nested`, the verdict. The `boot-fault` feature does not exist yet, so the live run is step 7 on.
- **Verify:** `cargo xtask test` passes; `cargo xtask check-docs` passes (docs-9: the README row).
- **Commit:** `feat(xtask): run --fault verdict for the trap test (#198)`

### Step 6: Wiring: handler, features, `install` (R1, R6, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/{Cargo.toml,src/main.rs,src/trap.rs,src/boot.rs}`, `crates/hw/Cargo.toml`, `crates/hw/src/{x86_64,aarch64,riscv64}.rs`
- **Test first:** Test: a build matrix that fails first: `cargo build` of the image for each of the three targets with no feature, `boot-panic` alone, `boot-fault` alone and both (`xtask` runs `--all-features`, so both must compile; `boot-fault` wins in `kmain`).
- **Change:** `hw` feature `test-fault`; `kernel-image` `boot-fault = ["hw/test-fault"]`; `kernel-image::trap` with the handler, a monomorphic `extern "C"` wrapper per architecture and the guard; in each `hw` module `install(handler)` and `test_fault_address()`/`test_fault()` as stubs that park; `kmain` calls `install` first, then (with `boot-fault`) prints the trigger line and calls `test_fault()`. No behaviour change for a normal run.
- **Verify:** `cargo xtask ci --quick`; the build matrix above; `cargo xtask run --arch riscv64` output unchanged.
- **Commit:** `feat(kernel-image): trap handler wiring and the boot-fault feature (#198)`

### Step 7: riscv64 vector (R1, R6, R7)

- [x] **Who:** builder
- **Files:** `crates/hw/src/riscv64.rs`
- **Test first:** The live run fails first: `cargo xtask run --arch riscv64 --fault` fails because the stub parks without a report.
- **Change:** `stvec` (direct mode, 4-byte aligned) stub that saves `x1`-`x31`, `sepc`, `sstatus`, `scause`, `stval` using `offset_of!` `const` operands, on a valid stack; `install`; the trigger as a hand-written assembly routine (not a Rust load, so the optimizer cannot remove it).
- **Verify:** `cargo xtask run --arch riscv64 --fault` passes; plain `run` and `--panic` serial output equals `main`'s (compare the logs); `nm` on the image has the trigger symbol only with `boot-fault`; the ELF has the stub in a non-empty `.text` section (specs-9). Log each command's result.
- **Commit:** `feat(hw): riscv64 trap vector and fault test (#198)`

### Step 8: aarch64 vectors (R1, R6, R7)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs`
- **Test first:** The live run fails first, as in step 7.
- **Change:** The 16-entry table (2 KiB aligned, 0x80 per entry), every entry to one stub that records the entry index in `source`, `VBAR_EL1` set in `install` followed by `isb`, a 16-byte-aligned `sp` in the stub, the trigger in assembly.
- **Verify:** As step 7 for `--arch aarch64`.
- **Commit:** `feat(hw): aarch64 trap vectors and fault test (#198)`

### Step 9: x86_64 GDT, TSS and IDT (R1, R5, R6, R7)

- [x] **Who:** builder
- **Files:** `crates/hw/src/x86_64.rs`
- **Test first:** The live run fails first, as in step 7.
- **Change:** Statics in `.data`/`.bss` (not `.rodata`: `ltr` sets the TSS busy bit) filled by the step 3 encoders, 32 IDT gates, `lgdt`, segment reload, `ltr`, `lidt`, `ist1` on vector 8; stubs saving the registers and `cr2` first (§4.2); no SSE and no red zone in the handler (check the target spec disables both); the trigger in assembly.
- **Verify:** As step 7 for `--arch x86_64`, plus: the GDT and TSS symbols sit in a writable section (`objdump -h`/`nm`), and the double-fault gate has IST 1 (host test in step 3).
- **Commit:** `feat(hw): x86_64 GDT, TSS, IDT and fault test (#198)`

### Step 10: CI and documentation (R8)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`, `crates/{kernel,hw,kernel-image}/README.md`, `crates/kernel-image/src/entry.rs` comments, `docs/adr/0007-*.md` entry table, `CHANGELOG.md`, the chunk's spec (link #200)
- **Test first:** `cargo xtask check-workflows` and `check-docs` pass before and after; before the change a grep for `--fault` in `ci.yml` finds nothing.
- **Change:** One `--fault` step after the `--panic` step in each `boot (<arch>)` job (actions stay pinned); the job timeout checked against a third boot; comments and the ADR 0007 table no longer say there is no vector; READMEs, the changelog and a link to follow-up #200 added (docs-4: `typos` over the chunk folder first).
- **Verify:** `cargo xtask check-workflows`, `check-docs`, `typos`.
- **Commit:** `docs: trap vectors in CI and READMEs (#198)`

### Step 11: Final verification (all)

- [x] **Who:** main session
- **Files:** none
- **Test first:** Each Done-when item has evidence in the log.
- **Change:** Tick the Done-when items in the spec with the log entry of their command.
- **Verify:** `cargo xtask ci` passes; the log holds the three `--fault` runs and the `nm` comparisons.
- **Commit:** `docs: record the trap chunk's verification (#198)`

## 3. Final verification

`cargo xtask ci`, then each item of the spec's section 9 with its log entry (step 11).

## 4. Lessons

- specs-2, specs-3 (one test per table row: steps 1, 5), specs-9 (a non-empty section in the booted ELF: steps 7 to 9), specs-10, specs-11 (steps 7 to 9 are the live runs): followed.
- xtask-14, xtask-15 (one architecture table; names checked against the kernel source): followed.
- docs-4 (typos over the chunk folder before `ci`), docs-9 (the README row with the command change): followed.
- interfaces-6: followed in part: `#[repr(C)]` frames with const size and offset assertions (step 1); it asks for an ADR for layouts shared by separately compiled images, and the frames are used by one image, so no ADR here (revisit at #196).

## 5. Deviations

- Step 4: all three architectures give an addressed fault, so no instruction-trap fallback.
- Step 5: `xtask/src/targets.rs` also changed (the expected cause and `addr` form sit in the one architecture table, xtask-15).
- Step 1: the aarch64 cause is the full `ESR_EL1`, named from its EC; the table adds `breakpoint lower`/`current` and `watchpoint lower`/`current`, and an unlisted EC prints the plain name `other ec` (spec §4.3 amended in review).
- Step 10: ADR 0007 held no entry table to change, so it is untouched; follow-up #200 is linked in the spec as text.
- Review (stage 5): the nested-trap guard became three-state (spec §4.5 and R4 amended with the maintainer's agreement); `install` stays `unsafe` as spec §6 says.
- Review (stage 5): `addr` is `none` for `sp alignment` and for an abort or watchpoint with `FnV` set (FAR_EL1 unknown); spec §4.3 amended.
