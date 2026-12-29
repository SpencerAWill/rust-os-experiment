# 044: check HS-mode and the H extension on the riscv64 boot hart

- **Status:** Implemented (PR #273, 2026-12-29)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (the exokernel core) · **Depends on:** none (#112, chunk 020, is merged) · **Decides:** no ADR; annotates [ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 7
- **Issue:** #127
- **Estimated size:** about 220 changed lines, excluding tests, lockfiles and generated files (`hw` probe about 50, `kernel` formatter about 40, `kernel-image` step about 30, `xtask` mode, flag and verdict about 100), plus about 40 lines of documents

[ADR 0005](../../adr/0005-boot-path-and-toolchain.md) leaves open whether the riscv64 core can use the H extension. This chunk answers it by running H instructions on the boot hart, on QEMU `virt` under OpenSBI, and recording the output.

## 1. Summary

The riscv64 image gets a boot step that, under a new feature, reads `hstatus` and `hgatp` from the mode OpenSBI enters, and prints what it found. `cargo xtask run --arch riscv64 --hext` boots the default CPU and passes when the step prints its lines; adding `--no-h` boots `-cpu rv64,h=off` and passes when the probe's `csrr hstatus` traps as an illegal instruction at the probe's own address. The two runs, a dump of QEMU's own device tree, and the reading of "HS-mode" below go into ADR 0005's annotation on decision 7.

## 2. Goals and non-goals

Goals:

- The answer to "does the boot hart have the H extension, and is the kernel in HS-mode", with a command and its output, for the default QEMU CPU and for a CPU with H off.
- The G-stage translation modes the core accepts in `hgatp` (Sv39x4, Sv48x4, Sv57x4), since a hypervisor design needs them next.
- The device-tree `riscv,isa` string QEMU hands the kernel, as host-side evidence of what the later device-tree route would see.

Non-goals:

- No device-tree parser in the kernel, and no production detection of H. The probe traps when H is absent and the kernel parks; a kernel that must survive a core without H detects it from the device tree, in a later chunk.
- No resume after a trap taken in S-mode. The trap stub resumes only to user mode, and changing it is a different chunk.
- No guest: nothing sets `hstatus.SPV`, enters VS-mode or enables G-stage translation. `hgatp` is restored to 0 before the step ends.
- No change to the minimum CPU of [ADR 0003](../../adr/0003-goals-and-minimum-hardware.md). QEMU reporting H does not make H a requirement; that needs its two-vendor check, in a decision of its own.
- aarch64 and x86_64: `--hext` is refused there (the EL2 and VMX questions are other issues).

## 4. Reference-level design

### 4.1 What "HS-mode" means here

The H chapter of the privileged manual ([`riscv-isa-manual`](../../../reference/README.md), version in `manifest.toml`, chapter 5 "H Extension for Hypervisor Support") says the extension changes S-mode into HS-mode, "acts the same as S-mode", and that an S-mode OS runs unmodified in HS-mode. OpenSBI enters the kernel in S-mode ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md), decision 7 annotation), so the kernel runs in HS-mode exactly when the core has H enabled. There is no mode to switch to. The question the chunk answers is whether H instructions and CSRs work from where the kernel runs. A successful `csrr hstatus` in S-mode is the observation; its failure is an illegal-instruction trap.

### 4.2 The probe (`hw`, riscv64)

`hw::riscv64`, behind a new feature `test-hext` (as `test-fault`), has one `unsafe` routine written in `global_asm!` with `norvc` so each instruction is 4 bytes, and a function returning the address of its first instruction (as `test_fault_address`):

1. `csrr hstatus`. This is the instruction that traps when H is absent.
2. For each MODE in 8 (Sv39x4), 9 (Sv48x4), 10 (Sv57x4): write `hgatp = MODE << 60` (PPN and VMID zero), read `hgatp` back, keep the value.
3. Write `hgatp = 0` (Bare). The routine MUST do this before returning.

It then reads `hgatp` once more and returns `hstatus`, the three read-backs and that last value. `hgatp` is a WARL register, so a mode the core does not support reads back as something other than what was written (manual 5.2.10 in `reference/text/riscv-isa-manual.txt`, Table 124). Writing a paged MODE with PPN 0 changes no translation: no guest runs and nothing uses G-stage. When `mstatus.TVM` is 1 an `hgatp` access from HS-mode traps; OpenSBI's setting is not read here, and a trap at step 2 is reported as a failure by the run (§4.5).

### 4.3 The report lines (`kernel`, pure)

`kernel::hext` formats the lines from the five values, so host tests cover it (as `kernel::report`). In order, after the banner:

- `hext: probe at 0x<addr>`, printed by the image before the probe, so the negative run has an address to compare with.
- `hext: hstatus=0x<hex>`.
- `hext: hgatp sv39x4=<yes|no> sv48x4=<yes|no> sv57x4=<yes|no> bare=<yes|no>`: `yes` for a mode when its read-back MODE equals the MODE written, and `bare=yes` when the last `hgatp` read is 0.
- `hext: present`, the last line of a passing positive run.

### 4.4 The image (`kernel-image`)

A feature `boot-hext = ["hw/test-hext"]`. On riscv64 `kmain` prints the probe line, calls the routine, prints the lines and parks, as `boot-fault` does its step. `boot-hext` yields to `boot-fault`, `boot-panic` and `boot-entry` (*main session's call*: only the new gate changes; the existing `boot-entry` gates stay as they are). On aarch64 and x86_64 the feature does nothing (not a `compile_error!`, since CI lints with `--all-features` on all three targets, as `boot-paging`).

### 4.5 `xtask`

- `Mode::Hext`, the flag `--hext`, and `--no-h` valid only with `--hext`. `--no-h` appends `-cpu rv64,h=off` to the QEMU arguments; the default has no `-cpu` ([`targets.rs`](../../../xtask/src/targets.rs) `run_facts`).
- A table fact `hext_cause: Option<&'static str>` in `RunFacts` (lesson xtask-15): `Some("illegal instruction")` for riscv64, the cause name the negative verdict expects; `None` for the others, where `--hext` is refused with one sentence (*main session's call*).
- Wait markers, as `--fault`: `hext: present\n` ends a positive run; `trap: stopped\n` ends a negative one; `trap: nested` and `cap: FAIL` are failures.
- Positive verdict: the banner, `cap: all checks passed` (the capability demo runs before every test step, and `fault_verdict` requires it too), the probe line, the `hstatus` line, the `hgatp` line with `sv39x4=yes` and `bare=yes`, and `hext: present`, in that order, and no `trap:` line. `sv48x4` and `sv57x4` are findings, not conditions. Negative verdict: the banner, `cap: all checks passed`, the probe line, then a `trap: riscv64 illegal instruction cause=0x0000000000000002 pc=<probe address> addr=none` report (the format of `kernel::trap`: `cause` and `pc` print as `{:#018x}`, and cause 2 has no address), no `hext: hstatus` line anywhere and no `hext:` line after the report. This is `fault_verdict`'s check with the cause name from `hext_cause` and `addr=none`.

### 4.6 Evidence and ADR

Run on the final commit, each announced first, with the limits of [chunk 020 §4.5](../020-xtask-build-run-riscv64-boot/spec.md) (256M, no nic, no drives, 20 s deadline, kill guard), and recorded in `log.toml` with the commit hash (specs-4):

1. `cargo xtask run --arch riscv64 --hext`, and the same with `--no-h`.
2. QEMU's device tree for the same machine and CPU, `qemu-system-riscv64` with the machine arguments of the table's riscv64 row (`-M virt -smp 1 -bios default`) with `,dumpdtb=<file>` added to `-M`, the chunk 020 limits (`-m 256M -nographic`, no nic, no drives) and no `-cpu` flag, then `dtc -I dtb -O dts <file>`, from which the `riscv,isa` and `riscv,isa-extensions` strings of cpu 0 are copied. QEMU exits after the dump; the command is run with the same limits. This is host-side evidence, not kernel code.
3. The ADR 0005 annotation on decision 7 gives the answer, the commands, the observed lines, and states what is not shown: this is QEMU and not hardware, no guest ran, and the minimum CPU is unchanged. The "Open, with a named place" bullet about a core in HS-mode with the H extension gets a pointer to the annotation.

## 5. Requirements

- **044-R1** `cargo xtask run --arch riscv64 --hext` MUST boot, print the lines of §4.3 in order, and exit 0 only when `hext: present` is the last line, the `hgatp` line has `sv39x4=yes` and `bare=yes`, and no `trap:` line appears. Requiring `sv39x4` is the maintainer's choice as a check that the probe's writes reach a real register: the manual defines the mode but the chunk found no sentence that makes it mandatory with H, so the ADR says so.
- **044-R2** The probe MUST restore `hgatp` to 0 before returning, and MUST write only MODE values 8, 9 and 10 with PPN and VMID zero.
- **044-R3** `cargo xtask run --arch riscv64 --hext --no-h` MUST exit 0 only when the log has the banner, `cap: all checks passed`, the `hext: probe at` line and a `trap: riscv64 illegal instruction` report with `addr=none` whose `pc=` equals that address, no `hext: hstatus` line, and no `hext:` line after the report.
- **044-R4** Each verdict MUST fail, with the log's last lines, for: a missing banner, a missing `cap: all checks passed`, a missing or reordered line, `bare=no`, `sv39x4=no`, a trap in the positive run, no trap in the negative run, a trap with another cause, and a trap with another `pc`. A test per case, each from a log that a naive check would pass (xtask-6).
- **044-R5** On aarch64 and x86_64 `--hext` MUST be refused (`hext_cause` is `None`) and no QEMU run, and `--no-h` without `--hext` MUST be refused. The feature `boot-hext` MUST build on all three targets under `--all-features`.
- **044-R6** The line formatter MUST be a pure function in `kernel` with host tests for each line, including `no` for a mode whose read-back differs, and a broken writer. The one `unsafe` routine MUST sit in the approved module `hw::riscv64` with a `SAFETY` comment, and `check-unsafe` MUST pass without a new entry.
- **044-R7** Runs without `--hext` MUST be unchanged: no probe line, no `hext:` text, the same wait markers.
- **044-R8** The evidence of §4.6 items 1 and 2 MUST be in `log.toml`, each with the command, its output and the commit it ran on, and the QEMU version from a separate `qemu-system-riscv64 --version` logged with the same commit (a run prints the OpenSBI banner, not QEMU's version).
- **044-R9** ADR 0005's annotation MUST state the answer for both runs, cite #127, and say what the runs do not show (§4.6 item 3). It MUST NOT change decisions 1 to 6, ADR 0003, or any status line beyond adding the annotation's date.
- **044-R10** The README of `xtask`, the README of `kernel-image` and `book/src/running.md` MUST list `--hext`, `--no-h` and `boot-hext` where they list their siblings (docs-10).

## 6. Cross-cutting concerns

- **`unsafe`:** one `global_asm!` routine and its call in `hw::riscv64`, an approved module. Invariants: runs once, on the boot hart, in S-mode, before any other hart; the CSRs it names are read or written as §4.2 says; `hgatp` is 0 on return. No new approved module and no change to `check-unsafe`.
- **Privilege and trust boundaries:** the probe runs in the kernel's own mode and reads nothing from firmware or the device tree. QEMU's `riscv,isa` string is read by the maintainer's host tools only.
- **Architecture portability:** riscv64 only. aarch64 and x86_64 refuse the flag; their features compile to nothing.
- **Concurrency and memory ordering:** `-smp 1`, one hart, no interrupts enabled by the step, no atomics (kernel-1 does not arise).
- **Interfaces and ABI:** none. Not part of the call ABI; the lines are a test interface of `xtask` and the image, not frozen.
- **Goals and scenarios (ADR 0003):** no effect: the chunk reads state and changes no minimum. Whether H becomes required is left to a later decision under the minimum CPU rule.
- **Hardware and specification assumptions:** privileged manual chapter 5 (H extension) and 5.2.10 (`hgatp`), version in `manifest.toml`; QEMU 11.1.3 `virt` with OpenSBI as chunk 020 booted it. Unverified until the runs: that QEMU's default CPU has H on; that OpenSBI hands an illegal-instruction trap from S-mode to the kernel's `stvec` (chunk 032 measured scause 5, not 2); that `mstatus.TVM` is clear. The plan's first step measures these three with a throwaway probe run, announced first, before any verdict code is written; if one is false the chunk stops and the spec is amended with the maintainer.
- **Testing level:** host unit tests (formatter, verdicts, flag parsing); two QEMU runs; one QEMU device-tree dump. No real hardware.
- **Performance:** n/a, a boot-time test step.
- **Documentation:** R10, the ADR annotation, `summary.md`, and the changelog line if the repository keeps one.
- **Policy changes:** none.

## 7. Alternatives considered

- **Read `misa`.** An M-mode CSR; the manual says `misa` is the M-mode register that enables H. Not used: S-mode access traps or reads zero, so it cannot answer for the kernel, and it would be unverified here.
- **Parse the device tree in the kernel.** The production route, and the only one that survives a core without H. Rejected for this chunk: it needs a parser with `unsafe` reads and a binding the repository does not hold (the Devicetree spec does not define `riscv,isa`). The host-side dump (§4.6 item 2) gives the evidence now at no code cost.
- **A trap-and-resume probe, so the negative boot continues.** Needs S-mode trap resume in the trap stub; rejected as a different chunk (§2).
- **Enter VS-mode with a tiny guest.** The strongest proof that the core can host a guest; too large here and it is the first hypervisor chunk.
- **Option 2 of decision 2: only the positive run is a command.** Rejected: the issue asks for the answer "with a command and its output", and the negative half would not be repeatable.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | the positive run on the final commit, recorded in `log.toml`; a host test of the verdict on that log |
| R2 | the `bare=yes` field of the positive run's `hgatp` line (the routine's own read after the restore), checked by the verdict; the asm read in review against the three MODE values |
| R3 | the negative run on the final commit, recorded in `log.toml` |
| R4 | one host test per listed case in `xtask/src/image.rs` |
| R5 | host tests of flag parsing and the refusal sentence; `cargo xtask ci` builds `--all-features` on all three targets |
| R6 | host tests in `kernel::hext`; `cargo xtask check-unsafe` |
| R7 | the existing `--fault`, `--entry` and normal-run tests pass unchanged; a test that their wait markers do not name `hext:` |
| R8 | `cargo xtask log show --tag done` after the runs; the lines hold the commit hash and versions |
| R9 | `review-spec` reading the annotation against the log; `git diff main...HEAD -- docs/adr` shows only the annotation |
| R10 | `grep -rn 'hext' xtask/README.md crates/kernel-image/README.md book/src/running.md` after the files are staged (specs-8) |

## 9. Done when

- [x] `cargo xtask ci` passes. Local run exit 0 on `3a1356a`; the PR's CI is pending.
- [x] The positive and negative runs and the device-tree dump are in `log.toml` with commit hashes. The final runs are on `020a3f4`.
- [x] ADR 0005's annotation on decision 7 states the answer and cites #127.
- [x] The three documents of R10 list the new flags. Review also added `hw` and `kernel` READMEs, `book/src/index.md` and the CHANGELOG.

## 10. Open questions

None.

## 11. Prior art and sources

- RISC-V privileged architecture, chapter 5 (H extension) and 5.2.1, 5.2.10; `reference/text/riscv-isa-manual.txt` lines 41318 to 41345 and 42053 to 42110 of the version in `manifest.toml`.
- [Chunk 032](../032-trap-vectors-fault-report/spec.md) (the fault test this mirrors) and [chunk 020](../020-xtask-build-run-riscv64-boot/spec.md) (the run's limits and the OpenSBI boot).
