# 032: Trap vectors and a fault report on all three architectures

- **Status:** Implemented (PR #206, 2026-12-23)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #198, the chunk issue (the pull request closes it)
- **Estimated size:** about 1100 changed lines, excluding tests, lockfiles and generated files (`kernel` frames, cause names, report, guard and x86_64 encoders about 400; `hw` assembly and tables about 450, x86_64 150, aarch64 150, riscv64 100, the shared install call and test trigger 50; `kernel-image` about 80; `xtask` `--fault` about 100; CI and README rows about 30)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

"Mine" marks a decision the maintainer has not made; the grill takes each one. Decided by the maintainer on 2026-12-23: the verdict is the serial marker, with no QEMU exit codes (§2; follow-up #200). This amends the issue's done-when item "ends with a failing QEMU exit code" to "ends with a marker line the runner checks". Also decided: one chunk for all three architectures (about 1100 lines, above the issue's Size M), with a plan step per architecture; if the work stage runs well past the estimate, the remainder is split into a new chunk issue as the workflow says.

## 1. Summary

Each architecture gets a trap entry that saves the registers into a frame, calls one Rust handler, and reports. The handler's first job is a fault report on serial (cause, program counter, fault address where there is one, the frame) and then a stop. A test-only boot feature `boot-fault` makes the image fault on purpose after the banner, and `cargo xtask run --arch <arch> --fault` passes only on the exact report. It runs now because #196 and #197 add the first user-mode calls, which are exceptions, and a mistake in their new assembly must show up as a report and not as a hang.

## 2. Goals and non-goals

Goals:

- An exception on any of the three architectures reaches one Rust handler with a saved frame and produces a serial report.
- The report is exact enough to check by machine: the cause name, the program counter (compared with the address of the instruction that faulted) and the fault address.
- The x86_64 GDT, TSS and IDT replace Limine's.
- A normal boot and `--panic` boot are unchanged.

Non-goals:

- No user mode, no system call, no interrupt handling (timer, external), no return from a trap to the interrupted code. #196 and #197 add the entry paths; the handler here never returns.
- No QEMU exit code, no `-device`, no `-semihosting`. The verdict is the marker (ADR 0006 rule 10). A follow-up, #200, covers exit codes.
- No MMU, page tables or frame allocator (#199). On x86_64 the page tables stay Limine's.
- No freeze of any frame field or of the handler's name (ADR 0007 F.1 names the register block in M3; this frame is the start of it and may change).
- No per-core state: one core, one trap stack.

## 3. Guide-level explanation

`cargo xtask run --arch riscv64 --fault` builds the image with `boot-fault`, boots it, and passes if the serial log has the banner, the capability demo's last line, a line naming the trigger's address, and a report whose cause and program counter match. A report looks like this (riscv64; the values are examples):

```text
fault test: trigger at 0x0000000080203a1c
trap: riscv64 load access fault cause=0x0000000000000005 pc=0x0000000080203a1c addr=0x0000000000001000
  ra=0x... sp=0x... gp=0x... tp=0x... t0=0x... (all registers, four per line)
  sepc=0x... sstatus=0x... scause=0x... stval=0x...
trap: stopped
```

An unexpected exception in any boot prints the same report and stops, so a fault in new assembly names itself.

## 4. Reference-level design

### 4.1 Where the code goes

- **`kernel`** (safe, `forbid(unsafe_code)`), new module `trap`: the three frame types, the cause names, the report formatting, the nested-trap guard (§4.5) and, for x86_64, the encoders for the GDT entries, the TSS and the IDT gates (they return the `u64`/byte values; `hw` only places them in statics and loads them). All of it compiles on every target, so host tests cover it (`kernel-image` and `hw` build only for `target_os = "none"`, so nothing in them is host-tested). *(main session's call)*
- **`hw`**, in the existing three architecture modules (`x86_64.rs`, `aarch64.rs`, `riscv64.rs`; no new module, so `check-unsafe`'s approved list is unchanged): the vector table, the register-save stubs, `install`, and the test trigger behind a new `hw` feature `test-fault` that `kernel-image`'s `boot-fault` turns on (`boot-fault = ["hw/test-fault"]`), so a normal image does not contain the trigger's symbol. *(main session's call)* The assembly lives here because it is hardware access.
- **`kernel-image`**, new safe module `trap` (no `unsafe`, so `entry` stays the only approved module): the handler, which formats the report on the console and parks; and the `boot-fault` hook in `boot::kmain`.
- **`xtask`**: `run --arch <arch> --fault`, the marker check, the `boot-fault` feature pass-through (mine: a mirror of `--panic`).
- **CI**: one more step in each `boot (<arch>)` job.

How the assembly reaches the handler (mine): `hw::<arch>::install(handler: extern "C" fn(&mut <Frame>) -> !)` stores the function pointer in a static that the stub calls through, so `hw` does not name a symbol in `kernel-image`, the layering stays `kernel-image` above `hw`, and the install call is the one place the handler is chosen.

### 4.2 Frames

One `#[repr(C)]` struct per architecture in `kernel::trap`, all fields `u64`, no padding. The assembly takes each field's offset from `core::mem::offset_of!` through a `const` operand of `global_asm!`, so the struct is the one copy of the layout.

- `X86Frame`, lowest address first: `cr2` (read by the stub and pushed last, so the slot is the stub's own and not live memory of the interrupted code), `r15` to `rax` (15 registers, reverse push order), `vector`, `error_code` (0 pushed by the stub where the CPU pushes none), then the CPU's `rip`, `cs`, `rflags`, `rsp`, `ss`.
- `Aarch64Frame`: `x0` to `x30`, `sp` (the interrupted stack pointer), `elr`, `spsr`, `esr`, `far`, and `source` (the vector's index 0 to 15).
- `Riscv64Frame`: `x1` to `x31`, `sepc`, `sstatus`, `scause`, `stval`.

Each implements a `Frame` trait: `ARCH` (the name the banner prints), `cause() -> u64` (the raw value), `cause_name() -> &'static str`, `pc() -> u64`, `fault_addr() -> Option<u64>`, and `registers(&self, f: &mut dyn FnMut(&'static str, u64))` to list the register names and values in a fixed order. `report(w: &mut dyn Write, frame: &impl Frame) -> fmt::Result` writes §4.3. (A stub with these signatures, and the `offset_of!` `const` operand in `global_asm!`, was compiled for `x86_64-unknown-none` in the grill.)

### 4.3 The report

Written to the console, one `write!` per line. Line 1 is the marker, with fixed-width lowercase hex:

```text
trap: <arch> <cause name> cause=0x<16 hex> pc=0x<16 hex> addr=0x<16 hex>|none
```

then the register lines (`  name=0x<16 hex>`, four to a line), and last `trap: stopped`. The cause names are lowercase words:

- **x86_64:** the 32 exception names of Intel SDM Vol. 3 Table 6-1 (`divide error`, `invalid opcode`, `double fault`, `general protection`, `page fault`, ...), and `reserved` for the reserved vectors. `addr` is `cr2` for vector 14 and `none` otherwise.
- **aarch64:** from the `EC` field of `ESR_EL1` for the classes the core can meet (`unknown reason`, `illegal execution state`, `svc`, `instruction abort lower`/`current`, `pc alignment`, `data abort lower`/`current`, `sp alignment`, `breakpoint lower`/`current`, `watchpoint lower`/`current`, `brk`, others the plain name `other ec`); `cause=` holds the full `ESR_EL1` value, so the raw class is there for an unlisted one. `addr` is `FAR_EL1` for the abort, `pc alignment` and watchpoint classes, and `none` otherwise, including an abort or watchpoint with `ESR_EL1.FnV` set and `sp alignment`, where the architecture leaves `FAR_EL1` unknown (Arm ARM DDI 0487 D1.4).
- **riscv64:** `scause` with the interrupt bit clear (`instruction address misaligned`, `instruction access fault`, `illegal instruction`, `breakpoint`, `load address misaligned`, `load access fault`, `store address misaligned`, `store access fault`, `ecall from u-mode`, `ecall from s-mode`, `instruction page fault`, `load page fault`, `store page fault`, others `reserved`). `addr` is `stval` for the access, page and misaligned causes and `none` otherwise. A trap with the interrupt bit set is named `interrupt` with the code in `cause`.

Every table is a `match` with a name per row and is tested row by row on the host (specs-3).

### 4.4 Entry per architecture

- **aarch64.** `VBAR_EL1` points to a 2 KiB-aligned table of 16 entries, 0x80 bytes apart (Arm ARM D1.4.1.6, "Exception vectors"; section number to be checked). All 16 entries go to the one save stub, which records the entry's index in `source`, so a fault from EL0 or at EL1 with `SP_EL0` still reports. The stub runs on the current stack (the image sets `SP_EL1` in `_start`). No `SPSel` or PSTATE change.
- **riscv64.** `stvec` points to one 4-byte-aligned stub in direct mode (RISC-V privileged manual, `stvec`). The stub runs on the current stack. `sscratch` is not used (the S-mode-only trap never swaps stacks here; #196 does).
- **x86_64.** A GDT of four descriptors in five slots (null, kernel code, kernel data, and the 16-byte TSS descriptor, which takes two slots; selectors 0x00, 0x08, 0x10, 0x18), loaded with `lgdt` and the segment registers reloaded (`CS` by a far return, then `DS`/`ES`/`SS` and zeroed `FS`/`GS`), a TSS with `rsp0` (a trap stack that nothing uses until #196: a ring-0 fault does not switch stacks) and `ist1` (a separate stack for vector 8, `double fault`), `ltr`, and an IDT of 32 gates (vectors 0 to 31, interrupt gates, present, DPL 0, vector 8 on `ist1`) loaded with `lidt`. 32 stubs push a zero error code where the CPU pushes none and a vector number, then share one body. User segments are not in the GDT; #197 adds them. Vectors 32 and up have no gate: an interrupt cannot arrive (`IF` clear, no APIC programmed) and a software `int` faults as `general protection`, which is reported.
- **All three.** The stub saves every general-purpose register, reads the architecture's status registers into the frame, aligns the stack, calls the handler through the pointer `install` stored, and never returns (the handler is `-> !`).

The tables and stacks are statics in the image, so Limine's memory can be reclaimed later without touching them.

### 4.5 The handler and the guard

`kernel-image::trap::handler<F: Frame>(frame: &mut F) -> !` writes the report with `crate::entry::console()` and calls `park()`. The guard is in `kernel::trap` (a `Guard` over an `AtomicU8` counting entries, saturating at 2, `enter() -> Entry` with `Entry::{First, Nested, Parked}`, host-tested): the first trap reports; a trap that arrives while a report has begun (a fault inside the report) writes `trap: nested` and parks without writing a frame; a third and any later entry parks silently with no output, so a console that faults on every write cannot loop forever. The handler is generic; each architecture has a monomorphic `extern "C"` wrapper, which is what `install` takes.

`boot::kmain` calls `install` as its first statement on every architecture, before the base-revision check and the banner, so a fault in the boot path itself is reported. The x86_64 GDT and TSS are in `.data`/`.bss` (not `.rodata`, which is read-only: `ltr` sets the TSS descriptor's busy bit).

### 4.6 The test fault

With `boot-fault` (an additive feature, mutually exclusive with `boot-panic` in the runner only), `kmain` prints the capability demo as usual, then `fault test: trigger at 0x<address>` and calls `hw::<arch>::test_fault()`. `hw::<arch>::test_fault_address() -> usize` returns the address of the faulting instruction (a label in a short assembly routine), `kmain` prints it, and `hw::<arch>::test_fault()` runs the routine, which performs a load from an address nothing on the `virt` or `q35` machine maps, so the fault has an address. The address per architecture is chosen and measured in plan step 1 (mine), because what happens is a QEMU behaviour, not a manual's:

- riscv64 in S-mode with `satp` = Bare: a load from an unmapped physical address is expected to be a `load access fault` with `stval` = the address (unverified).
- aarch64 with the MMU off: a load from an unassigned physical address is expected to be a synchronous external abort, `data abort current` with `FAR_EL1` = the address (unverified; address 0 is flash on `virt`, so not 0).
- x86_64 under Limine: a load from an address with no mapping is expected to be `page fault` with `cr2` = the address (unverified; whether Limine's tables leave low addresses unmapped is to be read, not assumed).

If a memory fault cannot be had on an architecture (Limine maps the address, or OpenSBI does not hand the access fault to S-mode), the test on that architecture is an instruction trap with no address (`ud2` as `invalid opcode`, `unimp` as `illegal instruction`, `brk #0` as `brk`), its expected `addr` is `none`, and the plan records it as a Deviation with what step 1 measured. This is the issue's "where there is one". The expected cause and whether `addr` is a value or `none` are per-architecture facts in the xtask architecture table (§4.7).

### 4.7 The runner

`xtask run --arch <arch> --fault` builds with `--features boot-fault`, boots as `run` does (same machine flags, same limits), and passes only when, in the log: the banner marker and `cap: all checks passed` appear; the line `fault test: trigger at 0x<a>` appears; and a line `trap: <arch> <expected name> cause=0x... pc=0x<a> addr=0x...` appears, with the same `<a>`, the expected name and the expected `addr` form (a value, or `none`) from the architecture table (xtask-15), then `trap: stopped`. The wait ends on `trap: stopped` (the verdict then reads the log) or early on `cap: FAIL` or `trap: nested`. The names are copies in the table, because `deny.toml` bans `xtask` from depending on `kernel`; a test reads `crates/kernel/src/trap.rs` and fails if a table name is not a string literal there (xtask-15). A plain `run` and `run --panic` end their wait on the whole lines `trap: stopped` and `trap: nested` (the report's last line, so the log still holds the cause and `pc`) so a run fails early when a report ends, and otherwise at the deadline, printing the log tail. Nothing else changes. `--fault` with `--panic` is an error.

## 5. Requirements

- **032-R1** On each architecture the image MUST install its trap entry before the banner, so that an exception reaches the handler on the image's own stack.
- **032-R2** The frame MUST hold every general-purpose register, the program counter, the stack pointer and the status registers named in §4.2, and the assembly's offsets MUST come from the structs (`offset_of!`), not from numbers written in the assembly.
- **032-R3** The report's first line MUST have the form of §4.3, with the cause named from the table of §4.3 and the fault address present exactly where §4.3 says; the report MUST end with `trap: stopped`.
- **032-R4** The handler MUST NOT return, MUST NOT allocate, and MUST report a nested trap as `trap: nested` and park, and MUST park silently on a third entry.
- **032-R5** On x86_64 the GDT, TSS and IDT MUST be image statics loaded before `kmain` prints the banner, the double fault MUST run on its own stack (`ist1`), and `CS`, `SS`, `DS` and `ES` MUST be reloaded from the new GDT.
- **032-R6** With `boot-fault` the image MUST print `fault test: trigger at 0x<a>` and then fault at exactly `<a>`; without it the image MUST NOT contain the trigger or its call, and a normal boot's and `--panic` boot's serial output and `run` exit MUST NOT change.
- **032-R7** `cargo xtask run --arch <arch> --fault` MUST pass only for a log with the banner marker, `cap: all checks passed`, the trigger line, and a report line whose architecture, expected cause name, `addr` form and `pc` equal `<a>`; a missing, wrong-cause or wrong-pc report MUST fail with the log's last lines.
- **032-R8** CI MUST run `--fault` in each of the three `boot (<arch>)` jobs.
- **032-R9** No `unsafe` outside the approved modules and no new approved module; the `hw` and `kernel-image` attributes are unchanged.

## 6. Cross-cutting concerns

- **`unsafe`:** assembly (`global_asm!`) and the register accesses in `hw`'s three architecture modules, each `unsafe` item with a `SAFETY` comment. `install` is `unsafe` (the handler pointer must stay valid for the program's life; the tables must not be loaded twice concurrently): its invariant is "called once, on the boot core, before any other core runs". `kernel` and `kernel-image::trap` have none.
- **Privilege and trust boundaries:** the handler trusts nothing from the frame beyond printing it. The frame contains registers of whatever faulted, including later user code; printing them is a debug facility and the `boot-fault` feature is the only way a normal-boot image reaches the trigger, so a release image has no deliberate fault. The report itself is on every build (an unexpected exception prints registers); later chunks decide whether production images keep that (not decided here).
- **Architecture portability:** the `Frame` trait and report are shared; the entry code is per architecture; the three differ in stack handling (x86_64 has `ist1`; the others use the current stack).
- **Concurrency and memory ordering:** one core. The nested-trap counter is an `AtomicU8` with `Relaxed` loads and stores, not a read-modify-write: that compiles to an exclusive access on aarch64, and the Arm ARM (DDI 0487, the list of MMU faults) allows an IMPLEMENTATION DEFINED "Unsupported Exclusive or Atomic access" fault; that it applies to the MMU-off Device memory here is unverified. No other core reads it. Interrupts are not enabled by this chunk.
- **Interfaces and ABI:** the frames and the handler's name are internal; nothing is frozen (§2).
- **Goals and scenarios (ADR 0003):** no effect on S1 to S4 or role 2: it adds trap handling the exokernel needs, and ADR 0007's entry paths build on it.
- **Hardware and specification assumptions:** Intel SDM 325462-093 (Vol. 3, exceptions, IDT, TSS, IST), Arm ARM (issue letter unconfirmed in `reference/manifest.toml`; vector table and ESR classes), RISC-V privileged manual (`riscv-isa-manual` 20261127: `stvec`, `scause`, `stval`), QEMU `virt`/`q35` behaviour for the test addresses (unverified until plan step 1), and OpenSBI handing the test's exception to S-mode (unverified; measured in plan step 1, with the instruction-trap fallback of §4.6). ADR 0003's minimum CPUs have these mechanisms (exceptions are base architecture).
- **Testing level:** host unit tests for the frames' offsets, cause tables, report and the `--fault` verdict; QEMU for the three entry paths. No hardware.
- **Performance:** none measured; traps are not on a hot path yet.
- **Documentation:** READMEs of `kernel`, `hw`, `kernel-image`, `xtask`, the `entry` comments that say there is no vector, `CHANGELOG.md`.
- **Policy changes:** none.

## 7. Alternatives considered

- **Exit codes in this chunk:** rejected by the maintainer; follow-up #200.
- **Frames in `hw`:** the layouts would then not be host-testable; `kernel` can define them as plain data.
- **Moving the trigger behind `kernel-image` only (no `hw` feature):** the `global_asm!` symbol would be emitted in every image; a section-gc check is weaker than no symbol.
- **A link-time symbol for the handler (`extern "C" fn trap_handler`) instead of `install(handler)`:** simpler assembly, but `hw` would depend on a name defined in a crate above it.
- **Two trigger instructions (an illegal instruction and a memory fault) per architecture:** doubles the CI runs for coverage that the cause table's host tests already give.
- **A full 256-gate IDT on x86_64:** nothing delivers vectors 32 and up yet; the APIC chunk adds them.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | the `--fault` run on each architecture: the report appears (it cannot appear without the install) |
| R2 | host tests: `offset_of!` of each field against the §4.2 order; the `--fault` runs print the frame |
| R3 | host tests: the report for each cause row of §4.3 and for `addr` present and absent; the `--fault` runs |
| R4 | host test of the guard (`First` once, `Nested` once, `Parked` after, the third entry writing nothing) and of the nested path on a recording writer; reading the handler's `-> !` signature |
| R5 | host tests of the GDT, TSS and IDT-gate encoders (field by field, `ist1` on vector 8 only); the x86_64 `--fault` run; the double fault itself is not run in this chunk |
| R6 | `cargo xtask run --arch <arch>` and `--panic` output compared with `main` (log lines); `nm` on the built ELF without and with `boot-fault`: the trigger symbol is absent, then present |
| R7 | xtask unit tests of the verdict (every rejection reason has a case); the three runs |
| R8 | the CI workflow diff and the pull request's three `boot` jobs |
| R9 | `cargo xtask check-unsafe`, `ci` |

## 9. Done when

- [x] On all three architectures `cargo xtask run --arch <arch> --fault` passes: the report names the cause, the program counter equal to the trigger's address and the fault address.
- [x] `cargo xtask run --arch <arch>` and `--panic` behave as before. Evidence: all six runs exit 0 on the final guard commit; equality with `main` was not independently shown (the builders' diffs were never attached).
- [x] The three `boot (<arch>)` jobs run the fault test. Evidence: the workflow change; the jobs themselves run on the pull request, pending.
- [x] The x86_64 GDT, TSS and IDT replace Limine's.
- [x] `cargo xtask ci` passes.

## 10. Open questions

None yet; the grill's questions go here until answered.

## 11. Prior art and sources

- Intel SDM 325462-093 (`intel-sdm`): Vol. 3 chapter 6 (interrupt and exception handling; Table 6-1), section 7.14.5 (interrupt stack table), the segment descriptor and TSS layouts.
- Arm ARM (`arm-arm`, issue letter unconfirmed): D1.4.1.6 "Exception vectors", `VBAR_EL1`, `ESR_EL1`, `FAR_EL1`.
- RISC-V privileged manual (`riscv-isa-manual` 20261127): `stvec`, `scause`, `stval`.
- ADR 0006 rules 10 and 11; ADR 0007 F.1; [chunk 020](../020-xtask-build-run-riscv64-boot/spec.md), [022](../022-boot-x86-64-limine-qemu/spec.md) and [023](../023-headless-boot-tests-ci/spec.md) for the runner and the boot code this extends.
- Never code copied from other projects (ADR 0001).
