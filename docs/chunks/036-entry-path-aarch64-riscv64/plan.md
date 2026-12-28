# 036 plan: Entry path on aarch64 and riscv64: a user-mode call into the core

- **Status:** Historical: executed in PR #222 (2026-12-24); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Safe, host-testable code first (hooks, then the call dispatch with the trap decision), then the `xtask` verdict (so the live runs have their check), then one architecture at a time, riscv64 first (the stack swap is the harder stub), then docs. Each commit builds on all three targets: `Handler` is per-architecture in `hw` and `kernel-image::trap` already has one `handle` per architecture, so the two stub changes land separately and x86_64 never changes.

Choices the spec leaves open (builder follows them): `Resume` is `#[repr(u64)] enum Resume { Park = 0, Resume = 1 }` in `kernel::trap`; the host-testable decision is `kernel::trap::on_trap<F: CallFrame, H: Hooks>(frame, guard: &Guard, hooks, check, out) -> Resume`, which runs `handle`, and for `Report` and `Stop` only goes through `Guard::enter` (first: report or nothing for `Stop`; nested: `report_nested`; later: park silently). The image's `handler` calls `on_trap` for aarch64 and riscv64; the x86_64 wrapper keeps `-> !` and calls the existing report path. The test program's sentinels are `SENTINEL_BASE = 0x5e57_0000_0000_0000`, `ARG_BASE = 0xa769_0000_0000_0000`, result `CHECK_STATUS = 0`, `CHECK_VALUE = 0x7e57_ca11_0000_0001`, all `pub const` in `kernel::call`, with the per-architecture register list in the assembly using `const` operands.

## 2. Steps

### Step 1: the hook module (R7, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/hook.rs` (new), `crates/kernel/src/lib.rs` (`pub mod hook;`, doc line)
- **Test first:** a test module with a `Recorder: Hooks` that pushes the method name into a `Vec`; a test that `NoHooks` implements all five and is zero-sized (`size_of::<NoHooks>() == 0`). Fails to compile before the module exists.
- **Change:** `pub trait Hooks { fn call_made(&mut self, number: u64, args: &[u64; 6]); fn call_result(&mut self, number: u64, status: u64, value: u64); fn event_written(&mut self); fn return_to_domain(&mut self); fn async_entry(&mut self, cause: u64); }` and `pub struct NoHooks;` with empty `#[inline]` bodies; each method's doc names its ADR 0009 place and says 3 and 5 have no call site yet. Doc comment on the module says M5 fills the bodies.
- **Verify:** `cargo xtask test` passes the new tests; `cargo xtask clippy` clean.
- **Commit:** `feat(kernel): hook module with five empty hook functions (#196)`

### Step 2: call dispatch and the trap decision (R1, R2, R5, R7, R10)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/call.rs` (new), `crates/kernel/src/trap.rs` (`Resume`, `on_trap`, `CallFrame` impls live in `call.rs`), `crates/kernel/src/lib.rs`
- **Test first:** host tests, each failing first because the items do not exist, one per row (lesson specs-3): `CallFrame` decoding for both frames (riscv64 `scause` 8 and 9, 2; aarch64 EC 0x15 with source 8 and imm 0 / 1, EC 0x15 with source 4, EC 0x25); `handle` with `CALL_CHECK` good (results set, pc skipped on riscv64 only, `Resume`, hook order `call_made, call_result, return_to_domain`), `CALL_CHECK` with one wrong argument, one wrong saved register and a wrong pc (each `Stop`, the `FAIL` text, no `return_to_domain`), `CALL_DONE` mask 0 and non-zero (`Stop`, lines), unknown number and non-zero immediate (status 5, value 0, `Resume`, all three hooks), a non-call (`Report`, no hooks); the `entry:` lines built from the `kernel::call` format constants; `on_trap` guard sequence call, call, fault (the third gets the report, not `trap: nested`) and fault, fault (nested).
- **Change:** `CallFrame` (as spec §4.1, `user_call() -> Option<bool>`), `Outcome`, `EntryCheck { expected_pc: u64, stage }` (plain loads and stores, no RMW: lesson kernel-1), `handle`, the constants of spec §4.4 and the format strings once, `on_trap`. Status for invalid argument is `abi::error::Error::InvalidArgument as u64`.
- **Verify:** `cargo xtask test`, `cargo xtask clippy` (all three targets), `cargo xtask doc`.
- **Commit:** `feat(kernel): user-call dispatch and trap decision with the entry check (#196)`

### Step 3: `xtask run --entry` and the feature names (R8)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`, `xtask/src/targets.rs`, `xtask/src/main.rs` (usage line), `crates/hw/Cargo.toml` (`test-entry = []`), `crates/kernel-image/Cargo.toml` (`boot-entry = ["hw/test-entry"]`)
- **Test first:** unit tests in `image.rs` beside the `Fault` ones (lesson xtask-6, one test per branch): a good log passes; each of these mutated logs fails with its own message: a missing `entry:` line, lines out of order, an `entry: FAIL`, a `trap:` report, `trap: nested`, no `entry: stopped`; the `--entry` build args carry `boot-entry`; x86_64 is refused with the text "#197 adds the SYSCALL path"; the wait ends at `entry: stopped`, `trap: stopped` and `trap: nested`. The fixtures take the `entry:` line texts from the same strings the kernel tests use (copied as literals, with a comment naming `kernel::call`; lesson xtask-15 keeps the per-architecture facts in the one table in `targets.rs`).
- **Change:** `Mode::Entry`, the flag, the verdict function, `entry_refusal` in the architecture table, the usage line. The feature does nothing yet.
- **Verify:** `cargo xtask test`; `cargo xtask run --arch riscv64` still boots (default); `cargo xtask run --arch riscv64 --entry` fails with the "entry: user mode" line missing (expected until step 4); `cargo xtask run --arch x86_64 --entry` is refused.
- **Commit:** `feat(xtask): run --entry with the entry-path verdict (#196)`

### Step 4: riscv64 return path, user entry and live check (R1 to R6, R10)

- [x] **Who:** builder
- **Files:** `crates/hw/src/riscv64.rs`, `crates/kernel-image/src/trap.rs`, `crates/kernel-image/src/boot.rs`, `crates/kernel-image/src/entry.rs` (only the stack-top accessor if needed)
- **Test first:** the live check is the test: with the stub unchanged, `cargo xtask run --arch riscv64 --entry` fails (step 3 left it failing); after each sub-change record what the run prints. Also run `--fault` first and record the current report as the baseline to compare.
- **Change:** `Handler` returns `kernel::trap::Resume`; the stub gets the `sscratch` swap prologue and the restore epilogue with `sret` (spec §4.2; every `SAFETY` and asm comment says what it relies on; `install` stores 0 to `sscratch`); `enter_user(pc, sp) -> !` and the `test-entry` program (sentinel loads from `const` operands, `ecall`, comparisons, mask, second `ecall`); `kmain` under `boot-entry` (below `boot-fault` and `boot-panic`) prints `entry: user mode pc=.. sp=..` and enters; `trap::handle` calls `on_trap`. The user stack is a 4 KiB aligned static in the test program's section; the kernel stack top is `__stack_top`. Unverified assumption to record in `log.md`: OpenSBI's PMP leaves U-mode access to all RAM (spec §6); if the first run faults on the first fetch, log it as a `surprise` and stop for the maintainer.
- **Verify:** `cargo xtask run --arch riscv64 --entry` passes; `cargo xtask run --arch riscv64 --fault`, `--panic` and default boot pass unchanged; `cargo xtask ci --quick`. Log the outputs with the commit hash (lesson specs-4).
- **Commit:** `feat(hw): riscv64 return path, user entry and the live entry check (#196)`

### Step 5: aarch64 return path, user entry and live check (R1 to R6, R9, R10)

- [x] **Who:** builder
- **Files:** `crates/hw/src/aarch64.rs`, `crates/kernel-image/src/trap.rs`, `crates/kernel-image/src/boot.rs`
- **Test first:** as step 4: `--entry` fails before, `--fault` baseline recorded.
- **Change:** as spec §4.2 to §4.4 for aarch64: the restore epilogue (`ldp` pairs, `msr elr_el1`/`spsr_el1`/`sp_el0`, `eret`; resume only for source 8, else park), `enter_user` (SPSR `EL0t` with `DAIF` masked, resets `SP_EL1`, `eret`), the program with `NZCV` set and read back, aligned accesses only. No atomic read-modify-write anywhere (lesson kernel-1); the `msr`/`mrs` blocks follow lesson kernel-2.
- **Verify:** `cargo xtask run --arch aarch64 --entry` passes; `--fault`, `--panic`, default pass; `llvm-objdump -d` of the `--entry` image piped to `grep -cE 'ldxr|stxr|ldaxr|stlxr|ldadd|cas|swp'` prints 0 (note the command, result and commit in `log.md`); `cargo xtask ci --quick`.
- **Commit:** `feat(hw): aarch64 return path, user entry and the live entry check (#196)`

### Step 6: documentation (spec §6 Documentation)

- [x] **Who:** main session
- **Files:** `xtask/README.md` (the `run` row names `--entry`), `crates/hw/README.md`, `crates/kernel/README.md`, `book/src/privilege.md`, `.github/workflows/ci.yml` (one step in the `boot (<arch>)` job after the `--fault` step, `if: matrix.arch != 'x86_64'`, same two-line `run` body with `--entry`, as the `--paging` step does the other way round)
- **Test first:** `cargo xtask check-docs` and `cargo xtask book` pass before; after the change they still do and `grep -n "\-\-entry" xtask/README.md` finds the row.
- **Change:** one row or paragraph per file; the book paragraph is four sentences on the first user call and links the ADR. `cargo xtask check-workflows` must still pass; if it objects to the step, stop and ask.
- **Verify:** `cargo xtask check-docs`, `cargo xtask book`, `cargo xtask typos`, `cargo xtask check-workflows`.
- **Commit:** `docs: document the entry path check and the hook module (#196)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when: `--entry` on both architectures; the hook module's five methods; `--fault`, `--panic`, default boot.

## 4. Lessons

- kernel-1: followed (no atomic read-modify-write; objdump check in step 5).
- kernel-2: followed (the `asm!` blocks that write `stvec`, `vbar_el1`, `sscratch` or `sp_el0` are not `nomem`; options only as true).
- kernel-3: followed (the guard counts `Report` and `Stop` entries; interrupted `sp` from `SP_EL0` stays; `on_trap` test).
- kernel-4: followed in spirit: `enter_user` is the one function that changes what the CPU runs on, takes no caller-controlled address except the program's own entry and stack, both from the same module.
- xtask-14: followed (the built image path from cargo's `compiler-artifact`, as `--fault` does).
- xtask-15: followed (the one architecture table gains `entry_refusal`).
- specs-3: followed (one test per outcome in step 2 and per verdict case in step 3).
- specs-10: followed (the verdict fixtures are built from the strings the kernel produces; step 4 and 5 compare with the real serial output).
- specs-11: followed (the live runs and the objdump check are their own steps, 4 and 5).

## 5. Deviations

Found in review round 1 (spec M3 chunk 036 is silent on them; all are test-only behaviour of the entry check):

- `EntryCheck` has a `Stage`, so a repeated or early `CALL_CHECK` or `CALL_DONE` prints `entry: FAIL order` and stops, where spec §4.1 says only that other numbers return invalid argument.
- `CallFrame` gains `sentinel_mismatch` and `pc`, and `EntryCheck` holds `expected_pc` and `stage`, beyond the spec's list.
- The maintainer is asked to agree at the merge go-ahead; no spec amendment unless they want one.
