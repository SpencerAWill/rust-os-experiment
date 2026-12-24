# 038 log: Entry path on x86_64: a SYSCALL call into the core

- **Status:** Living (2026-12-24)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-24T21:24Z decision claimed #197 as chunk 038 on branch chunk/197-entry-path-x86-64; blockers #198 #199 #211 #227 all merged
- 2026-12-24T21:24Z decision maintainer: return path is SYSRET with IRETQ when rip is not canonical; user fault ends in the ordinary #198 report checked by xtask
- 2026-12-24T21:24Z done lessons: crates/hw/src/x86_64.rs crates/kernel/** crates/kernel-image/** xtask/** docs/chunks/** -> kernel-1 kernel-2 kernel-3 kernel-4 kernel-6 kernel-7 specs-2 specs-3 specs-10 specs-11 xtask-15
- 2026-12-24T21:24Z decision tier: full, new asm and MSR setup in hw (unsafe) and a privilege boundary: the light conditions do not hold
- 2026-12-24T21:24Z decision main session's calls in the draft: swapgs + per-core record, TSS to GDT slots 5-6, Resume value 2, CALL_CHECK_SLOW test call, minimal return_flags rule; for the grill
- 2026-12-24T21:27Z decision maintainer: ring-3 code is a page-aligned .user_text image section; map exempts it for user+read+execute only (cold read: arena frames are refused for execute by #227)
- 2026-12-24T21:27Z decision main session's calls from the cold read: enter_user() takes no args and IRET hard-codes selectors (kernel-4); Outcome::ResumeFull chosen before set_results; failures stop with entry: FAIL + stopped, pass path ends in the fault report; boot-entry compiles the paging machinery via cfg, user addresses 0x4010_0000/0x4010_4000; xtask matches cs in the report's own {:#018x} form
- 2026-12-24T21:28Z decision spec approved by the maintainer ("yes"); comprehension questions not answered in the reply
- 2026-12-24T21:28Z done plan written: 7 steps; lessons kernel-1..7 specs-2/3/4/10/11 xtask-6/15 in its Lessons section
- 2026-12-24T21:35Z decision 038 step1: cargo xtask test takes no -p; ran cargo nextest run -p kernel for the kernel crate. canonical48 written as top 17 bits all equal (clippy denies the i64 cast form).
- 2026-12-24T21:35Z surprise 038 step1: SEL_TSS is now 0x28 but crates/hw/src/x86_64.rs still has a 5-slot GDT with the TSS at slot 3 (step 3 rebuilds it); hw builds but would fault at ltr until step 3.
- 2026-12-24T21:35Z done 038 step1: trap.rs user descriptors, SEL_USER_*, GDT_SLOTS, VECTOR_SYSCALL, STAR, FMASK, return_flags, canonical48 plus tests; FMASK RF->VM mutation failed fmask_bits, reverted; ci --quick passes.
- 2026-12-24T21:39Z decision step2: CheckSlow stage is entered only when !F::STOP_AFTER_DONE (x86_64); aarch64/riscv64 treat CALL_CHECK_SLOW as unknown (invalid arg, resume) as before. Added CallFrame::flags_ok (default true) for the x86 rflags check; X86_TEST_FLAGS=0xcc3 in call.rs. Slow check expects same expected_pc as the first (program loops over the same SYSCALL address).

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
