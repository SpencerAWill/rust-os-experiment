# 038 plan: Entry path on x86_64: a SYSCALL call into the core

- **Status:** Historical: executed in PR #231 (2026-12-24); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Bottom-up so every step builds and passes host tests: pure `kernel` logic first (descriptors, flags rule, canonical rule, `X86Frame` as a `CallFrame`, the `ResumeFull` outcome), then `hw` (GDT, MSRs, stub, return paths, `enter_user`, test program, `.user_text`), then `kernel-image` (the `map` exemption, features, handler, `kmain`), then `xtask`, then evidence and docs. 036's code is the pattern: read `crates/kernel/src/call.rs`, `crates/kernel/src/trap.rs` (`on_trap`, `Resume`), `crates/hw/src/riscv64.rs` and `aarch64.rs` (resume stubs, `enter_user`, test program) and `crates/kernel-image/src/trap.rs` first. Choices the spec leaves: `VECTOR_SYSCALL` is 256 (`X86Frame.vector` is `u64`); the per-core record is a `#[repr(C)]` static `{ kernel_rsp: u64, user_rsp: u64 }` in `hw::x86_64`, whose address goes to `IA32_KERNEL_GS_BASE`; the test program's check of `rcx` and `r11` is in the guest, the core checks `rip` and `rflags`.

## 2. Steps

### Step 1: user descriptors, flags and canonical rules (R3, R4)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/trap.rs`
- **Test first:** host tests that fail to compile or assert: `gdt_user_data()` and `gdt_user_code()` encodings (DPL 3, code `L` set, data writable; compare with `gdt_kernel_*` differing only in DPL), `SEL_USER_DATA` = 0x1b, `SEL_USER_CODE` = 0x23, `SEL_TSS` = 0x28, `STAR` value constant = `0x0010_0008_0000_0000` and `STAR[63:48] + 8 | 3` = `SEL_USER_DATA`, `+ 16 | 3` = `SEL_USER_CODE` (derive both from `STAR`, not from the constants, kernel-5); `FMASK` constant has exactly `IF DF TF NT AC RF`; `return_flags` on each cleared bit and on `DF|CF|ZF|SF|OF` kept, bit 1 set; `canonical48(rip)` true at 0, `0x7fff_ffff_ffff`, `0xffff_8000_0000_0000`, false at `0x8000_0000_0000` and `0x0001_0000_0000_0000`.
- **Change:** the encoders and constants; `SEL_TSS` moves to 0x28; update the #198 layout test of the GDT (7 slots, TSS at 5 and 6); `return_flags`, `canonical48`, `VECTOR_SYSCALL = 256`, `STAR`/`FMASK` constants.
- **Verify:** `cargo xtask test -p kernel` passes; deliberately swap `RF` for `VM` in `FMASK` and see the test fail (kernel-5), then revert.
- **Commit:** `feat(kernel): x86_64 user descriptors, return-flags and canonical rules (#197)`

### Step 2: X86Frame as a call frame, ResumeFull, the x86_64 test sequence (R1, R2, R4, R5, R8, R11)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/call.rs`, `crates/kernel/src/trap.rs`
- **Test first:** host tests on `X86Frame`: a `VECTOR_SYSCALL` frame dispatches (args from `rdi rsi rdx r10 r8 r9`, number `rax`, results in `rax` and `rdx`, no other field changed, `rip` untouched); vector 14 and a syscall vector with `cs` RPL 0 give `Report`; unknown number gives invalid argument and resumes; `CALL_CHECK` then `CALL_CHECK_SLOW` then `CALL_DONE` returns `Resume`, `ResumeFull`, `Resume` and the hooks are recorded in order (`call_made`, `call_result`, `return_to_domain`); a non-canonical `rip` gives `ResumeFull`; wrong order stops with `entry: FAIL order`; each of `rbx rbp r12 r13 r14 r15` altered gives `entry: FAIL regs <name>`; wrong `rip` gives `pc`; wrong `rflags` gives a new `flags` failure; `CALL_DONE` with mask 0 prints `entry: guest verdict pass` and `entry: user fault next` and resumes on x86_64 but stops on both other frames (existing tests keep passing); guard sequence call, call, fault prints the full report (R11); `on_trap` maps `Resume` to 1 and `ResumeFull` to 2.
- **Change:** `impl CallFrame for X86Frame`; `CallFrame::needs_full_return(&self, number) -> bool` (default false), `STOP_AFTER_DONE` const, `Outcome::ResumeFull`, `Stage::CheckSlow`, `CALL_CHECK_SLOW = 0x7e57_0003`, `Resume` value 2 (`repr(u64)`), the x86_64 `entry: user fault next` line constant; `handle` picks the outcome before `set_results`. Existing aarch64 and riscv64 behaviour unchanged.
- **Verify:** `cargo xtask test -p kernel`; then `cargo xtask ci --quick`.
- **Commit:** `feat(kernel): dispatch SYSCALL frames and choose the full return path (#197)`

### Step 3: hw: GDT, MSRs, entry stub, return paths, enter_user, test program, .user_text (R1 to R4, R6, R10)

- [x] **Who:** builder
- **Files:** `crates/hw/src/x86_64.rs`, `crates/hw/Cargo.toml` (feature `test-entry` already exists; check x86_64 is not excluded), `crates/kernel-image/link/x86_64.ld`
- **Test first:** no host test can run this asm; the failing check is the step-6 live run. Within this step the build is the check (`cargo xtask ci --quick` plus `cargo build -p kernel-image --target x86_64-unknown-none --features boot-entry` as `xtask build` does). Where a pure piece exists (the layout asserts) add `const` asserts: record offsets, `X86Frame` offsets used by the stub, the `.user_text` start and end 4096-aligned (checked in step 4's boot check, kernel-7).
- **Change:** `Handler` returns `kernel::trap::Resume`; GDT of 7 slots from step 1's encoders; `enable_syscall()` writing `EFER.SCE`, `STAR`, `LSTAR`, `FMASK`, `KERNEL_GS_BASE` (called from `install`, so every x86_64 image has it; document in the doc comment); `hw_syscall_entry` per spec §4.2 and the resume tails of §4.3 (`sysretq` for 1, `iretq` for 2, `ss`/`cs` written by the stub, `rcx`/`r11` loaded from the frame's `rip` and `return_flags(rflags)` computed in asm as a mask with the same bits as step 1's constant, asserted equal by a `const` assert); the common exception stub keeps parking if the handler returns; `pub unsafe fn enter_user() -> !` with no arguments reading `USER_CODE_ENTRY` and `USER_STACK_TOP` from consts in `hw` (documented) and a safe wrapper rule per kernel-4 (the only caller is `kmain`); under `test-entry` the program in `.user_text` per spec §4.5, with `pub fn test_user_after_call_offset()`, `test_user_len()`, `.user_text` bounds symbols in the linker script (`__user_text_start`, `__user_text_end`, page-aligned, in the `text` segment). Every `asm!` that touches MSRs or the stack carries a `SAFETY` comment and options that are true (kernel-2).
- **Verify:** `cargo xtask ci --quick`; `llvm-objdump -d` of the `--entry` image shows `sysretq`, `iretq`, `swapgs` exactly where the stub is and `.user_text` page-aligned (`readelf -S`), noted in the log with the commit (specs-2).
- **Commit:** `feat(hw): x86_64 SYSCALL entry, return paths and ring-3 test program (#197)`

### Step 4: kernel-image: the map exemption, features, handler, kmain (R5, R7, R11)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/src/entry.rs`, `trap.rs`, `boot.rs`, `crates/kernel-image/Cargo.toml`
- **Test first:** `ActiveTables::map` tests per permission bit (kernel-7), in the existing test style or, if `map` is not host-testable, by extracting the policy into a pure function in `kernel::mem` with host tests: refused: user mapping of an ordinary image frame; write mapping of `.user_text`; user+write+execute of `.user_text`; executable mapping of the data frame; allowed: user read-execute of `.user_text`, user read-write of the data frame; mutate each condition once and watch a test fail. Add boot checks in `image_frame_checks` (`mm: refused ... ImageFrame`) for the new refusals, so `--paging` fails if a condition is dropped.
- **Change:** the exemption; `ImageTables`, `switch_tables`, `ActiveTables` compiled for `any(boot-paging, boot-entry)`; `boot-entry` unchanged in Cargo (`["hw/test-entry"]`); the x86_64 handler uses `kernel::trap::on_trap` like the other two (shared `handle_call`, generic over `CallFrame`; `GUARD` and the two statics are no longer cfg-limited); `kmain` for x86_64 `boot-entry`: switch tables, map `USER_CODE` and `USER_STACK` (spec §4.6), print `entry: user mode`, set the expected pc, `enter_user()`; yields to `boot-fault` and `boot-panic`; with `boot-paging` the paging sequence runs first.
- **Verify:** `cargo xtask test`; `cargo xtask ci --quick`; the `--all-features` clippy for all three targets (part of ci).
- **Commit:** `feat(kernel-image): map the ring-3 program and enter user mode on x86_64 (#197)`

### Step 5: xtask: run --arch x86_64 --entry (R9)

- [x] **Who:** builder
- **Files:** `xtask/src/` (the run and architecture-table code that has `entry_refusal`), `xtask/README.md`
- **Test first:** unit tests of the verdict on a good log (copied from the real output of step 6 if available, else built from `kernel::trap::report`'s and `kernel::call`'s own strings, a Deviation if the latter, specs-10) and on mutated logs: missing second call line, `entry: FAIL`, `cs` 0x0 in the report, wrong `addr=`, `trap: nested`, lines out of order; the x86_64 refusal test is replaced by an acceptance test; each mutation must fail the verdict (xtask-6).
- **Change:** drop x86_64's `entry_refusal`; the verdict for x86_64 per spec §4.6 (the `cs` text is the report's `{:#018x}` form, xtask-15); stop-waiting lines; README and usage line.
- **Verify:** `cargo xtask test -p xtask`; `cargo xtask ci --quick`.
- **Commit:** `feat(xtask): run x86_64 --entry (#197)`

### Step 6: live runs and the objdump check (R6, R9, R10)

- [x] **Who:** builder runs, main session records
- **Files:** `docs/chunks/038-entry-path-x86-64/log.toml` (through `cargo xtask log`)
- **Test first:** n/a, this is evidence: run before fixing anything and log each result with the commit it ran on (specs-4).
- **Change:** `cargo xtask run --arch x86_64 --entry`, then `--arch aarch64 --entry`, `--arch riscv64 --entry`, and `--fault`, `--panic`, the default boot on all three, and `--paging` on x86_64; the aarch64 `llvm-objdump -d` check of §8 R10. Fix failures through the step that caused them. If the live check shows F.1 wrong for x86_64, stop and ask.
- **Verify:** every run exits 0 and its lines are as in spec §3; the objdump grep prints 0.
- **Commit:** `docs: record the x86_64 entry live runs (#197)` (log only)

### Step 7: documentation (R9)

- [x] **Who:** main session
- **Files:** `crates/hw/README.md`, `crates/kernel/README.md`, `crates/kernel-image/README.md` if it lists features, the book page "Privilege" under `docs/` (find it with `grep -rl Privilege docs/book`), `docs/roadmap.md` only if it lists the chunk
- **Test first:** `cargo xtask check-docs` fails for none; the check is that each new public item named in the spec appears in the README of its crate (`grep`).
- **Change:** list the new items; add the x86_64 paragraph to the book page.
- **Verify:** `cargo xtask check-docs` and `cargo xtask ci --quick`.
- **Commit:** `docs: document the x86_64 entry path (#197)`

## 3. Final verification

`cargo xtask ci`; the spec's Done-when list: `--entry` on x86_64 (and the other two), the ring-3 fault report, the hook order test, and the regression runs of step 6 re-run on the final commit (specs-11).

## 4. Lessons

- **kernel-1:** followed (step 6 objdump on aarch64; x86_64 code adds no RMW to MMU-off code).
- **kernel-2:** followed (step 3: the `asm!` options are only those that are true).
- **kernel-3:** followed (step 2: the guard sequence call, call, fault).
- **kernel-4:** followed (steps 3 and 4: `enter_user()` takes no arguments; the return stubs write `cs` and `ss` themselves).
- **kernel-5:** followed (step 1 derives the `STAR` checks from the constant itself and mutates once).
- **kernel-6:** followed (`FMASK` and `return_flags` clear `IF`; entry `rflags` is 2).
- **kernel-7:** followed (step 4: per-bit tests and boot checks, a new check for `.user_text`).
- **specs-2, specs-4, specs-11:** followed (steps 3 and 6 record evidence with commits; the final re-run).
- **specs-3:** followed (step 2 lists one test per §5 row it covers).
- **specs-10:** followed or a Deviation in step 5.
- **xtask-6, xtask-15:** followed (step 5).

## 5. Deviations

- Step 2: added `CallFrame::flags_ok` (default true) for the new `flags` check, and `Stage::CheckSlow` is used only when `!STOP_AFTER_DONE`. The slow check expects the same `expected_pc` as the first, so step 3's program must make both calls from one `SYSCALL` address (a loop).
- Step 3: `crates/kernel-image/src/trap.rs` (step 4's file) changed by one signature line (`handle` returns `Resume`, still diverging through `handler`) so the commit passes `ci --quick`. The `llvm-objdump` evidence was taken by the builder on a patched copy, since `xtask build --entry` for x86_64 is refused until step 5; it is repeated on the real image in step 6.
- Step 4: the map policy is a pure function `kernel::mem::image::image_frame_allowed` (`crates/kernel/src/mem/image.rs`, host tests), as the plan allowed. `boot-paging` now enables `hw/test-entry` so `.user_text` is non-empty for the paging checks (the program is not run). `boot-entry` is unchanged.
- Step 5: no real x86_64 log existed when the verdict tests were written (the live run fails, see step 6), so the good-log test is built from `kernel::call`'s `LINE_*` strings and `kernel::trap::report`'s format, with source-reading tests tying it to those files (specs-10, xtask-15). `entry_refusal` became `entry_ends_in_fault`.
- Step 6: the first live x86_64 `--entry` run failed with `entry: FAIL order` (the image kept only a bool between calls, so the `CheckSlow` stage was lost); fixed in `fix(kernel-image): keep the whole check stage between calls` and the runs repeated. The fix is a defect in step 4's code, found by step 6's evidence.
- Step 7: also removed the x86_64 `SYSCALL` row from `book/src/planned.md` (it exists now) and edited `book/src/privilege.md`; `docs/roadmap.md` does not list the chunk.
- Review round 1: the linker moved `__text_end` after `.user_text` (the kernel alias stays in the r-x text range; spec §4.6); `Stage` is persisted as an `AtomicU8` with `to_u8` and `from_u8`; the frame's `error_code` carries the previous return path (spec §4.2, amended); #DB, NMI and #MC got `ist2` to `ist4` (R12) and `enter_user` zeroes the registers (R13). The change is about 2,800 inserted lines against the estimate of about 850: most of it tests and docs.
