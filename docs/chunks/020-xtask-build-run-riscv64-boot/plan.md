# 020 plan: xtask build and run per architecture, first boot on riscv64

- **Status:** Historical: executed in PR #128 (2026-12-15); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

Keep it short: a plan records the decisions a builder cannot make alone (files, names, signatures, the tests that prove each step). It does not restate the spec.

## 1. Approach

Safe, host-tested pieces first, then the image, then the commands, then the only steps that start QEMU, then documents. `cargo xtask ci --quick` stays green at every commit: the commands exist (step 1) before there is an image, and fail with a plain message until step 4 wires them. No step before 6 starts QEMU.

Choices the spec leaves to implementation:

- **Where code goes.** `xtask/src/image.rs` (new) holds `Arch`, the build argument list and environment, the QEMU argument list and `build`/`run`; `main.rs` only parses and dispatches. `spike.rs` has its own `Arch` (aarch64 and riscv64 only): leave it alone, and reuse its repository-root and output-escaping helpers (xtask-1, xtask-10) by making them `pub(crate)` if they are not.
- **Pure functions take their inputs** (root path, architecture, flags) and return `Vec<String>`/`Vec<(String, Option<String>)>`, so tests assert exact vectors without starting a process (xtask-6: each test names the mutation it catches).
- **Entry to Rust.** `entry.rs` (the approved `unsafe` module) has the `global_asm!` stub and `#[unsafe(no_mangle)] extern "C" fn rust_entry(hartid: usize, dtb: usize) -> !`, which calls the safe `crate::boot::kmain` (new `boot.rs`, not in the approved list, so it holds no `unsafe`).
- **`kernel` additions** (safe, host-tested): `kernel::report::panic_report(w: &mut dyn core::fmt::Write, location: Option<(&str, u32, u32)>, message: &dyn core::fmt::Display) -> core::fmt::Result`, printing `panicked at <file>:<line>:<column>: <message>\n` (or `panicked at <unknown location>: ...`), and `kernel::poll::poll_until(limit: u32, f: impl FnMut() -> bool) -> bool`, true if `f` returned true within `limit` calls. The handler adapts `PanicInfo` to those arguments.
- **UART** in `hw::riscv64::uart`: `pub struct Uart` (zero-sized, constructor `unsafe fn new() -> Uart` documenting the address contract) with `pub fn write_byte(&mut self, b: u8) -> Result<(), fmt::Error>` (as built; see Deviations) using `poll_until(1_000_000, ..)` on the line-status register (offset 5, bit 5), a volatile write to offset 0, and `impl core::fmt::Write`. Base `0x1000_0000`.
- **Marker strings** are constants in `image.rs` (as built: `image at 0x80200000`; `: deliberate`; see Deviations, step 6), and the kernel's output uses the same words, asserted by a test that formats the line `boot.rs` builds (a pure `fn banner(hart, addr, w)` in `kernel::report`, so the host sees it).

## 2. Steps

### Step 1: `build` and `run` commands: architecture table and parsing (R1, R2)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs` (new), `xtask/src/main.rs`, `xtask/src/targets.rs`
- **Test first:** one test per row of R1/R2, each failing before the code exists and each naming its mutation: `build --arch riscv64` and `run --arch riscv64` parse; `run --arch riscv64 --panic` sets `panic`; rejected: no `--arch`, `--arch` with no value, `--arch` twice, `--arch sparc`, an unknown flag, `build --panic`, `--panic` twice; `x86_64` and `aarch64` parse but `image::check_runnable(arch)` returns an error naming `#114` and `#113` respectively, and `riscv64` returns `Ok`. Run `cargo nextest run -p xtask --no-fail-fast image` before the code (compile failure), then with stubs to see assertion failures.
- **Change:** `Arch { X86_64, Aarch64, Riscv64 }` in `targets.rs` with `name()`, `triple()` (the three of `TRIPLES`) and a `from_name`; `Command::Build { arch }` and `Command::Run { arch, panic }`; parsing follows the existing `only`/`parse_spike` style; `execute` calls `image::build`/`image::run`, which for now call `check_runnable` and then return `Err("not wired yet")`. Add both commands to the "missing command" hint.
- **Verify:** `cargo nextest run -p xtask image` passes; `cargo xtask build --arch aarch64` prints the `#113` message and exits non-zero without starting a process; `cargo xtask ci --quick`.
- **Commit:** `feat(xtask): parse build and run with --arch, reject unbuilt architectures (#112)`

### Step 2: safe helpers in `kernel`: panic report and bounded poll (R9)

- [x] **Who:** builder
- **Files:** `crates/kernel/src/lib.rs`, `crates/kernel/src/report.rs` (new), `crates/kernel/src/poll.rs` (new), `crates/kernel/README.md`
- **Test first:** unit tests in each new file (host, `cargo nextest run -p kernel`): `panic_report` with a location gives exactly `panicked at crates/x.rs:12:5: boom\n`; without a location gives the `<unknown location>` form; into a writer that always returns `Err` it returns `Err` and does not panic; a fixed 64-byte buffer writer too small for the message returns `Err` after writing a prefix. `poll_until(3, f)` with `f` true on call 3 is true and calls `f` three times; false forever returns false after exactly `limit` calls; `limit = 0` returns false and calls nothing. `banner(7, 0x8020_0000, w)` writes exactly `kernel-image: riscv64 booted, hart 7, image at 0x80200000\n`. Mutation to check by hand once: an off-by-one in `poll_until`'s count must fail a test.
- **Change:** the three functions, `#![no_std]`, no `alloc`, no `unsafe`; docs on every item. README Contents lists the modules.
- **Verify:** `cargo nextest run -p kernel`; `cargo xtask ci --quick`.
- **Commit:** `feat(kernel): panic report, bounded poll and boot banner formatting (#112)`

### Step 3: the riscv64 image: link script, entry, UART, `kmain`, panic handler (R3 image half, R4, R8, R9)

- [x] **Who:** builder
- **Files:** `crates/kernel-image/link/riscv64.ld` (new), `crates/kernel-image/src/{main,entry,boot,panic}.rs` (`boot.rs` new), `crates/kernel-image/Cargo.toml` (`[features] boot-panic = []`), `crates/hw/src/riscv64.rs` (or `riscv64/uart.rs` with `mod uart` inside the approved `riscv64` module), `xtask/src/check_unsafe.rs` only if the checks reject the layout (stop and report: the spec says the approved list does not change)
- **Test first:** `cargo build -p kernel-image --target riscv64imac-unknown-none-elf` already links with the stub; the failing check is `llvm-readelf -lh` on the result showing no segment at `0x80200000` and an entry other than `_start`'s address. Record that output, then make it pass. For clippy: `cargo xtask clippy` must stay green for all three triples (`boot-panic` is covered by `--all-features`).
- **Change:** as spec §4.3. Link script after the spikes' `spikes/boot-path/link-riscv64.ld` in layout only (ADR 0001: written fresh, not copied): VMA = LMA = `0x80200000`, `.text._start` first, a 16 KiB NOLOAD `.stack`, and the symbols `__image_start`, `__image_end`, `__bss_start`, `__bss_end`, `__stack_top`. `entry`: stub sets `sp`, clears `.bss` in a loop, `tail`s to `rust_entry`; `unsafe extern "C" { safe static __image_start: u8; }` and `pub(crate) fn image_start() -> usize` using `&raw const`. `boot::kmain` prints the banner through the `Uart` (ignoring write errors), calls `panic!("deliberate")` under `#[cfg(feature = "boot-panic")]`, else loops on `wfi` behind a safe wrapper in `hw::riscv64` (`pub fn wait_for_interrupt()`). `panic.rs` is a handler per architecture by `cfg`: riscv64 builds the writer and calls `panic_report`, ignoring errors, then parks; `x86_64` and `aarch64` keep the spin stub; `_start` and `kmain` for those two stay the existing stub. Every `unsafe` carries `SAFETY`.
- **Verify:** `cargo xtask clippy`; `cargo xtask check-unsafe`; `cargo build -p kernel-image --target riscv64imac-unknown-none-elf --features boot-panic` (with the link script argument passed by hand: `cargo rustc ... -- -C link-arg=-T$PWD/crates/kernel-image/link/riscv64.ld`); `llvm-readelf -lhs` shows one `LOAD` at `0x80200000` and entry equal to `_start`; paste it. No QEMU.
- **Commit:** `feat(kernel-image): riscv64 entry, UART and panic handler, linked at 0x80200000 (#112)`

### Step 4: `build` runs the compile (R3)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`
- **Test first:** tests on two pure functions: `build_args(root, arch, panic)` equals (as planned; the review added `--locked`, `--message-format=json-render-diagnostics` and `-C metadata=<hash>`, see Deviations) `["rustc", "-p", "kernel-image", "--target", "riscv64imac-unknown-none-elf", ("--features", "boot-panic" only when panic), "--", "-C", "link-arg=-T<root>/crates/kernel-image/link/riscv64.ld"]`; `build_env(parent_env)` removes `RUSTUP_TOOLCHAIN`, `CARGO`, `RUSTC`, `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, every `CARGO_BUILD_*` and `CARGO_TARGET_*`, and sets `RUSTUP_AUTO_INSTALL=0`, leaving `PATH`, `HOME` and others. Mutations named in the tests: keeping one family, a prefix match too loose (`CARGO_HOME` must survive), `--features` always on.
- **Change:** `image::build` runs `cargo` in the root found by `git rev-parse --show-toplevel`, prints the ELF path, returns it as `PathBuf` for `run`; child output printed with control characters escaped (reuse the helper).
- **Verify:** tests pass; `RUSTFLAGS='-D warnings' cargo xtask build --arch riscv64` exits 0 and prints `target/riscv64imac-unknown-none-elf/debug/kernel-image`; `llvm-readelf -h` on it shows the entry from step 3; `cargo xtask ci --quick`. No QEMU.
- **Commit:** `feat(xtask): build the kernel image for riscv64 (#112)`

### Step 5: `run` starts QEMU under the limits (R5, R6, R7)

- [x] **Who:** builder
- **Files:** `xtask/src/image.rs`, `xtask/src/qemu.rs` only to make an item `pub(crate)`
- **Test first:** (as built, `qemu_args(arch, elf)` and `marker(arch, panic)` take an `Arch` and return `Result`; review round 1) `qemu_args(elf)` equals exactly `COMMON` then `["-M","virt","-smp","1","-bios","default","-kernel",<elf>]`, and a test asserts no `-drive`, `-device`, `-accel`, `-serial`, `-gdb`, `-s`, `-netdev`, `-net`, `-virtfs`, `-fsdev`, `-display` and a single `-m`; `marker(panic)` returns the two strings of the plan's Approach; `DEADLINE` is 20 s; `log_path(root, arch)` is `<root>/target/run/riscv64.log`. A runner test with a stand-in program (a shell loop printing without stopping, finite) shows `run_one` returns false at the deadline: only if no such test exists in `qemu.rs` for `run_one` (xtask-3); the existing ones cover it, so cite them instead of adding one. The exit-code mapping (`Ok(true)` is 0, `Ok(false)` is an error carrying the last 10 log lines, escaped) is a pure function with three tests.
- **Change:** `image::run` builds (step 4), creates `target/run/`, calls `run_one` with `qemu-system-riscv64` (the `doctor` helper that finds the binary, if there is one; otherwise `PATH`) and the marker, then prints the result. Missing QEMU gives the install hint style of the other commands. **It does not run QEMU in any test.**
- **Verify:** `cargo nextest run -p xtask image`; `cargo xtask ci --quick`. Not run against QEMU in this step.
- **Commit:** `feat(xtask): run the riscv64 image under QEMU with a deadline (#112)`

### Step 6: first boots, and the evidence (R4, R5, R6)

- [x] **Who:** main session announces, then builder runs
- **Files:** `docs/chunks/020-xtask-build-run-riscv64-boot/log.toml`
- **Test first:** none to write; the first run is the evidence, and its outcome is recorded whatever it is.
- **Change:** after `cargo xtask ci --quick` passes and the main session has announced it in the session, the builder runs, once each: `cargo xtask run --arch riscv64` and `cargo xtask run --arch riscv64 --panic`, with `ulimit -v`-free defaults (the runner's caps are the limits; no other process is started). Log, naming the commit they ran on (specs-4): the full serial output, the exit codes, `target/run/riscv64.log` size, and `llvm-readelf -lhs` of the ELF (the layout and the `image at` address equal to `0x80200000`). A failure is logged and fixed in a `fix:` commit through the earlier step's files, then the run is repeated. After each run, confirm no `qemu-system-riscv64` process remains (`pgrep -lf qemu-system-riscv64`; if the sandbox hides it, say so).
- **Verify:** both runs exit 0; the log entries hold the output.
- **Commit:** `docs: log the first riscv64 boots (#112)`

### Step 7: where `-kernel` places the image (R10)

- [x] **Who:** builder
- **Files:** `docs/chunks/020-xtask-build-run-riscv64-boot/log.toml` (the experiment edits `crates/kernel-image/link/riscv64.ld` locally and `git checkout`s it afterward; nothing else is committed)
- **Test first:** n/a, an experiment. The expected observation to record first: with VMA ≠ LMA either the printed `image at` equals the LMA (QEMU loads by physical address, the code ran where it was loaded) or the image prints nothing.
- **Change:** announce, then edit the link script so the segment's VMA is `0x8040_0000` and its LMA (`AT`) stays `0x8020_0000`, boot once with `cargo xtask run --arch riscv64` (the same limits), record the output and which of the two cases it was. If silent, redo with an entry that prints a pc-relative address from assembly alone (a throwaway local change, reverted). Then `git checkout crates/kernel-image/link/riscv64.ld` and confirm `git status` is clean. Log the result and the commit it ran on.
- **Verify:** `git status --short` prints nothing for `crates/`; the log entry holds the command output.
- **Commit:** `docs: log where QEMU places the riscv64 image (#112)`

### Step 8: documentation and the ADR 0005 annotation (R10)

- [x] **Who:** main session
- **Files:** `xtask/README.md` (Contents `src/`, Commands table; replace "Commands to build, run and test the kernels under QEMU arrive with M2" with what exists), `crates/kernel-image/README.md` (link script, `boot-panic`, `boot.rs`, entry), `crates/hw/README.md` (the UART), `crates/kernel/README.md` (done in step 2: check), `crates/README.md` only if the layering text changes, `docs/adr/0005-boot-path-and-toolchain.md` (a dated annotation after decision 7: the riscv64 answer from step 7, and that the link is VMA = LMA until paging, plus the follow-up issue number for the HS-mode question), `docs/chunks/020-…/log.md`
- **Test first:** `cargo xtask check-docs` and `typos` pass before; after writing, `git grep` for the old sentence "arrive with M2" returns nothing in the READMEs (run after `git add`, specs-8); it still matches chunk 001's spec and this plan, which quote it.
- **Change:** as listed. Open the HS-mode follow-up issue only at close-out (stage 7), then fill its number into the annotation in the close-out commit.
- **Verify:** `cargo xtask check-docs`, `typos`, `git grep -n 'arrive with M2' -- '*.md'`.
- **Commit:** `docs: document build and run, annotate ADR 0005 decision 7 (#112)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist: the parsing tests (step 1), `run` and `--panic` output in `log.md` (step 6), the layout and placement answer (steps 6 and 7), READMEs and the ADR annotation (step 8). Every requirement R1 to R10 has a step: R1/R2 step 1; R3 steps 3 and 4; R4 steps 3 and 6; R5, R6 steps 5 and 6; R7 step 5; R8 step 3 (`check-unsafe`); R9 steps 2 and 3; R10 steps 7 and 8.

## 4. Lessons

- xtask-1, xtask-3, xtask-6, xtask-9, xtask-10: followed (steps 1, 4, 5).
- xtask-8, xtask-13: followed: no `#[path]`, `include!` or macro tricks; the new modules are plain `mod` items, and `check-unsafe` runs in step 3.
- docs-2, docs-3, docs-4, docs-5: followed (typos before `ci`; claims point at log entries; grep over all tracked text).
- specs-1, specs-3, specs-4, specs-8: followed (one test per row in step 1; evidence names its commit in steps 6 and 7; grep after staging in step 8).
- interfaces-6: n/a, `hw` is not shared by separately compiled images.

## 5. Deviations

- Step 1: `Arch::triple` has no non-test caller until step 4, so it carries `#[cfg_attr(not(test), expect(dead_code, ...))]`; step 4 removes it. The separate stub stage of test-first was skipped (compile failure only).
- Step 2: clippy pedantic needed `# Errors` docs, `writeln!`, and `#[allow(clippy::missing_panics_doc)]` on the two test modules; `lib.rs` gains `#[cfg(test)] extern crate std;`. The "prefix written" assertion in the 64-byte test is weak (checks only that something was written and matches the start).
- Step 3: `Uart::new` is `unsafe` as planned, but `boot.rs` and `panic.rs` are not approved `unsafe` modules, so the one call sits in `entry::uart()` (approved module); `Default` dropped. `llvm-readelf` is absent from `llvm-tools`; `llvm-readobj --elf-output-style=GNU` from the sysroot is used instead.
- Step 4: the escape helper in `spike/compile.rs` escapes newlines too, so `image.rs` has its own `escape_control` (keeps `\n` and `\t`); the root comes from `doctor::repository_root`. `build_elf(arch)` has no `panic` parameter yet: step 5 adds it for `run --panic`.
- Step 5: `build_elf` gained a `panic` parameter; `qemu.rs` needed no change (`run_one_in` already creates the log directory); the binary is found on `PATH` (no `doctor` helper exists).
- Step 6 (fix): the plan's markers were prefixes of output lines, so QEMU was killed before the rest of the line (the `image at` address, the panic location) was printed. `marker(false)` is `image at 0x80200000`, `marker(true)` is `: deliberate`, and `panic_location_ok` checks `panicked at crates/kernel-image/src/<file>.rs:<digits>:` in the log (R6).
- Step 3: `write_byte` returns `Result<(), core::fmt::Error>`, not `Result<(), TimedOut>`: it is the error `fmt::Write` needs, and a timeout is the only failure.
- Review round 1: `build_args` also passes `--locked` and `--message-format=json-render-diagnostics` (the ELF path comes from cargo); `build_env` shares `spike::compile::is_removed`; the per-architecture run facts (`RunFacts`: QEMU binary, machine arguments, load address) are in `xtask/src/targets.rs`, as spec 4.1 says, and `qemu_args`, `marker` and `run` take `Arch`.
- Step 7 (fix): cargo does not track the link script passed through `-C link-arg`, so editing it left a stale ELF and `run` could pass against it. `build_args` takes a hash of the script's bytes and passes `-C metadata=<hash>`.
- Step 8: `typos` (not part of `ci --quick`) flagged the UART status-bit constant, now `LSR_TX_EMPTY` (own commit), and abbreviated readelf field names, now written out in `log.md`. The ADR 0005 annotation says the HS-mode follow-up issue is opened at close-out; its number is filled in then.
