# 050 plan: riscv64 page tables

- **Status:** Historical: executed in PR #323 (2026-12-30); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Safe logic first, host-tested (steps 1 and 2), with aarch64 moved onto the shared code before riscv64 uses it. Then the boot in three stages: high half on early tables, final tables, user mode. `--entry` on riscv64 is broken between steps 3 and 5 (the early tables give U-mode nothing); say so in step 3's commit body.

Rules for every builder step: register, PTE and fence facts come from `reference/text/riscv-isa-manual.txt` and are cited in the comment by section. Every `unsafe` block has a `SAFETY` comment. One `cargo xtask run` per architecture at a time (xtask-27). No existing aarch64 or x86_64 output line changes. Run `cargo xtask ci --quick` before reporting.

## 2. Steps

### Step 1: riscv64 entry format (R4)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/paging.rs`, `paging/riscv64.rs` (new)
- **Test first:** riscv64-format tests as the aarch64 ones: one per `MapError` in order with tables unchanged, a call that fails two checks, `map` then `translate` per permission set, the PTE bits (`V R W X U G A D`, PPN at bits 53:10), one root for both halves, 3 levels, `W` without `R` absent, a large leaf refused. They fail to compile.
- **Change:** `Format` gains `const LEVELS: usize`; `map`, `leaf_present` and `translate` walk that many, with the leaf at the last (x86_64, aarch64: 4). `pub struct Riscv64`; `Mapper::new_riscv64`, `root()`, `map_device` (same bits as `map` for this format). `G` on every non-user leaf, `A` on every leaf, `D` when writable. No existing test edited.
- **Verify:** `cargo xtask test`.
- **Commit:** `feat(kernel): add the riscv64 Sv39 format to the mapper (#293)`

### Step 2: share the layout, policy and self-check; move aarch64 onto them (R2, R3, R5, R10)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/{layout,image,mod}.rs`, `crates/kernel-image/src/entry/paging_aarch64.rs`, `boot/paging_checks_aarch64.rs`, `boot/user_mode.rs` as needed
- **Test first:** for a riscv64 layout value, the every-page test of 049 step 2 (count from the RAM size, kernel-5): no page below `0x8020_0000` mapped, guard unmapped, UART mapped, no low-half page, none writable and executable. Policy tests in refusal order (`NotUser`, `NotRam`, `TableFrame`, `ImageFrame`), one per permission bit pattern (kernel-7). Self-check tests with one wrong page each. They fail to compile.
- **Change:** `pub struct Layout` (offset, RAM start and end, mapped-from address, device pages) with `AARCH64` and `RISCV64` values; `phys_to_virt`, `virt_to_phys`, `in_ram`, `map_kernel` as methods, still the only conversions; `check_kernel_map` (the body of aarch64's `check` less the two running-address tests); a `UserMapPolicy` function returning the refusal. aarch64 uses them.
- **Verify:** `cargo xtask test`; `cargo xtask run --arch aarch64 --paging` and `--entry` pass, dev and `--release`.
- **Commit:** `refactor(kernel): share the direct-map layout and mapping policy (#293)`

### Step 3: run in the high half on early tables (R1, R9, R10)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/link/riscv64.ld`, `src/entry/start.rs`, `src/entry/arch.rs`, `crates/hw/src/riscv64.rs` (UART address), `xtask/src/{targets,image}.rs` and tests
- **Test first:** set the riscv64 `load_address` to `0xffffffc080200000`; `load_address_equals_the_link_script_origin` fails. Change the `--fault` verdict tests to cause 13, `load page fault`.
- **Change:** as `aarch64.ld`: page-aligned `.text`, `.rodata`, `.user_text`, `.data`, a guard page, a 16 KiB stack aligned to 32 KiB, `AT()` physical load addresses, entry point the physical `_start`. Stub as spec §4.2. **Measure** the entry QEMU jumps to and read the `.bss` size from the ELF (specs-9); log both.
- **Verify:** `cargo xtask run --arch riscv64`, `--panic`, `--fault`, `--hext`, `--hext --no-h`, each dev and `--release`; the banner says the high image address.
- **Commit:** `feat(kernel-image): boot riscv64 in the high half (#293)`

### Step 4: final tables and `--paging` (R2, R3, R5, R6, R8, R9)

- [x] **Who:** builder
- **Files:** `crates/hw/src/riscv64.rs`, `crates/kernel-image/src/entry.rs`, `entry/paging_aarch64.rs` -> `entry/paging_high.rs`, `boot.rs`, `boot/paging_checks_aarch64.rs` -> `boot/paging_checks_high.rs`, `xtask/src/{targets,image}.rs`
- **Test first:** `xtask` verdict tests for the riscv64 lines, one per removed line, and `--paging` parsing for riscv64; they fail.
- **Change:** `hw`: `ArenaTables` through the direct map, `publish` = `sfence.vma x0, x0`; `publish_table_writes`; `unsafe fn switch_tables(root)` with `sfence.vma` before and after, not `nomem` (kernel-2); `sstatus()` read. Image: the two aarch64 files become one each for both architectures, per-architecture facts behind `cfg`. riscv64 adds these lines: `mm: tables switched satp=0x..`, `mm: refused <firmware frame> NotRam` (probe `0x8000_0000`), `mm: sstatus SUM clear`; its user-page line has no `read back` (spec §4.6).
- **Verify:** `--paging` passes on riscv64 and aarch64, dev and `--release`; riscv64 normal, `--panic`, `--fault`, `--hext` still pass.
- **Commit:** `feat(kernel-image): switch riscv64 to the final page tables (#293)`

### Step 5: user mode from its own pages (R7)

- [x] **Who:** builder
- **Files:** `crates/hw/src/riscv64.rs` (test program into `.user_text`, `enter_user`), `crates/kernel/src/call.rs`, `crates/kernel-image/src/boot/user_mode.rs`, `entry/arch.rs`, `trap.rs` if needed, `xtask/src/{targets,image}.rs`
- **Test first:** host test that a `Riscv64Frame` passing `CALL_DONE` prints the verdict, `entry: user fault next` and resumes (update the `STOP_AFTER_DONE` assertion at `call.rs`); `xtask` verdict tests for the riscv64 fault form (missing report, `entry: stopped` present, wrong address, report from S-mode). They fail.
- **Change:** as 049 step 5. The program takes no kernel symbol's address (today it loads `hw_test_user_stack_top`); `enter_user()` takes no arguments, keeps `sie` zero (kernel-6), zeroes `x1` to `x31` except `sp`, then `sret`. It loads from the image start given as a constant. riscv64 `EntryFault` with cause 13; which report field shows U-mode is measured and logged.
- **Verify:** `--entry` passes on riscv64, dev and `--release`; aarch64 and x86_64 `--entry` unchanged.
- **Commit:** `feat(kernel-image): run the riscv64 user program from user pages (#293)`

### Step 6: stack bounds check (R8)

- [x] **Who:** builder
- **Files:** `crates/hw/src/riscv64.rs`
- **Test first:** temporary unbounded recursion in the `fault` scenario, run **before** the change; log what happens.
- **Change:** on the S-mode path of the stub, before any store to the frame, test that the frame lies in the stack without losing a register, else `wfi` for ever. Rewrite the stub comment's note on the two `sscratch` windows (spec §4.6).
- **Verify:** the same temporary run parks; show nothing below the stack was written, and log command and result (specs-2). Remove the temporary code; `--fault` and `--entry` pass.
- **Commit:** `fix(hw): park on a riscv64 kernel stack overflow (#293)`

### Step 7: CI and documentation (R6, R10, R11)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`, READMEs of `crates/kernel`, `hw`, `kernel-image`, `xtask`, `book/src/{memory,boot,running,index}.md`, `CONTRIBUTING.md`, `SECURITY.md`
- **Test first:** `grep -rn -E "MMU|satp|riscv64 boots|!= 'riscv64'|x86_64 and aarch64" book/src crates xtask .github CONTRIBUTING.md SECURITY.md README.md` lists the stale statements (docs-10).
- **Change:** drop the two `if: matrix.arch != 'riscv64'`; fix each stale statement.
- **Verify:** `cargo xtask check-docs`, `check-workflows`, `typos`; the grep's remaining hits are true.
- **Commit:** `docs: describe riscv64 paging and run it in CI (#293)`

## 3. Final verification

`cargo xtask ci`; every boot command of the CI `boot` job on all three architectures; spec §9.

## 4. Lessons

- kernel-1: followed (no new atomic read-modify-write).
- kernel-2 (steps 3, 4), kernel-3 (step 6, the nested-report guard is unchanged), kernel-4 (step 4), kernel-5, kernel-7 (step 2), kernel-6 (step 5), kernel-9, kernel-10 (step 1, 4): followed.
- kernel-8: followed (step 6 looks at every trap that can arrive during the two windows).
- specs-2, specs-9: followed (steps 3, 6). specs-6, specs-12: followed.
- xtask-6, xtask-15, xtask-27: followed (steps 3 to 5).
- docs-4, docs-8, docs-9, docs-10: followed (step 7; ADR 0014's index entry is already Accepted).

## 5. Deviations

- Step 1 also touched `paging/aarch64.rs` and `paging/x86_64.rs`: one `LEVELS = 4` line each, which the trait constant requires.
- Step 2 kept the free `phys_to_virt` and `virt_to_phys` as aarch64-only delegates to `AARCH64`, since `hw/aarch64.rs` (not in the step) uses them in constants. The review fix removed them.
- Step 4 also edited comments in `entry/arena.rs` and `boot/paging_checks.rs` that the step made false, added `hw::riscv64::satp()` for the switch line, and changed `xtask` tests so riscv64 waits for `mm: stopped` in every mode.
- Step 5 also changed `boot.rs` (the `entry` scenario takes the tables on riscv64). `CallFrame::STOP_AFTER_DONE` is now false on all three frames and is left in place.
- Step 7 also edited `book/src/privilege.md`, which its file list does not name.
- Step 6 tested one address bit, which did not meet spec §4.6; the review fix made the stack check exact.
