# 013 log: Test strategy and the `unsafe` policy

- **Status:** Living (2026-12-06). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-06 decision Scope (maintainer, brainstorm): research note, ADR superseding ADR 0002, and a small spike under `spikes/`; no `xtask/` change.
- 2026-12-06 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, AGENTS.md, CONTRIBUTING.md, spikes/** -> docs-1, docs-3, docs-4, docs-5, spikes-1, spikes-2, spikes-3, spikes-4, specs-4, specs-6, specs-7

- 2026-12-06 decision `unsafe` policy (maintainer, brainstorm): confined and checked: named modules, SAFETY comments, `forbid(unsafe_code)` elsewhere, Miri and Kani on host-runnable code; no mandatory safe-wrapper crate.
- 2026-12-06 decision Nightly (maintainer, brainstorm): allowed for host-side checking tools only (Miri); the core stays on stable (ADR 0005).
- 2026-12-06 decision QEMU in CI (maintainer, brainstorm): ADR commits to headless TCG boot tests on all three architectures with serial output and a pass/fail exit, bounded by a timeout; HVF a local extra; record/replay and plugins recorded as options.
- 2026-12-06 note `gh` fails inside compound shell commands (sandbox cannot read its config); run each alone.

- 2026-12-06 done grill cold read (`spec-reader`): 7 questions, all settled without the maintainer. Facts checked: the runner returns only whether the marker was seen (`xtask/src/qemu.rs`, `wait_for_marker`); a spike needs exactly one `bin`; Miri, Kani and `loom` are in dev-environment §4 (spec said §5, fixed); `reference/text/` has no PSCI document.
- 2026-12-06 decision Main session's calls from the cold read, all in the spec: failure run omits the marker, QEMU exit status unverified and left to M2's tooling chunk; aarch64 has no failure code without semihosting, ADR decides; riscv64 runs `-bios none` (finisher) and `-bios default` (SBI SRST); host crate is a `lib` beside the `bin`; Kani tried only if it installs, nightly allowance covers its own toolchain; ADR states the exact lint shape (`deny` plus `allow`, or per-crate `forbid`); spikes exempt from the new rules but repointed at ADR 0006.
- 2026-12-06 decision Spec approved by the maintainer; status Accepted (2026-12-06). ADR 0006 is accepted with it.
- 2026-12-06 done plan written: 9 steps (2 spike by builder, 5 note sections by researcher, ADR and policy text by main session). No new lesson paths: the spec's paths are inside the stage 1 list.

- 2026-12-06 done step 1 spike `spikes/testing/` (uncommitted; ran on top of commit bb0bc28998c1f12926f6847bfd360dc8cfa96d38 plus the working tree). Test first: `cd spikes/testing && cargo test --lib` against `todo!()` bodies: `test result: FAILED. 0 passed; 3 failed` (`panicked at src/ring.rs:27:9: not yet implemented`).
- 2026-12-06 done lint first: `cargo clippy --lib --locked` with the `unsafe` block in `src/mmio.rs` lacking a comment: `error: unsafe block missing a safety comment` (`#![deny(clippy::undocumented_unsafe_blocks)]`). After adding the `// SAFETY:` comment: `Finished dev profile`, exit 0; same with `--profile test`. Implemented bodies: `cargo test --lib`: `4 passed; 0 failed` (3 ring tests, 1 mmio test).
- 2026-12-06 done `cargo xtask spike check` exit 0 (same commit and working tree): `ok spike testing: metadata (1 runs)`, `ok spike testing: build aarch64`, `ok spike testing: deny`. The stub bin builds with 1 warning (no entry symbol or unused code; not inspected further, step 2 replaces it).
- 2026-12-06 dead-end Miri: `rustup component add --toolchain nightly-2026-11-12 miri` (miri is not installed for that nightly or for `nightly`; `cargo +nightly-2026-11-12 miri --version` says `'cargo-miri' is not installed`) fails in the sandbox: `error: component download failed for miri-aarch64-apple-darwin: error opening file for download: cleaning up cached downloads: No such file or directory (os error 2)`. Not worked around; needs `! rustup component add --toolchain nightly-2026-11-12 miri` run by the maintainer. Miri part unverified.
- 2026-12-06 dead-end Kani: `cargo-kani` is not installed (`which cargo-kani` empty); `cargo install --locked kani-verifier` fails: `[56] Failure when receiving data from the peer (CONNECT tunnel failed, response 403)`, `error: download of config.json failed`; sandbox reported `deny network-outbound index.crates.io:443`. Not worked around. Kani unverified (spec §4.3 allows this).
- 2026-12-06 lesson? A `bin` that is `no_std`/`no_main` with a `#[panic_handler]` breaks `cargo test --tests` and `cargo clippy --tests` for the spike (duplicate `panic_impl`, E0152); run host checks with `--lib` (and `--profile test` for clippy of test code).

- 2026-12-06 done step 2 test first (on e035717 plus the working tree): with the stub `bin` and the placeholder run, `cargo xtask spike run testing` gave `FAIL spike testing/aarch64-stub: no "SPIKE DONE" within 10 s` and `xtask: spike testing: 1 run(s) failed`, exit 1 (the stub cannot exit, so it took the whole deadline).
- 2026-12-06 done step 2 runs (on e035717 plus the working tree), `cargo xtask spike run testing`, exit 1 as designed: `ok aarch64-psci-ok` (line `arch=aarch64 mech=psci-system-off CurrentEL=0x1 psci_version=0x10001`), `FAIL aarch64-psci-fail`, `ok riscv64-finisher-ok` (`mode=M a0=0 mhartid=0`), `FAIL riscv64-finisher-fail`, `ok riscv64-srst-ok` (OpenSBI v1.8.1, `Standard SBI Extensions: time,rfnc,ipi,base,hsm,srst,...`, `mode=S probe_srst_err=0 probe_srst=1`), `FAIL riscv64-srst-fail`; each FAIL is `no "SPIKE DONE" within 20 s` and `xtask: spike testing: 3 run(s) failed`. Per arch: `--arch riscv64` took 0.59 s total and `--arch aarch64` 0.44 s, so the fail runs ended by QEMU exiting, not by the deadline.
- 2026-12-06 surprise The runner's FAIL text says "within N s" also when QEMU exited early (`wait_for_marker` returns false on end of input); the elapsed time is the way to tell. Not changed (xtask is out of scope).
- 2026-12-06 done aarch64 failure code: PSCI `SYSTEM_OFF` (0x84000008) has no status argument; `SYSTEM_RESET` (0x84000009) would reboot, so the fail run uses the same `SYSTEM_OFF` and is told apart only by the withheld marker. No failure code without semihosting, as the spec expected (semihosting not tried).
- 2026-12-06 done riscv64 `-bios default`: OpenSBI's Domain0 region table lists `0x100000-0x100fff` with S/U `(R,W)`, so S-mode may reach the finisher; not tried (the SRST runs are the spec's).
- 2026-12-06 done step 2 checks (same tree): `cd spikes/testing && cargo test --lib` 4 passed; `cargo clippy --lib --locked` clean; `cargo clippy --bins` for aarch64 `psci`, riscv64 `srst`, riscv64 `finisher,fail` clean; `cargo xtask spike check` exit 0 (`ok spike testing: deny`; deny prints "unmatched license allowance" warnings only); `typos` on the chunk folder and `spikes/testing` exit 0. Not run: QEMU exit status, HVF, semihosting, any hand-started QEMU (the runner was used throughout).
- 2026-12-06 decision Spike `bin` holds the `unsafe` for asm and the finisher write in the arch files, only the UART goes through `mmio.rs`; the README says so. Run list is exactly the six runs of the step; the finisher-from-S-mode run was left out.

- 2026-12-06 done Miri ran (run by the maintainer outside the sandbox, which blocks Miri's sysroot build: it needs index.crates.io; `rustup component add` of `miri` and `rust-src` for `nightly-2026-11-12` also ran outside it). `cd spikes/testing && cargo +nightly-2026-11-12 miri test --lib` on the lib as committed in e035717cbaa05775cbb7931a3911d4e0662683ec (the lib is unchanged in ac7ea93): `Preparing a sysroot for Miri (target: aarch64-apple-darwin)... done`, `4 passed; 0 failed`, no undefined behaviour reported. Corrects the step 2 entries' `on e035717 plus the working tree`: those runs are in commit ac7ea93.

- 2026-12-06 done step 3 lint experiment "lint shape" (repository at commit 3398c5c5e1b1d2d87b3de78f292d99a97059bec5, no repository file used; `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `clippy 0.1.100 (0ef1bc3860 2026-11-09)`, aarch64-apple-darwin host). One fresh edition-2024 `no_std` lib crate per case under `$TMPDIR/lintexp`, each built with `cargo build --quiet` (clippy cases with `cargo clippy --quiet`); errors listed by their first line:
  - (a) `#![deny(unsafe_code)]` at the root, `#[allow(unsafe_code)]` on module `hw` holding an `unsafe` block, a safe module beside it: exit 0, no diagnostics.
  - (b) `#![forbid(unsafe_code)]` at the root, same `#[allow]` module: exit 101, `error[E0453]: allow(unsafe_code) incompatible with previous forbid` (note: "`forbid` level set here", "overruled by previous forbid") and `error: usage of an \`unsafe\` block`.
  - (c) `deny` at the root, `unsafe` block in a module without `allow`: exit 101, `error: usage of an \`unsafe\` block`.
  - (d) `#![forbid(unsafe_code)]` as an inner attribute of a module, `#[allow(unsafe_code)]` on a function inside it: exit 101, the same E0453 and `usage of an \`unsafe\` block`.
  - (e) `deny` at the root, no `unsafe` block, items only: exit 101, `declaration of an \`unsafe\` function`, `declaration of an \`unsafe\` trait`, `implementation of an \`unsafe\` trait`, `declaration of a \`no_mangle\` function` (for `#[unsafe(no_mangle)]`), `declaration of a function with \`link_section\``, `usage of \`core::arch::global_asm\`` (note: "using this macro is unsafe even though it does not need an \`unsafe\` block"); also `invalid Mach-O section specifier`, a host artefact of the test's section name.
  - (f) no lint attributes, `unsafe fn` whose body calls `core::ptr::write_volatile` without an inner block: exit 0, `warning[E0133]: call to unsafe function \`core::ptr::write_volatile\` is unsafe and requires unsafe block`, note "`#[warn(unsafe_op_in_unsafe_fn)]` (part of `#[warn(rust_2024_compatibility)]`) on by default".
  - (g) `deny` at the root; a `macro_rules!` expanding to an `unsafe` block, defined in a `#[allow(unsafe_code)]` `#[macro_use]` module and invoked in another module: exit 101, `usage of an \`unsafe\` block` at the invocation.
  - (h) `#![deny(clippy::undocumented_unsafe_blocks, clippy::multiple_unsafe_ops_per_block, clippy::missing_safety_doc)]`, `cargo clippy`: exit 101, `unsafe function's docs are missing a \`# Safety\` section`, 2 x `unsafe block missing a safety comment`, `this \`unsafe\` block contains 2 unsafe operations, expected only one`, 3 x `this public function might dereference a raw pointer but is not marked \`unsafe\``.
  - (h2) the same code with no lint attributes: `cargo clippy` gives `#[deny(clippy::not_unsafe_ptr_arg_deref)]` and `#[warn(clippy::missing_safety_doc)]` "on by default" and nothing about safety comments; adding `-- -W clippy::pedantic` changes nothing; `-- -W clippy::restriction` adds `undocumented-unsafe-blocks` and `multiple-unsafe-ops-per-block` ("implied by `-W clippy::restriction`") and warns "`clippy::restriction` is not meant to be enabled as a group".
  - (i) Cargo.toml `[lints]` with `workspace = true` and `rust.unsafe_code = "forbid"`: exit 101, `failed to parse manifest`, "cannot override \`workspace.lints\` in \`lints\`, either remove the overrides or \`lints.workspace = true\` and manually specify the lints".
  - (j) Cargo.toml `[lints.rust] unsafe_code = "forbid"`, `#[allow(unsafe_code)]` module in source: exit 101, E0453 and `usage of an \`unsafe\` block`.
  - (k) Cargo.toml `[lints.rust] unsafe_code = "deny"`, one `#[allow(unsafe_code)]` module and one module without: exit 101, a single `usage of an \`unsafe\` block`, in the module without the `allow`.
  - (l) no lint attributes: `core::arch::asm!("nop")` outside `unsafe`, `#[no_mangle]` and `#[naked]` without `unsafe(...)`: exit 101, `error[E0133]: use of inline assembly is unsafe and requires unsafe block` and 2 x `unsafe attribute used without unsafe`.
  - (m) `deny` at the root: `unsafe extern "C" { safe fn ext_fn(); }`, `#[unsafe(export_name = "renamed")]`, `pub static mut COUNTER: u32 = 0;`: exit 101, `usage of an \`unsafe extern\` block` and `declaration of a function with \`export_name\``; the `static mut` declaration is not flagged.
- 2026-12-06 done step 3 lint defaults: `rustc -W help` (1.100.0) lists `unsafe-code` and `unsafe-op-in-unsafe-fn` at default `allow`, `static-mut-refs` and `unused-unsafe` at `warn`, `deref-nullptr` at `deny`, and `unsafe-op-in-unsafe-fn` in the `rust-2024-compatibility` group. `cargo clippy --explain undocumented_unsafe_blocks` (0.1.100): checks "for \`unsafe\` blocks and impls without a \`// SAFETY: \` comment", which "must appear on the line(s) preceding the unsafe block with nothing appearing in between".
- 2026-12-06 done step 3 Theseus at commit 1fbfe567075a65ed749b6680db1aeb538819c70c (`gh api repos/theseus-os/Theseus/commits/theseus_main`, committed 2024-09-22, the last push): GitHub code search `unsafe_code repo:theseus-os/Theseus` (2026-12-06) returns 0 results; `curl` of four `applications/` crates' `src/lib.rs` at that commit, grep `unsafe *(\{|fn|impl)`: `loadc` line 112 (`unsafe { core::mem::transmute(...) }`), `bm` line 511, `heap_eval` lines 190 and 191, `test_libc` lines 25 and 34.
- 2026-12-06 done step 3 Asterinas at commit 6b1ee8397bf00630b7db939e32c82ffcc4be9741 (`gh api repos/asterinas/asterinas/commits/main`, 2026-12-05): `kernel/src/lib.rs` line 7 `#![deny(unsafe_code)]`; root `Cargo.toml` `[workspace.lints]` names no unsafe lint; `ostd/src/lib.rs` has `unsafe fn` and `unsafe` blocks from line 81. GitHub code search (2026-12-06): `"deny(unsafe_code)" repo:asterinas/asterinas` 49 results (kernel crates, components and the OSDK templates among them); `"allow(unsafe_code)" repo:asterinas/asterinas` 0 results.
- 2026-12-06 done step 3 Redox kernel at commit 85743b656f69ced98f0236d08f284ef12f2620ab (GitLab API, committed 2026-12-01): `Cargo.toml` edition 2024; `[lints.clippy]` sets `not_unsafe_ptr_arg_deref = "deny"` and no safety-comment lint; `[lints.rust]` sets `static_mut_refs = "warn"` ("FIXME deny once all occurrences are fixed"); no `unsafe_code` setting in `Cargo.toml` or the `#![...]` attributes of `src/main.rs`; `rust-toolchain.toml` channel `nightly-2026-05-24`. Redox book at commit 4741931d6708c47e504d19ba7f5870b8cf8d2462 (2026-11-26): `src/why-rust.md` "## Unsafes", `src/rusting-properly.md` line 13. `doc.redox-os.org/book/ch01-06-why-rust.html` returned 404.
- 2026-12-06 done step 3 Tock at commit 68474d1430aa0c8fea1a1a0aecabd913b236fdbd (`gh api repos/tock/tock/commits/master`, 2026-12-04): `capsules/core/src/lib.rs` and `capsules/extra/src/lib.rs` line 5 `#![forbid(unsafe_code)]`; `kernel/src/lib.rs` lines 94 and 97 `#![deny(clippy::missing_safety_doc)]`, `#![deny(clippy::undocumented_unsafe_blocks)]`, with comments that as of September 2026 they start with the kernel crate; `doc/CodeReview.md` "`unsafe` Code".
- 2026-12-06 dead-end step 3 The Asterinas book page `.../rust-guidelines/language-items/unsafety.html`, returned by a web search, gives 404; the same rules were read from the book source at the commit above (`book/src/to-contribute/coding-guidelines/for-security/memory-safety.md`).
- 2026-12-06 surprise step 3 Theseus's book forbids `unsafe` in `applications/`, but four application crates at its last commit contain `unsafe` blocks, and no `unsafe_code` lint setting was found: the rule is not compiler-enforced there.
- 2026-12-06 lesson? A `#[allow(unsafe_code)]` module does not leak through a local `macro_rules!`: the lint fires where the macro is expanded (case g), so confinement by module survives macros defined in the allowed module. Not tested for macros from another crate.
- 2026-12-06 done step 3 note `docs/research/testing-and-unsafe.md` created (status, provenance, §1 "`unsafe` practice", 1.1 to 1.5) and indexed in `docs/research/README.md`; `cargo xtask check-docs`: `check-docs: 0 problems`; `typos docs/research docs/chunks/013-test-strategy-unsafe-policy`: exit 0 (on 3398c5c5e1b1d2d87b3de78f292d99a97059bec5 plus the working tree, uncommitted).

- 2026-12-06 done step 4 host harness re-run (repository at e99b34b9215ce1999ce6a9b9efb6ae4deba9dd18, clean tree; `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, `cargo-nextest 0.9.151`): in `spikes/testing`, `cargo test --lib`: `4 passed; 0 failed`; `cargo test --tests`: exit 101, `error[E0152]: found duplicate lang item \`panic_impl\``, `could not compile \`testing\` (bin "testing" test)`; `cargo test --doc`: `running 0 tests`, `ok`.
- 2026-12-06 done step 4 Miri in the sandbox (same commit): with the sysroot already prepared by the maintainer's run, `cargo +nightly-2026-11-12 miri test --lib` in `spikes/testing` ran inside the sandbox: `4 passed; 0 failed`, exit 0; `cargo +nightly-2026-11-12 miri --version`: `miri 0.1.0 (3ef0c22cdb 2026-11-11)`.
- 2026-12-06 done step 4 Miri limits, two throwaway `no_std` lib crates under `$TMPDIR` (no repository file; same toolchains): (1) a test calling `core::arch::asm!("nop")`: `cargo test --lib` `1 passed`; under Miri `error: unsupported operation: inline assembly is not supported`. (2) a test doing `write_volatile` one byte past a `[u8; 4]`: `cargo test --lib` `1 passed` (not caught); under Miri `error: Undefined Behavior: memory access failed: attempting to access 1 byte, but got alloc40708+0x4 which is at or beyond the end of the allocation of size 4 bytes`.
- 2026-12-06 done step 4 Kani re-checked: `which cargo-kani` prints `cargo-kani not found`; not installed, not retried (the sandbox blocks the install, entry "Kani" above). Latest release `kani-0.68.0 2026-09-16T03:43:14Z` (`gh api repos/model-checking/kani/releases/latest`). Miri README read at master, head `0b704928bf099580349dffceae7866a4b18c9bd3` (`gh api repos/rust-lang/miri/commits/master`, 2026-12-06).
- 2026-12-06 done step 4 sources read 2026-12-06: rustc book "Tests" (`--test` links libtest, "part of the standard library"); nextest "Running tests" (doctests "currently not supported"; run `cargo test --doc`); nextest "Why process-per-test"; Kani book "Getting started", "Rust feature support", "Loops, unwinding, and bounds". `cargo xtask test` read from `xtask/src/main.rs` (`run_tests`, `ci_steps`) and `cargo xtask spike check` from `xtask/src/spike.rs` (`check_with`) at e99b34b9215ce1999ce6a9b9efb6ae4deba9dd18.
- 2026-12-06 done step 4 `rustc --explain E0152` (1.100.0): "A lang item was redefined." and "Lang items are already implemented in the standard library. Unless you are writing a free-standing application (e.g., a kernel), you do not need to provide them yourself."
- 2026-12-06 surprise step 4 Miri runs inside the sandbox once its sysroot exists: only the first run (sysroot build, crates.io) needs to leave it.
- 2026-12-06 done step 4 note part "## 2. Host tests and verification tools" (2.1 to 2.8) appended to `docs/research/testing-and-unsafe.md`; part 1 not edited. `cargo xtask check-docs`: `check-docs: 0 problems`; `typos docs/research docs/chunks/013-test-strategy-unsafe-policy`: exit 0 (on e99b34b9215ce1999ce6a9b9efb6ae4deba9dd18 plus the working tree, uncommitted).

- 2026-12-06 done step 5 versions (repository at 90d869fddea1af785e34f44aeda6e49915e5cdb2, clean tree): `qemu-system-aarch64 --version`, `qemu-system-riscv64 --version`, `qemu-system-x86_64 --version` each print `QEMU emulator version 11.1.3`. No QEMU was started by hand in step 5; the spike's code is unchanged since ac7ea93426819b79fbba7e29f0020f5a6b13472d (`git diff --stat ac7ea93 HEAD -- spikes/testing`: README only).
- 2026-12-06 done step 5 QEMU source read at tag `v11.1.3` (raw.githubusercontent.com, 2026-12-06): `hw/misc/sifive_test.c` (`sifive_test_write`: low 16 bits the status, high 16 bits the code; FAIL calls `qemu_system_shutdown_request_with_code(SHUTDOWN_CAUSE_GUEST_PANIC, code)`, PASS the same with `SHUTDOWN_CAUSE_GUEST_SHUTDOWN`, RESET a reset request); `include/hw/misc/sifive_test.h` (`FINISHER_FAIL = 0x3333`, `FINISHER_PASS = 0x5555`, `FINISHER_RESET = 0x7777`); `hw/misc/debugexit.c` (`isa-debug-exit`, a write requests shutdown with code `(val << 1) | 1`; properties `iobase` default `0x501`, `iosize` default `0x02`); `system/runstate.c` (`shutdown_exit_code` starts at `EXIT_SUCCESS`; at shutdown the status is that code when non-zero, else `EXIT_FAILURE` only for a guest-panic cause with `panic_action` exit-failure); `target/arm/tcg/psci.c` and `target/arm/hvf/hvf.c` (`SYSTEM_OFF` calls `qemu_system_shutdown_request(SHUTDOWN_CAUSE_GUEST_SHUTDOWN)`, no code; the TCG file names "ARM DEN 0022D.b"); `target/arm/kvm-consts.h` (`SYSTEM_OFF` = base `0x84000000` + 8); `hw/riscv/virt.c` (test device at `0x100000` size `0x1000`, created unconditionally, devicetree node compatible `sifive,test1`, `sifive,test0`, `syscon`, plus `/poweroff` `syscon-poweroff` with `value` `FINISHER_PASS` and `/reboot` `syscon-reboot` with `FINISHER_RESET`); `qemu-options.hx` (`-nographic`, `-no-reboot` "Exit instead of rebooting.", `-no-shutdown`, `-action panic=pause|shutdown|exit-failure|none` default shutdown, `-semihosting` with its host-filesystem warning); `docs/about/emulation.rst` "Semihosting" ("only available using TCG emulation"; used "to exit test code while reporting the success state"). `target/arm/psci.c` returned 404 (the file is under `tcg/`).
- 2026-12-06 done step 5 OpenSBI at tag `v1.8.1` (2026-12-06): `gh api "repos/riscv-software-src/opensbi/contents/lib/utils/reset?ref=v1.8.1"` lists `fdt_reset_atcwdt200.c`, `fdt_reset_gpio.c`, `fdt_reset_htif.c`, `fdt_reset_rpmi.c`, `fdt_reset_sg2042_hwmon_mcu.c`, `fdt_reset_sunxi_wdt.c`, `fdt_reset_syscon.c`; in `fdt_reset_syscon.c`, `syscon_do_poweroff(u32 type, u32 reason)` calls `syscon_reset_exec(syscon_reset_get(false, type))`, which writes the node's `value`; `reason` is not used.
- 2026-12-06 done step 5 Arm semihosting specification, `ARM-software/abi-aa` `semihosting/semihosting.rst` at `main`, release `2026Q3` (2026-12-06): `SYS_EXIT (0x18)`, A64 entry takes a two-field block; "if field 1 is `ADP_Stopped_ApplicationExit` then field 2 is an exit status code", "A simulator receiving this request must notify a connected debugger, if present, and then exit with the specified status"; A64 trap `HLT #0xF000`. Arm's PSCI document (DEN0022) not read: `developer.arm.com/documentation/den0022/latest/` redirects to `support.arm.com/...`, which returned only the page title.
- 2026-12-06 done step 5 Limine `CONFIG.md` at `v12.11.2` (2026-12-06): `timeout` "If set to `0`, boot the selected entry instantly, without showing the menu"; `serial` "If set to `yes`, enable serial I/O for the bootloader"; `serial_baudrate` "BIOS only, ignored with Limine UEFI".
- 2026-12-06 done step 5 GitHub (read 2026-12-06): `gh api repos/SpencerAWill/rust-os-experiment --jq .visibility` prints `public`. [Runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), public repositories: Linux x64 `ubuntu-latest` 4 CPU 16 GB; Linux arm64 `ubuntu-24.04-arm`, `ubuntu-26.04-arm` 4 CPU 16 GB; macOS arm64 `macos-latest` 3 CPU (M1) 7 GB; Linux "support hardware acceleration for Android SDK tools"; macOS arm64 "Nested-virtualization is not supported". [Limits](https://docs.github.com/en/actions/reference/limits): "Each job in a workflow can run for up to 6 hours of execution time"; Free plan 20 concurrent jobs, 5 macOS. `actions/runner-images` at 237b61eac51a84fe74d93db2fa0b93a812d3803d (2026-12-04): README maps `ubuntu-latest` to Ubuntu 26.04; `Ubuntu2604-Readme.md` image 20261122.9.1, OS 26.04.1 LTS, `Cargo 1.100.0`, and no line matching `qemu` (grep -i); the 24.04 readme at `main` has none either.
- 2026-12-06 done step 5 Ubuntu packages (packages.ubuntu.com, 2026-12-06): `qemu-system-misc` resolute-updates `1:10.2.1+ds-1ubuntu3.3`, noble-updates `1:8.2.2+ds-0ubuntu1.18`; resolute amd64 file lists: `qemu-system-arm` has `/usr/bin/qemu-system-aarch64`; `qemu-system-misc` has no riscv64 binary; `qemu-system-riscv` has `/usr/bin/qemu-system-riscv64` and `/usr/share/qemu/opensbi-riscv64-generic-fw_dynamic.bin`. `qemu-system-x86` and the x86 firmware packages not checked.
- 2026-12-06 done step 5 repository read at 90d869fddea1af785e34f44aeda6e49915e5cdb2: `.github/workflows/ci.yml` (jobs `fmt`, `clippy`, `test`, `doc`, `check-workflows`, `check-docs`, `typos`, `deny` on `ubuntu-latest`, `macos` on `macos-latest`; no step installs or runs QEMU, `deny` ends with `cargo xtask spike check`; no `timeout-minutes`); `xtask/src/qemu.rs` (`COMMON` = `-nographic -monitor none -no-reboot -m 256M -nic none`; `run_one_in` puts stdout and stderr on one pipe and a `ChildGuard` kills QEMU when it returns; `wait_for_marker` returns false "on the deadline or on end of input"); `xtask/src/spike.rs` (`qemu_args` adds `-name` and `-kernel <elf>`; the `FAIL ... no "<marker>" within <deadline_secs> s` line); `xtask/src/spike/metadata.rs` (`QEMU_FLAGS` = `-M`, `-machine`, `-cpu`, `-accel`, `-smp`, `-m`, `-bios`; `deadline_secs` 1 to 300).
- 2026-12-06 surprise step 5 Read from source, not run: on QEMU `virt` riscv64 an SBI SRST shutdown with reason "system failure" reaches OpenSBI's `syscon-poweroff` driver, which ignores the reason and writes `FINISHER_PASS`; and a finisher FAIL word whose code field is 0 leaves QEMU's status at success. So under `-bios default` a failure code needs the finisher written directly with a non-zero code.
- 2026-12-06 lesson? A guest exit mechanism's status has to be traced to QEMU's exit code through every layer (SBI firmware, the device, `runstate.c`): a reason argument at the top can be dropped silently below.
- 2026-12-06 done step 5 `grep -n -i 'htif\|gpio-poweroff\|gpio-restart\|rpmi\|watchdog'` over QEMU v11.1.3 `hw/riscv/virt.c` prints nothing: of OpenSBI's reset drivers only `syscon` has a node on `virt`.
- 2026-12-06 done step 5 note part "## 3. QEMU boot tests per architecture" (3.1 to 3.10) appended to `docs/research/testing-and-unsafe.md`; parts 1 and 2 not edited. `cargo xtask check-docs`: `check-docs: 0 problems`; `typos docs/research docs/chunks/013-test-strategy-unsafe-policy`: exit 0 (on 90d869fddea1af785e34f44aeda6e49915e5cdb2 plus the working tree, uncommitted).

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
