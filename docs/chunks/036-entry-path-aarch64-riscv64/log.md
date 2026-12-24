# 036 log: Entry path on aarch64 and riscv64

- **Status:** Historical: PR #222 (2026-12-24)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-24T18:26Z decision check mode: boot-entry feature plus xtask run --entry, default boot unchanged (maintainer)
- 2026-12-24T18:26Z decision verdict: user program compares results and preserved registers, then a second 'done' call carries pass/fail; core prints its side (maintainer)
- 2026-12-24T18:26Z decision hooks: five empty fns in a kernel hook module; sites 1,2,4,5 called, 3 defined but uncalled until an event writer exists (maintainer)
- 2026-12-24T18:26Z decision stubs: handler returns (fault path still parks), stubs gain restore+eret/sret, riscv64 gains sscratch stack swap (maintainer)
- 2026-12-24T18:28Z done lessons: crates/kernel/src/trap.rs crates/hw/src/{aarch64,riscv64}.rs crates/kernel-image/src/** xtask/src/image.rs docs/chunks/** -> kernel-1, kernel-2, kernel-3, kernel-4, xtask-14, xtask-15, specs-3, specs-10, specs-11
- 2026-12-24T18:28Z decision tier: full, touches unsafe in hw and xtask (conditions fail)
- 2026-12-24T18:28Z decision mine: hook 5 (asynchronous entry) also defined, not called, like hook 3: no interrupt entry exists; issue's five sites become five defined, three reachable (needs approval)
- 2026-12-24T18:30Z decision grill, main session's calls: core mismatch stops; guard counts only Report/Stop; Hooks trait + NoHooks (test recorder); unknown number and non-zero SVC immediate return invalid argument and resume with all hooks; guest checks all non-result regs and NZCV; install zeroes sscratch; x86_64 Handler stays -> !; resume only from vector entry 8; boot-entry yields to fault/panic; entry: stopped ends the wait
- 2026-12-24T18:35Z decision spec approved by the maintainer ("yes"), including the narrowing to five hooks defined and three reachable; comprehension questions asked, no answers given
- 2026-12-24T18:36Z decision plan: six steps (hooks, call dispatch + on_trap, xtask --entry, riscv64, aarch64, docs incl. one ci.yml step); lessons kept as logged
- 2026-12-24T18:40Z done step 1: hook module with Hooks (five methods), NoHooks (zero-sized) and two tests; tests failed to compile first; test and clippy pass
- 2026-12-24T18:40Z surprise clippy missing_panics_doc fires on test modules in kernel; each needs the existing allow with the 'test functions assert' comment
- 2026-12-24T18:44Z done step 2: kernel::call (CallFrame, handle, EntryCheck, constants) and kernel::trap::{Resume,on_trap} with host tests; test, clippy, doc pass
- 2026-12-24T18:44Z decision sentinel is SENTINEL_BASE + x register number (riscv64 ra = x1); steps 4 and 5 assembly must load these values
- 2026-12-24T18:44Z decision EntryCheck gains a Stage so an out-of-order call prints 'entry: FAIL order' and stops
- 2026-12-24T18:48Z done step 3: xtask run --entry, entry_verdict, entry_refusal, features test-entry/boot-entry; xtask test 1029 pass, clippy clean; x86_64 --entry refused; riscv64 --entry fails (20 s timeout) as expected before step 4
- 2026-12-24T18:48Z surprise before kernel support, --entry times out after 20 s rather than failing on the missing 'entry: user mode' line; the verdict's missing-line messages only appear once the wait ends on entry: stopped or a trap line
- 2026-12-24T18:52Z done step 4: riscv64 --entry prints user mode, call ok, guest verdict pass, all checks passed, entry: stopped (exit 0); --fault (scause 5, trap: stopped), --panic, default boot unchanged and pass; ci --quick passes. Commit: the step 4 commit on this branch
- 2026-12-24T18:52Z done OpenSBI PMP assumption holds: U-mode fetch and RAM access work on riscv64 QEMU (spec section 6)
- 2026-12-24T18:52Z decision riscv64 stub picks the sp slot by sstatus.SPP, not by sscratch being nonzero, so a user sp of 0 still works
- 2026-12-24T18:52Z decision test program spills x1..x31 to its stack and compares from memory, so comparisons need no scratch register
- 2026-12-24T18:52Z decision boot-entry code is cfg'd out under boot-fault or boot-panic so all-features clippy sees no dead code; entry::enter_user wrapper in entry.rs because boot.rs denies unsafe
- 2026-12-24T18:52Z lesson? asm! with noreturn cannot have output operands; li of a u64 constant needs i64::from_ne_bytes (clippy cast_possible_wrap)
- 2026-12-24T18:52Z lesson? with --all-features a feature's helpers count as dead code when a higher-priority feature wins; cfg the helpers like the call site
- 2026-12-24T18:56Z done step 5: aarch64 --entry passes (entry: stopped); aarch64 --fault, --panic, default, riscv64 --entry/--fault, x86_64 default pass; ci --quick passes
- 2026-12-24T18:56Z done R9 atomics check: /Library/Developer/CommandLineTools/usr/bin/llvm-objdump -d target/aarch64-unknown-none-softfloat/debug/kernel-image (built with --entry) | grep -cE 'ldxr|stxr|ldaxr|stlxr|ldadd|cas|swp' prints 0; the dump has 2 svc, at the step 5 commit
- 2026-12-24T18:56Z decision aarch64 enter_user does msr spsel,#1 first so mov sp writes SP_EL1; SPSR_EL1 = 0x3c0 (EL0t, DAIF masked)
- 2026-12-24T18:56Z decision aarch64 program builds 64-bit constants from movz/movk; compare mask bit n = xn, bit 31 = sp, bit 32 = NZCV
- 2026-12-24T18:57Z done step 6: docs (xtask, hw, kernel READMEs, book privilege page, ci.yml --entry step on non-x86_64); check-docs, book, typos, check-workflows pass
- 2026-12-24T19:06Z done review review-code 0/1/7: round 1: enter_user wrapper takes arbitrary pc/sp (should-fix); noreturn asm, chk value bits, trap.rs doc, README caps, Stage deviation, dead hook test, log hashes
- 2026-12-24T19:06Z done review review-security 0/1/1: round 1: resume stubs trust frame privilege state (spsr/sstatus.SPP) (should-fix); enter_user leaves kernel values in GPRs
- 2026-12-24T19:06Z done review review-docs 0/4/5: round 1: boot-entry/--entry missing from kernel-image README, privilege.md, running.md, boot.md; xtask README, CHANGELOG, log status, spec repeats, size estimate
- 2026-12-24T19:06Z done review review-spec 0/2/2: round 1: full ci not logged; Stage/sentinel_mismatch/pc not a recorded deviation; log hashes missing
- 2026-12-24T19:06Z done review review-conditional 0/2/7: interfaces and ABI, architecture portability, concurrency: enter_user wrapper; riscv64 sie not written, SPIE comment wrong; sentinel_mismatch, Resume naming, u16 compare, R2 frame test, stub gating, sscratch windows
- 2026-12-24T19:06Z decision review round 1 triage: fix all should-fix (enter_user no-arg wrapper; riscv64 sie=0 and SPIE comment; stubs force user mode on resume; docs boot-entry mentions; full ci). Nits fixed: chk value_lo, u16 compare, R2 whole-frame test, dead recorder test, trap.rs doc, README caps, sscratch-window comment. Not fixed: noreturn on enter_user asm (tmp output blocked it; log 18:52), Resume rename, sentinel_mismatch placement, GPR zeroing (document instead), CHANGELOG (close-out). Stage/sentinel_mismatch/pc recorded as plan Deviation, asked at merge go-ahead. Step hashes: step 4 = 1c1ad58, step 5 = b264d8d
- 2026-12-24T19:10Z decision round 1 fixes: trailing_zeros() >= 16 used because clippy denies esr & 0xffff == 0; riscv64 resume always clears SPP and sets sscratch; step 4 commit 1c1ad58 and step 5 commit b264d8d are the commits of the objdump/R9 checks (re-run at 0561393 by review-code: 0)
- 2026-12-24T19:10Z lesson? riscv64 U-mode is gated only by sie, not sstatus.SIE/SPIE; a trap stub derives return privilege from forced values, not frame fields (kernel-4 candidate); when a chunk adds a boot-* feature or run flag, grep book/src and the kernel-image README for sibling flags
- 2026-12-24T19:11Z done full cargo xtask ci exit 0 at f2385fc (after review round 1 fixes); deny prints unused-wrapper warnings, not failures
- 2026-12-24T19:11Z done boots at 7060cc5 (code as f2385fc), both riscv64 and aarch64: run --entry, --fault, --panic and default all exit 0 with markers entry: stopped, trap: stopped, deliberate, cap: all checks passed
- 2026-12-24T19:13Z done review review-code 0/0/2: round 2 at 7060cc5: enter_user fix verified; nits: 118-col comment line, TrapsInstalled token idea (not done)
- 2026-12-24T19:13Z done review review-security 0/0/2: round 2: stub forcing verified; nits: long comment line, riscv64 stub lacks the from-U-mode check aarch64 has (not reachable today)
- 2026-12-24T19:13Z done review review-docs 0/0/3: round 2: boot-entry mentions verified; nits: boot.md list punctuation, kernel-image README status line, planned.md process note
- 2026-12-24T19:13Z done review review-spec 0/1/1: round 2: both round-1 items met; should-fix: boots not re-run after fix commits, done at 7060cc5 (8 runs logged); nit: log names f2385fc
- 2026-12-24T19:13Z done review review-conditional 0/0/2: round 2: sie and wrapper fixes verified; nits: value_lo/value_low names, trailing_zeros form (clippy forces it)
- 2026-12-24T19:14Z decision stage 6: lessons: kernel-4 edited+recurred 036 (safe wrapper of unsafe entry; asm resume forces privilege); kernel-6 added (riscv64 sie); docs-10 added (grep sibling flags); specs-7 recurred 036 (Stage/sentinel_mismatch not in spec, review-spec caught); specs-11 recurred 036 (boots not rerun after fixes), Not enforced reason added. Dropped: noreturn/li lesson (compiler errors say it), all-features dead-code (clippy says it), 'ci pass is not boot evidence' (covered by specs-11)
- 2026-12-24T19:14Z decision trace: code should-fix enter_user wrapper -> kernel-4 recurred; security should-fix stub trusts frame -> kernel-4 edited; conditional should-fix sie -> kernel-6 added; docs should-fix x4 -> docs-10 added; spec should-fix ci not logged -> none: full ci was run in the Done-when order after the fixes, logged late; spec should-fix Stage deviation -> recurred specs-7; spec round 2 boots -> recurred specs-11
- 2026-12-24T19:17Z done final cargo xtask ci exit 0 at 09717ba95bae3af7cbec6d372e3da9eb32197dd8 (close-out commit)
- 2026-12-24T19:20Z decision merge: maintainer chose to keep the Stage rule, sentinel_mismatch, pc and EntryCheck fields as a plan Deviation, no spec amendment; comprehension questions asked, no answers given yet
- 2026-12-24T19:22Z decision typos failed in CI on a short hash in the final-ci log line (written after the last ci run); replaced by the full hash; recurred: docs-4 (Not enforced reason added)

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 1
security = 1
docs = 1
spec = 1
conditional = 1
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 1
nit = 7

[findings.security]
blocker = 0
should_fix = 1
nit = 1

[findings.docs]
blocker = 0
should_fix = 4
nit = 5

[findings.spec]
blocker = 0
should_fix = 2
nit = 2

[findings.conditional]
blocker = 0
should_fix = 2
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
count = 0
ids = ["kernel-4", "kernel-3"]

[simplify]
files = 3
lines = 15

[tokens."builder"."claude-sonnet-5-5"]
input = 204
output = 93357
cache_read = 5919272
cache_create = 488940

[tokens."main"."claude-sonnet-5-5"]
input = 256
output = 80912
cache_read = 12502426
cache_create = 319577

[tokens."review-code"."claude-opus-5-5"]
input = 80
output = 35435
cache_read = 2534410
cache_create = 183252

[tokens."review-conditional"."claude-opus-5-5"]
input = 54
output = 24453
cache_read = 1411636
cache_create = 138260

[tokens."review-docs"."claude-sonnet-5-5"]
input = 26
output = 6687
cache_read = 267462
cache_create = 78821

[tokens."review-security"."claude-opus-5-5"]
input = 48
output = 13683
cache_read = 1029825
cache_create = 114500

[tokens."review-spec"."claude-sonnet-5-5"]
input = 30
output = 8447
cache_read = 358623
cache_create = 72920

[tokens."spec-reader"."claude-opus-5-5"]
input = 14
output = 7427
cache_read = 224314
cache_create = 64751
```
