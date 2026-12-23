# 032 log: Trap vectors and a fault report on all three architectures

- **Status:** Historical: PR #206 (2026-12-23)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-23T21:04Z decision exit signal: marker only (ADR 0006 rule 10); no QEMU exit codes in this chunk; amend the issue's done-when 'failing exit code' to a marker line; follow-up issue for exit codes
- 2026-12-23T21:04Z done follow-up #200 opened: QEMU exit codes for the boot tests (Inbox)
- 2026-12-23T21:04Z done lessons: crates/hw/src/*.rs, crates/kernel-image/{src,link}, crates/kernel/src, xtask/src/image.rs, xtask/src/qemu.rs, .github/workflows/ci.yml, docs/chunks/** -> specs-2, specs-3, specs-9, specs-10, specs-11, xtask-14, xtask-15
- 2026-12-23T21:04Z decision tier: full, condition 2 fails (Rust, assembly and workflow files)
- 2026-12-23T21:07Z done spec drafted (stage 1); typos allow-list gains IST/ist for the x86_64 interrupt stack table
- 2026-12-23T21:09Z decision grill, main session's calls: x86_64 frame puts cr2 first; guard and x86_64 table encoders live in kernel::trap (host-testable); hw feature test-fault behind kernel-image boot-fault; instruction-trap fallback (addr none) allowed per architecture, recorded as a Deviation; names copied into the xtask table with a test reading kernel source (deny.toml bans xtask->kernel); plain run and --panic fail early on a 'trap: ' line; install is kmain's first statement; GDT in .data
- 2026-12-23T21:10Z decision maintainer: one chunk for all three architectures with per-architecture plan steps; split only if the work stage overruns the ~1100-line estimate
- 2026-12-23T21:37Z decision plan written (stage 3): 11 steps; lessons added docs-4, docs-9, interfaces-6 (in part); spec Accepted 2026-12-23
- 2026-12-23T21:41Z decision step1: Frame::cause for aarch64 is the full ESR (name from EC); cause_name is &'static str so unlisted EC is 'other ec' (raw value in cause=); aarch64 adds breakpoint lower/current and watchpoint lower/current rows; pc alignment has addr; riscv misaligned causes 0,4,6 have addr; x86 field order r15..r8,rdi,rsi,rbp,rbx,rdx,rcx,rax; frame! macro defines structs plus const layout asserts; report is generic over F: Frame
- 2026-12-23T21:41Z done step1: kernel::trap frames, Frame trait, report, host tests (9) pass; clippy, fmt, check-unsafe clean
- 2026-12-23T21:43Z done Step 2: trap::Guard (AtomicBool, Relaxed), enter(), report_nested; 2 host tests; test failed first on missing Guard
- 2026-12-23T21:45Z decision Step 3: GDT selectors fixed as null 0x00, code 0x08, data 0x10, TSS 0x18 (slots 3-4); encoders in kernel::trap: gdt_kernel_code/data, gdt_tss, tss_bytes, idt_gate, idt_entries (32 gates, ist1 on vector 8 only)
- 2026-12-23T21:45Z done Step 3 encoders done; 863 tests pass, clippy/fmt/check-unsafe clean. Test first failed with E0425 (GDT_NULL, SEL_* not found).
- 2026-12-23T21:45Z lesson? A test fn named like an imported fn (tss_bytes with use super::*) shadows it and gives confusing 'takes 0 arguments' errors
- 2026-12-23T21:48Z done measured riscv64: load from 0x8000000 (hole between PLIC 0xc000000 and test/clint/pio on virt, under OpenSBI, satp Bare) -> scause=0x5 (load access fault), stval=0x8000000 = addr, sepc=trigger fn. addr form: value. OpenSBI delegates it to S-mode. (see attachments/m-riscv64.txt)
- 2026-12-23T21:48Z done measured aarch64: load from 0xc000000, MMU off (SCTLR_EL1.M=0, CurrentEL=EL1, SPSel=1) -> ESR_EL1=0x96000010 (EC=0x25 data abort, same EL; DFSC=0x10 synchronous external abort), FAR_EL1=0xc000000 = addr, ELR=trigger fn. Name data abort current; addr form: value. VBAR_EL1 vector (any of 16 entries) was reached. (see attachments/m-aarch64.txt)
- 2026-12-23T21:48Z done measured x86_64: load from 0x10000000 under Limine -> vector 14 page fault, err=0x0 (not present, read, supervisor), cr2=0x10000000 = addr, rip=trigger fn: Limine leaves it unmapped. Limine GDT base 0xffff80000fe3e000 limit 0x47 readable; Limine IDTR base 0 limit 0; image-static IDT at 0xffffffff8020b760 readable; cs=0x28 cr3=0xde19000. addr form: value. (see attachments/m-x86_64.txt)
- 2026-12-23T21:48Z decision step 4: all three architectures give an addressed fault, so no instruction-trap fallback and no Deviation needed. Chosen addresses: riscv64 0x8000000, aarch64 0xc000000, x86_64 0x10000000. Expected causes: riscv64 scause 5 load access fault, aarch64 ESR EC 0x25 data abort current (DFSC 0x10), x86_64 vector 14 page fault.
- 2026-12-23T21:48Z surprise xtask run stops at the 'cap: all checks passed' marker, so a probe placed after the cap demo printed nothing; the probe had to run before it, with the run then ending at the 20 s deadline (exit 1). Serial logs are in target/run/<arch>.log.
- 2026-12-23T21:51Z done step5: xtask run --fault: Mode{Normal,Panic,Fault}, fault_verdict, RunFacts.fault_cause/fault_addr (targets.rs, xtask-15), plain/--panic fail early on a line starting trap:, README row; 873 xtask tests pass, clippy/fmt/check-docs/typos clean; tests failed first on missing Mode/fault_verdict (E0432/E0425); no live run (boot-fault not built yet)
- 2026-12-23T21:54Z decision step 6: install/test_fault are placeholders in hw (HANDLER atomic; test_fault parks with wfi); handler in kernel-image::trap, kmain calls install_traps first; boot-fault wins over boot-panic via cfg
- 2026-12-23T21:54Z done step 6 wired: matrix 3 targets x {none,boot-panic,boot-fault,both} ok; ci --quick exit 0; check-unsafe 0 problems; run per arch passes marker. Matrix failed first: 'package kernel-image does not contain this feature: boot-fault'
- 2026-12-23T21:55Z done step7 test-first: run --arch riscv64 --fault failed: 'the marker did not appear within 20 s', log ends at 'fault test: trigger at 0x80200ca8' (stub parks) (see attachments/f0.txt)
- 2026-12-23T21:56Z done step7 riscv64 vector done (hw/riscv64.rs): run --fault passes: 'trap: riscv64 load access fault cause=0x5 pc=0x80200cb8 addr=0x8000000' pc equals trigger line; plain log identical to pre-change; --panic passes (differs from plain only by the panic line); nm normal image has hw_trap_entry but no test_fault/trigger, fault image has hw_test_fault(_insn); objdump -h: .text 0x4ca8 holds the stub; ci --quick exit 0; check-unsafe 0 problems; aarch64/x86_64 plain runs still pass (see attachments/step7-checks.txt)
- 2026-12-23T21:56Z lesson? riscv64 stub: use an unsafe extern block with fn hw_trap_entry() and cast to usize for stvec; global_asm sym HANDLER and const offset_of! work; llvm tools (objdump) live in ~/.rustup/.../bin, system nm/objdump print xcrun cache errors in the sandbox but still work
- 2026-12-23T21:58Z done step8 test-first: run --arch aarch64 --fault failed: 'the marker did not appear within 20 s', log ends 'fault test: trigger at 0x402012d4' (placeholder parks) (see attachments/step8.txt)
- 2026-12-23T21:58Z done step8 aarch64 vectors done (hw/aarch64.rs): run --fault passes: 'trap: aarch64 data abort current cause=0x96000010 pc=0x40202020 addr=0xc000000', pc equals trigger; plain log IDENTICAL to pre-change; --panic passes; nm normal image: hw_vectors 0x40201800 (2KiB aligned), hw_trap_common, no test_fault/trigger symbols; objdump -h .text 0x7f60 non-empty; ci --quick exit 0; check-unsafe 0 problems
- 2026-12-23T21:58Z decision step8: entries 0-3 record SP_EL0 as interrupted sp (else sp+frame); entry saves x0,x1 then x0=index and branches to hw_trap_common
- 2026-12-23T22:01Z done step9 test-first: run --arch x86_64 --fault failed 'marker did not appear within 20 s', log ends 'fault test: trigger at 0xffffffff802014b0' (placeholder parks)
- 2026-12-23T22:01Z done step9 x86_64 GDT/TSS/IDT done (hw/x86_64.rs): run --fault passes: 'trap: x86_64 page fault cause=0xe pc=0xffffffff80201695 addr=0x10000000', pc equals trigger; plain log IDENTICAL to pre-change; --panic passes; normal image nm: no test_fault/trigger symbols, hw_trap_stubs/common present; GDT/TSS/IDT/stacks are .bss (writable, 0xffffffff8020b920..); .text 0x8e1f holds stubs; ci --quick exit 0; check-unsafe 0 problems (see attachments/step9.txt)
- 2026-12-23T22:01Z decision step9: stubs 16 bytes each (hw_trap_stubs+16*v), error-code vectors 8,10-14,17,21,29,30; tables built at runtime in install (addresses not const); fs/gs loaded null; cs by retfq; common stub does cld + and rsp,-16; target x86_64-unknown-none has no red zone/SSE
- 2026-12-23T22:02Z done step10: ci.yml --fault step in each boot job (15 min timeout kept: three 20 s runs on a cached build); entry.rs comments, three crate READMEs and CHANGELOG updated; ADR 0007 had no 'no vector' text to change; #200 already linked in the spec; check-workflows, check-docs, typos clean
- 2026-12-23T22:02Z done step11: full cargo xtask ci exit 0; --fault passes on riscv64 (pc 0x80200cb8 addr 0x8000000), aarch64 (pc 0x40202020 addr 0xc000000), x86_64 (pc 0xffffffff80201695 addr 0x10000000), re-run by the main session; plain run logs identical to before on all three (builders' diffs), --panic passes; nm shows no trigger symbol in normal images; ci.yml has a --fault step in each boot job
- 2026-12-23T22:07Z done stage 5 step 1: simplify pass over main...HEAD, every changed source file read whole; no cleanups worth making, no commit; ci --quick exit 0
- 2026-12-23T22:13Z decision review round 1 triage: fix all should-fix (xtask early marker, aarch64 lower-EL sp, install unsafe, nomem ordering, x86 preserves_flags, three-state guard with maintainer-approved spec amendment) plus nits; GDT slot wording and aarch64 rows in spec; R6 plain-run diffs were never attached, say so in the PR; size estimate: diff 2244 lines incl tests/docs/attachments, one-chunk decision stands
- 2026-12-23T22:17Z done review review-code 0/3/4: round 1: early trap marker, aarch64 lower-EL sp, install safe; all fixed
- 2026-12-23T22:17Z done review review-security 0/0/3: round 1: unescaped cause, nomem store order, aarch64 lower-EL sp; fixed
- 2026-12-23T22:17Z done review review-docs 0/2/3: round 1: spec drift on aarch64 rows fixed; R6 plain-run diffs never attached (stated in the PR)
- 2026-12-23T22:17Z done review review-spec 0/1/4: round 1: log.md uncommitted (committed); GDT slot wording and deviations fixed
- 2026-12-23T22:17Z done review review-conditional 0/6/4: round 1, interfaces and ABI, architecture portability, concurrency: install unsafe, preserves_flags, aarch64 sp, nomem order, three-state guard, early marker; fixed
- 2026-12-23T22:23Z done review review-code 0/1/3: round 2: stale guard text in the spec (fixed); README row and wait_markers comment nits fixed
- 2026-12-23T22:23Z done review review-security 0/1/2: round 2: stale guard text in the spec; entry.rs privilege comment, spec 4.7 wording; fixed
- 2026-12-23T22:23Z done review review-docs 0/1/2: round 2: lesson_covered count (fixed); history markers in the spec removed; post-fix runs logged
- 2026-12-23T22:23Z done review review-spec 0/1/2: round 2: spec still named AtomicBool and enter() -> bool (fixed); post-fix runs recorded
- 2026-12-23T22:23Z done review review-conditional 0/2/1: round 2, interfaces and ABI, portability, concurrency: aarch64 exclusives in the guard at MMU off (fixed with load and store), stale spec text (fixed)
- 2026-12-23T22:23Z done post-fix runs on the guard commit: --fault, plain and --panic exit 0 on riscv64, aarch64 and x86_64 (builder, reported); aarch64 debug image has 0 ldxr/stxr (llvm-objdump, main session); full cargo xtask ci exit 0
- 2026-12-23T22:23Z decision R6 plain-run equality was claimed from builders' diffs that were never attached; the PR says so and claims only the runs above
- 2026-12-23T22:26Z done review review-code 0/0/1: round 3: round 2 spec fixes verified; nits fixed
- 2026-12-23T22:26Z done review review-security 0/0/2: round 3: no findings in code; spec wording nits fixed
- 2026-12-23T22:26Z done review review-docs 0/0/3: round 3: wording nits fixed, plan step 2 marked superseded
- 2026-12-23T22:26Z done review review-spec 0/0/2: round 3: all requirements met; PR claims only the logged runs
- 2026-12-23T22:26Z done review review-conditional 0/0/1: round 3, interfaces and ABI, portability, concurrency: guard has no read-modify-write (objdump on all three images); LSE wording fixed
- 2026-12-23T22:27Z done stage 5 step 6: full cargo xtask ci exit 0 on b4c1935 (final code is 50d7a66 plus doc-comment change)
- 2026-12-23T22:28Z decision lesson? test fn shadowing an imported fn: dropped, a compile error that names itself, not costly
- 2026-12-23T22:28Z decision lesson? riscv64 stub and llvm tool notes: dropped, machine notes found by reading the code and one failed build
- 2026-12-23T22:28Z decision lesson? nomem asm moves stores: added kernel-2 (also covers preserves_flags finding)
- 2026-12-23T22:28Z decision lesson? aarch64 stack per vector group and guard for a faulting report: added kernel-3
- 2026-12-23T22:28Z decision lesson? early-exit marker must be the report's last line: recurred xtask-14, wording widened
- 2026-12-23T22:28Z decision lesson? atomic RMW before MMU on: added kernel-1; no xtask objdump check made (new check is a stop-and-ask, left to the maintainer)
- 2026-12-23T22:28Z decision lesson? amendment changes a signature, grep for old names: recurred docs-9, Not enforced with a reason; fix commit-after-measure line already covered by docs-9
- 2026-12-23T22:28Z decision trace: early marker should-fix recurred xtask-14; aarch64 sp and faulting console should-fix kernel-3; nomem and preserves_flags kernel-2; aarch64 exclusives kernel-1; spec drift recurred docs-9; install safe vs unsafe none: spec said unsafe and the builder departed from it, review caught it; lesson_covered count none: own metrics slip, fixed

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 3
security = 3
docs = 3
spec = 3
conditional = 3
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 4
nit = 8

[findings.security]
blocker = 0
should_fix = 1
nit = 7

[findings.docs]
blocker = 0
should_fix = 3
nit = 8

[findings.spec]
blocker = 0
should_fix = 2
nit = 8

[findings.conditional]
blocker = 0
should_fix = 8
nit = 6

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 4
ids = ["xtask-14", "xtask-10", "specs-3", "docs-9"]

[simplify]
files = 0
lines = 0
```
