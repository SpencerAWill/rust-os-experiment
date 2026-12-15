# 021 log: boot aarch64 under QEMU with serial output and a panic handler

- **Status:** Historical: PR #130 (2026-12-15)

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
- 2026-12-15 done step 3: `link/aarch64.ld`, the aarch64 stub, `console()`, `park()`, `ARCH`; gates widened to `any(aarch64, riscv64)`; README and `boot-panic` comment updated. `ci --quick` and `check-unsafe` green; `cargo rustc ... --features boot-panic` then `llvm-readobj -lh` (re-run by the main session): one LOAD `0x40200000` (file size 0x3288, memory size 0x7290, RWE), entry `0x40200000` = `_start`.
- 2026-12-15 surprise `.bss` is empty in the aarch64 image (`__bss_start` = `__bss_end` = `0x40203288`), so the stub's clearing is unexercised (specs-9).
- 2026-12-15 done step 4 test-first: with `targets.rs` reverted, `cargo nextest run -p xtask --no-fail-fast` fails 5 tests (`aarch64_qemu_args_are_common_then_virt_cortex_a72_and_nothing_else`, `aarch64_marker_names_its_load_address`, `qemu_args_exclude_devices_and_host_access`, `unbuilt_architectures_name_their_issue`, `load_address_equals_the_link_script_origin`); all 523 pass with it (main session re-ran both).
- 2026-12-15 done step 4: aarch64 `RunFacts` (`qemu-system-aarch64`, `-M virt,gic-version=3 -cpu cortex-a72 -smp 1`, `0x4020_0000`), tests and README; `cargo xtask build --arch aarch64` exits 0, `ci --quick` green. No QEMU.
- 2026-12-15 lesson? when an architecture becomes runnable, an xtask test that expects `build(arch)` to be refused must use the still-unbuilt architecture, or it starts a real build; and nextest needs `--no-fail-fast` to show every test that fails first (xtask-6).
- 2026-12-15 decision step 5 announced; the maintainer asked that QEMU runs protect the host. The runner already limits the guest (256M, `-nic none`, no monitor, no drives or host access, 20 s deadline, child killed and reaped on every path) but caps neither the serial log file nor the in-memory channel (`wait_for_marker`), so a kernel that prints in a loop could flood disk or memory within the deadline. Each run therefore went through a throwaway wrapper in the scratchpad (not committed): own process group, `ulimit -f` 20 MiB hard file-size cap, kill at 1 GiB RSS, 5 MiB log or 40 s wall clock; the prebuilt `target/debug/xtask` was run so the cap never lands on a compiler.
- 2026-12-15 surprise the wrapper's first version only polled the log size every 0.5 s: a `yes > file` test wrote 911 MB before it was killed (the file was deleted). The `ulimit -f` cap fixed it: the same test stopped at exactly 20 MiB.
- 2026-12-15 surprise one `run --arch aarch64 --panic` was run once without the wrapper (a slip; it ran under 1 s and passed); the guarded run of it is the one recorded below.
- 2026-12-15 done first boots, all on commit fe534b16de9d56df228980138ce5ca3704fa2636, all exit 0, watchdog never fired:
  - `run --arch aarch64`: marker `image at 0x40200000` seen; serial `kernel-image: aarch64 booted, hart 0, image at 0x40200000`.
  - `run --arch aarch64 --panic`: marker `: deliberate` seen; serial adds `panicked at crates/kernel-image/src/boot.rs:21:5: deliberate`.
  - `run --arch riscv64`: marker `image at 0x80200000` seen; serial ends `kernel-image: riscv64 booted, hart 0, image at 0x80200000` (OpenSBI banner before it).
  - `run --arch riscv64 --panic`: marker `: deliberate` seen; `panicked at crates/kernel-image/src/boot.rs:21:5: deliberate`. The riscv64 refactor of step 1 did not change behaviour (R9).
- 2026-12-15 done layout of the aarch64 ELF (`llvm-readobj --elf-output-style=GNU -lhS`, `llvm-readobj` from the rustup toolchain bin directory): type EXEC, entry `0x40200000`; one LOAD, offset `0x010000`, VirtAddr = PhysAddr = `0x40200000`, file size `0x3200`, memory size `0x7200`, RWE, align `0x10000`; `.text` `0x40200000` size `0x2750`, `.rodata` `0x40202750`, `.bss` `0x40203200` size 0, `.stack` `0x40203200` size `0x4000`; `_start` = `0x40200000`, `__stack_top` = `__image_end` = `0x40207200`, `__bss_start` = `__bss_end` = `0x40203200`. `.bss` is empty, so the stub's `.bss` clearing is unexercised.
- 2026-12-15 done R6 FP/SIMD search on commit fe534b16de9d56df228980138ce5ca3704fa2636: `llvm-objdump -d --no-show-raw-insn <elf>` piped through an awk filter that keeps instruction lines only, strips the `addr:` prefix, `//` comments and `<symbol>` labels, and flags a mnemonic starting with `f` or an operand register `b`/`h`/`s`/`d`/`q`/`v` followed by 0 to 31. Self-test on four synthetic lines (`fmov d0, x1`, `ldr q0, [x1]`, `eor v0.16b, ...`, `str s31, [sp, #8]`) plus two non-matches printed `count=4`; on the image: 2516 instruction lines, `count=0`.
- 2026-12-15 done `pgrep -lf qemu-system` after the runs printed `pgrep: Cannot get process list` (the sandbox hides the process list), so a leftover QEMU is neither confirmed nor ruled out from here; every run's child was killed and reaped by the runner, and the wrapper exited with the runner each time.
- 2026-12-15 lesson? a wall-clock or size poll cannot protect the host from an output flood (911 MB in one poll interval); a kernel-enforced `ulimit -f` can. Candidate follow-up: bound the boot log and the channel in `xtask/src/qemu.rs` (stop-and-ask: not in this spec).
- 2026-12-15 done step 6 (R10), all on commit cd8934466cfb75b75bf6efe24b54fba3e4fd3160 plus a local, throwaway edit of `crates/kernel-image/link/aarch64.ld`, run under the same watchdog and 20 MiB file cap as step 5; the script was restored with `git checkout` and `git status` is clean. Both links: VMA `0x40400000` (`. = 0x40400000;`), `.text : AT(0x40200000)`.
  - (a) `ENTRY(_start)`: readobj entry `0x40400000`, one LOAD VirtAddr `0x40400000` PhysAddr `0x40200000` file size `0x3208`. `cargo xtask run --arch aarch64`: no output, marker not seen in 20 s (exit 1).
  - (b) first two attempts were invalid links, not results: `__entry_lma = LOADADDR(.text);` placed before `.text` gave file size 0; placed after it, `_start` was no longer reachable from `ENTRY`, so `--gc-sections` dropped the stub (no `_start` symbol). With `KEEP(*(.text._start))` the link is valid: `ENTRY(__entry_lma)`, entry `0x40200000`, LOAD VirtAddr `0x40400000` PhysAddr `0x40200000` file size `0x3208`, `_start` `0x40400000`, `rust_entry` `0x4040008c`. `xtask run`: no output, marker not seen in 20 s (exit 1). As the spec foresaw, "no output" from both is inconclusive on its own.
  - To read it off, one extra run of `qemu-system-aarch64` by hand with `xtask`'s flags plus `-d in_asm -D <file>` on link (b) (killed after 3 s; the 7 KB trace file was written under the file-size cap): the first translated block is at `0x40200000` and decodes as the stub (`mrs x9, currentel` ...), so `-kernel` loaded the segment at its physical address `p_paddr` and jumped to `e_entry`. The stub and `rust_entry` ran from there (position-independent `adr`), up to a `blr x8` through a `fmt::Write` vtable whose entry is the absolute link address `0x40400a44`; nothing is mapped there (`udf`), hence no output.
  - Conclusion for aarch64 (answers decision 7's question): QEMU `-kernel` places an ELF segment by its physical address (`p_paddr`/LMA) and starts at `e_entry` as written, with no translation of either. (a)'s silence is inferred, not traced: it jumps to the empty `0x40400000`. A VMA != LMA image also needs its absolute pointers (vtables) relocated or avoided, which this chunk does not do.
- 2026-12-15 lesson? an ELF whose entry symbol is not `_start` needs `KEEP` on the stub's section, or `--gc-sections` removes it.
- 2026-12-15 lesson? `llvm-readobj` is not on PATH; it is in `~/.rustup/toolchains/<toolchain>/lib/rustlib/<host>/bin/`; `-s` prints ~550 symbols, so filter. Machine fact: not a repository rule.
- 2026-12-15 done step 7: ADR 0005 annotated (decision 6: no FP or SIMD instruction in the image, run-time still unproven; decision 7: `-kernel` places by `p_paddr`, `e_entry` as written, the `e_entry` question for Limine stays open for x86_64; the Consequences bullet), `crates/kernel-image/README.md` says aarch64 boots; `check-docs` 0 problems, `typos` clean (a readobj column name reworded). `git grep '#113' xtask/README.md crates` prints nothing.
- 2026-12-15 done all seven plan steps ticked; full `cargo xtask ci` exits 0 on the commit that reworded the log line; the spec's Done-when list is ticked, each item against the log entries above.

- 2026-12-15 done simplify (builder, 59 diff lines, `d1de1ca`): `Arch::ALL` and the test helper `common_then`; one red check re-run through the helper (aarch64 `-cpu` changed to `cortex-a53`: `aarch64_qemu_args_are_common_then_virt_cortex_a72_and_nothing_else` failed, restored). The restore kept an old mtime, so `target/` held a test binary built from the mutated file until the code reviewer found it; `touch`ed and `cargo xtask ci --quick` re-run: exit 0, 535 passed.
- 2026-12-15 decision review round 1 (five reviewers, no trial applies: the diff touches no skill and no trial's `**Reads:**`). Triage: code blocker (the decision 7 `e_entry` claim) fixed; spec S1 to S3, conditional x0 should-fix, ADR "MMU off", the log's commit gaps and the docs nits fixed; security should-fix (the runner caps neither log file nor channel) is a follow-up issue, not this chunk (the same candidate as the step 5 `lesson?`), to be agreed at the merge go-ahead; the `VBAR_EL1` nit needs no change.
- 2026-12-15 surprise the step 6 conclusion "starts at `e_entry` as written" was wrong: QEMU's `include/hw/elf_ops.h` (master, read from a copy fetched by the code reviewer; not the installed 11.1.3) moves `e_entry` by LMA minus VMA when `translate_fn` is NULL (`hw/arm/boot.c` passes NULL), the segment is executable, its VMA != LMA and `e_entry` lies in it. Link (a) therefore probably entered at `0x40200000` too, and its silence is the same vtable failure as (b)'s. What the runs show: the segment is placed by `p_paddr` (the trace of (b)). Whether `e_entry` is used as written is not determined by them; ADR 0005's annotation is corrected to say so. This supersedes the "Conclusion for aarch64" entry above.
- 2026-12-15 lesson? a two-arm loader experiment whose arms can fail for the same later reason cannot tell the hypotheses apart: trace every arm, or read the loader's source, before recording which one holds.
- 2026-12-15 surprise the entry state was not read back: only EL1 is observed (the stub parks unless `CurrentEL` is EL1 and the banner printed). The MMU state is presumed (the image runs at physical addresses, no page tables) and `x0` is not read at all: for an ELF under `-kernel` QEMU probably boots bare metal and `x0` is 0, with the device tree at `0x4000_0000` (from memory of QEMU's docs, unverified). The spec §4.2 and §6 sentences "`x0` = device tree" are therefore a stated assumption, not an observation; recorded in the plan's Deviations; the stub's header comment is reworded. Nothing dereferences `x0`.
- 2026-12-15 lesson? a boot-register claim counts as checked by observation only if the boot prints or asserts the register; for aarch64 `-kernel` it also depends on whether the file is an ELF (bare metal) or an Image (Linux protocol).
- 2026-12-15 done R6 command, literal (replaces the prose of the R6 entry above; run on `d1de1ca`, a debug build with `cargo xtask build --arch aarch64`, no `boot-panic`; `OD` is the `llvm-objdump` in `~/.rustup/toolchains/<toolchain>/lib/rustlib/<host>/bin/`): `$OD -d --no-show-raw-insn target/aarch64-unknown-none-softfloat/debug/kernel-image | awk -f fpsimd.awk` with `fpsimd.awk` being
  ```awk
# Reads `llvm-objdump -d --no-show-raw-insn` text; counts instruction lines and FP/SIMD hits.
BEGIN { regs = "[bhsdqv]"; num = "(" "[0-9]|[12][0-9]|3[01]" ")"; reg = "(^|[^a-z0-9_])" regs num "([^0-9]|$)" }
/^[ \t]*[0-9a-f]+:[ \t]/ {
  line = $0
  sub(/^[ \t]*[0-9a-f]+:[ \t]*/, "", line)   # strip "addr:"
  sub(/\/\/.*$/, "", line)                  # strip comments
  gsub(/<[^>]*>/, "", line)                 # strip <symbol> labels
  n++
  split(line, w, /[ \t]+/)
  if (w[1] ~ /^f/ || line ~ reg) { count++; print "HIT: " $0 }
}
END { printf "instructions=%d count=%d\n", n, count+0 }
  ```
  Self-test (six lines: `fmov d0, x1`, `ldr q0, [x1]`, `eor v0.16b, v1.16b, v2.16b`, `str s31, [sp, #8]`, `mov x0, x1`, `ldr x0, [sp, #8] // d1 here`): `instructions=6 count=4`. On the image: `instructions=2516 count=0`, the same as the first run on `fe534b1`.
- 2026-12-15 done the layout entry above (`llvm-readobj -lhS`) was read from the build without `boot-panic`, at `fe534b1` (file size `0x3200`, memory size `0x7200`); the step 3 numbers (`0x3288`, `0x7290`) were with `boot-panic`. The boots ran on `fe534b1` and `cd89344`; `d1de1ca` changed only `xtask` (`Arch::ALL`, `from_name`, tests), no kernel-image or hw code, and the full `cargo xtask ci` is re-run on the final code commit (step 6 of stage 5).
- 2026-12-15 done R5's read-back and R8's host test: R5 is met by review plus the EL1 observation above; R8's host test is the failing-writer test in `crates/kernel/src/report.rs` (the "writer that always fails" helper), which the panic path's `try_for_each` relies on.

- 2026-12-15 decision review round 2 (fresh code, spec and conditional reviewers at `54be1fa`; docs and security had only nits or a follow-up, checked by the main session): the blocker and the x0 should-fix are closed. New should-fixes fixed: ADR 0005 still said the `e_entry` question was settled for aarch64 (lines 23 and 33 and the annotation's last clause reworded) and the spec's own sentences were wrong (§4.2 `x0` and the byte write, §4.4 `e_entry`, §6 entry state), amended in place with "amended in review" markers (specs-6); spec S4 below. Nits: "where nothing is mapped" was wrong (RAM is 256 MiB, the address is zeroed RAM, `udf`), corrected in the ADR; a `kmain` doc line on `dtb` by a builder; the Metrics block below.
- 2026-12-15 surprise spec S4: no log entry records that step 6 was announced before its QEMU runs (step 5's is the entry that records the maintainer's request for host protection); whether it was announced in conversation is not on disk, and a step 6 run was under the same watchdog and file cap as step 5. Not reconstructed.
- 2026-12-15 done the boots ran on `fe534b1` and `cd89344`; since then `entry.rs` changed only comments (`45059a1`, `kmain` doc line) and `xtask` code and tests changed (`d1de1ca`). No boot is re-run on those commits; the final full `cargo xtask ci` is run on the last code commit and is recorded in the pull request.
- 2026-12-15 lesson? an ADR annotation narrowed in a fix round has its closing "stays open for X" clause and the matching Consequences annotation re-read against the spec's non-goals (a docs-5 recurrence).

- 2026-12-15 decision review round 3 (fresh code reviewer at `28613fa`): the two round 2 should-fixes are closed. New should-fix fixed: ADR 0005 decision 6 and spec §4.4 stated "the CPU model has FP enabled" as fact; `CPACR_EL1` was never read back, so the ADR now says it is not known whether this boot ran with FP enabled or trapped. Nits: spec §6 "device-tree pointer is not dereferenced" now says `x0`; the stub's header says MMU presumed off; `x0` is cited as measured 0 for a bare ELF in M0.4 (`docs/chunks/004-spike-runner/log.md`, `-cpu max`), superseding "probably 0 ... from memory" of the step 54 entry above.
- 2026-12-15 lesson? an entry-state claim about a control register ("FP enabled", "MMU off") needs the register read back or the loader's source cited, otherwise "not read back"; found again in round 3 after round 1 fixed the same kind of claim for `x0` (a second instance of the `x0` lesson above).

- 2026-12-15 decision review round 4 (fresh code reviewer at `74baf9e`): no blocker or should-fix; five nits fixed: "MMU off" in `link/aarch64.ld` and `crates/kernel-image/README.md` now says presumed, the plan's two `x0` lines match the spec, spec §8 R5 says only EL1 is observed, §4.2 says "this image holds none" (§4.4).
- 2026-12-15 done R6 on the `--panic` image: I did not scan it. Two reviewers each built `kernel-image` with `--features boot-panic` into their own scratch target and ran the same `fpsimd.awk` over it: `instructions=2530 count=0`, one LOAD at `0x40200000`, file size `0x3288`, memory size `0x7290` (the step 3 numbers). That is the reviewers' run, not the main session's; the default-build scan above is the one whose command is in this log.

- 2026-12-15 decision stage 6, lessons: docs-8 edited (not a recurrence: its text covered a claim the note marks unverified, not one nothing checked; now also the entry-state claims, the two-arm experiment, and a four-round example), which takes the `lesson?` lines on the two-arm experiment, the boot-register claim and the control-register claim. Recurred: docs-5 (round 3 and 4, a relabel not re-applied to the link script and README; its `review-docs.md` enforcement is detection and stays), specs-4 (the log's commit gaps, round 1), specs-6 (spec sentences wrong about `x0`, `e_entry`, entry state, amended in place in round 2); each has `*Not enforced:*` or `*Enforced by:*` already. Dropped: the `build(arch)` refusal test line (xtask-6 covers it and the `Arch::ALL` test enforces it), the `KEEP` line (visible in `aarch64.ld`), `llvm-readobj` (a machine fact), the ADR annotation line (docs-5). The `ulimit -f` line becomes the runner-cap follow-up issue, not a lesson. Trace of should-fixes: security (runner caps) is that follow-up; spec S1 to S3 and S4 recurred specs-4/specs-6; the FP, `x0`, MMU and `e_entry` findings edited docs-8; the stale test binary is xtask-6's mutation advice plus the builder's `touch` instruction, none beyond that.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 4
security = 1
docs = 1
spec = 2
conditional = 2
sources = 0
trial_replay = 0

[findings.code]
blocker = 1
should_fix = 3
nit = 12

[findings.security]
blocker = 0
should_fix = 1
nit = 1

[findings.docs]
blocker = 0
should_fix = 0
nit = 3

[findings.spec]
blocker = 0
should_fix = 4
nit = 6

[findings.conditional]
blocker = 0
should_fix = 1
nit = 5

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 10
ids = ["docs-8", "specs-4", "specs-4", "docs-5", "specs-6", "docs-5", "docs-5", "docs-5", "docs-5", "specs-6"]

[simplify]
files = 2
lines = 59

[tokens."builder"."claude-sonnet-5-5"]
input = 126
output = 32554
cache_read = 2018118
cache_create = 326312

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 10
output = 6383
cache_read = 63373
cache_create = 40449

[tokens."main"."claude-sonnet-5-5"]
input = 384
output = 121406
cache_read = 16172597
cache_create = 584564

[tokens."review-code"."claude-opus-5-5"]
input = 184
output = 70779
cache_read = 5624468
cache_create = 351513

[tokens."review-conditional"."claude-opus-5-5"]
input = 46
output = 17596
cache_read = 872764
cache_create = 112660

[tokens."review-docs"."claude-sonnet-5-5"]
input = 20
output = 3672
cache_read = 207548
cache_create = 45874

[tokens."review-security"."claude-opus-5-5"]
input = 22
output = 5167
cache_read = 284714
cache_create = 53477

[tokens."review-spec"."claude-sonnet-5-5"]
input = 32
output = 11773
cache_read = 437471
cache_create = 100484

[tokens."spec-reader"."claude-opus-5-5"]
input = 16
output = 8744
cache_read = 180594
cache_create = 40237
```

Tokens: a snapshot of the logs when `cargo xtask tokens 021` ran; sessions still open can add more.
