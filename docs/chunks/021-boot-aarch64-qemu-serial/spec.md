# 021: boot aarch64 under QEMU with serial output and a panic handler

- **Status:** Implemented (PR #130, 2026-12-15)
- **Kind:** build · **Milestone:** M2 (one binary that boots under QEMU on three architectures and prints over serial) · **Depends on:** chunk 020 (xtask build/run and the riscv64 boot, #112, merged) · **Decides:** no ADR
- **Issue:** #113, the chunk issue (the pull request closes it)
- **Estimated size:** about 250 changed lines, excluding tests, lockfiles and generated files

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

This chunk makes `kernel-image` boot on aarch64 under QEMU `virt` with `gic-version=3`: an entry stub at EL1, a PL011 serial write, a panic handler that prints file and line, and the aarch64 link script. It reuses the `build` and `run` commands of [chunk 020](../020-xtask-build-run-riscv64-boot/spec.md), so two of the three architectures then boot and #115 can run them headless. At the end, `cargo xtask run --arch aarch64` prints one line from the kernel and exits, `--panic` prints the location of a deliberate panic, and ADR 0005 decisions 6 and 7 are annotated with what the run showed for aarch64.

## 2. Goals and non-goals

Goals:

- `build` and `run` accept `--arch aarch64` and boot as ADR 0005 decision 2 says (`-kernel` on `virt`, `gic-version=3`).
- The link layout and load address are recorded with how each was read back; decision 7's question (does `-kernel` place segments by physical or virtual address) is answered for aarch64 by a run.
- The softfloat build is checked for what ADR 0005 decision 6 left unverified: the image holds no FP or SIMD instruction.
- The console shape is settled for the two architectures that have one: no trait, per-architecture `console()` and `park()` in `entry` (§4.3).

Non-goals:

- x86_64 (#114) and the headless tests in CI (#115). `run` stays a developer command.
- EL2 and the drop to EL1 below a stub (ADR 0004 defers it to #4): the image is entered at EL1, which `virt` does without `virtualization=on`.
- Programming the GIC (it is pinned, not touched; ADR 0003's GICv3 stays provisional), the timer, the MMU, caches, vectors, more than one core, the device tree, an allocator. A fault before vectors exist is a hang.
- Any external crate (ADR 0011). The PL011 is written by hand.
- Initialising the PL011 (baud, line control, enable): QEMU's model transmits without it; a real board's would not (§6).
- How one ELF's `e_entry` serves both `-kernel` and Limine (ADR 0005 decision 7): stays open.

## 3. Guide-level explanation

```sh
cargo xtask build --arch aarch64          # target/aarch64-unknown-none-softfloat/debug/kernel-image
cargo xtask run --arch aarch64            # prints `kernel-image: aarch64 booted, hart 0, image at 0x40200000`
cargo xtask run --arch aarch64 --panic    # prints `panicked at crates/kernel-image/src/boot.rs:<line>:<col>: deliberate`
```

The log is `target/run/aarch64.log`, as for riscv64.

## 4. Reference-level design

### 4.1 xtask

`Arch::run_facts` in `xtask/src/targets.rs` gains the aarch64 row: `qemu-system-aarch64`, machine arguments `-M virt,gic-version=3 -cpu cortex-a72 -smp 1`, load address `0x4020_0000`. `-cpu` is needed because `virt` has no default CPU under TCG; `cortex-a72` pins one so runs repeat. No `-bios`, `-accel`, `-device`, `-drive`, `-serial` or gdb flag (chunk 020 §4.5 holds unchanged, with the same `COMMON`, 20 s deadline and kill guard). `facts` in `xtask/src/image.rs` drops the aarch64 "arrives with #113" error; x86_64's stays. The riscv64 `-bios default` stays in its row, so the "machine arguments" test is per architecture. The shared tests keep their form: a table-driven check that each runnable row's load address equals the `. = ` address in its link script (lesson xtask-15), and the marker is `image at 0x40200000`.

### 4.2 The image

- **Link script** `crates/kernel-image/link/aarch64.ld`, the shape of `riscv64.ld`: `ENTRY(_start)`, one `PT_LOAD` at `0x4020_0000` (RAM starts at `0x4000_0000`, where QEMU may put the device tree, so the image sits 2 MiB above, as the spike did), VMA = LMA, flags RWE (`FLAGS(7)`; W^X comes with paging), sections `.text` (`_start` first), `.rodata`, `.data`, `.bss`, a NOLOAD 16 KiB stack, and the symbols `__image_start`, `__image_end`, `__bss_start`, `__bss_end`, `__stack_top`. The log records `.bss`'s size from `llvm-readobj`: QEMU's RAM starts zeroed, so a zero read-back proves nothing about the stub's clearing, and no static is added only for a test; if `.bss` is empty the log says the clearing is unexercised (lesson specs-9). Nothing copies `.data`, since VMA = LMA. *(main session's call)*
- **Entry stub** (`entry.rs`, the approved `unsafe` module): `global_asm!` at `_start`. `x0` on entry is passed on as the second argument and not dereferenced; what it holds is unverified (*amended in review*: it was written as the device-tree address, QEMU's convention for a Linux `Image`, but for an ELF QEMU boots bare metal, and `x0` was measured as 0 for a bare ELF under `-M virt` in M0.4 ([log](../004-spike-runner/log.toml), `-cpu max`; [note](../../research/boot-path/2-bootloaders.md)), not read back by this image). The stub reads `CurrentEL` and parks if it is not EL1; loads `sp` from `__stack_top`; zeroes `.bss`; computes the hart as `MPIDR_EL1.Aff0` (my call: enough for `-smp 1`, labelled in the header); and jumps to `rust_entry(hart, dtb)`, which calls `kmain` as on riscv64. The stub does not enable FP or SIMD: this image holds none (§4.4). Its header lists what it does not set up (spikes-2): vectors (`VBAR_EL1`), MMU and caches, FP and SIMD access (`CPACR_EL1`), secondary cores, PSTATE interrupt masks beyond what QEMU hands over.
- **PL011** (`hw/src/aarch64.rs`, approved): a write-only driver for the PL011 that `virt` puts at `0x0900_0000`, `write_byte` waiting while `UARTFR.TXFF` (offset `0x18`, bit 5) is set for at most 1,000,000 polls, then a 32-bit volatile write of the byte to `UARTDR` (offset 0; *amended in review*, see the plan's Deviations), `Err` if the wait ran out; a `core::fmt::Write` impl and `wait_for_interrupt` (`wfi`). `Uart::new` is `unsafe` with the `virt`-machine contract, taking no address (spikes-10), as on riscv64.
- **Console shape.** `entry` exposes, per architecture, `console() -> impl core::fmt::Write` and `park() -> !`, and `image_start()`. `boot.rs` and `panic.rs` use them under `cfg(any(target_arch = "aarch64", target_arch = "riscv64"))` and keep today's spin fallbacks under the complement, so #114 replaces the fallback and adds x86_64's two functions to `entry`; the `boot-panic` comment in `kernel-image/Cargo.toml` names aarch64 too. *(main session's call)* The `kernel::report` formatting is unchanged. `boot-panic` now works on both.
- **`kmain`** prints `kernel-image: aarch64 booted, hart <n>, image at <addr>` through `kernel::report::banner`; with `boot-panic`, then `panic!("deliberate")`; else it parks.

### 4.3 Running

`run --arch aarch64` is chunk 020 §4.4 with the aarch64 row. With `--panic` the log must also hold `panicked at crates/kernel-image/src/<file>.rs:<line>:`.

### 4.4 Link layout, load address, softfloat and decision 7, read back

- **Layout:** `llvm-readobj --elf-output-style=GNU -lhs` of the ELF (program headers, entry, symbols) goes in `log.md` with the command; the printed `image at` address is the run-time one and must equal the link address.
- **Softfloat:** `llvm-objdump -d --no-show-raw-insn` of the ELF, searched on the instruction text only (mnemonic and operands, not the `<symbol>` labels, which can look like register names) for the registers `b`/`h`/`s`/`d`/`q`/`v` followed by 0 to 31 and for FP mnemonics (`f*`, `ldr`/`str` of those registers). The target spec reads `+v8a,+strict-align,-neon` with the softfloat ABI (read back with `rustc -Z unstable-options --print target-spec-json` under `RUSTC_BOOTSTRAP=1`, for reading only), which does not list scalar FP as disabled, so the disassembly is the evidence. The command, its output and a count of zero go in `log.md`; it is a logged command, not an `xtask` check (§6). A non-zero count is a stop-and-ask, not a fix: the stub does not enable `CPACR_EL1.FPEN` to make it pass, since that changes ADR 0005 decision 6's premise. A boot alone cannot show this, since `CPACR_EL1` is not read back (*amended in review*: this said the CPU model has FP enabled, which nothing read). *(main session's call)*
- **Decision 7:** under `-kernel` QEMU loads the ELF's segments and jumps to `e_entry` (*amended in review*: QEMU's `elf_ops.h` moves `e_entry` by LMA minus VMA when it lies in an executable segment whose VMA differs from its LMA, so link (a) below probably entered at the LMA too and (a) and (b) cannot separate "as written" from "adjusted"; the trace of (b) answers only where the segment was placed); on riscv64 OpenSBI chose the jump, on aarch64 QEMU takes it from the ELF, so a link with VMA ≠ LMA and `e_entry` = VMA that prints nothing cannot tell "loaded at the LMA" from any other hang. The experiment is therefore two throwaway links (local edits of the link script, reverted before commit), each with VMA `0x4040_0000` and `AT(0x4020_0000)` as LMA, booted through `cargo xtask run --arch aarch64` with no extra flag: (a) `e_entry` = the VMA (`_start` as usual), and (b) `e_entry` = the LMA (`ENTRY` set to a symbol defined as `LOADADDR(.text)`). The observable is which of them prints, and the `image at` address if one does: (b) printing `image at 0x40200000` shows the segment was loaded at its LMA; (a) printing shows it was loaded at its VMA; neither printing is recorded as inconclusive, with the entry state unread, and the question stays open in the annotation. *(main session's call)* ADR 0005 gets dated annotations for aarch64 on decisions 6 and 7 (replacing "the aarch64 answer ... stay[s] open" in decision 7's riscv64 annotation with a pointer to the new one) and on the Consequences bullet "Open, with a named place".

## 5. Requirements

- **021-R1** `run --arch aarch64` MUST build the image and boot it under QEMU `virt` with `gic-version=3` and exit 0 only if the serial output contains `image at 0x40200000` before the 20 s deadline; `build --arch aarch64` MUST produce an ELF for `aarch64-unknown-none-softfloat` linked with `crates/kernel-image/link/aarch64.ld`.
- **021-R2** `run --arch aarch64 --panic` MUST exit 0 only if the serial output contains `panicked at crates/kernel-image/src/` followed by a file, line and column.
- **021-R3** The QEMU argument list for aarch64 MUST be exactly `COMMON` followed by `-M virt,gic-version=3 -cpu cortex-a72 -smp 1 -kernel <elf>`, with none of the flags chunk 020 §4.5 excludes.
- **021-R4** The ELF MUST have one `PT_LOAD` segment at `0x4020_0000` and entry point `_start`, and the image MUST print the run-time address of `__image_start`, equal to it.
- **021-R5** The entry stub MUST park, printing nothing, if `CurrentEL` is not EL1.
- **021-R6** The built ELF MUST contain no FP or SIMD instruction.
- **021-R7** Every `unsafe` block MUST carry a `SAFETY` comment and sit in `kernel-image::entry` or `hw::aarch64`; `cargo xtask check-unsafe` MUST pass without a change to its approved list. `Uart::new` MUST be `unsafe` and take no address.
- **021-R8** The panic handler MUST NOT allocate, and MUST reach `park()` even if every UART write fails; `write_byte` MUST be bounded and fallible.
- **021-R9** The riscv64 boot MUST keep working after the console refactor: `run --arch riscv64` and `--panic` still exit 0.
- **021-R10** The aarch64 answers to ADR 0005 decisions 6 and 7, and the layout with how it was read back, MUST be in `log.md`, and the ADR annotated.

## 6. Cross-cutting concerns

- **`unsafe`:** `entry` (`global_asm!`, the `#[unsafe(no_mangle)]` symbols) and `hw::aarch64` (volatile MMIO at the `virt` PL011 address, `wfi`). Both are already approved modules.
- **Privilege and trust boundaries:** as chunk 020: trusted guest code in a VM with only a serial stream; the host escapes what it prints. `x0` is not dereferenced.
- **Architecture portability:** shared: xtask plumbing, `kmain`, the panic handler, `kernel::report`; per architecture: link script, stub, UART. After this chunk two architectures use `console()` and `park()`; #114 adds the third.
- **Concurrency and memory ordering:** one core (`-smp 1`), no interrupts. n/a beyond that.
- **Interfaces and ABI:** the entry contract with QEMU's loader (EL1 observed; MMU off presumed; `x0` unverified, *amended in review*). `kmain`'s signature is internal and not frozen.
- **Goals and scenarios (ADR 0003):** no effect: it is the aarch64 boot ADR 0005 already chose. The GIC is pinned but unprogrammed, so ADR 0003's provisional GICv3 stays provisional.
- **Hardware and specification assumptions:** `virt` maps a PL011 at `0x0900_0000` and RAM at `0x4000_0000`; QEMU enters `-kernel` images at EL1 (observed) with the MMU off (presumed, not read back); `x0` is unverified; the PL011 needs no initialisation under QEMU (a real PL011 does: the UART is not valid on hardware). `CurrentEL` and `MPIDR_EL1` are cited from the Arm Architecture Reference Manual in `reference/text/arm-arm.txt` (ARM DDI 0487, copyright 2013-2026; the revision letter was not read), sections C5.2.2 and D24.2.137, and the MMU-off memory type from D8.2.12.1. The PL011 manual and QEMU's loader behaviour (EL1, the MMU, `x0`) are not in `reference/text/`: those claims are unverified, and the boot observes EL1 only. With the MMU off data accesses are Device memory, so unaligned access faults: the aarch64 targets set `+strict-align`, which the log confirms from the rustc target spec. The base ISA only; GICv3 is not used. Checked against ADR 0003's minimum CPU: nothing beyond AArch64 at EL1.
- **Testing level:** host unit tests for the xtask table and argument list; one QEMU boot per mode, plus the riscv64 regression boots (R9) and the decision-7 run, each announced first and run only after `cargo xtask ci --quick` passes (chunk 020's rule); evidence in `log.md` naming the commit (specs-4). The PL011's MMIO is not host-tested.
- **Performance:** none measured.
- **Documentation:** `xtask/README.md`, the READMEs of `kernel-image` and `hw`, `crates/README.md` if layering text changes, the `boot-panic` comment in `kernel-image/Cargo.toml`, and the ADR 0005 annotations.
- **Policy changes:** none. No `xtask` check is added or changed.

## 7. Alternatives considered

- **`virtualization=on`, enter at EL2 and drop to EL1:** rejected, it adds a stub for boards ADR 0004 defers to #4.
- **`-cpu max`:** rejected, it varies with the QEMU version; `cortex-a72` repeats.
- **A console trait now:** rejected, two implementations of a two-method shape do not need it; #114 may add it if x86_64 needs it.
- **Splitting `entry.rs` per architecture:** rejected, a directory would change `check-unsafe`'s approved list.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | unit tests of the table row and marker; `cargo xtask run --arch aarch64` once, output in `log.md` |
| R2 | `cargo xtask run --arch aarch64 --panic` once, output in `log.md` |
| R3 | unit test of the aarch64 argument list (exact set, none of the excluded flags) |
| R4 | `llvm-readobj` output and the printed address, in `log.md`; test that the table's load address equals the link script's |
| R5 | review of the stub; EL1 is observed in `log.md`; the rest of the entry state is not read back (*amended in review*) (a run where it is not EL1 is not feasible without `virtualization=on`, so this is review only) |
| R6 | `llvm-objdump` search on instruction text, command, output and zero count in `log.md` |
| R7 | `cargo xtask check-unsafe`; review |
| R8 | review; existing host tests of `report` with a failing writer |
| R9 | the two riscv64 `run` invocations after the refactor, in `log.md` |
| R10 | `log.md` entry, the ADR annotations (decisions 6 and 7 and the Consequences bullet), `git grep` after staging; the decision-7 runs (a) and (b) in `log.md` |

## 9. Done when

- [x] `cargo xtask run --arch aarch64` prints the kernel's line and exits 0; its output is in `log.md`.
- [x] `--panic` prints the panic location and exits 0; its output is in `log.md`.
- [x] riscv64 still boots in both modes after the refactor.
- [x] Layout, FP check and decision 7's answer are in `log.md`; ADR 0005 is annotated.
- [x] READMEs updated; `cargo xtask ci` passes (exit 0 on the commit before this one).

## 10. Open questions

None.

## 11. Prior art and sources

[Chunk 020](../020-xtask-build-run-riscv64-boot/spec.md) (the riscv64 equivalent, whose structure this follows); [ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decisions 2, 6 and 7; [ADR 0004](../../adr/0004-privilege-model.md); [`spikes/boot-path/`](../../../spikes/boot-path/README.md) (the earlier aarch64 boot and its link script, studied not copied: ADR 0001).
