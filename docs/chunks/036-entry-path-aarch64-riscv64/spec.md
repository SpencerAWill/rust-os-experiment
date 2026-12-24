# 036: Entry path on aarch64 and riscv64: a user-mode call into the core

- **Status:** Implemented (PR #222, 2026-12-24)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none (#198, the trap vectors, is merged) · **Decides:** no ADR
- **Issue:** #196, the chunk issue (the pull request closes it)
- **Estimated size:** about 850 changed lines, excluding tests, lockfiles and generated files (`kernel` call dispatch and hooks 300; `hw` aarch64 and riscv64 stubs, user entry and test program 350, 175 each; `kernel-image` 80; `xtask` 100; docs 20)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

"Mine" marks a decision the maintainer has not made; the grill takes each one. Decided by the maintainer on 2026-12-24: the check is a `boot-entry` feature run by `xtask run --entry` (default boot unchanged); the guest reports its verdict in a second call; the five hook functions are one `kernel` module; the trap stubs change in this chunk (the handler returns, the stubs restore and return, riscv64 swaps stacks).

## 1. Summary

A program running in EL0 (aarch64) or U-mode (riscv64) makes a call with the entry instruction, `SVC #0` or `ECALL`, and the core receives it, checks the registers [ADR 0007](../../adr/0007-exokernel-interface.md#entry-per-architecture-note-f1) F.1 names, returns two results and resumes the program after the call. This is the first crossing of the core and guest boundary, and it measures F.1's register convention on QEMU before guests depend on it. It also adds the hook module of [ADR 0009](../../adr/0009-interposition-placement-and-first-feature.md) ("Constraints on M3 and M5") with empty bodies. `cargo xtask run --arch aarch64 --entry` and `--arch riscv64 --entry` pass on the serial lines the check prints.

## 2. Goals and non-goals

Goals:

- A trap from user mode that is a call reaches one architecture-independent function in `kernel`, which reads the number and six arguments, runs the hooks, sets the two results and tells the stub to resume.
- The trap stubs of both architectures gain the return path: restore the frame, return to user mode at the frame's program counter. A fault still reports and parks.
- A test program in user mode makes two calls (§4.4) and the core and the program check, between them, every line of F.1's table for the architecture: number and argument registers, result registers, no other register changed, the program counter after the call.
- The hook module has five empty functions; the ones with a place in today's path are called there (§4.5).

Non-goals:

- No operation of ADR 0007. The two call numbers are test numbers, provisional and not part of the interface; a call with any other number returns *invalid argument* (my call; the operations chunks replace the table). The number space, the reserved range and the interface-version call are M3's.
- No x86_64 (#197: `SYSCALL`, RCX and R11, the page tables of #199), no paging on these two architectures (translation stays off), no isolation between the guest and the kernel (the user program is linked into the image and shares its memory), no domains, contexts, scheduler, interrupts or timer, no event record, no register block or upcall.
- No floating-point or vector state (the kernel is soft-float and touches none, so it is untouched by construction, not tested).
- No change to the fault report's text, `--fault`, `--panic` or the default boot.

## 3. Guide-level explanation

```text
$ cargo xtask run --arch riscv64 --entry
...
entry: user mode pc=0x... sp=0x...
entry: call 0x7e570001 args ok regs ok pc ok
entry: guest verdict pass
entry: all checks passed
entry: stopped
```

The program loads a different known value into every general register, makes call `0x7e570001`, and compares afterwards: the two results, every other register, and that execution resumed at the next instruction (it would not be running otherwise). It then makes call `0x7e570002` whose first argument is its verdict. The core's side (arguments, the saved registers, the program counter) prints the `entry:` lines; a mismatch on either side prints `entry: FAIL <what>` and `entry: stopped`.

## 4. Reference-level design

### 4.1 Frame access and dispatch (`kernel`, safe)

A trait `CallFrame: Frame` (in a new module `kernel::call`) gives what dispatch needs, implemented for `Aarch64Frame` and `Riscv64Frame`, so the dispatch is host-testable on every target:

- `fn user_call(&self) -> Option<bool>`: `None` if the trap is not a call from user mode; `Some(true)` for a call the core dispatches; `Some(false)` for an unrecognised call. aarch64: `ESR_EL1.EC` = 0x15 (SVC from AArch64) with `source` 8 (vector entry 8: synchronous, lower EL, AArch64; the immediate is in `ISS[15:0]`) is `Some(true)` when the immediate is 0 and `Some(false)` otherwise (ADR 0007 F.1: another immediate is an unrecognised call). riscv64: `scause` 8 (environment call from U-mode) is `Some(true)`; everything else `None`.
- `fn call_number(&self) -> u64` (`x8`, `a7`), `fn args(&self) -> [u64; 6]` (`x0`..`x5`, `a0`..`a5`), `fn set_results(&mut self, status: u64, value: u64)` (`x0`,`x1`; `a0`,`a1`), `fn skip_call(&mut self)`: riscv64 adds 4 to `sepc` (ECALL is 4 bytes; the core adds it, ADR 0007 F.1); aarch64 does nothing (`ELR_EL1` already holds the next instruction).

`pub fn handle<F: CallFrame, H: Hooks>(frame: &mut F, hooks: &mut H, check: &mut EntryCheck, out: &mut dyn Write) -> Outcome` with `Outcome` = `Resume`, `Report` or `Stop`. `Resume` only for a recognised call from user mode, after `skip_call` and the hooks; `Stop` after the final test call or after a core-side mismatch (park, no fault report; *main session's call*: a mismatch ends the run at once, so the guest's verdict is not needed); anything else is `Report`, and the image's handler does what it does today (report, park). Both an unknown number and an unrecognised call (`Some(false)`) set status *invalid argument* and value 0, pass all three hooks like any call, and resume. The trap guard (lesson kernel-3) counts only `Report` and `Stop` entries, not resumed calls, so a fault after a resumed call still gets the full report (*main session's call*; a host test covers the guard sequence call, call, fault). `EntryCheck` holds the §4.4 test state: which call is expected next and what the user program's addresses are.

### 4.2 Return path in the stubs (`hw`, aarch64 and riscv64)

`Handler` becomes `extern "C" fn(&mut Frame) -> Resume` (a `bool`-like `#[repr(u64)]` enum from `kernel`: 0 = park, 1 = resume; the stub parks on anything else). On resume the stub loads every register from the frame (`x0`..`x30` or `x1`..`x31`, except it reloads `sp` last), writes `ELR_EL1`/`SPSR_EL1`/`SP_EL0` or `sepc`/`sstatus` from the frame, and returns with `eret` or `sret`. A handler that parks never returns, as now.

- **riscv64 stack swap (R2).** `sscratch` holds the kernel stack top while the hart is in U-mode and 0 while in S-mode. The stub starts with `csrrw sp, sscratch, sp`: if `sp` is then 0 the trap came from S-mode (`sscratch` held 0), so it swaps back and continues on the interrupted stack as today. From U-mode the frame's `sp` slot is the user's `sp` (read from `sscratch` after the swap) and `sscratch` is cleared to 0 while the core runs; the restore path sets `sscratch` to the stack top again before `sret` to U-mode (`sstatus.SPP` = 0). The exact instruction sequence is the plan's.
- **aarch64.** A trap from EL0 runs on `SP_EL1` (hardware selects it); `enter_user` (§4.3) sets it to the kernel stack top first. Only vector entry 8 (synchronous, lower EL, AArch64) can resume; a handler return of resume for any other entry parks. `install` on riscv64 writes `sscratch` = 0 before it points `stvec` at the stub, so the S-mode trap path does not depend on what OpenSBI left there (*main session's call*). On x86_64 `Handler` stays `-> !` and its stub is unchanged (#197 adds its return path); the shared `kernel-image` handler is split so the x86_64 wrapper reports and parks as now.

### 4.3 Entering user mode (`hw`)

`pub unsafe fn enter_user(pc: usize, sp: usize) -> !` per architecture: aarch64 sets `SP_EL0`, `ELR_EL1` = `pc`, `SPSR_EL1` = EL0t with `DAIF` masked, resets `SP_EL1` to the kernel stack top, then `eret`; riscv64 sets `sepc`, `sscratch` = stack top, `sstatus.SPP` = 0 and `SPIE` = 0, `sp` = user stack, then `sret`. `satp` stays Bare and `SCTLR_EL1.M` stays 0 (the user program runs on physical addresses). Data accesses by the user program on aarch64 are to Device memory (MMU off): the program uses aligned accesses only.

### 4.4 The test program and the two calls

Under the `hw` feature `test-entry`, per architecture, an assembly routine in `hw` (`.text`, 4-byte aligned, no data accesses beyond its own stack). Constants are named in `kernel::call` and shared by both architectures: `CALL_CHECK = 0x7e57_0001`, `CALL_DONE = 0x7e57_0002` (provisional, mine).

1. Load every general register except `sp`, the link register where the call convention uses it and the two result registers with `SENTINEL_BASE + index` (a distinct, non-zero value per register), the six argument registers with `ARG_BASE + i`, the number register with `CALL_CHECK`; on aarch64 also set `NZCV` to a fixed non-zero pattern (`msr nzcv`; ADR 0007 "Operations": flags are preserved by a call). Then `SVC #0` / `ECALL`. A label marks the next instruction.
2. After the call, compare: status = `CHECK_STATUS` (0), value = `CHECK_VALUE` (a fixed value), every other register still holds what it held, **including** the arguments 3 to 6 and the number register, and on aarch64 `NZCV` still holds its pattern (*main session's call*: this makes §2's "every line of F.1's table" true). Build a mask of failed comparisons (bit per register, one for `NZCV`).
3. Load the mask (0 = pass) into the first argument register, `CALL_DONE` into the number register, call again. This call must not return to a program that continues: the core parks after printing the verdict.

The core, in `handle`: for `CALL_CHECK` it verifies `args` equal `ARG_BASE + i`, every saved register other than the number and results equals its sentinel, and the saved program counter after `skip_call` equals the address of the label (passed in `EntryCheck`); it prints `entry: call 0x7e570001 args ok regs ok pc ok`, sets the results and resumes, or on the first mismatch prints `entry: FAIL <what>`, `entry: stopped`, and stops. For `CALL_DONE` it prints `entry: guest verdict pass` or `entry: FAIL guest mask=0x...`, then `entry: all checks passed` and `entry: stopped` (the last line is what `xtask` waits for, as `mm: stopped` is for `--paging`), then returns `Stop`. `kmain` prints `entry: user mode pc=0x<hex> sp=0x<hex>` before `enter_user`; the format strings live once in `kernel::call` and the host tests build the log lines from them.

### 4.5 Hooks (`kernel::hook`)

One module `kernel::hook` with a trait `Hooks` of five methods and the production type `NoHooks`, whose methods are empty `#[inline]` bodies; `handle` is generic over `H: Hooks`, so a host test passes a recorder and the production build has no code (*main session's call*: a `cfg(test)` recorder inside the module would make the module non-empty in test builds). Each method has the arguments the place has: `call_made(number, args)`, `call_result(number, status, value)`, `event_written()`, `return_to_domain()`, `async_entry(cause)`. `handle` calls `call_made` for every call, the two test calls, an unknown number and an unrecognised call included, after the arguments are read and before anything acts on them (ADR 0009 hook 1), `call_result` after the results are set (also for `CALL_DONE` and a stopping call) (2), and `return_to_domain` just before a `Resume` only (4). `event_written` (3) and `async_entry` (5) are defined and not called: there is no event writer and no interrupt entry yet; the chunk that adds each adds its call (mine: this reads the issue's "the five hook sites exist" as five defined, three reachable).

### 4.6 The image and xtask

- `kernel-image` feature `boot-entry = ["hw/test-entry"]`. After the banner and capability demo, `kmain` calls `enter_user` (aarch64 and riscv64 only; on x86_64 the feature is a no-op like `boot-paging` on the others). `trap::handle` calls `kernel::call::handle`, returns `Resume` or parks per the outcome.
- `xtask`: `Mode::Entry`, `run --arch <arch> --entry` builds with `boot-entry`, and passes only if the log has the banner, `cap: all checks passed`, then `entry: user mode`, `entry: call 0x7e570001 args ok regs ok pc ok`, `entry: guest verdict pass`, `entry: all checks passed` and `entry: stopped` in order, and no `entry: FAIL`, `trap:` report or `trap: nested`. It stops waiting at `entry: stopped`, `trap: stopped` or `trap: nested`. `boot-entry` yields to `boot-fault` and `boot-panic` when features are combined (CI's `--all-features` lint builds all three; the priority is fault, panic, entry). The architecture table gets an `entry_refusal` (x86_64: "#197 adds the SYSCALL path"). `xtask/README.md` and the usage line name the flag. CI's `boot (<arch>)` jobs run it for the two architectures.

## 5. Requirements

- **036-R1** On aarch64 and riscv64, a user-mode `SVC #0` / `ECALL` MUST reach `kernel::call::handle` with the call number from `x8` / `a7` and the six arguments from `x0`..`x5` / `a0`..`a5`.
- **036-R2** `handle` MUST set the status in `x0` / `a0` and the value in `x1` / `a1`, and MUST change no other register of the frame; after the stub restores the frame, the program MUST resume at the instruction after the call (riscv64: `sepc` + 4 by the core).
- **036-R3** The stubs MUST restore every register of the frame and return with `eret` / `sret` when the handler returns resume, and MUST park when it returns park.
- **036-R4** On riscv64 a trap from U-mode MUST run on the kernel stack and record the user's `sp` in the frame; a trap from S-mode MUST behave as before (the `--fault` report is unchanged).
- **036-R5** A trap that is not a call from user mode MUST NOT resume; an unknown call number, and an `SVC` with a non-zero immediate, MUST return *invalid argument* in the status with value 0 and resume.
- **036-R6** The live check MUST pass on both architectures: the core's checks of arguments, saved registers and program counter, and the guest's checks of results and all other registers (§4.4).
- **036-R7** The hook module MUST have five empty methods; `call_made` and `call_result` MUST each be called once per call, `return_to_domain` once per resumed call, in that order; the other two MUST be defined and not called.
- **036-R8** `xtask run --arch <arch> --entry` MUST pass only on the output of R6 and MUST be refused for x86_64; `--fault`, `--panic`, the default boot and `cargo xtask ci` MUST still pass.
- **036-R9** The change MUST add no atomic read-modify-write to code that runs with the aarch64 MMU off (lesson kernel-1) and MUST NOT make any hook function do anything.
- **036-R10** A resumed call MUST NOT use up the trap guard: a fault after a resumed call MUST print the full report.

## 6. Cross-cutting concerns

- **`unsafe`:** only in `hw::aarch64` and `hw::riscv64` (already approved modules): the stub's restore epilogue, `enter_user`, the test program. Each `SAFETY` comment names its invariant: `enter_user` is called once from `kmain`, never returns, on the boot core at EL1 / S-mode; the stack top is the image's `__stack_top`. `kernel`, `abi`, `kernel-image` stay safe code (`kernel-image::entry` keeps its existing allowance).
- **Privilege and trust boundaries:** the guest is untrusted: the core reads the number, arguments and registers from the frame as data. No guest value is used as an address or length in this chunk. The test program shares the kernel's memory and is no isolation claim.
- **Architecture portability:** the dispatch, hooks and constants are shared; the stub, the entry and the test program are per architecture. x86_64 is #197.
- **Concurrency and memory ordering:** one hart, interrupts masked in user mode and in the stub; `EntryCheck` is plain data owned by the handler's static, accessed with loads and stores, no RMW (R9).
- **Interfaces and ABI:** the frame layouts of #198 do not change (the compile-time layout checks keep passing); `Handler`'s signature changes, which no external consumer sees. The two call numbers are test-only and not frozen. ADR 0007 F.1 is exercised, not changed; if the live check shows F.1 wrong for an architecture, stop and ask (an ADR change).
- **Goals and scenarios (ADR 0003):** no effect: it adds the first guest entry on two architectures and rules nothing out.
- **Hardware and specification assumptions:** aarch64: `SVC` from EL0 sets `ESR_EL1.EC` 0x15 and the immediate in `ISS[15:0]`, `ELR_EL1` is the next instruction, exceptions from EL0 use `SP_EL1` (Arm ARM DDI 0487, D1 and D17). riscv64: `scause` 8 is environment call from U-mode, `sepc` is the `ECALL` itself, `sret` with `SPP` = 0 enters U-mode, OpenSBI leaves PMP open to S and U (RISC-V privileged ISA, `sepc`, `sscratch`, `sstatus` sections). Check each against `reference/text/` first and mark the rest unverified in the plan; QEMU `virt` with OpenSBI is the only evidence for the PMP claim.
- **Testing level:** host unit tests for `handle` with both frames (every §5 outcome, the hook order with a test recorder, the immediate rule); QEMU live checks (`--entry` ×2, `--fault` ×3 as regression); objdump check for R9.
- **Performance:** none measured.
- **Documentation:** `xtask/README.md` and the usage line; `crates/hw/README.md` and `crates/kernel/README.md` list the new items; the book page "Privilege" gets a paragraph on the first user call.
- **Policy changes:** none.

## 7. Alternatives considered

- **Always in the default boot:** rejected by the maintainer (the user program in every image, no CI line of its own).
- **Separate user-entry stubs beside the fault ones:** rejected by the maintainer; the issue says to reuse the trap entry and frame.
- **The program writes its verdict to the UART:** bypasses the core and would prove nothing about the entry.
- **A QEMU exit code:** out of scope (#200).

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | host tests of `handle` on both frames; the live `--entry` lines on both architectures |
| R3 | the live `--entry` run (the program resumes and compares); `--fault` still parks |
| R4 | live `--entry` on riscv64 (the program's `sp` is checked as unchanged); `--fault` riscv64 report unchanged |
| R5 | host tests (immediate, non-call causes, unknown number) |
| R10 | host test of the guard sequence: call, call, fault |
| R6 | `cargo xtask run --arch aarch64 --entry` and `--arch riscv64 --entry` |
| R7 | host test with the recording build |
| R8 | xtask unit tests (verdict on good and mutated logs, x86_64 refusal); `cargo xtask ci` |
| R9 | `llvm-objdump -d` on the aarch64 `--entry` image, `grep -cE 'ldxr|stxr|ldaxr|stlxr|ldadd|cas|swp'` is 0, noted in `log.md` with the commit |

## 9. Done when

- [x] On aarch64 and riscv64, `cargo xtask run --arch <arch> --entry` passes (both exit 0 at 7060cc5, logged): a user-mode call reaches the core, returns, and the F.1 register checks pass on both sides.
- [x] The hook module exists with its five functions, three called in the path (R7).
- [x] `--fault`, `--panic`, the default boot (all exit 0 on both architectures at 7060cc5) and `cargo xtask ci` (exit 0 at f2385fc; re-run on the final commit before the go-ahead).

## 10. Open questions

None yet; the grill's questions go here until answered.

## 11. Prior art and sources

ADR 0007 F.1 and ADR 0009 "Constraints on M3 and M5"; the Arm Architecture Reference Manual (DDI 0487) for `SVC`, `ESR_EL1`, `ELR_EL1`, `SPSR_EL1`, `SP_EL0`; the RISC-V privileged ISA for `ECALL`, `sepc`, `sscratch`, `sret`. No code from other projects (ADR 0001).
