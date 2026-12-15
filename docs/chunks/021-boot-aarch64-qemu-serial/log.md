# 021 log: boot aarch64 under QEMU with serial output and a panic handler

- **Status:** Living (2026-12-15)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-15 done claimed chunk 021 for #113 (branch chunk/113-boot-aarch64-qemu-serial); dispatched `lessons-researcher` as the registered agent type.
- 2026-12-15 done lessons: crates/kernel-image/**, crates/hw/src/aarch64.rs, crates/kernel/src/report.rs, xtask/src/**, xtask/README.md, crates/README.md, docs/adr/0005, docs/chunks/** -> docs-3, docs-4, docs-5, docs-8, specs-4, specs-6, specs-9, xtask-3, xtask-4, xtask-6, xtask-14, xtask-15; by topic (path `spikes/**` not touched) spikes-1, spikes-2, spikes-3, spikes-10
- 2026-12-15 decision maintainer ("go") accepted the six brainstorm recommendations: EL1 entry (no EL2 handover); `-M virt,gic-version=3 -cpu cortex-a72 -smp 1`; no console trait, per-architecture `console()` and `park()` in `entry`; link at 0x4020_0000, VMA = LMA, plus a throwaway VMA != LMA run for ADR 0005 d7; a disassembly check that the image holds no FP or SIMD instruction; marker `image at 0x40200000`.
- 2026-12-15 decision (my call) the aarch64 "hart" in the banner is `MPIDR_EL1.Aff0`; the stub parks if `CurrentEL` is not EL1, so a wrong entry state is a missing marker, not a pass (spikes-4's lesson applied).
- 2026-12-15 decision (my call) `entry` stays one file: splitting it into a directory would change `check-unsafe`'s approved list, a CI policy this spec does not name.
- 2026-12-15 done grill cold read: 5 questions, none for the maintainer. Main session's calls, written into the spec: (1) decision 7 is two throwaway links, `e_entry` = VMA and `e_entry` = LMA, because QEMU jumps to `e_entry` on aarch64 so one "no output" run is inconclusive; (2) no test-only static: the log records `.bss`'s size and says "unexercised" if empty, `.data` is not copied; (3) a non-zero FP count is a stop-and-ask, the pattern is on instruction text only, a logged command not a check; (4) ADR 0005's Consequences bullet gets an aarch64 annotation too, and decision 7's "stays open" is restated; (5) `boot.rs` and `panic.rs` gate on aarch64 or riscv64 and keep spin fallbacks for x86_64, `Cargo.toml`'s `boot-panic` comment names aarch64. Facts looked up: the target spec is `+v8a,+strict-align,-neon`; `arm-arm.txt` is in `reference/` (cited), the PL011 manual is not.
- 2026-12-15 decision spec approved by the maintainer; set `Accepted (2026-12-15)`.
- 2026-12-15 done lessons for the plan: no new paths beyond stage 1's list -> no added IDs.
- 2026-12-15 done plan written: 7 steps; QEMU starts only in steps 5 and 6, each announced first.
- 2026-12-15 done step 1: `entry::console()`, `ARCH` and `park()` added for riscv64; `boot.rs` and `panic.rs` use them; gate is riscv64 only until step 3. `ci --quick` and `check-unsafe` green, `git grep 'uart()'` empty (re-run by the main session).
- 2026-12-15 done step 2 test-first: a throwaway `hw::aarch64::Uart::new()` in kernel-image failed with E0433 `cannot find Uart in aarch64` before the driver existed; removed.
- 2026-12-15 done step 2: PL011 `Uart` and `wait_for_interrupt` in `hw::aarch64`, `crates/hw/README.md` updated; `cargo xtask clippy`, `check-unsafe` and `ci --quick` green (re-run by the main session).
- 2026-12-15 decision PL011 registers are accessed as 32-bit volatile, matching the register width; recorded in the plan's Deviations.
- 2026-12-15 done step 3 test-first: with no script, `rust-lld: error: cannot find linker script .../aarch64.ld`; the spin stub linked by a minimal script (`. = 0x10000`) gave entry `0x10000` and no LOAD at `0x40200000`.
- 2026-12-15 done step 3: `link/aarch64.ld`, the aarch64 stub, `console()`, `park()`, `ARCH`; gates widened to `any(aarch64, riscv64)`; README and `boot-panic` comment updated. `ci --quick` and `check-unsafe` green; `cargo rustc ... --features boot-panic` then `llvm-readobj -lh` (re-run by the main session): one LOAD `0x40200000` (FileSiz 0x3288, MemSiz 0x7290, RWE), entry `0x40200000` = `_start`.
- 2026-12-15 surprise `.bss` is empty in the aarch64 image (`__bss_start` = `__bss_end` = `0x40203288`), so the stub's clearing is unexercised (specs-9).
- 2026-12-15 done step 4 test-first: with `targets.rs` reverted, `cargo nextest run -p xtask --no-fail-fast` fails 5 tests (`aarch64_qemu_args_are_common_then_virt_cortex_a72_and_nothing_else`, `aarch64_marker_names_its_load_address`, `qemu_args_exclude_devices_and_host_access`, `unbuilt_architectures_name_their_issue`, `load_address_equals_the_link_script_origin`); all 523 pass with it (main session re-ran both).
- 2026-12-15 done step 4: aarch64 `RunFacts` (`qemu-system-aarch64`, `-M virt,gic-version=3 -cpu cortex-a72 -smp 1`, `0x4020_0000`), tests and README; `cargo xtask build --arch aarch64` exits 0, `ci --quick` green. No QEMU.
- 2026-12-15 lesson? when an architecture becomes runnable, an xtask test that expects `build(arch)` to be refused must use the still-unbuilt architecture, or it starts a real build; and nextest needs `--no-fail-fast` to show every test that fails first (xtask-6).
- 2026-12-15 lesson? `llvm-readobj` is not on PATH; it is in `~/.rustup/toolchains/<toolchain>/lib/rustlib/<host>/bin/`; `-s` prints ~550 symbols, so filter. Machine fact: not a repository rule.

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
