# 020 log: xtask build and run per architecture, first boot on riscv64

- **Status:** Historical: PR #128 (2026-12-15)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-15 done claimed chunk 020 for #112 (branch chunk/112-xtask-build-run-riscv64-boot); dispatched `lessons-researcher` as the registered agent type.
- 2026-12-15 done lessons: xtask/src/**, crates/kernel-image/**, crates/hw/src/riscv64.rs, docs/chunks/**, docs/adr/** -> xtask-1, xtask-3, xtask-6, xtask-8, xtask-9, xtask-10, xtask-13, docs-2, docs-3, docs-4, docs-5, specs-1, specs-3, specs-4, specs-8, interfaces-6
- 2026-12-15 decision (my call) ADR 0006 decision 15's allow-list check already exists (chunk 019, `xtask/src/check_unsafe.rs`), so this chunk adds no check.
- 2026-12-15 decision (my call) UART written by hand, no crate: ADR 0011 admits none for M2. Link script passed by `xtask` through `cargo rustc -- -C link-arg`, not a build.rs (ADR 0011 decision 7). Deliberate panic via a `boot-panic` Cargo feature. Dev profile only.
- 2026-12-15 decision host safety was raised by the maintainer mid-stage: spec §4.5 fixes the QEMU limits (256M, no nic, no drives, 20 s deadline, kill guard); no QEMU run without announcing it first.

- 2026-12-15 done grill cold read: 9 questions. Settled by the main session (calls): formatting in `kernel::report` so it is host-tested; link at VMA = LMA, a deliberate step beyond ADR 0005 d7 (annotated); `write_byte` bounded and fallible (R9); other architectures keep spin stubs, no console trait; `image_start()` via `unsafe extern` safe static in `entry`; `-smp 1` stays in `run`, not `COMMON`; env list gains `RUSTC` and `CARGO_ENCODED_RUSTFLAGS`; the SBI entry registers are unverified (the SBI spec v3.0 defines them only for HSM-started harts).
- 2026-12-15 decision maintainer: the builder runs the QEMU boots, each announced first, after `ci --quick` passes (no extra wait); HS-mode/H-extension check deferred to a follow-up issue opened at close-out and cited in the ADR 0005 annotation.
- 2026-12-15 decision spec approved by the maintainer; set `Accepted (2026-12-15)`.
- 2026-12-15 done lessons for the plan: no new paths beyond stage 1's list (crates/kernel/**, crates/hw/**, docs/adr/0005 added; all fall under the matched files) -> no added IDs.
- 2026-12-15 done plan written: 8 steps; QEMU starts only in steps 6 and 7, each announced first.
- 2026-12-15 done Step 1: Arch table, build/run parsing and check_runnable in xtask/src/image.rs; 7 tests; ci --quick green.
- 2026-12-15 surprise Arch::triple is dead code outside tests until step 4; clippy -D warnings fails without a cfg_attr(not(test), expect(dead_code)) on it; remove that attribute in step 4.
- 2026-12-15 done step 2: `kernel::report::{panic_report, banner}` and `kernel::poll::poll_until`; 11 host tests; `ci --quick` green.
- 2026-12-15 done mutation `0..limit+1` in `poll_until` fails 2 tests (`false_forever_makes_exactly_limit_calls`, `limit_zero_calls_nothing`).
- 2026-12-15 surprise workspace clippy pedantic fires `missing_panics_doc` on `#[test]` fns in a lib crate's `mod tests`; new test modules need `#[allow(clippy::missing_panics_doc)]`.
- 2026-12-15 lesson? `write!` ending in `\n` trips `clippy::write_with_newline`; use `writeln!`.
- 2026-12-15 done step 3: link script, entry stub, `hw::riscv64::Uart`, `boot::kmain`, panic handler; clippy and check-unsafe green. Before (stub): entry 0x11158, no segment at 0x80200000. After (uncommitted tree at step 3): one LOAD 0x80200000 (RWE, file size 0x24ba, memory size 0x64c0), entry 0x80200000.
- 2026-12-15 decision `Uart::new` is unsafe per plan; the one call sits in `kernel-image::entry::uart()` because boot.rs and panic.rs are not approved unsafe modules (R8).
- 2026-12-15 surprise `llvm-tools` has no `llvm-readelf`; use `llvm-readobj --elf-output-style=GNU -lhs` from `$(rustc --print sysroot)/lib/rustlib/<host>/bin`.
- 2026-12-15 lesson? a plain `cargo build` of kernel-image for riscv64 without `-T` fails to link (undefined `__stack_top` etc.); expected, the link script is always passed by xtask.
- 2026-12-15 lesson? `///` doc comments on `global_asm!` trigger `unused_doc_comments`; use `//`.
- 2026-12-15 done Step 4: `image::build_elf` runs `cargo rustc` with a cleaned env (`build_args`, `build_env` pure and tested); `RUSTFLAGS='-D warnings' cargo xtask build --arch riscv64` exit 0, ELF entry 0x80200000; ci --quick green.
- 2026-12-15 decision `build_env` also drops an inherited `RUSTUP_AUTO_INSTALL` before setting it to 0; `escape_control` keeps newlines and tabs so cargo diagnostics stay readable.
- 2026-12-15 done Step 5: `image::run` builds with `panic`, then runs `qemu-system-riscv64` under `COMMON` plus `-M virt -smp 1 -bios default -kernel <elf>`, a 20 s deadline and the log at `target/run/<arch>.log`; exit mapping in pure `outcome`; no QEMU started in any test; 22 image tests, ci --quick green.
- 2026-12-15 decision the `run_one` deadline test is not repeated: `run_one_times_out_and_still_returns` in `qemu.rs` covers it (xtask-3).
- 2026-12-15 lesson? clippy `-D warnings` in xtask rejects `format!` inside `.map().collect::<String>()` (`format_collect`) and `|s| s.to_string()` closures; use `fold` and `ToString::to_string`.
- 2026-12-15 done step 6, first attempt, on 7f22195 (clean tree): `cargo xtask run --arch riscv64` exit 0, log 2945 B, OpenSBI v1.8.1 (Platform `riscv-virtio,qemu`, Next Address 0x80200000, Next Mode S-mode, boot hart 0, `rv64imafdch`), ends `kernel-image: riscv64 booted`. `--panic` exit 0, log 3011 B, ends `kernel-image: riscv64 booted, hart 0, image at 0x80200000` then `panicked at crates/kernel-image/src/`. ELF (`llvm-readobj -lh`, non-panic build): entry 0x80200000, one LOAD 0x80200000 (RWE, file size 0x244a, memory size 0x6450, align 0x1000).
- 2026-12-15 surprise the markers are too weak: `run_one` kills QEMU at the first match, so the normal log is cut before `image at ...` (R4 unchecked by that run) and the panic log is cut before the file and line, yet it exits 0, which R6 forbids ("followed by a line number"). Fix: normal marker `image at 0x80200000`; panic marker `: deliberate` (the end of the report line) plus a pure check that the log holds `panicked at crates/kernel-image/src/<file>.rs:<digits>:`; then repeat both runs.
- 2026-12-15 surprise `pgrep` is blocked in the sandbox ("Cannot get process list"), so leftover `qemu-system-riscv64` processes cannot be checked from an agent; the runner's `ChildGuard` kills and reaps the child.
- 2026-12-15 done marker fix: `marker(false)` is `image at 0x80200000`, `marker(true)` is `: deliberate`; `panic_location_ok` and `location_outcome` fail `run --panic` unless the log holds the file:line: after `panicked at crates/kernel-image/src/`; 25 image tests, ci --quick green.
- 2026-12-15 lesson? a marker that is a prefix of a line matches before the rest of the line is printed, and QEMU is killed at the match; pick a marker at the end of the line and check the earlier part of the line in the log.
- 2026-12-15 done step 6, repeat after the marker fix, on 21dadb4 (clean tree). `cargo xtask run --arch riscv64`: exit 0, `riscv64: marker `image at 0x80200000` seen`, log 2974 B, OpenSBI v1.8.1 (SBI 3.0, Next Address 0x80200000, Next Mode S-mode, boot hart 0), last line `kernel-image: riscv64 booted, hart 0, image at 0x80200000`. `cargo xtask run --arch riscv64 --panic`: exit 0, `marker `: deliberate` seen`, log 3035 B, last lines `kernel-image: riscv64 booted, hart 0, image at 0x80200000` and `panicked at crates/kernel-image/src/boot.rs:16:5: deliberate`.
- 2026-12-15 done ELF of the non-panic build at 21dadb4 (`llvm-readobj -lh`): ELF64 EXEC RISC-V, entry 0x80200000, one LOAD offset 0x1000, virtual address = physical address 0x80200000, file size 0x244a, memory size 0x6450, flags RWE, align 0x1000 (holds .text .rodata .bss .stack); the other program header is ATTRIBUTES. R4 holds: the printed `image at` equals the link address.
- 2026-12-15 surprise the single LOAD segment is RWE (one PHDR with FLAGS(7)); fine with the MMU off, but a W^X split belongs with paging; mention in the ADR 0005 annotation (step 8).
- 2026-12-15 surprise step 7's first attempt (on 2b80643) booted a stale image: the ld was edited to VMA 0x80400000 / LMA 0x80200000 but cargo does not track a script passed by `-C link-arg=-T`, so the ELF stayed at entry 0x80200000 and the run printed `image at 0x80200000` and exit 0. It says nothing about VMA != LMA. Cause: xtask passed only the script's path.
- 2026-12-15 done fix: `build_args` takes `script_hash(bytes)` and passes `-C metadata=<hash>`; editing only the ld changed the ELF entry 0x80200000 -> 0x80300000 -> 0x80200000 with no source touched (build only); 26 image tests, ci --quick green.
- 2026-12-15 lesson? cargo does not track a link script passed via `-C link-arg=-T`: put a content hash in `-C metadata`. A stale image also gives a false pass; verify by editing only the .ld and reading the ELF entry.
- 2026-12-15 done step 7 experiment on 01e2a78 (link script edited locally, then `git checkout`ed; `git status` clean after; both runs exit 1 by the 20 s deadline, as expected for a failing boot). Script: `. = 0x80400000;` and `.text : AT(0x80200000)`; `llvm-readobj -lh`: entry 0x80400000, LOAD virtual address 0x80400000, physical address 0x80200000. Expected (stated first): `image at` prints the LMA, or nothing. Run 1 (`cargo xtask run --arch riscv64`): no `kernel-image:` line, log 2917 B ending at the OpenSBI banner. Run 2 (throwaway `auipc` + UART write at the top of `_start`, reverted): 842,787 lines of `K=0000000080200000` (log 16 MB), no `kernel-image:` line. Result: QEMU `-kernel` loads the segment at its physical address (LMA, 0x80200000) and OpenSBI jumps there, so the code runs at the LMA; the pc-relative `la` and `tail` targets are linked for the VMA, so the stub cannot reach `rust_entry` and the image never prints. The repeating `K=` lines show `_start` re-entered over and over after that; the cause (a trap loop or a restart) was not investigated and is not needed for the answer.
- 2026-12-15 decision R10's answer for the ADR 0005 annotation: with the MMU off the link must be VMA = LMA = 0x80200000; a higher-half VMA needs a boot stage that sets up paging first (a later chunk), as the chunk 019 spike's flow does.
- 2026-12-15 done step 8: READMEs (xtask, kernel-image, hw) and the ADR 0005 decision 7 annotation written; `check-docs` 0 problems, `typos` clean, no old "arrive with M2" sentence left in a README.
- 2026-12-15 surprise `typos` is not in `ci --quick` and flagged the UART status-bit constant and the readelf field names (abbreviated size and address words); renamed the constant and spelled the fields out. Run `typos` before the commit, not only at the full `ci` (docs-2 followed late).
- 2026-12-15 decision HS-mode follow-up issue to be opened at close-out (stage 7); its number goes into the ADR 0005 annotation in the close-out commit.
- 2026-12-15 done simplify pass (c6ce1cc): image.rs log_tail helper, run() drops duplicate check_runnable, stale module doc fixed.
- 2026-12-15 done review round 1 (agents review-code, review-security, review-docs, review-spec, review-conditional; trial-replay n/a: the diff touches no skill and no trial `**Reads:**` path). Triage: fix by a builder: ELF path from cargo not computed (code, security: false pass on a stale image), per-arch run facts into targets.rs (conditional, spec 4.1), `--locked`, shared env cleaner, `.srodata` in the link script, `banner` takes the arch name, weak poll test, boots re-run at HEAD with symbol read-back (code, spec). Fix by main session: spec 4.4/4.6/11 and plan text synced to the recorded deviations, ADR 0005 annotations (decision 6, Consequences, RWE segment, corrected VMA!=LMA cause), this log. Not fixed: panic re-entry guard (unreachable, the only message is static), `.bss` zeroing loop never ran on a non-empty `.bss` (stated here, not changed), SAFETY comment width in hw/riscv64.rs (cosmetic), `ci` evidence (final run at re-verify). Spec text amended to match deviations already in the plan; named in the merge go-ahead message.
- 2026-12-15 surprise the step 7 cause above ("the pc-relative `la` and `tail` targets are linked for the VMA, so the stub cannot reach `rust_entry`") is wrong as a mechanism: review-code read the disassembly, `_start` is `auipc`-relative and the whole image moves together, so it reaches `rust_entry`; the 20 absolute pointers in `.rodata` (vtables, locations) are the likelier failure. Not measured. The finding (QEMU loads at the LMA; link VMA = LMA) stands; the ADR annotation now says "printed nothing".
- 2026-12-15 lesson? a build-then-run command takes the artifact path from cargo (`compiler-artifact` `executable`), not from `<root>/target/...`: `build.target-dir` in a config file survives an environment clear. (security, code, 020)
- 2026-12-15 lesson? when a fix in review changes a marker or argument line that the spec states literally, amend the spec text, not only the plan's Deviations (docs, spec, 020; extends specs-1/specs-7).
- 2026-12-15 lesson? every per-architecture fact (QEMU binary, machine flags, load address, marker) goes in the one architecture table from the first chunk (conditional, 020).
- 2026-12-15 lesson? a section-dependent boot path (`.bss` zeroing) counts as verified only if the section is non-empty in the booted ELF (conditional, 020).
- 2026-12-15 done review round 1 fixes (485afa4): ELF path from cargo's JSON messages (`elf_from_messages`), `--locked`, `RunFacts` in `targets.rs`, `build_env` shares `compile::is_removed`, `.srodata` in the link script, `banner` takes the arch name, poll boundary test; the xtask tests were edited with the code in one step, so their red run was not seen (the kernel ones were: `error[E0061]` on the new `banner` arguments); 531 tests pass.
- 2026-12-15 done boots on the code of 485afa4 (only documents uncommitted): `cargo xtask run --arch riscv64` exit 0, `marker `image at 0x80200000` seen`, last line `kernel-image: riscv64 booted, hart 0, image at 0x80200000`; `--panic` exit 0, `marker `: deliberate` seen`, last line `panicked at crates/kernel-image/src/boot.rs:16:5: deliberate`. These replace the 21dadb4 runs as R5 and R6 evidence.
- 2026-12-15 done symbols of the image (read by the builder with the `llvm-readobj` under `~/.rustup` on the same code): entry 0x80200000, one LOAD virtual address 0x80200000 flags 0x7, `_start` 0x80200000, `__image_start` 0x80200000, `__stack_top` 0x80206480. R4 read back directly.
- 2026-12-15 surprise `.bss` is empty in the booted ELF (size 0), so the zeroing loop has not run on data; stated, not changed.
- 2026-12-15 done review round 2 (fresh review-code, -security, -docs, -spec, -conditional; no blockers). Triage: fixed by the main session: ADR 0005 Consequences annotation and HS-mode wording, `llvm-readelf` to `llvm-readobj` in spec 4.6/R4, spec 4.3 (`.srodata`, `.sdata`, RWE), spec 4.6 conclusion note, plan step 5 note, xtask README build row, ADR decision 7 wording, `[simplify]` metrics (c6ce1cc: 2 files, 29 lines). Fixed by a builder: `check_runnable` derived from `run_facts` with an agreement test (conditional should-fix, code nit), facts looked up once before the build, QEMU install hint, test comment, symbol read-back of the normal build with the command. Not fixed: a test tying `load_address` to the link script (the marker already checks the two agree at run time); plan lines 45/47/56/73 name `llvm-readelf` (their Deviations line corrects them); spec size estimate (a close-out figure); the superseded cause on the step 7 line stays (append-only, corrected in the entry below it).
- 2026-12-15 lesson? the cause of a failed boot experiment stays a hypothesis until a disassembly or trap read-back supports it and before an ADR annotation cites it (code, 020; step 7's cause was contradicted by `llvm-objdump` one round later).
- 2026-12-15 lesson? one per-variant fact answered in two places (is it runnable / its facts) is derived from one source or tested for agreement over every variant (conditional, 020).
- 2026-12-15 done review round 2 code fixes (76c5e47): `check_runnable` is `facts(arch).map(drop)`, `facts` reads `Arch::run_facts()` and keeps the #113/#114 messages, `run` looks the facts up once before `build_elf`, `qemu_args` and `marker` take `&RunFacts`; install hint reads `install QEMU (macOS: `brew install qemu`)`; new test `runnable_exactly_when_the_table_has_run_facts` (its red run was a compile error on the new signatures, so the test itself was not seen failing).
- 2026-12-15 done boots on 76c5e47 (clean tree after commit): `cargo xtask run --arch riscv64` exit 0, `marker `image at 0x80200000` seen`, last line `kernel-image: riscv64 booted, hart 0, image at 0x80200000`; `--panic` exit 0, `marker `: deliberate` seen`, last line `panicked at crates/kernel-image/src/boot.rs:16:5: deliberate`. These supersede the 485afa4 boots as R5 and R6 evidence.
- 2026-12-15 done symbols of the normal build at 76c5e47, command `~/.rustup/toolchains/1.100.0-aarch64-apple-darwin/lib/rustlib/aarch64-apple-darwin/bin/llvm-readobj --program-headers --file-headers --symbols <elf>` (the elf is the path `cargo xtask build --arch riscv64` prints): entry 0x80200000; one PT_LOAD offset 0x1000, virtual = physical 0x80200000, file size 9338, memory size 25728, flags 0x7; `_start` and `__image_start` 0x80200000, `__bss_start` and `__bss_end` 0x80202480 (so `.bss` is empty), `__stack_top` 0x80206480 (stack 0x4000 bytes, the end of the segment). These replace the symbol line above, which did not name its build.
- 2026-12-15 done review round 3 (fresh review-docs and review-conditional; no blockers, no should-fix): the two round 2 should-fix findings are fixed. Nits not fixed: plan lines naming `llvm-readelf` (corrected in its Deviations), the HS-mode issue number (filled in at close-out), and, raised in rounds 2 and 3 by review-conditional, a test tying `load_address` and the link script's existence to the run facts (the boot marker already checks the address at run time; a drift shows as a marker timeout). To be named in the merge go-ahead message.
- 2026-12-15 decision stage 6 gate: dropped `write!`/`writeln!`, `unused_doc_comments` and `format_collect` lines (clippy in `ci` enforces each) and the plain `cargo build` line (the spec §4.2 and the kernel-image README state it). Added xtask-14 (artifact path from cargo, `-C metadata` hash, end-of-line marker) and xtask-15 (one architecture table, runnable derived, shared facts tested against files), specs-9 (section-dependent boot step verified only when non-empty). Edited specs-7 and specs-5: recurrence 020.
- 2026-12-15 decision finding trace: ELF path computed, not from cargo (security, code): xtask-14. Runnable and facts answered twice, per-arch facts outside the table (conditional): xtask-15. Spec text and plan Deviations out of step after a fix (docs, spec): recurred: specs-7 (its enforcement, `review-spec.md`, caught it; no change). Wrong cause stated for the VMA!=LMA failure (code): recurred: specs-5 (one entry, no enforcement field needed yet). `.bss` never exercised (conditional): specs-9. `llvm-readelf` named but absent from llvm-tools (docs): none: the spec asked to cite a command that was run and the plan step was not run before writing; no new rule beyond Always "verify before claiming". ADR Consequences stale after a decision changed (docs): recurred: docs-5 (re-apply a changed rule to every place; its enforcement, `review-docs.md`, caught it, so no change); `*Recurred:*` now lists 020. Missing `--locked`, `.srodata`, banner arch name, weak poll test, shared env cleaner (code, security): none: found by review of new code with no earlier rule; xtask-9 already names the env cleaner and was followed.
- 2026-12-15 done follow-up issue #127 (HS-mode and the H extension) opened; number put into ADR 0005 and spec §10/§11.
## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 2
docs = 3
spec = 2
conditional = 3
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 3
nit = 7

[findings.security]
blocker = 0
should_fix = 1
nit = 3

[findings.docs]
blocker = 0
should_fix = 5
nit = 11

[findings.spec]
blocker = 0
should_fix = 4
nit = 10

[findings.conditional]
blocker = 0
should_fix = 2
nit = 9

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 9
ids = ["docs-3", "specs-1", "specs-4", "specs-5", "specs-7", "specs-8", "docs-5", "xtask-6", "xtask-9"]

[simplify]
files = 2
lines = 29

[tokens."builder"."claude-sonnet-5-5"]
input = 278
output = 82505
cache_read = 5220550
cache_create = 601075

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 12
output = 4528
cache_read = 68958
cache_create = 28642

[tokens."main"."claude-sonnet-5-5"]
input = 422
output = 116896
cache_read = 17855396
cache_create = 457295

[tokens."review-code"."claude-opus-5-5"]
input = 86
output = 44747
cache_read = 2844138
cache_create = 207941

[tokens."review-conditional"."claude-opus-5-5"]
input = 52
output = 17012
cache_read = 628566
cache_create = 143440

[tokens."review-docs"."claude-sonnet-5-5"]
input = 40
output = 12543
cache_read = 418635
cache_create = 123652

[tokens."review-security"."claude-opus-5-5"]
input = 40
output = 14087
cache_read = 737112
cache_create = 106223

[tokens."review-spec"."claude-sonnet-5-5"]
input = 26
output = 12309
cache_read = 335464
cache_create = 103664

[tokens."spec-reader"."claude-opus-5-5"]
input = 12
output = 7314
cache_read = 131745
cache_create = 42366
```
