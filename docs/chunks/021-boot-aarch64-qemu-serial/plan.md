# 021 plan: boot aarch64 under QEMU with serial output and a panic handler

- **Status:** Historical: executed in PR #130 (2026-12-15); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

Keep it short: a plan records the decisions a builder cannot make alone (files, names, signatures, the tests that prove each step). It does not restate the spec.

## 1. Approach

The riscv64 refactor first (no behaviour change), then the aarch64 image, then the `xtask` row, then the only steps that start QEMU, then documents. `cargo xtask ci --quick` stays green at every commit. No step before 5 starts QEMU; steps 5 and 6 are announced in the session first and run only after `ci --quick` passes (chunk 020's rule).

Choices the spec leaves to implementation:

- **`entry.rs` API.** Per architecture, `pub(crate) const ARCH: &str` ("riscv64", "aarch64"), `pub(crate) fn console() -> impl core::fmt::Write`, `pub(crate) fn park() -> !` (a loop over `hw::<arch>::wait_for_interrupt()`), and the shared `image_start()`. `boot.rs` and `panic.rs` call only these under `cfg(any(target_arch = "aarch64", target_arch = "riscv64"))`; the complement keeps today's spin code. `rust_entry(hartid: usize, dtb: usize) -> !` has the same signature on both.
- **aarch64 stub shape.** `mrs x9, CurrentEL; lsr x9, x9, #2; cmp x9, #1; b.ne <park>`; `mov x1, x0` (`x0` passed on unread); `mrs x0, mpidr_el1; and x0, x0, #0xff` (hart); `adrp`/`add` for `__stack_top`, then `mov sp`; clear `.bss` with 8-byte `str xzr` stores; `b rust_entry`. The park label is `wfe; b .`. The header comment lists what the stub does not set up (spec §4.2).
- **PL011** in `hw::aarch64`: `pub struct Uart(())`, `pub unsafe fn new() -> Uart`, `pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error>` using `kernel::poll::poll_until(1_000_000, ..)` on `UARTFR` (`0x0900_0000 + 0x18`, bit 5 clear), then a volatile byte write to `0x0900_0000`; `impl fmt::Write`; `pub fn wait_for_interrupt()` (`wfi`). Constants named, each with a doc comment; the base is a `const`, not an argument (spikes-10).
- **xtask** changes stay in `targets.rs` (the aarch64 `RunFacts`) and `image.rs` (`facts` and tests); the tests are table-driven over the runnable architectures where they can be (xtask-15).

## 2. Steps

### Step 1: `console()` and `park()` in `entry`, riscv64 only (R9, R7)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/src/{entry,boot,panic}.rs`
- **Test first:** none beyond the build: this is a refactor with no behaviour change. The check that can fail is `cargo xtask clippy` (all triples, `--all-features`) and `cargo xtask check-unsafe`; the boot regression is step 5.
- **Change:** rename `uart()` to `console()` returning `impl core::fmt::Write`; add `ARCH` and `park()`; `boot.rs` and `panic.rs` use them under the `any(aarch64, riscv64)` gate, spin fallbacks under the complement. Nothing aarch64 is added yet, so the gate's aarch64 arm cannot compile: gate on `target_arch = "riscv64"` alone here and widen it in step 3.
- **Verify:** `cargo xtask ci --quick`; `git grep -n 'uart()' crates/kernel-image` prints nothing.
- **Commit:** `refactor(kernel-image): console and park per architecture in entry (#113)`

### Step 2: the PL011 in `hw::aarch64` (R7, R8)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs`, `crates/hw/README.md`
- **Test first:** `cargo clippy -p hw --target aarch64-unknown-none-softfloat --all-features` with a throwaway call of `hw::aarch64::Uart` in `kernel-image`'s aarch64 path fails to resolve it; record that, remove the call. (MMIO is not host-tested; the bounded wait is `poll_until`'s, tested in `kernel`.)
- **Change:** as §1; every `unsafe` carries `SAFETY`; `Uart::new`'s `# Safety` names the `virt` machine contract.
- **Verify:** `cargo xtask clippy`; `cargo xtask check-unsafe`.
- **Commit:** `feat(hw): PL011 write driver for the aarch64 virt machine (#113)`

### Step 3: the aarch64 image: link script, entry stub, `kmain` (R4 image half, R5, R7, R8)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/link/aarch64.ld` (new), `crates/kernel-image/src/{entry,boot,panic}.rs`, `crates/kernel-image/Cargo.toml` (the `boot-panic` comment), `crates/kernel-image/README.md`
- **Test first:** `cargo rustc -p kernel-image --target aarch64-unknown-none-softfloat -- -C link-arg=-T$PWD/crates/kernel-image/link/aarch64.ld` fails (no script); then, with the spin stub linked by a minimal script, `llvm-readobj --elf-output-style=GNU -lh` shows no `LOAD` at `0x40200000`; record, then make it pass.
- **Change:** link script as spec §4.2 (written fresh in the layout of `riscv64.ld`, ADR 0001; `0x4020_0000`, 16 KiB NOLOAD `.stack`, the five symbols); the stub and `rust_entry` as §1 above under `cfg(target_arch = "aarch64")`; `console()`, `park()`, `ARCH` for aarch64; widen step 1's gate to `any(aarch64, riscv64)`; `kmain` prints `kernel::report::banner(entry::ARCH, hart, image_start(), ..)`.
- **Verify:** `cargo xtask ci --quick`; `cargo rustc -p kernel-image --target aarch64-unknown-none-softfloat --features boot-panic -- -C link-arg=-T$PWD/crates/kernel-image/link/aarch64.ld`, then `llvm-readobj -lhs` shows one `LOAD` at `0x40200000` and entry equal to `_start`; paste it. No QEMU.
- **Commit:** `feat(kernel-image): aarch64 entry, PL011 console and panic handler, linked at 0x40200000 (#113)`

### Step 4: `xtask` knows the aarch64 image (R1, R3, R4)

- [x] **Who:** builder
- **Files:** `xtask/src/targets.rs`, `xtask/src/image.rs`, `xtask/README.md`
- **Test first:** change the existing tests so they fail first: `unbuilt_architectures_name_their_issue` and `runnable_exactly_when_the_table_has_run_facts` (aarch64 now runnable, x86_64 still names #114); an aarch64 `qemu_args` test equal to `COMMON` then `-M virt,gic-version=3 -cpu cortex-a72 -smp 1 -kernel <elf>` and none of the excluded flags (extend the exclusion test over every runnable architecture); `marker` for aarch64 is `image at 0x40200000`; a table-driven test that for each runnable architecture the `. = 0x...` address in `crates/kernel-image/link/<arch>.ld` equals `load_address` (read from the repository root via `CARGO_MANIFEST_DIR/..`). Mutations named in each test: a wrong load address, `-cpu` dropped, `-bios default` copied from riscv64, the excluded-flag test only run for riscv64. Run `cargo nextest run -p xtask image targets` first and see them fail (xtask-6).
- **Change:** the aarch64 `RunFacts` row; `facts` loses the aarch64 arm.
- **Verify:** `cargo nextest run -p xtask`; `cargo xtask build --arch aarch64` exits 0 and prints `target/aarch64-unknown-none-softfloat/debug/kernel-image`; `cargo xtask ci --quick`. No QEMU.
- **Commit:** `feat(xtask): build and run the aarch64 image (#113)`

### Step 5: first boots, FP check and layout (R1, R2, R4, R6, R9)

- [x] **Who:** main session announces, then builder runs
- **Files:** `docs/chunks/021-boot-aarch64-qemu-serial/log.toml`
- **Test first:** none to write; each run is the evidence, whatever it shows.
- **Change:** after `cargo xtask ci --quick` passes and the announcement, run once each: `cargo xtask run --arch aarch64`, `... --panic`, then `cargo xtask run --arch riscv64` and `... --panic` (R9). Log, naming the commit they ran on (specs-4, docs-4: full hash): the serial output, exit codes, `llvm-readobj --elf-output-style=GNU -lhs` of the aarch64 ELF (layout, entry, the size of `.bss`; say "clearing unexercised" if empty, specs-9), and the R6 search of `llvm-objdump -d --no-show-raw-insn` on instruction text with its command, output and count. Afterwards `pgrep -lf qemu-system` (say if the sandbox hides it; spikes-1). A non-zero FP count or a failed boot is logged and escalated, not worked around.
- **Verify:** all four runs exit 0; the log holds the output; the FP count is 0.
- **Commit:** `docs: log the first aarch64 boots (#113)`

### Step 6: where `-kernel` places the image (R10)

- [x] **Who:** main session announces, then builder runs
- **Files:** `docs/chunks/021-boot-aarch64-qemu-serial/log.toml` (the experiment edits `crates/kernel-image/link/aarch64.ld` locally and `git checkout`s it afterwards; nothing else is committed)
- **Test first:** none; the observable is which link prints (spec §4.4).
- **Change:** two throwaway links, each VMA `0x4040_0000` with `AT(0x4020_0000)`: (a) `ENTRY(_start)` as usual; (b) `ENTRY` a symbol set to `LOADADDR(.text)`. Boot each through `cargo xtask run --arch aarch64`, no extra flag. Log the edits, readobj of each, the output (or "no output") and the conclusion, naming the commit; confirm `git status` shows the link script restored.
- **Verify:** `git diff --stat` empty for the link script; the log answers the question or says inconclusive.
- **Commit:** `docs: log where -kernel places the aarch64 image (#113)`

### Step 7: documents and ADR annotations (R10)

- [x] **Who:** main session
- **Files:** `docs/adr/0005-boot-path-and-toolchain.md`, `xtask/README.md`, `crates/kernel-image/README.md`, `crates/hw/README.md`, `crates/README.md` if layering text changed
- **Test first:** `git grep -n 'aarch64' ` over the READMEs shows the "still spin" and "#113" statements that must change; they are the failing check (docs-5).
- **Change:** dated aarch64 annotations on ADR 0005 decisions 6 and 7 and the Consequences bullet, citing the log entries (docs-3: grep the log for the output first); decision 7's "the aarch64 answer ... stay open" restated; READMEs say aarch64 boots.
- **Verify:** `cargo xtask check-docs`; `typos` over the chunk folder (docs-4); `git grep -n '#113' xtask/README.md crates` shows no "arrives with".
- **Commit:** `docs: aarch64 boots, annotate ADR 0005 decisions 6 and 7 (#113)`

## 3. Final verification

`cargo xtask ci`, and the spec's Done-when checklist ticked with evidence.

## 4. Lessons

- docs-3, docs-4, docs-5: followed (steps 5 and 7).
- docs-8: n/a, no ADR is accepted here; followed as far as grepping "open" points in ADR 0005 (step 7).
- specs-4: followed (step 5, 6: commit named in each entry).
- specs-6: followed in the grill.
- specs-9: followed (step 5: `.bss` size logged).
- xtask-3, xtask-4: followed by reuse; the runner is unchanged and its tests cover them.
- xtask-6: followed (step 4 names mutations).
- xtask-14: followed by reuse of `build_args`.
- xtask-15: followed (step 4's table-driven test).
- spikes-1: followed (step 5, `pgrep`); spikes-2: followed (the stub's header lists what it does not set up); spikes-3: followed (the log reads the realised machine only where it is claimed); spikes-10: followed (step 2).

## 5. Deviations

- Step 2: the PL011 registers are accessed as 32-bit volatile (`UARTFR` read as `u32`, `UARTDR` written as `u32::from(byte)`), not a byte write as §1 says: the `virt` PL011 registers are 32-bit and the low byte of `UARTDR` is the data.
- Step 4: `facts` keeps an `Arch::Aarch64` arm ("no run facts for aarch64") instead of losing it: the `match` must stay exhaustive; it is unreachable while the table has aarch64 facts.
- Step 5: the main session ran the four boots itself (no builder), each under an external watchdog (see log.md), because the runner caps neither the serial log nor its in-memory channel.
- Step 6: link (b) needed `KEEP(*(.text._start))` and the `LOADADDR` symbol placed after `.text`, and one extra throwaway run of QEMU by hand with `-d in_asm -D <file>` (a flag `xtask run` does not pass) was needed to read where the image ran; the spec's two runs alone were inconclusive.
- Step 3 (review round 1): `entry::ARCH` (`pub(crate) const`) exists beside `console()`, `park()` and `image_start()`; the spec's §4.2 list does not name it.
- Step 3 (review round 1): spec §4.2 and §6 say `x0` is the device-tree address on entry and that the boot checks it. It does not: nothing reads `x0`, and it was measured as 0 for a bare ELF in M0.4 (`-cpu max`), not read back by this image. Likewise the MMU state is presumed, not read back (only EL1 is observed). The spec sentences were amended in place in review round 2 (marked "amended in review"), as specs-6 asks; the stub's comment and ADR 0005's annotation say the same.
- Step 2 (review round 1): the PL011 write is a 32-bit volatile write of the byte; spec §4.2's "volatile byte write" is superseded (see the first bullet).
