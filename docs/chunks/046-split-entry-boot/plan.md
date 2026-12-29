# 046 plan: split `entry` and `boot` of `kernel-image` into modules

- **Status:** Historical: executed in PR #279 (2026-12-29); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Capture the baseline from `main` first (step 1): after the move there is nothing to compare with. Then move code in three commits that each build on all three triples: the ungated part of `entry` (2), the x86_64 part of `entry` with the one body change (3), and `boot` (4). `entry`'s facade keeps `crate::entry::<name>` working, so `boot.rs`, `trap.rs` and `panic.rs` need no edit until step 4. Run every scenario again and compare (5), update documents (6), and run CI (7).

Choices the spec leaves to implementation:

- Convert with `git mv` where a whole block moves, and keep each moved item's text byte for byte; the builder uses `git diff --color-moved` after each step to read the residue (R7).
- `rustfmt` may reflow a line whose path got shorter or longer; that is accepted and listed in the step's report, not fought.
- The facade (`entry.rs`) re-exports only the names `boot.rs`, `trap.rs` or `panic.rs` use. A name that `cargo xtask clippy` reports as an unused import is removed from the re-exports, not allowed (R8).
- Each builder runs `cargo xtask clippy` (all three triples) and `cargo xtask check-unsafe` before it reports, not only the host tests; `kernel-image` has no host tests.

## 2. Steps

### Step 1: capture the baseline from `main` (R6)

- [x] **Who:** main session (commands only, no product code).
- **Files:** `docs/chunks/046-split-entry-boot/attachments/base-<arch>-<mode>.txt` (new), `log.toml`.
- **Test first:** n/a (it records the behaviour to keep). It runs at the commit before step 2, a tree with no code change. First check that `target/run/<arch>.log` holds the whole serial output of a run (a plain riscv64 run, then read the log), since that file, not stdout, is what is compared (cold-read note).
- **Change:** for each of R6's 15 pairs (`normal`, `panic`, `fault`, `entry` on riscv64, aarch64 and x86_64; `paging` on x86_64; `hext` and `hext --no-h` on riscv64): `cargo xtask run --arch <a> <flag>`, copy `target/run/<a>.log` to the attachment, and note the exit status. Per architecture, `cargo xtask build --arch <a>` and the ELF path's `ls -l` size and `size` totals (record the command and its output). Record the count `git grep -hE '\bunsafe\b' -- crates/kernel-image/src | grep -vE '^\s*(//|\*)' | wc -l` (R3). Log each with `cargo xtask log done '<what>' --attach <file>`, naming the commit (specs-4).
- **Verify:** every run exits 0; the list of attachments equals R6's list (15 files); the baseline commit's hash is in the log.
- **Commit:** `docs: record the entry and boot split baseline (#266)`

### Step 2: `entry/start.rs`, `entry/arch.rs`, `entry/arena.rs` (R1, R3, R4, R7)

- [x] **Who:** builder.
- **Files:** `crates/kernel-image/src/entry.rs`, `crates/kernel-image/src/entry/start.rs`, `entry/arch.rs`, `entry/arena.rs` (new).
- **Test first:** the check that fails before: `git grep -c 'global_asm!' crates/kernel-image/src/entry.rs` prints 3 now and MUST print 0 after; the same for `fn console`, `fn install_traps` (arch) and `struct Arena` (arena). Record the "before" output.
- **Change:** spec 4.1. `start.rs`: the three stubs with their header comments, `__image_start`, `image_start`, `rust_entry`; its comment "see the comment on the aarch64 stub in `entry`" becomes `entry::start`, and `boot.rs`'s doc comment that says the same is edited in step 4. `arch.rs`: `ARCH` (three cfg variants), `console`, `park`, `hext_probe`, `enter_user`, `install_traps`. `arena.rs`: `Arena` (type and field `pub(super)`), its `unsafe impl Sync` with its `SAFETY` comment, `ARENA`, `ARENA_SIZE` (`pub(super)`). `entry.rs`: module doc, `mod start; mod arch; mod arena;`, `pub(crate) use arch::{ARCH, console, park, enter_user, install_traps, ...}` (with the `target_arch` cfg `hext_probe` needs) and `pub(crate) use start::image_start`. The x86_64 code stays in `entry.rs` for now and reaches `ARENA` and `ARENA_SIZE` through `arena::`. `#[allow(dead_code)]` on `Arena`'s field moves with it.
- **Verify:** `cargo xtask ci --quick` passes; `cargo xtask clippy` and `cargo xtask check-unsafe` pass (all three triples are built by clippy); the failing greps now print 0; `git diff --color-moved=dimmed-zebra HEAD~1` read, and anything that is not moved or a path, visibility or `use` line is listed in the report.
- **Commit:** `refactor(kernel-image): split the start stubs, glue and arena out of entry (#266)`

### Step 3: `entry/limine.rs` and `entry/paging.rs` (R1, R3, R4, R5, R7)

- [x] **Who:** builder.
- **Files:** `crates/kernel-image/src/entry.rs`, `entry/limine.rs`, `entry/paging.rs` (new).
- **Test first:** `git grep -n 'fn executable_address' crates/kernel-image/src` prints the definition in `entry.rs` with the `ACTIVE_ROOT` check inside it; after the step it MUST print the raw definition in `entry/limine.rs` (no `ACTIVE_ROOT`) and the guarded one in `entry/paging.rs`. Record the "before" output.
- **Change:** spec 4.1. `limine.rs` (declared `#[cfg(target_arch = "x86_64")] mod limine;`): `BaseRevision`, `BASE_REVISION`, `base_revision_supported`, the request and response types, `EXECUTABLE_ADDRESS_REQUEST`, and `pub(super) fn executable_address() -> Option<(u64, u64)>` without the `ACTIVE_ROOT` test. Its second `SAFETY` comment loses "(in its page tables, which are still the active ones)" as a claim and says the caller must have checked that; the first test of the old function becomes `paging`'s. `paging.rs` (x86_64 gated on its `mod` line, no `cfg` inside): everything else x86_64 in the old `entry.rs` (4.1's table), with a private `fn executable_address() -> Option<(u64, u64)>` that returns `None` when `ACTIVE_ROOT` is non-zero and otherwise calls `super::limine::executable_address()`; every old caller in the file keeps calling `executable_address()` unchanged. `TEST_PAGE`'s doc comment is reworded (it is used by `read_test_page`, not only by `boot`). `entry.rs` becomes only docs, `mod` lines and `pub(crate) use` lines (cfg `target_arch = "x86_64"` where the name exists only there). Moves `use core::sync::atomic::{...}` to `paging.rs`.
- **Verify:** as step 2, plus `git grep -n 'executable_address' crates/kernel-image/src` lists only `entry/limine.rs` and `entry/paging.rs` (R5); `wc -l crates/kernel-image/src/entry.rs` is under 60 and `git grep -nE 'static|fn |struct ' crates/kernel-image/src/entry.rs` prints nothing (R1); `cargo xtask run --arch x86_64 --paging` and `--entry` pass (a quick check, not the baseline comparison).
- **Commit:** `refactor(kernel-image): split the Limine requests and paging memory out of entry (#266)`

### Step 4: `boot/paging_checks.rs` and `boot/user_mode.rs` (R2, R4, R7)

- [x] **Who:** builder.
- **Files:** `crates/kernel-image/src/boot.rs`, `boot/paging_checks.rs`, `boot/user_mode.rs` (new).
- **Test first:** `git grep -c 'fn image_frame_checks\|fn enter_user_x86' crates/kernel-image/src/boot.rs` prints 2 now and MUST print 0 after; `wc -l` of `boot.rs` is 486 now and MUST be under 150.
- **Change:** spec 4.2. `paging_checks.rs`: `scenario` (the x86_64 `paging_scenario`, renamed), `fail`, `image_frame_checks`, `user_text_checks`, `paging`, `TEST_VALUE`; `mod paging_checks;` carries `#[cfg(target_arch = "x86_64")]`. `boot.rs` keeps `kmain`, `fault`, `hext_scenario`, the test-fault helpers, and a `#[cfg(not(target_arch = "x86_64"))] fn paging_scenario` that parks; the `match` calls `paging_checks::scenario` on x86_64 and `paging_scenario` elsewhere through the two same-named-per-arch functions, as the builder finds simplest without a `cfg` outside `target_arch`. `user_mode.rs`: `scenario` (renamed from `entry_scenario`, both variants), `enter_user` (riscv64, aarch64), `entry_fail`, `entry_tables`, `enter_user_x86` (x86_64), with their per-item `target_arch` gates. `boot.rs`'s doc comment "see the comment on the aarch64 stub in `entry`" becomes `entry::start`. No message string changes (R6 compares them).
- **Verify:** as step 2; the failing checks pass; `git grep -n 'cfg(' crates/kernel-image/src` read for R4.
- **Commit:** `refactor(kernel-image): split the paging and user-mode scenarios out of boot (#266)`

### Step 5: run every scenario again and compare (R3, R6, R7)

- [x] **Who:** main session (commands only).
- **Files:** `attachments/after-<arch>-<mode>.txt` (new), `log.toml`.
- **Test first:** n/a (it compares with step 1's baseline). It runs on the commit of step 4, with a clean tree (`git status`), whose hash is logged.
- **Change:** the 15 runs of step 1 on the new tree; per architecture the ELF size and `size` totals; the unsafe-line count of step 1. Compare each pair with every `0x` hex value and the panic's `boot.rs:<line>:<col>` masked: `sed -E 's/0x[0-9a-fA-F]+/0x#/g; s/boot\.rs:[0-9]+:[0-9]+/boot.rs:L:C/'` on both files, then `diff`; `frames=255` is compared unmasked (it has no `0x`). Attach the masked diffs (empty) and log the sizes and the unsafe-line counts. Read `git diff --color-moved=dimmed-zebra <baseline commit>..HEAD -- crates/kernel-image/src` once and list the residue (R7).
- **Verify:** every run exits 0; every masked diff is empty; the unsafe-line count equals step 1's; `git diff <baseline commit>..HEAD --stat -- xtask` shows only `xtask/src/image.rs`, and its diff only the one test of the R3 amendment.
- **Commit:** `docs: record the entry and boot split comparison (#266)`

### Step 6: documents (R9)

- [x] **Who:** main session.
- **Files:** `crates/kernel-image/README.md`, `book/src/boot.md`, `book/src/memory.md`, `CHANGELOG.md`, the comment of `crates/kernel-image/src/main.rs` if it names a moved item.
- **Test first:** `git grep -n 'entry\.rs\|boot\.rs' -- book README.md crates/kernel-image/README.md CHANGELOG.md` run after the code steps lists the hits that now name the wrong file (record them); it fails the R9 read.
- **Change:** the README's Contents and `src/` paragraph describe the new files (what each holds, that `entry` is the one approved module and its submodules inherit it); the two book tables list the new files; a CHANGELOG entry in the style of 045's (chunk, issue, one sentence). `docs-10` does not apply (no scenario or flag changes).
- **Verify:** `cargo xtask check-docs` passes; the R9 grep read, each hit naming the right file; `typos` clean (docs-4).
- **Commit:** `docs: describe the entry and boot modules (#266)`

### Step 7: final verification

- [x] **Who:** main session.
- **Files:** none.
- **Change:** `cargo xtask ci` to a scratchpad file; read its exit status and failures only.
- **Verify:** exit 0; every box of the spec's §9 can be ticked.
- **Commit:** none (the ticks go in the close-out).

## 3. Final verification

`cargo xtask ci`, and the spec's Done-when checklist: R1 to R9 with the baseline and after-change runs logged, and the image sizes before and after.

## 4. Lessons

- kernel-4: followed (`ActiveTables` and `ImageTables` keep their private fields in `paging.rs`; the raw `executable_address` says what its caller must have checked).
- kernel-9: followed (each new module's `cfg` is `target_arch` only; clippy runs for every triple in every step). Its text ("`entry.rs`") is edited in stage 6.
- specs-8: followed (every verification grep runs after the new files are staged, or with `grep -r`).
- specs-10: followed (step 5 compares output captured from real runs of both trees).
- specs-11: followed (steps 1 and 5 are the live runs, on named commits).

## 5. Deviations

- Step 4: the xtask test `paging_markers_are_the_literals_the_kernel_prints` reads `boot.rs` and fails once the paging strings move. Spec R3 and its verification row amended (maintainer approved, 2026-12-28) to allow that one test edit in `xtask/src/image.rs`; the builder makes it in step 4.
- Step 1: the unsafe-line count uses `git grep -hwE 'unsafe'` (BSD grep has no `\b`; the plan's form prints 0), and sizes come from the toolchain's `llvm-size` (macOS `size` cannot read ELF). Step 5 uses the same commands.
- Step 3: `base_revision_supported` stays `pub(crate)` in `limine.rs` (a `pub(super)` item cannot be re-exported `pub(crate)`); only `executable_address` is `pub(super)`. A comment in `entry/start.rs` names `executable_address` (prose, not a call), so the R5 grep lists it too.
