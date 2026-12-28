# 022 plan: boot x86_64 under QEMU through Limine with serial output and a panic handler

- **Status:** Historical: executed in PR #133 (2026-12-15); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Host-testable xtask work first (table row, staging, arguments, `fetch-limine`), then the image (link script, stub, UART, console refactor), then the measured boots, then documents. The boots need the Limine binary, which only the maintainer can fetch (the sandbox blocks the redirect host): step 4 starts by asking for `! cargo xtask fetch-limine`. Choices left to implementation: the firmware search is a `pub(crate)` function in `doctor.rs` that `image.rs` calls; the pflash and `fat:` drive details are fixed by the first working run and `qemu_args` and R3's test are amended to match (spec §4.1 allows it for interface and index). Every QEMU run is announced first and happens only after `cargo xtask ci --quick` passes.

## 2. Steps

### Step 1: x86_64 run row, staging and arguments (R1, R3)

- [x] **Who:** builder
- **Files:** `xtask/src/targets.rs`, `xtask/src/image.rs`, `xtask/src/doctor.rs`
- **Test first:** in `image.rs` tests: `qemu_args` for x86_64 is exactly `COMMON`, `-M q35 -cpu qemu64 -smp 1`, the pflash drive, the `fat:<dir>` drive, with none of `-bios -kernel -device -accel -serial -gdb -s`; the staging function leaves exactly `EFI/BOOT/BOOTX64.EFI`, `EFI/BOOT/limine.conf`, `kernel` (a stale extra file in a pre-existing dir is gone); `limine.conf` text equals spec §4.3; the load-address test (existing `load_address_equals_the_link_script_origin`) covers x86_64 and parses a 16-digit address; marker is `image at 0xffffffff80200000` (format with `{:#018x}` for this row, the other rows keep `{:#010x}`; use `{:#x}` padded to the row's width via a `marker_width` or by formatting the number as `{:#x}`, builder's choice, riscv and aarch64 tests must stay green); `unbuilt_architectures_name_their_issue` and `runnable_exactly_when_the_table_has_run_facts` updated (x86_64 now runnable). Expected failure: the table has no x86_64 row.
- **Change:** `RunFacts` gains `boot: Boot { Kernel, LimineUefi }`; x86_64 row per spec §4.1; `image.rs` `run` stages the volume for `LimineUefi` (needs `target/limine/BOOTX64.EFI`, else error "run `! cargo xtask fetch-limine`"), finds `edk2-x86_64-code.fd` through a function extracted from `check_firmware` in `doctor.rs` (same `-L help` search), and builds the argument list; `facts()` loses the "comes with #114" message. The link-script path for x86_64 is `crates/kernel-image/link/x86_64.ld` (the file arrives in step 3; `build_args` stays unchanged except for a static-relocation flag if step 4 shows a PIE).
- **Verify:** `cargo xtask test` passes; `cargo xtask ci --quick` passes (the load-address test needs the link script, so create an empty-but-valid `. = 0xffffffff80200000;` placeholder only if step 3 is not yet in; otherwise order stands: step 3 precedes the full run).
- **Commit:** `feat(xtask): run facts, staging and QEMU arguments for x86_64 (#114)`

### Step 2: `fetch-limine` (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/limine.rs` (new), `xtask/src/main.rs`, `xtask/src/refs.rs` (only to make `place`, `curl_args` and the digest helper reachable, no copying)
- **Test first:** unit tests with a fake downloader (as `refs` does): a download with the wrong digest fails and the file is deleted; a right one extracts only `BOOTX64.EFI` into a fresh empty directory (use a tiny `tar` fixture built in the test); a missing member is an error; the command parses (`fetch-limine`, rejects flags); a test that `build`, `run`, `test` and `ci` code paths never reference `limine::fetch` (grep-style test over the dispatch, or structural: only `Command::FetchLimine` calls it). Constant `LIMINE_SHA256 = "d799cc87cf633ee25911a6c521b57700c01046443e5bc63e7e58fd84f21f2d4f"`, URL `https://github.com/Limine-Bootloader/Limine/releases/download/v12.11.2/limine-binary.tar.gz`. Expected failure: no module.
- **Change:** as spec §4.1. Extraction runs host `tar` with the member path found by listing (`tar -tzf`), never extracting other members; the member path is not assumed (spec §10).
- **Verify:** `cargo xtask test`; `cargo xtask ci --quick`. No real download in this step.
- **Commit:** `feat(xtask): add fetch-limine with a pinned checksum (#114)`

### Step 3: the image (R5, R6, R7, R8, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/link/x86_64.ld` (new), `crates/kernel-image/src/{entry,boot,panic}.rs`, `crates/kernel-image/Cargo.toml` (comment), `crates/hw/src/x86_64.rs`, `crates/kernel/src/report.rs` (doc comment only), crate READMEs
- **Test first:** host tests where possible: `hw::x86_64` poll-bound logic behind a small pure function (as `aarch64` does for its bound), and the existing `report` tests with a failing writer; the build `cargo xtask build --arch x86_64` fails first (no linker script). `llvm-readobj`/`objdump` evidence is step 4.
- **Change:** as spec §4.2: link script, `.limine_requests` tag (UnsafeCell wrapper, RW segment), stub, `rust_entry(0, 0)`, `console()/park()/ARCH/image_start()` for x86_64, COM1 driver, drop the `cfg(any(..))` guards and spin fallbacks, keep `check-unsafe` approved list unchanged, update the stale "eight digits" doc in `report.rs`, update `boot-panic` comment.
- **Verify:** `cargo xtask build --arch x86_64` exits 0; `cargo xtask build --arch aarch64` and `--arch riscv64` too; `cargo xtask check-unsafe`; `cargo xtask ci --quick`.
- **Commit:** `feat(kernel-image): boot x86_64 through Limine with COM1 output (#114)`

### Step 4: measured boots (R1, R2, R5, R7, R10, R11)

- [x] **Who:** main session
- **Files:** `log.md`; any xtask amendment the runs force (a builder fix step, then logged)
- **Test first:** the failing evidence is the boot itself; before it, ask the maintainer to run `! cargo xtask fetch-limine` and log its output and the archive's member list.
- **Change:** announce, then run `cargo xtask run --arch x86_64`, `--panic`, record output; `llvm-readobj --elf-output-style=GNU -lhs` and the FP search (spec §4.4) on the ELF; regression: `run` and `run --panic` on riscv64 and aarch64. Failures follow spec §4.6 (stop and ask) or a measured fix.
- **Verify:** the five outputs in `log.md` naming the commit (specs-4); FP count 0; ELF is `ET_EXEC`, no `PT_DYNAMIC`, no W+X segment, entry `_start`.
- **Commit:** `docs: log the x86_64 boot measurements (#114)`

### Step 5: documents (R11)

- [x] **Who:** main session
- **Files:** `xtask/README.md`, `crates/kernel-image/README.md`, `crates/hw/README.md`, `reference/README.md` if needed, `docs/adr/0005-boot-path-and-toolchain.md` (decisions 6 to 9 and Consequences bullet), `docs/adr/0010-crate-and-workspace-layout.md` (open row), `docs/chunks/020-xtask-build-run-riscv64-boot/spec.md` §4.5 (amendment note for x86_64)
- **Test first:** `cargo xtask check-docs` and `typos` stay green; `git grep` for "comes with #114" and "arrives with #114" finds the stale text before, none after.
- **Verify:** `cargo xtask ci` exit 0; Done-when checklist of the spec ticked.
- **Commit:** `docs: record the x86_64 Limine boot in the ADRs and READMEs (#114)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when list.

## 4. Lessons

xtask-14, xtask-15, xtask-10, xtask-3, xtask-4, xtask-5, xtask-6, xtask-8, xtask-13, specs-9, specs-6, specs-1, specs-2, specs-4, docs-8, docs-4, docs-2: followed (marker line end, table-derived runnable check, escaped output, evidence naming the commit, a non-empty `.bss` or a logged reason).

## 5. Deviations

- Step 1: `run_facts` keeps its `Option` return (every arch has a row; a future one may not), under `#[expect(clippy::unnecessary_wraps)]`. `unbuilt_architectures_name_their_issue` became `every_architecture_is_runnable`. `limine.conf` indentation is the builder's choice, pinned by a test. `crates/kernel-image/link/x86_64.ld` is a placeholder until step 3.
- Step 3: `xtask/src/image.rs` `build_args` gained `-C relocation-model=static` for x86_64 (rustc links `x86_64-unknown-none` as a static PIE by default; the plan allowed this flag, spec §4.1). It was done in step 3's builder session with a test, not in step 4.
- Step 4: the first run showed QEMU rejects the plain `fat:` drive; a builder fix (commit c87fff9) changed it to `if=virtio,readonly=on` and spec §4.1 was amended, as spec §4.1 allowed. No stop-and-ask: EDK2 and Limine accepted the volume.
- Step 5: `_typos.toml` gained `THR` and `THRE` (16550 register names); `CHANGELOG.md` and `docs/chunks/020-*/spec.md` §4.5 (an amendment note) were edited too. `reference/README.md` needed no change.
- Review (stage 5): the guard test for R4 grew from a `limine::run` grep to a recursive scan of every module for the module path, the `FetchLimine` variant and the `"fetch-limine"` string, with exact exempt lines; `fetch-limine` refuses a symlinked `target` or `target/limine`; `require_limine` checks the archive digest; `drive_path` refuses `,` and `:`; the marker uses the banner's format. Details in `log.md`.
