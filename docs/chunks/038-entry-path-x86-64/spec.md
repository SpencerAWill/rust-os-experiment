# 038: Entry path on x86_64: a SYSCALL call into the core

- **Status:** Implemented (PR #231, 2026-12-24)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none (#198 trap vectors, #199 page tables, #211 and #227 image-frame refusals are merged) · **Decides:** no ADR
- **Issue:** #197, the chunk issue (the pull request closes it)
- **Estimated size:** about 850 changed lines at the grill (about 2,800 inserted by the end, with the review amendments), excluding tests, lockfiles and generated files (`hw` x86_64 GDT, `SYSCALL` entry stub, `enter_user`, test program 380; `kernel` frame impl, return-flags rule, `Resume` third value 120; `kernel-image` user pages, handler wiring 220; `xtask` 100; docs 30)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

"Mine" marks a decision the maintainer has not made; the grill takes each one. Decided by the maintainer on 2026-12-24: the return path is `SYSRET`, with `IRETQ` when the return address is not canonical; the ring-3 access to a kernel page ends in the ordinary #198 fault report, which `xtask` checks; the user code lives in its own page-aligned image section, which `ActiveTables::map` exempts for user+read+execute only (§4.6).

## 1. Summary

A program in ring 3 on x86_64 makes a call with `SYSCALL`; the core receives it, checks the registers [ADR 0007](../../adr/0007-exokernel-interface.md#entry-per-architecture-note-f1) F.1 names (including `RCX` and `R11`), returns two results and resumes the program after the call. This completes the entry-path check begun in chunk 036 on the other two architectures, and reuses its dispatch (`kernel::call::handle`) and hook module. The program and its stack run on user pages from #199's tables; a deliberate access to a kernel page from ring 3 ends the run in #198's page-fault report. `cargo xtask run --arch x86_64 --entry` passes on the serial lines it prints.

## 2. Goals and non-goals

Goals:

- `EFER.SCE`, `STAR`, `LSTAR`, `SFMASK` and the user segments in the GDT, so a `SYSCALL` from ring 3 reaches a core entry stub that builds an `X86Frame` and calls the installed handler.
- A resume path on x86_64: the stub restores the frame and returns by `SYSRETQ`, or by `IRETQ` when the handler asks for it (§4.3).
- `X86Frame` implements `CallFrame`; the test program makes the calls of §4.5; the core and the program between them check every line of F.1's table for x86_64.
- The user program, its stack and nothing else of the guest's run on user pages; the program cannot read a kernel page (a ring-3 load from one ends in the #198 report).
- The five hook sites are those of 036 (`kernel::hook`), reached through the shared `handle`.

Non-goals:

- No operation of ADR 0007: the call numbers are test numbers (036's two, plus one). No domains, contexts, scheduler, interrupts, timer, event record, register block or upcall.
- No resume after a fault, and no `swapgs` on the exception stubs: a fault from ring 3 reports and parks as in #198.
- No FSGSBASE, no FS or GS base handling for guests, no canonical check on a loaded program counter, no flags mask for write context (F.7: M3; §4.4 fixes only what a call's return does).
- No floating-point or vector state (the kernel is soft-float and touches none).
- No SMEP, SMAP or CR4 changes (the user pages are never executed or read by the core; not measured here).
- No change to `--fault`, `--panic`, `--paging`, the default boot or the report's text.

## 3. Guide-level explanation

```text
$ cargo xtask run --arch x86_64 --entry
...
entry: user mode pc=0x... sp=0x...
entry: call 0x7e570001 args ok regs ok pc ok
entry: call 0x7e570003 args ok regs ok pc ok
entry: guest verdict pass
entry: user fault next
trap: page fault (vector 14) ... cr2=0x... cs=0x23 ...
```

The program loads a distinct value into every general register it may, sets a flags pattern, calls (`SYSCALL`, number `0x7e570001`) and compares afterwards; it then repeats the sequence with `0x7e570003`, which makes the core return by `IRETQ` (§4.3). It reports its verdict in a last call, then loads from a kernel address, which faults.

## 4. Reference-level design

### 4.1 GDT and entry setup (`hw::x86_64`, `kernel::trap`)

The GDT gains the user descriptors between the kernel data segment and the TSS (the order `SYSRET` needs, with `STAR[63:48]` = 0x10): slot 3 user data (selector `0x1b`), slot 4 user 64-bit code (`0x23`), the TSS moves to slots 5 and 6 (`SEL_TSS` = `0x28`), so the GDT has 7 slots (my call: the TSS moves; the alternative of putting the user slots after it would break the `SYSRET` order). `kernel::trap` gets the two encoders (`gdt_user_data`, `gdt_user_code`) and the selector constants, host-tested like the others, and the layout test of #198 is updated.

`install` (or a new `hw::x86_64::enable_syscall(entry_stub)`, called from `install_traps`) writes: `IA32_EFER` |= `SCE`; `IA32_STAR` = `0x0010_0008_0000_0000` (kernel CS 0x08, user base 0x10); `IA32_LSTAR` = the entry stub; `IA32_FMASK` = `IF | DF | TF | NT | AC | RF` (the bits the kernel must not inherit; kernel-6); `IA32_KERNEL_GS_BASE` = the address of a per-core record `{ kernel_rsp, user_rsp_scratch }` (mine: `swapgs` rather than a static scratch word, because ADR 0007 F.1 keeps `IA32_KERNEL_GS_BASE` as the core's and M3 is multicore). `rsp0` of the TSS is the kernel stack of both the exception and the call path. Vectors 1 (#DB), 2 (NMI) and 18 (#MC) use `ist2`, `ist3` and `ist4` (TSS offsets 44, 52, 60), each a separate stack in `.bss` like `ist1`'s; `tss_bytes` takes all four and `idt_entries` sets the index (host-tested per vector, as `ist1_on_vector_8_only` is). Amended in review round 1.

### 4.2 The `SYSCALL` entry stub

`hw_syscall_entry`: `swapgs`; save the user `rsp` in the record, load `kernel_rsp`; push a frame in `X86Frame`'s layout: `ss` 0x1b, user `rsp`, `rflags` = `R11`, `cs` 0x23, `rip` = `RCX`, `error_code` = how the previous call returned (0 before the first, 1 `SYSRETQ`, 2 `IRETQ`; the stub stores it in the core record, the next entry copies it, and the core checks it for the two check calls; added in review round 1 so the live run can tell the two tails apart), `vector` = `VECTOR_SYSCALL` (256, outside the 0 to 255 of real vectors), the 15 general registers as they are (the guest's `RCX` and `R11` are in the frame as the hardware left them, which are the return address and the flags), `cr2` slot 0; then the common tail of #198 (`cld`, align, call the handler through `HANDLER`). The `swapgs` is the stub's first instruction; no stack access happens before the stack switch, and the only vectors that can arrive between are #DB, NMI and #MC, which run on their own `ist` stacks (R12; the record is in the image's `.bss`, mapped, so the `gs`-relative accesses do not fault).

### 4.3 Return path

`Handler` becomes `extern "C" fn(&mut X86Frame) -> Resume`, the type of the other two architectures. The exception stubs are unchanged: they park if the handler returns (only a `SYSCALL` frame is ever resumed). `Resume` (`kernel::trap`, `repr(u64)`: 0 park, 1 resume) gains the value 2, *resume by the full return* (my call); the aarch64 and riscv64 stubs park on any value other than 1, so 2 is a park there and the handler never returns it there.

On 1 the stub first tests the frame's `rip` itself for canonical form and takes the `IRETQ` path if it is not (amended: it does not rely on the handler's choice alone, kernel-4), then restores the 15 registers (`RCX` from the frame's `rcx`, which `handle` has not changed), loads `R11` from the frame's `rflags` with `IF`, `IOPL`, `NT`, `RF` and `VM` cleared and bit 1 set (§4.4), loads `RCX` from the frame's `rip`, restores the user `rsp` last, `swapgs`, `sysretq` (`SYSRET` takes its selectors from `STAR`, so no frame field can change the privilege it returns to). On 2 it builds the five-word `IRETQ` frame from the frame's `rsp`, `rflags` (same rule) and `rip`, with `ss` 0x1b and `cs` 0x23 written by the stub itself, never read from the frame (kernel-4), loads `RCX` and `R11` the same way (F.1: they hold the return address and flags on every entry path), `swapgs`, `iretq`.

`handle` chooses, before it sets the results (the call number is still in the frame): `Outcome` gains `ResumeFull`, returned when `CallFrame::needs_full_return(&self, number)` (default false) holds; on x86_64 it holds when `rip` is not canonical in 48 bits (`rip` sign-extended from bit 47 differs from `rip`) or the number is the test call `CALL_CHECK_SLOW` (§4.5), and `on_trap` maps `Resume` to 1 and `ResumeFull` to 2 (main session's call). Rationale: `SYSRET` with a non-canonical `RCX` raises a general-protection fault in ring 0 on Intel with the user's `rsp` still loaded (the guest then controls the kernel's stack), so a return address that is not provably canonical takes `IRETQ`, which faults on the kernel stack. The fault case itself is not run live (a guest that returns to a non-canonical address faults after the return whichever path is taken); the choice is a pure function, host-tested on both sides of bit 47 (48-bit is conservative under 57-bit paging).

### 4.4 Flags on return (my call, minimal)

`return_flags(rflags) = (rflags & !(IF | IOPL | NT | RF | VM)) | 0x2`, in `kernel::trap`, used by both paths. The call does not otherwise change the guest's flags, so `R11` after the call equals the flags at the call except these bits (all clear in the test: the guest enters with `rflags` = 2). F.7's wider mask for write context stays M3's; this function is its first member.

### 4.5 Frame access and the test program

`impl CallFrame for X86Frame`: `user_call` is `Some(true)` for `vector == VECTOR_SYSCALL`, `None` for any other vector; `call_number` is `rax`; `args` are `rdi, rsi, rdx, r10, r8, r9`; `set_results` writes `rax` (status) and `rdx` (value); `skip_call` does nothing (`rip` already is the address after the call). `sentinel_mismatch` names the first of `rbx, rbp, r12, r13, r14, r15` that differs from `SENTINEL_BASE + n` (`n` = the register's hardware number); `rsi, rdi, r8, r9, r10` and `rdx` are arguments, `rax` is the number, and `rcx` and `r11` hold the return address and flags (the frame's `rip` against `check.expected_pc` is the program-counter check, and `rflags` against the pattern the program sets is the flags check, both new for x86_64).

The test program is an assembly routine in `hw` (feature `test-entry`), position independent, placed in its own page-aligned image section `.user_text` and mapped as the user code page (§4.6). It:

1. loads sentinels into `rbx, rbp, r12 to r15` and arguments `ARG_BASE + i` into `rdi, rsi, rdx, r10, r8, r9`, sets `rax` to the call number, sets `DF`, `CF`, `ZF`, `SF`, `OF` (`popfq`; `IF` stays 0, which ring 3 cannot change anyway), notes `rsp`, `SYSCALL`;
2. compares: `rax` = `CHECK_STATUS`, `rdx` = `CHECK_VALUE`, `rcx` = the address of the next instruction, `r11` = the flags it set (`DF CF ZF SF OF | 2`), `rbx, rbp, r12 to r15, rsi, rdi, r8 to r10` as loaded, `rsp` as noted; builds a mask (bit per register, one for `rcx`, one for `r11`);
3. runs 1 and 2 again with `CALL_CHECK_SLOW`;
4. calls `CALL_DONE` with the mask in `rdi`; on return, loads from a kernel address (the image's start), which faults.

`SYSCALL` sets `CF`..`OF` back to the guest's values on return because `R11` is its `rflags`; the test checks that. `CALL_CHECK_SLOW = 0x7e57_0003` is x86_64-only and provisional (mine). The core's `handle` runs the same checks for both check calls (a `Stage` value `CheckSlow` between `Check` and `Done`), and on x86_64 `CALL_DONE` resumes (a `CallFrame` associated constant `STOP_AFTER_DONE`: true for aarch64 and riscv64, false for x86_64) and on a zero mask prints `entry: guest verdict pass` and `entry: user fault next` (not `entry: all checks passed` or `entry: stopped`; the run ends in the fault report). A core-side mismatch or a non-zero mask still prints `entry: FAIL <what>` and `entry: stopped` and stops, as in 036 (main session's call).

### 4.6 User pages and the image

The test program is in `.user_text`, a section of `x86_64.ld` that is page-aligned, a whole number of pages and holds nothing else, in the text segment. `ActiveTables::map` gets one exemption beyond the data frame: a mapping of a `.user_text` frame that is user, read and execute and not write is allowed; any write mapping of it, and any other image frame as before, stays refused. The kernel's own alias of those frames stays read-only and executable, so no frame has a writable alias (kernel-7: one test and one boot check per permission bit, and a new check that a writable user mapping of `.user_text` is refused).

`kmain` (feature `boot-entry`, x86_64) builds and switches to the image tables as `boot-paging` does (the `ImageTables`, `switch_tables` and `ActiveTables` code is compiled for `any(boot-paging, boot-entry)`; `--entry` does not run `paging`'s own checks), maps `USER_CODE` = `0x4010_0000` to the section (user, read, execute) and `USER_STACK` = `0x4010_4000` to the data frame (user, read, write, not execute; the existing data frame, one page, top `0x4010_5000`; main session's call: addresses chosen clear of `boot-paging`'s scratch mappings at `0x4000_0000` to `0x4000_5000`). The page below the stack is left unmapped. It records the expected pc (the user address of the label) and calls `hw::x86_64::enter_user()`, which takes no arguments (kernel-4) and reads its own constants for the entry address and stack top; it zeroes the 15 general registers (R13), then builds an `IRETQ` frame with `ss` 0x1b, `cs` 0x23, `rflags` 2 (`IF` clear) with `rsp0` already in the TSS. `boot-entry` yields to `boot-fault` and `boot-panic`; with `boot-paging` the paging sequence runs first, then the entry (the `--all-features` lint builds all four).

`xtask`: `run --arch x86_64 --entry` is allowed (036's `entry_refusal` for x86_64 is removed); it passes only if the log has the banner, `cap: all checks passed`, `entry: user mode`, both `entry: call .. ok` lines, `entry: guest verdict pass`, `entry: user fault next`, then the #198 report with `page fault`, a `cs` of `0x0000000000000023` (the report's own `{:#018x}` form, taken from `kernel::trap::report`, xtask-15) and the `addr=` of the kernel address, in order, with no `entry: FAIL` and no `trap: nested`. It stops waiting at `entry: stopped`, `trap: stopped` or `trap: nested`, as for `--fault` (the plan names the exact line the report ends with).

## 5. Requirements

- **038-R1** After `enable_syscall`, a ring-3 `SYSCALL` MUST reach `kernel::call::handle` with the number from `rax` and the arguments from `rdi, rsi, rdx, r10, r8, r9`.
- **038-R2** `handle` MUST set status in `rax` and value in `rdx` and change no other register; the program MUST resume at the instruction after `SYSCALL`, with `RCX` equal to its address and `R11` equal to the flags at the call.
- **038-R3** On a `SYSCALL` entry the stub MUST switch to the core's stack before its first push, and the core MUST NOT use the guest's `rsp` as a stack; `FMASK` MUST clear `IF`, `DF`, `TF`, `NT`, `AC` and `RF` for the core.
- **038-R4** The return MUST use `SYSRETQ` only when the frame's `rip` is canonical in 48 bits, and `IRETQ` otherwise and for `CALL_CHECK_SLOW`; the stub MUST check this itself, not take it from the handler's return value alone; both MUST return `RCX` and `R11` as F.1 fixes them, with the flags of §4.4.
- **038-R5** A trap that is not a `SYSCALL` from ring 3 MUST NOT resume; an unknown call number MUST return *invalid argument* with value 0 and resume.
- **038-R6** The live check MUST pass: the core's checks (arguments, saved registers, `rip`, `rflags`) and the guest's (results, `RCX`, `R11`, every other register, `rsp`) for both check calls.
- **038-R7** The user program and stack MUST be mapped user, none both writable and executable, and no frame the kernel can write MUST be executable in ring 3; a ring-3 load from a kernel address MUST produce #198's page-fault report with a ring-3 `cs`.
- **038-R8** The five hook functions of `kernel::hook` MUST be reached on x86_64 as on the other architectures (`call_made` and `call_result` once per call, `return_to_domain` once per resumed call).
- **038-R9** `xtask run --arch x86_64 --entry` MUST pass only on the output of §4.6, and `--fault`, `--panic`, `--paging`, the default boot and the other two architectures' `--entry` MUST still pass.
- **038-R10** The change MUST NOT add an atomic read-modify-write to code that runs with the aarch64 MMU off (kernel-1; x86_64 code here is not that code, so the check is that aarch64 objdump stays at 0).
- **038-R11** A resumed call MUST NOT use up the trap guard (036-R10 holds on x86_64: the ring-3 fault after the calls still reports in full).
- **038-R12** Vectors 1, 2 and 18 MUST each run on an `ist` stack of their own, so none of them can push on a guest-chosen `rsp` (§6). A faulting `iretq` or `sysretq` in the stubs' windows is not covered by this (the canonical check removes `sysretq`'s cause; the swapped-`gs` window is M3's).
- **038-R13** `enter_user` MUST zero the 15 general registers before `IRETQ`, so the guest starts with no kernel value in a register (the guest is untrusted; §6).

## 6. Cross-cutting concerns

- **`unsafe`:** only in `hw::x86_64` (approved): the MSR writes, the GDT, the entry stub, `enter_user`, the program. `kernel`, `kernel-image` stay safe, except the existing `kernel-image::entry` allowance for the page copy (the user page write goes through the arena helper there, a `SAFETY` comment names the frame's ownership).
- **Privilege and trust boundaries:** the guest is untrusted: number, arguments, registers and `rip` are data; no guest value is an address or length in this chunk. The one guest-controlled value the stub acts on, `rip`, is checked for canonical form before `SYSRET`. A page fault from ring 3 is reported and parks; it does not return to the guest.
- **Architecture portability:** the dispatch, hooks and constants are shared with 036; the GDT, stub, flags rule and test program are x86_64-only; `Resume` 2 is x86_64-only in effect.
- **Concurrency and memory ordering:** one core, interrupts off in the core (`FMASK`, and ring 3 runs with `IF` 0). The per-core record is one record for the boot core; multicore setup is M3's. The IDT has present gates for all 32 vectors; an NMI (2), debug exception (1) or machine check (18) in the stub's first instructions, or after it restores the guest's `rsp`, would push a ring-0 frame on a stack the guest chose. So vectors 1, 2 and 18 each get their own `ist` stack (§4.1, 038-R12). Amended in review round 1 (the first text said these were not IDT vectors; `idt_entries` installs all 32).
- **Interfaces and ABI:** the `X86Frame` layout does not change (`vector` takes the value 256 for a call). `Handler`'s signature on x86_64 changes (no external consumer). ADR 0007 F.1 is exercised, not changed; if the live check shows F.1 wrong for x86_64, stop and ask.
- **Goals and scenarios (ADR 0003):** no effect: it adds the first ring-3 entry on x86_64 and rules nothing out.
- **Hardware and specification assumptions:** Intel SDM and AMD APM on `SYSCALL`/`SYSRET` (`RCX`, `R11`, `STAR` selector arithmetic, the non-canonical `RCX` fault), `IRETQ`, MSR numbers, and the descriptor encodings; check each against `reference/text/` first and mark the rest unverified in the plan. QEMU `q35` under TCG is the only evidence for the live run (no x86 hardware; memory note `no-x86-linux-hardware`); the Intel-versus-AMD difference of the `SYSRET` fault is not exercised.
- **Testing level:** host unit tests (the encoders, `return_flags`, the canonical rule, `handle` on `X86Frame` for every §5 outcome, the guard sequence call, call, fault); QEMU live (`--entry` on all three, `--fault`, `--panic`, `--paging` as regression); objdump check for R10.
- **Performance:** none measured.
- **Documentation:** `xtask/README.md` and the usage line; `crates/hw/README.md` and `crates/kernel/README.md` list the new items; the book page "Privilege" gets a paragraph on the x86_64 call.
- **Policy changes:** none.

## 7. Alternatives considered

- **`IRETQ` only:** simpler, but leaves F.1's "so a core may use `SYSRET`" untested and M3 will want the fast path; rejected by the maintainer in favour of both paths.
- **`SYSRET` only:** leaves a non-canonical return address as a ring-0 fault with the guest's stack; rejected.
- **A static scratch word instead of `swapgs`:** one fewer MSR, but not safe once there is a second core; rejected (mine, to confirm).
- **The core recognises the user fault and prints a verdict:** adds a special case to the trap path that production would not have; rejected by the maintainer.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2, R6 | host tests of `handle` on `X86Frame`; the live `--entry` lines |
| R3 | the stub read in review; the live run (a wrong stack faults); host test of the `FMASK` constant |
| R4 | host tests of the canonical rule and `return_flags`; the live second check call (the `IRETQ` path); the on-target `canonical48_selftest` (the stub's `canon48!` test against `kernel::trap::canonical48` on six edge values; hand mutation `sar 47` to `sar 48` fails `--entry`) |
| R5, R11 | host tests (non-`SYSCALL` vector, unknown number, call, call, fault guard sequence) |
| R7 | the live run's page-fault report; `ActiveTables::map` tests per permission bit (a user write or execute mapping of any other image frame, a write mapping of `.user_text`, an executable mapping of the data frame: refused) and boot checks for each |
| R8 | host test with the recording hooks on `X86Frame` |
| R9 | xtask unit tests (good and mutated logs); `cargo xtask run --arch <arch>` for every mode and architecture; `cargo xtask ci` |
| R12 | host tests: `tss_bytes` holds the four stack tops; `idt_entries` gives vectors 1, 2, 18 and 8 distinct nonzero `ist` and no other vector one |
| R13 | the stub read in review; the live run: the test program ORs the registers other than rax and rsp at entry and sets mask bit 16 if any is nonzero, so a leftover value fails `--entry` (hand mutation: removing the `xor` of esi, edi or r8d to r11d fails the run; kmain already leaves rax, rbx, rcx, rdx, rbp and r12 to r15 at zero, so removing their `xor`s is not observable and is covered by the code read only) |
| R10 | `llvm-objdump -d` on the aarch64 `--entry` image, `grep -cE 'ldxr|stxr|ldaxr|stlxr|ldadd|cas|swp'` is 0, noted in `log.md` with the commit |

## 9. Done when

- [x] On x86_64, `cargo xtask run --arch x86_64 --entry` passes: a user-mode call reaches the core and returns on both return paths, and F.1's register checks pass, `RCX` and `R11` included. (Run at 27ec331, exit 0; both return paths checked by the path trace.)
- [x] A ring-3 load from a kernel page reaches #198's report as a page fault with a ring-3 `cs`. (Run at 27ec331: `cs=0x23` in the report.)
- [x] The hook sites are reached through the shared `handle` on x86_64. (Host tests with recording hooks, and the live run.)
- [ ] `--fault`, `--panic`, `--paging`, the default boot on all three architectures, and `cargo xtask ci`. (Run at 27ec331, all exit 0; `ci` exit 0 at 74263ca. Ticked once the pull request's CI is green: pending.)

## 10. Open questions

None yet; the grill's questions go here until answered.

## 11. Prior art and sources

ADR 0007 F.1 and F.7; ADR 0009 "Constraints on M3 and M5"; spec 036 (the dispatch this reuses); Intel SDM and AMD APM for `SYSCALL`, `SYSRET`, `IRETQ`, `STAR`, `LSTAR`, `FMASK`, `swapgs`. No code from other projects (ADR 0001).
