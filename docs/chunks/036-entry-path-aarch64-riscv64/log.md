# 036 log: Entry path on aarch64 and riscv64

- **Status:** Template (2026-12-05). Copied into the chunk folder when the chunk is claimed (`/chunk next`). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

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
