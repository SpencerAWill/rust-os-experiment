# 038 log: Entry path on x86_64: a SYSCALL call into the core

- **Status:** Historical: PR #231 (2026-12-24)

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
- 2026-12-24T21:45Z done step 3 hw built (no commit yet): hw x86_64 GDT 7 slots, enable_syscall (EFER/STAR/LSTAR/FMASK/KERNEL_GS_BASE) from install, hw_syscall_entry, sysretq/iretq tails, enter_user(), test program in .user_text (one SYSCALL in a loop), clippy -D warnings clean for hw on all 3 targets with all features
- 2026-12-24T21:45Z decision linker: .user_text is its own output section after .text in the text segment (page-aligned both ends, ASSERT <= 1 page); __text_end moved after it so the kernel alias stays in the r-x text range. hw exports USER_CODE_ENTRY=0x40100000, USER_STACK=0x40104000, USER_STACK_TOP, test_user_after_call_offset/test_user_len/user_text_start/user_text_end.
- 2026-12-24T21:45Z surprise kernel-image x86_64 does not build (and 'ci --quick' clippy fails there) until step 4: crates/kernel-image/src/trap.rs handle returns ! but Handler is now -> Resume. Verified link in a scratch copy with handle -> Resume and enter_user called: llvm-objdump shows hw_syscall_entry swapgs first, swapgs;sysretq at +0xa5, swapgs;iretq at +0xf4, enter_user iretq; .user_text VMA ffffffff8020a000 size 0x1000 (page aligned), hw_test_user..after_call at +0xb3, one syscall insn.
- 2026-12-24T21:45Z lesson? llvm-objdump/readobj are not on PATH; use ~/.rustup/toolchains/<tc>/lib/rustlib/aarch64-apple-darwin/bin/llvm-objdump (llvm-readelf and readelf are absent: llvm-objdump -h shows section VMA and size).
- 2026-12-24T21:50Z decision Step 4: map policy extracted to kernel::mem::image::image_frame_allowed (host tests, 5 mutations each killed); boot-paging now enables hw/test-entry so .user_text has a frame for the paging checks (otherwise the section is empty and the user-text allowed check cannot run); paging() returns ActiveTables for the entry that follows
- 2026-12-24T21:50Z surprise Mapper itself refuses write+execute, so the user-text w=true x=true boot check is refused by Map(WriteExecute) mapped ImageFrame-first by policy; ordering keeps ImageFrame first. Table machinery cfg is any(boot-paging, boot-entry without panic/fault) to avoid dead code in every feature combo (checked 8 combos by clippy)
- 2026-12-24T21:55Z done step 5: xtask x86_64 --entry verdict (entry_fault_verdict), entry_refusal replaced by entry_ends_in_fault in the arch table, README updated; unit tests built from kernel strings (no real log existed)
- 2026-12-24T21:55Z surprise live 'cargo xtask run --arch x86_64 --entry' FAILS in the image: 'entry: user mode pc=0x40100000 sp=0x40105000', 'entry: call 0x7e570001 args ok regs ok pc ok', then 'entry: FAIL order', 'entry: stopped' (second call 0x7e570003 never reached the core in order). Product code not touched; log in scratchpad live-x86-entry.log
- 2026-12-24T21:57Z done trap.rs persists the whole Stage (AtomicU8, Stage::to_u8/from_u8 in kernel call.rs, host round-trip test); x86_64 --entry now passes with ring-3 fault report; aarch64, riscv64 pass
- 2026-12-24T21:58Z done step 6 live runs on 6025332, all exit 0: --entry x86_64 (user mode, calls 0x7e570001 and 0x7e570003 ok, guest verdict pass, user fault next, trap: x86_64 page fault pc=0x401002ff addr=0xffffffff80200000, trap: stopped), --entry aarch64, --entry riscv64; default, --fault, --panic on all three; --paging x86_64. R10: llvm-objdump -d of the aarch64 --entry image, grep -cE 'ldxr|stxr|ldaxr|stlxr|ldadd|cas|swp' = 0. Surprise before: first x86_64 --entry run printed entry: FAIL order (stage persisted as a bool), fixed in 6025332
- 2026-12-24T22:27Z decision 038 stage 5: simplify pass done (4 cleanups, committed); tier full unchanged; dispatching review-code, -security, -docs, -spec, -conditional
- 2026-12-24T22:28Z done review review-docs 0/5/4: round 1: stale 'aarch64 and riscv64 only' claims in book running/boot/index/privilege/planned and kernel-image README; step 6 live runs predate 33eda9f (specs-11); nits: simplify metrics, hw README length, trailing space, SDM/APM check line
- 2026-12-24T22:29Z done review review-spec 0/2/2: round 1: R1-R11 met; should-fix: live runs not repeated after simplify 33eda9f (specs-11); R3 stack-switch-order only stub-read (specs-3, optional); nits: spec sample output differs, deviations list incomplete
- 2026-12-24T22:30Z done review review-security 0/2/1: round 1: should-fix: spec §6 wrongly says NMI/#MC not in IDT (idt_entries installs all 32; ring-0 push onto guest-chosen rsp in stub window) -> correct spec + follow-up for IST; enter_user does not clear GPRs, doc cites a non-goal the spec lacks; nit: cs&3 check in user_call is synthetic
- 2026-12-24T22:31Z done review review-conditional 0/1/4: round 1 (interfaces/ABI, portability, concurrency; performance n/a): should-fix: SYSRET path trusts handler for canonical rip, check in asm (kernel-4); nits: STAR_AFTER_DONE couples slow stage, ENTRY_X86_CS hand-copied (xtask-15), swapgs window at 20: for M3, R10 objdump re-run hash; question: TF/#DB without IST
- 2026-12-24T22:33Z done review review-code 0/2/2: round 1: should-fix: SYSRETQ stub trusts handler for canonical rip (kernel-4); live check cannot tell IRETQ from SYSRETQ path, je->jne mutation survives (kernel-5); nits: hw_test_user vs user_text_start not checked, xtask Some(1|2) branch untested (xtask-6)
- 2026-12-24T22:33Z decision 038 review round 1 triage: spec-touching findings (spec §6 NMI/MC/#DB IDT claim and IST follow-up; enter_user GPR clearing, spec silent) go to the maintainer; asm canonical check, IRETQ trace, docs staleness, re-run of live runs on final commit are fixed by default
- 2026-12-24T22:42Z decision 038 spec amended on maintainer's answers (review round 1): vectors 1, 2, 18 get own IST stacks in this chunk (R12, spec §6 corrected: IDT has all 32 vectors); enter_user zeroes the 15 GPRs (R13); stub checks canonical rip itself (R4)
- 2026-12-24T22:42Z decision 038 spec §6 source check: SYSRET #GP(0) on non-canonical RCX checked against reference/text/intel-sdm.txt, SYSRET—Return From Fast System Call (Vol. 2B 4-709), operation pseudocode 'IF (RCX is not canonical) THEN #GP(0)'; the AMD APM STAR layout was not re-read here, unverified beyond the host-tested arithmetic
- 2026-12-24T22:47Z decision R1/R2 mutations run by hand on the x86_64 --entry live run: (a) 'cmp rax, resume_full; je 20f' -> 'je 10f' gives 'entry: FAIL path' (done sees trace SYSRET, wants IRET), exit 1; (b) 'cmp rax, resume; je 10f' -> 'je 20f' gives 'entry: FAIL path' at the second call (trace IRET, wants SYSRET), exit 1. Both reverted; unmutated run exits 0.
- 2026-12-24T22:47Z decision R4 canonical-rip mutation: QEMU TCG does not fault SYSRETQ in ring 0 on a non-canonical rcx (the report is the same ring-3 #GP with and without the check), so the live run cannot tell by the report. A temporary harness (handler sets frame.rip bit 47 on the first call and returns Resume; hw printed CoreRecord.last_path on #GP, since reverted) showed last_path=2 (IRETQ taken) with the 'sar/add/cmp/ja 20f' check and last_path=1 (SYSRETQ taken) with the 'ja 20f' line removed. Real Intel behaviour is not exercised by any local test.
- 2026-12-24T22:47Z lesson? TCG does not model Intel's ring-0 #GP for SYSRETQ with a non-canonical rcx, so a stub path chosen for it cannot be told apart by the fault report; trace which tail ran in a CoreRecord word (the frame's error_code) and check that in the core.
- 2026-12-24T22:47Z decision R12/R13/kernel-5 done: IST2-4 stacks (#DB, NMI, #MC), enter_user zeroes 15 GPRs, SYSCALL stub stores last_path (1 SYSRETQ, 2 IRETQ) and the next entry's frame error_code carries it; core checks it at CALL_CHECK_SLOW (want 1) and CALL_DONE (want 2) and prints 'entry: FAIL path'.
- 2026-12-24T22:49Z decision 038 round 1 fixes committed: stub checks rip canonical itself, last_path trace in CoreRecord (error_code of the next entry; spec §4.2 said 0, a deviation), ist2-4 for #DB/NMI/#MC, GPR zeroing; docs staleness fixed in 2a6b5f6. Round 2: fresh review-code, -security, -conditional (ABI of error_code, IST), -spec, -docs on the fixes
- 2026-12-24T22:50Z done review review-docs 0/1/2: round 2: fixes verified; should-fix: privilege.md:35 says only the double-fault gate has its own stack; nits: plan line count, R13 evidence row
- 2026-12-24T22:52Z done review review-security 0/1/2: round 2: R12/R4/R13 fixes verified; should-fix: nothing tests the GPR zeroing (guest overwrites registers first; R13 row promises a check); nits: spec §4.2 'no exception can occur' false, stale sysretq #GP comment
- 2026-12-24T22:52Z done review review-spec 0/2/3: round 2: R1-R12 met; should-fix: R13 zeroing has no observable check (§8 names evidence not produced, same as security); specs-11 evidence on final commit still to be logged, R4 non-canonical branch only a one-off TCG harness; nits: size estimate, log wording, R12 wording scope
- 2026-12-24T22:53Z done review review-conditional 0/0/3: round 2 (interfaces/ABI, portability, concurrency; performance n/a): canonical-rip fix verified; nits: R13 evidence row, wrong-trace vs mask result values at done, STOP_AFTER_DONE/prior_return coupling note
- 2026-12-24T22:53Z done review review-code 0/1/1: round 2: round-1 fixes verified by objdump and mutations traced; should-fix: nothing verifies the GPR zeroing (guest loads all registers first); nit: stub's canonical test is an untested asm copy of canonical48 (sar 47->48 mutation survives)
- 2026-12-24T22:53Z decision 038 round 2 triage: no blockers. Fix: R13 gets an observable check (guest ORs registers at entry, mask bit), stub canonical test moved to a macro with a boot check against kernel canonical48 on edge values, stale sysretq comment, prior_return coupling note; docs: privilege.md IST sentence, spec §4.2 sentence, R13 row, plan size. Then final ci and live runs on the final code commit with its hash (specs-11)
- 2026-12-24T22:55Z done R13: hw_test_user ORs 14 regs into rax first, sets mask bit 16 (GUEST_MASK_ENTRY_REGS); failure text names it. Mutation: deleting one xor in enter_user fails the live --entry run (guest mask=0x10000) for esi, edi, r8d, r9d, r10d, r11d; for eax ebx ecx edx ebp r12d-r15d the run still passes because kmain leaves them 0 there. Unmutated run exit 0.
- 2026-12-24T22:56Z done R4 evidence: hw_canon48 macro shared by the SYSCALL stub and hw_is_canonical48; hw::x86_64::canonical48_selftest compares 6 probes with kernel::trap::canonical48, run in enter_user_x86 before entering ring 3. Mutation sar rax,47 -> sar 48: live --entry exits 1 with 'entry: FAIL canonical48 differs between the stub and the core at 0x800000000000'; reverted, unmutated exit 0. Also stale sysretq comment fixed, STOP_AFTER_DONE/prior_return docs extended.
- 2026-12-24T22:57Z done Round 2 verification: ci --quick exit 0; live runs exit 0 for x86_64 --entry/--fault/--panic/--paging/default, aarch64 --entry, riscv64 --entry; aarch64 debug kernel-image llvm-objdump grep count 0.
- 2026-12-24T22:59Z done final code commit e260b72 (specs-11): full cargo xtask ci exit 0; live runs all exit 0 (x86_64 --entry/--fault/--panic/--paging/default, aarch64 and riscv64 --entry/--fault/--panic/default); aarch64 --entry objdump atomics grep count 0. R4 non-canonical branch: evidence is hand mutations (sar 47->48 fails --entry via the on-target canonical48 self-test) and the one-off TCG harness; TCG does not model Intel's SYSRET #GP
- 2026-12-24T23:01Z done review review-code 0/1/3: round 3 on e260b72: macro expansion unchanged (objdump), guest OR harmless, self-test not vacuous; should-fix: hw_is_canonical48 extern lacks cfg(test-entry) so plain builds warn dead code (CI clippy only --all-features); nits: ja branch outside the macro (jg mutation survives), hard-coded shl 16 vs GUEST_MASK_ENTRY_REGS, 128-col comment; spec R4 row lacks selftest
- 2026-12-24T23:01Z lesson? code compiled only under a feature (a test-only extern or helper) needs the same cfg as its only user; CI clippy runs only --all-features, so dead code in the plain build passes CI and warns in every image build
- 2026-12-24T23:03Z decision r3: hw_canon48 is now a Rust macro_rules canon48! (asm .macro does not carry across global_asm blocks, tested: 'invalid instruction mnemonic'); includes the ja; hw_is_canonical48 + extern gated on test-entry; guest shl uses GUEST_MASK_ENTRY_REGS.trailing_zeros() const
- 2026-12-24T23:03Z done r3 mutation: ja->jg in canon48! made --entry fail: 'entry: FAIL canonical48 differs between the stub and the core at 0xffff7fffffffffff'; reverted. ci --quick 0; live x86_64 entry/fault/panic/paging/default, aarch64 and riscv64 --entry exit 0, no warnings; aarch64 atomics grep 0
- 2026-12-24T23:04Z done final code commit 27ec331 (specs-11): full cargo xtask ci exit 0; all live runs exit 0 (x86_64 --entry/--fault/--panic/--paging/default, aarch64 and riscv64 --entry/--fault/--panic/default); builder's aarch64 objdump atomics grep count 0 on this code; jg mutation fails --entry via the self-test
- 2026-12-24T23:05Z decision compound: llvm-objdump path lesson? dropped: a tool location hint, found by one command, not costly to miss
- 2026-12-24T23:05Z decision compound: TCG SYSRET #GP lesson? folded into kernel-5 (edited, Recurred 038); canonical-rip finding: recurred: kernel-4 (Recurred 038, Not enforced with reason)
- 2026-12-24T23:05Z decision compound: feature-only dead code lesson? added as kernel-9; IST/zeroing-probe findings added as kernel-8; round-2/3 should-fix R13 observability: kernel-8; specs-11 final-commit evidence: recurred: specs-11 (Recurred 038)
- 2026-12-24T23:05Z decision compound: stale aarch64-and-riscv64-only doc claims (round 1 docs should-fix): none: no template or lesson catches a claim made stale by a later chunk; the fix grepped all docs, and review-docs found it as designed

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 3
security = 2
docs = 2
spec = 2
conditional = 2
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 4
nit = 6

[findings.security]
blocker = 0
should_fix = 3
nit = 3

[findings.docs]
blocker = 0
should_fix = 6
nit = 6

[findings.spec]
blocker = 0
should_fix = 4
nit = 5

[findings.conditional]
blocker = 0
should_fix = 1
nit = 7

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 7
ids = ["specs-11", "specs-3", "kernel-4", "kernel-5", "xtask-6", "xtask-15", "specs-4"]

[simplify]
files = 4
lines = 25

[tokens."builder"."claude-sonnet-5-5"]
input = 446
output = 160400
cache_read = 15574043
cache_create = 905681

[tokens."main"."claude-sonnet-5-5"]
input = 380
output = 104862
cache_read = 19004234
cache_create = 458346

[tokens."review-code"."claude-opus-5-5"]
input = 158
output = 56973
cache_read = 4757941
cache_create = 282399

[tokens."review-conditional"."claude-opus-5-5"]
input = 94
output = 32248
cache_read = 2860349
cache_create = 177637

[tokens."review-docs"."claude-sonnet-5-5"]
input = 40
output = 10365
cache_read = 553523
cache_create = 90172

[tokens."review-security"."claude-opus-5-5"]
input = 64
output = 25747
cache_read = 1514725
cache_create = 161514

[tokens."review-spec"."claude-sonnet-5-5"]
input = 36
output = 13703
cache_read = 603046
cache_create = 101319

[tokens."spec-reader"."claude-opus-5-5"]
input = 26
output = 9909
cache_read = 483047
cache_create = 61591
```
