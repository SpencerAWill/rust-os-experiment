# 033 plan: Frame allocator and x86_64 page tables with user pages

- **Status:** Historical: executed in PR #212 (2026-12-24); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Facts first (step 1), because three of them can change the design. Then the safe code in `kernel`, host-tested, one concern per step (allocator, model and Kani, entries and `map`, one test per refusal). Then the image: link script and statics, `hw` primitives, the `boot-paging` sequence, and the runner. The last two steps are documentation and the evidence the spec names (the real run, the other architectures, Kani, `ci`), each its own step (specs-11). Every step builds on all three targets (`cargo xtask build`). Names: `kernel::mem::frame::{Allocator, AllocError, FreeError}`, `kernel::mem::paging::{Perms, TableMemory, Mapper, MapError}`, `hw::x86_64::{load_cr3, invlpg, enable_nx_and_wp, ArenaTables}`.

## 2. Steps

### Step 1: Read the facts the design relies on (spec §4.2, §10)

- [x] **Who:** main session (dispatching a `web-fetch` agent for pages; read-only)
- **Files:** `log.md` only.
- **Test first:** the check that can fail is each answer: a fact that contradicts the spec goes to the maintainer before step 2.
- **Change:** from Limine's `PROTOCOL.md` (publisher's repository, the revision matching base revision 6): the Executable Address request's id words, revision, response layout (`physical_base`, `virtual_base`); the machine state at entry (`CR0.WP`, `EFER.NXE`, `CR4.SMAP`, paging mode, whether the image's segments sit at one physical offset). From the Intel SDM (`reference/text/intel-sdm.txt`) vol. 3 ch. 4: the 4-level entry bits used (P, R/W, U/S, NX, address mask). Also read `xtask/src/targets.rs` for the QEMU CPU. Log one `done` line per fact with its source and section, "unverified" where only a secondary source was reachable. Also read `kmain`'s path for any address Limine maps that the core touches after the switch (the console is I/O ports; the response is read before).
- **Verify:** `cargo xtask log show --tag done --tail 8` shows the lines; each fact cites a document id and section (reference/README.md).
- **Commit:** `docs(chunk-033): record the Limine and paging facts (#199)`

### Step 2: The frame allocator (R1, R2)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/mod.rs`, `crates/kernel/src/mem/frame.rs`, `crates/kernel/src/lib.rs` (`pub mod mem;`), `crates/kernel/README.md`.
- **Test first:** unit tests in `frame.rs`: alloc to exhaustion returns distinct aligned in-arena frames then `Exhausted`; `free` of unaligned, below-base, one-past-end gives `OutOfRange`; second free and free of never-allocated give `NotAllocated`; a refused call leaves the allocator equal to before (`PartialEq`); `new` with an unaligned base is `Err(BadBase)`. They fail to compile first (no module); then fail on assertions with a stub returning `Exhausted`.
- **Change:** `Allocator<const FRAMES: usize>`; stable Rust cannot size an array by `FRAMES.div_ceil(64)`, so the bitmap is `[bool; FRAMES]` (256 bytes for the arena; the builder may use a second const `WORDS` instead). Errors derive and implement `Display`/`Error` (§4.4).
- **Verify:** `cargo xtask test` passes; `cargo xtask clippy` clean.
- **Commit:** `feat(kernel): frame allocator over a fixed arena (#199)`

### Step 3: Model test and Kani harness for the allocator (R3)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/frame/model.rs` (test-only), `.../kani.rs` (`cfg(kani)`); `frame.rs` becomes `frame/mod.rs` if needed. Follow `crates/kernel/src/cap/model.rs` and `kani.rs`.
- **Test first:** the model comparison over all op sequences up to a bound on a small arena (4 frames), and one broken variant per bug class that it must reject (free accepts out of range, double free succeeds, alloc returns an allocated frame, alloc skips a free frame, refused free mutates, alloc returns unaligned), each asserted rejected. Kani: no returned frame outside the arena; `free` of an out-of-range address never succeeds.
- **Verify:** `cargo xtask test`; `cargo kani -p kernel` ends successful (read the summary, specs-11: its own run).
- **Commit:** `test(kernel): model and Kani harness for the frame allocator (#199)`

### Step 4: Page-table entries, `Mapper::map` and `translate` (R5)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/paging.rs`, `mem/mod.rs`, README.
- **Test first:** with a `Vec<[u64;512]>`-backed `TableMemory` over a test `Allocator`: map then translate returns (phys, perms) for each combination of write/execute/user; entry bits (NX set exactly when not execute, U exactly when user, at the leaf); unmapped address gives `None`; two pages in the same 2 MiB share their tables (allocated count). Fails first on a stub returning `None`.
- **Change:** per spec §4.4: `Perms`, `TableMemory`, `Mapper::new` (zeroes the root), `map`, `translate`; intermediate entries permissive (P, W, U); only checks needed for the happy path are exercised here, the refusals in step 5.
- **Verify:** `cargo xtask test`, clippy.
- **Commit:** `feat(kernel): x86_64 page-table entries and map/translate (#199)`

### Step 5: One test per `MapError` (R4)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/mem/paging.rs` (its tests).
- **Test first:** one test per error (specs-3): `Unreadable`, `WriteExecute`, `Misaligned` (virt, then phys), `NonCanonical`, `UpperHalf` (user only; a supervisor upper-half map succeeds), `AlreadyMapped`, `OutOfFrames` (allocator exhausted mid-walk), `BadTable` (accessor returns `None`); the tables (and allocator) compared before and after for every one except the two walk errors; one test that fails two checks (user, unreadable, upper half) and expects `Unreadable`.
- **Change:** whatever the tests show missing in `map`'s order.
- **Verify:** `cargo xtask test`; revert-check: temporarily swapping two checks makes the two-fault test fail (log it).
- **Commit:** `test(kernel): each map refusal and the check order (#199)`

### Step 6: The arena, link-script symbols and the Limine request (R8, R9, R10)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/link/{x86_64,aarch64,riscv64}.ld`, `crates/kernel-image/Cargo.toml` (`boot-paging = []`), `crates/kernel-image/src/entry.rs` (the `.arena` static, the request static and `executable_address() -> Option<(u64,u64)>`, `unsafe` with `SAFETY`), `crates/kernel-image/README.md`.
- **Test first:** a check that fails first: `readelf -S`/`-l` of each built image does not show `.arena` of size 0x100000 (expected: absent), and on x86_64 no `__data_start` symbol (`nm`). Layout per spec §4.1.
- **Change:** per spec §4.1, §4.2; the request id words and layout as recorded in step 1. Nothing is called yet; the statics are `#[used]`.
- **Verify:** `cargo xtask build` for all three; `readelf`/`nm` show `.arena` size 0x100000 in each ELF (specs-9) and the symbols on x86_64; `cargo xtask run --arch <arch>` still passes on all three and `check-unsafe` passes.
- **Commit:** `feat(kernel-image): arena section and Limine executable-address request (#199)`

### Step 7: `hw::x86_64` paging primitives (R6, R10)

- [x] **Who:** builder
- **Files:** `crates/hw/src/x86_64.rs`, `crates/hw/README.md`.
- **Test first:** none on the host (`hw`'s x86_64 module builds only for `target_os = "none"`); step 9's boot run is its test, and the commit body says so.
- **Change:** `load_cr3(phys)` (unsafe; not `nomem`, kernel-2; contract per spec §6), `invlpg(addr)`, `enable_nx_and_wp()` only if step 1 shows it needed, and `ArenaTables` implementing `TableMemory` over `.arena` (phys to image address by the §4.2 offset; refuses addresses outside the arena). Each `unsafe` has a `SAFETY` comment.
- **Verify:** `cargo xtask build`, `cargo xtask clippy`, `cargo xtask check-unsafe`.
- **Commit:** `feat(hw): x86_64 CR3, invlpg and arena table memory (#199)`

### Step 8: `cargo xtask run --paging` (R11)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs` (`Mode::Paging`, markers, verdict) and wherever `--fault` is parsed, `xtask/README.md`, the arch table (xtask-15: "MMU off" refusal text per architecture).
- **Test first:** unit tests beside `--fault`'s (`wait_markers`, verdict, `build_args`): a full good log passes; a log with a different read-back value fails; no `UpperHalf` refusal fails; `mm: FAIL` ends the wait early and fails; `--paging` on aarch64/riscv64 and with `--panic`/`--fault` is an error. Fail first on a missing `Mode::Paging`. The marker matches the whole line end (xtask-14).
- **Change:** as spec §4.7.
- **Verify:** `cargo xtask test`; the runner's end-to-end pass is step 9's verify (the feature exists from step 6).
- **Commit:** `feat(xtask): run --paging for the x86_64 page-table test (#199)`

### Step 9: The `boot-paging` sequence (R6, R7)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/src/boot.rs`, README.
- **Test first:** the expected log of spec §3 written down; `cargo xtask run --arch x86_64 --paging` fails before this step (no `mm:` lines).
- **Change:** spec §4.5, §4.6: build tables from the link symbols (`.text` R+X, `.rodata` R, `__data_start`..`__image_end` RW NX), `load_cr3`, map and read back the user page (one shared constant for the value), the refused call, the `mm:` lines, `mm: FAIL <what>` otherwise. Without the feature nothing changes; on aarch64 and riscv64 the feature, if given, is an error at build (`compile_error!`), builder's call.
- **Verify:** `cargo xtask build` and clippy; `cargo xtask run --arch x86_64 --paging` (step 8's runner) passes, with its output summary and the commit it ran on in the log (specs-4).
- **Commit:** `feat(kernel-image): boot-paging builds tables, maps and reads a user page (#199)`

### Step 10: CI step and documentation (R11)

- [x] **Who:** main session
- **Files:** `.github/workflows/ci.yml` (one step in `boot (x86_64)`, pinned and permission rules unchanged), `docs/roadmap.md` if it names the chunk, READMEs not yet updated.
- **Test first:** `cargo xtask check-workflows` and `check-docs` before the edit pass; the check that fails is a grep for `--paging` in `ci.yml` (absent).
- **Change:** the step; the README rows.
- **Verify:** `cargo xtask check-workflows`, `check-docs`.
- **Commit:** `ci: run the x86_64 paging test in the boot job (#199)`

### Step 11: Evidence the spec names (R6 to R9, R11)

- [x] **Who:** main session
- **Files:** `log.md` (via `cargo xtask log`).
- **Test first:** n/a, this step runs the checks.
- **Change:** log, with the commit hash each ran on (specs-4): `cargo xtask run --arch x86_64 --paging` output; `readelf -l` of the x86_64 ELF showing no `W X` segment (R6); `run`, `run --panic`, `run --fault` on all three architectures unchanged (R8); `.arena` size in the aarch64 and riscv64 ELFs and no MMU enable (R9); a patched-fixture run where the read-back value is wrong fails (R11, specs-10); `cargo kani -p kernel`.
- **Verify:** every item above logged with its exit status.
- **Commit:** `docs(chunk-033): record the verification runs (#199)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist item by item against the step 11 log.

## 4. Lessons

- kernel-2 (`asm!` for `mov cr3`/`lidt`-like state is not `nomem`): followed, step 7.
- kernel-3 (trap guard when reporting): followed; traps are installed before the switch and a missing mapping is reported by the existing handler (no change).
- specs-3 (one test per row): followed, steps 3 and 5.
- specs-9 (section non-empty in the booted ELF): followed, step 6 and 11.
- specs-10 (output from the real tool or a named fixture): followed, steps 8 and 11.
- specs-11 (own plan step for runs): followed, step 11.
- xtask-14 (artifact path from cargo's JSON): followed, `--paging` reuses `--fault`'s build path.
- xtask-15 (per-architecture facts in the one table): followed, step 9.

## 5. Deviations

- Step 1: Limine's `PROTOCOL.md` is no longer in the `limine` repository at v12.11.2; it was read from `Limine-Bootloader/limine-protocol` trunk (no tags), so it is not pinned to base revision 6 by tag. Entry state already has `CR0.WP` and `EFER.NXE` set, so `enable_nx_and_wp` is dropped from steps 7 and 9 (spec §4.2 allowed this). The SDM paging chapter is vol. 3A ch. 5, not ch. 4.
- Step 3: `cargo xtask kani` does not exist; Kani runs as `cargo kani -p kernel`. Plan steps 3 and 11 named the wrong command and are fixed, and spec §8 (R3 row) and §11 (SDM chapter) were amended in stage 5.
- Step 4: `map` implements every §4.4 check already (step 5 adds one test per error, not the code); `Mapper` owns the memory and the allocator (spec gives only `new(mem, alloc, root)`), with `root`, `allocator`, `allocator_mut`, `memory` accessors; a PS (large-page) entry is `BadTable`.
- Step 2: `Allocator::new` returns `Err(NewError)` (not `BadBase`) and also refuses a base whose arena end overflows `u64`.
- Step 8: `trap: nested` is a wait marker of `--paging` too (the Normal mode has it); not in spec §4.7.
- Step 11: `cargo kani -p kernel` reports 3 harnesses (the kernel crate's earlier harness plus this chunk's two).
- Review fix: the allocator has 255 frames; the last arena frame is the test data frame (`DATA_FRAME_OFFSET`), outside `ArenaTables`. `switch_tables` and `read_test_page` take the `Mapper` and check it; `write_arena_word` became `write_data_word`.
- Step 6: the host has no `readelf`; `llvm-readobj` and `llvm-nm` from the pinned toolchain's `rustlib/<host>/bin` were used for the ELF checks (steps 6 and 11).
- Step 7: `ArenaTables::new(virt_base, phys_base, len)` is unsafe and takes the arena's physical base from the caller (step 9 computes it from the Limine response), so `hw` never reads the response; `arena_offset` has no host test (the x86_64 module builds only for `target_os = "none"`); the `--paging` boot run is its test.
- Step 9: on aarch64 and riscv64 `boot-paging` is a silent no-op, not a `compile_error!` (CI lints `--all-features` on all three targets; the runner already refuses `--paging` there). `--panic` on x86_64 was not run in this step; step 11 covers R8.
- Review fixes (rounds 3 and 4): `Mapper::new(mem, alloc)` allocates its own root (the spec's `new(mem, alloc, root)` is amended); `entry::image_tables()` builds the mapper so `boot.rs` never holds one, and `switch_tables(ImageTables)` returns `ActiveTables`; `memory()` and `allocator_mut()` are `cfg(test)`; `translate` requires allocated table frames and combines W/U (AND) and NX (OR); `ActiveTables::map` refuses the arena's table frames with `TableFrame`, and `--paging` prints two `mm: refused ... TableFrame` lines (spec 3, 4.4, 4.5, 4.6 amended); `BuildError::NoExecutableAddress` keeps spec 4.2's `mm: FAIL no executable address`.
