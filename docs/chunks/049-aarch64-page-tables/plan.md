# 049 plan: aarch64 page tables

- **Status:** Historical: executed in PR #316 (2026-12-30); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Safe logic first, host-tested (steps 1 and 2), then the boot in three stages: high half on early tables, final tables, user mode. `--entry` on aarch64 is broken between steps 3 and 5 (the early tables give EL0 nothing); say so in step 3's commit body. x86_64 and riscv64 behaviour never changes.

Rules for every builder step: register, descriptor and barrier facts come from `reference/text/arm-arm.txt` (DDI 0487 M.d; sections in spec §6) and are cited in the comment. Every `unsafe` block has a `SAFETY` comment. One `cargo xtask run` per architecture at a time (xtask-27). Run `cargo xtask ci --quick` before reporting.

One reading of spec §4.5, so the `UpperHalf` line of §3 can appear: aarch64 `ActiveTables::map` returns `NotUser` for any request with `perms.user == false`; a user request at a high address goes to `Mapper::map`, which returns `UpperHalf`.

## 2. Steps

### Step 1: entry formats in `kernel::mem::paging` (R4)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/paging.rs` (may become `paging/{mod,x86_64,aarch64}.rs`)
- **Test first:** aarch64-format tests, one per `MapError` in spec 033's order with the tables unchanged, one call that fails two checks, `map` then `translate` for each permission set, the descriptor bits (`AF`, `AP[2:1]`, `PXN`, `UXN`, attribute index), high and low roots from one allocator, a device mapping. They fail to compile.
- **Change:** `trait Format` (address checks, root count and choice, table and leaf encode and decode); `pub struct X86_64`, `pub struct Aarch64`; `Mapper<M, const FRAMES: usize, F: Format = X86_64>`, so x86_64 callers are unchanged. `root()` stays x86_64's; aarch64 has `low_root()` and `high_root()`. `map_device(virt, phys, perms)` exists for `Aarch64` only; `map` can never produce Device memory. `PhysOutOfRange` at bit 48 (aarch64), 52 (x86_64). `Display` texts that name x86_64 become neutral.
- **Verify:** `cargo xtask test` passes with no existing x86_64 test edited.
- **Commit:** `feat(kernel): add the aarch64 table format to the mapper (#292)`

### Step 2: aarch64 layout, kernel map and user-only rule (R2, R3, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/layout.rs` (new), `mem/mod.rs`, `mem/image.rs`
- **Test first:** build the map over a `Vec` table memory with sample image spans, then translate **every** page of RAM and the UART: permissions as spec §4.3's table, none writable and executable, the guard page `None`, the low root empty. Count pages from the RAM size, not from the builder's ranges (kernel-5). `user_only` refuses each non-user bit pattern.
- **Change:** `KERNEL_OFFSET`, `RAM_BASE`, `RAM_SIZE` (256 MiB), `UART_PHYS`; `phys_to_virt` and `virt_to_phys`, the only conversions (no other code adds or subtracts `KERNEL_OFFSET`); `struct ImageSpans { text, rodata, user_text, data, guard }`; `map_kernel(&mut Mapper<_, _, _>, &ImageSpans) -> Result<(), (u64, MapError)>`; `user_only(perms) -> bool` in `image.rs`.
- **Verify:** `cargo xtask test`.
- **Commit:** `feat(kernel): describe the aarch64 kernel map (#292)`

### Step 3: run in the high half on early tables (R1, R7)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/link/aarch64.ld`, `src/entry/start.rs`, `src/entry/arch.rs`, `crates/hw/src/aarch64.rs` (UART address), `xtask/src/targets.rs`, `xtask/src/image.rs` and its tests
- **Test first:** set the aarch64 `load_address` to `0xffff000040200000`; `load_address_equals_the_link_script_origin` fails.
- **Change:** link at `KERNEL_OFFSET + 0x4020_0000` with `AT()` physical load addresses; page-aligned `.text`, `.rodata`, `.user_text`, `.data`; guard page, then a 16 KiB stack aligned to 32 KiB (`__stack_bottom`, `__stack_top`). Stub as spec §4.2, entered at a physical symbol. **Measure** how QEMU treats `e_entry` and where the devicetree lands, and log both (specs-9: also read the `.bss` size from the ELF). The stub comment in `start.rs` is rewritten.
- **Verify:** `cargo xtask run --arch aarch64`, `--panic` and `--fault` pass, each also with `--release`; the banner says `image at 0xffff000040200000`.
- **Commit:** `feat(kernel-image): boot aarch64 in the high half (#292)`

### Step 4: final tables and `--paging` (R2, R3, R5, R9)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs`, `crates/kernel-image/src/entry.rs`, `entry/paging_aarch64.rs` (new), `boot.rs`, `boot/paging_checks_aarch64.rs` (new), `xtask/src/{targets,image}.rs`
- **Test first:** `xtask` verdict tests for the aarch64 log below, one per removed line, and `--paging` now parsing for aarch64; they fail.
- **Change:** `hw`: table memory over the arena through `phys_to_virt`; `unsafe fn switch_tables(high_root, low_root)` with break-before-make run from the identity map (spec §4.3), neither `nomem` nor touching the stack (kernel-2). Image: build in **every** scenario after `install_traps`, `mm: FAIL <what>` then `mm: stopped` on error; a safe `ActiveTables` with `map`, `translate`, `alloc_frame` as on x86_64, plus the `NotUser` refusal, checking its own inputs (kernel-4). `TTBR0` gets an empty table. `--paging` lines, in order:
  `mm: arena phys=0x.. frames=255`, `mm: tables switched ttbr1=0x..`, `mm: direct map 0xffff00004ffff000 read back 0xa5a5a5a5a5a5a5a5`, `mm: guard page 0x.. unmapped`, `mm: user page 0x0000000040000000 -> 0x.. read back 0xa5a5a5a5a5a5a5a5`, `mm: refused 0xffff000000000000 UpperHalf`, `mm: refused 0x.. TableFrame`, `mm: refused 0x.. NotUser`, `mm: refused 0x.. ImageFrame user=true w=.. x=..` (one per permission bit pattern of kernel-7), `mm: all checks passed`.
- **Verify:** `cargo xtask run --arch aarch64 --paging` passes, dev and `--release`; normal, `--panic`, `--fault` still pass; x86_64 `--paging` unchanged.
- **Commit:** `feat(kernel-image): switch aarch64 to the final page tables (#292)`

### Step 5: user mode from its own pages (R6)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs` (test program into `.user_text`), `crates/kernel/src/call.rs`, `crates/kernel-image/src/boot/user_mode.rs`, `trap.rs` if needed, `xtask/src/{targets,image}.rs`
- **Test first:** host test that an `Aarch64Frame` passing `CALL_DONE` prints `entry: guest verdict pass`, `entry: user fault next` and resumes, with no slow-call stage; `xtask` verdict tests for the aarch64 fault form (missing report, `entry: stopped` present, wrong `addr`, report not from EL0). They fail.
- **Change:** `STOP_AFTER_DONE` false for aarch64; the slow call and return-path checks move to their own constant, x86_64 only. The program is position-independent, takes no kernel symbol's address, uses `USER_CODE_ENTRY` and `USER_STACK` / `USER_STACK_TOP` (the data frame), and after `CALL_DONE` loads from the image start given as a constant. Image maps both through `ActiveTables`, then `tlbi`. Set aarch64 `entry_ends_in_fault`; `entry_fault_verdict` takes its lines, report head and lower-EL evidence from the architecture table (xtask-15).
- **Verify:** `cargo xtask run --arch aarch64 --entry` passes, dev and `--release`; `--entry` on x86_64 and riscv64 unchanged.
- **Commit:** `feat(kernel-image): run the aarch64 user program from user pages (#292)`

### Step 6: stack bounds check (R9)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs`
- **Test first:** add temporary unbounded recursion to the `fault` scenario and run it **before** the change; log what happens.
- **Change:** in every vector, after `sub sp`, test that `sp` is inside the stack (the 32 KiB alignment makes it one bit) without losing a register, else `wfi` for ever; each entry stays within 0x80 bytes.
- **Verify:** the same temporary run now parks; read `.bss` or a canary at the guard's lower side to show nothing below the stack was written, and log the command and result (specs-2). Remove the temporary code; `--fault` and `--entry` pass.
- **Commit:** `fix(hw): park on an aarch64 kernel stack overflow (#292)`

### Step 7: CI and documentation (R5, R7, R8)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml`, READMEs of `crates/kernel`, `hw`, `kernel-image`, `xtask`, `book/src/memory.md`, `boot.md`, `running.md`
- **Test first:** `grep -rn -E 'MMU (stays )?off|SCTLR_EL1.M|x86_64 only' book/src crates xtask .github` lists the stale statements (docs-10).
- **Change:** the two `--paging` steps run for `matrix.arch != 'riscv64'`; fix each stale statement.
- **Verify:** `cargo xtask check-docs`, `check-workflows`; the grep's remaining hits are all still true.
- **Commit:** `docs: describe aarch64 paging and run it in CI (#292)`

### Step 8: clear the registers on user entry (R10)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs`
- **Test first:** none on the host: the change is assembly inside `enter_user`, checked by review (spec §8).
- **Change:** zero `x0` to `x30` after the system registers and `sp` are set, directly before `eret`; correct the `SAFETY` doc.
- **Verify:** `cargo xtask run --arch aarch64 --entry`, dev and `--release`.
- **Commit:** `fix(hw): clear the registers before entering EL0 (#292)`

## 3. Final verification

`cargo xtask ci`; every boot command of the CI `boot` job on all three architectures; spec §9.

## 4. Lessons

- kernel-1: followed (no new atomic read-modify-write; the stub runs before the MMU).
- kernel-2, kernel-4, kernel-7: followed (step 4). kernel-5: followed (step 2). kernel-9: followed.
- specs-1: followed (step 7's grep names its paths). specs-6: followed. specs-9: followed (step 3).
- xtask-6, xtask-15: followed (steps 4 and 5).
- docs-9, docs-10: followed (step 7).

## 5. Deviations

- Step 1: the aarch64 constructor is `new_aarch64`, since a second `new` would make existing `Mapper::new` calls ambiguous. `map_device` refuses a user or executable page with a new `MapError::DeviceAccess`, checked after `WriteExecute`; `map` is unchanged. `paging::MAIR_EL1` holds the value step 3's stub writes.
- Step 4: the tables are switched before the banner, so a failure shows in every scenario's log. The `ImageFrame` line is printed once per `(write, execute)` pattern. The `.user_text` checks run only from step 5, when the section is filled. Step 5 also corrects the `SAFETY` comment on `Arena`'s `Sync` in `entry/arena.rs`, which names only the x86_64 accessors.
- Step 5: `boot.rs` and `entry/arch.rs` also changed, since `kmain` owns `ActiveTables` and `enter_user` takes no arguments (kernel-4). `entry_ends_in_fault` became `Option<EntryFault>`, and two tests of the old behaviour were updated.
- Step 8 was added after step 5 by the spec amendment of 2026-12-30 (R10). It runs before step 6.
- Review: a second spec amendment (R11) added the `NotRam` refusal of non-RAM frames and its `--paging` line.
- Step 6: the temporary recursion went in `kernel-image/src/boot.rs` and was removed. The check holds `x0` in `TPIDR_EL1`, so later per-CPU code must not use that register without changing the vectors. An `sp` 16 to 32 KiB below the stack passes the one-bit test; only a frame larger than the 4 KiB guard can get there.
