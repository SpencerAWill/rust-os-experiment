# 020: xtask build and run per architecture, first boot on riscv64

- **Status:** Implemented (PR #128, 2026-12-15)
- **Kind:** build · **Milestone:** M2 (one binary that boots under QEMU on three architectures and prints over serial) · **Depends on:** chunk 019 (workspace skeleton, #111), #109 (ADR 0011, done) · **Decides:** no ADR
- **Issue:** #112, the chunk issue (the pull request closes it)
- **Estimated size:** about 450 changed lines, excluding tests, lockfiles and generated files

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

This chunk adds `cargo xtask build --arch <arch>` and `cargo xtask run --arch <arch>`, and makes `kernel-image` boot on riscv64 under QEMU `virt` with OpenSBI: an entry stub, a UART write, and a panic handler that prints file and line. It is the first kernel code and the first time anything runs the core; the aarch64 and x86_64 chunks reuse the commands. At the end, `cargo xtask run --arch riscv64` prints one line from the kernel on the serial console and exits, and `--panic` prints the location of a deliberate panic.

## 2. Goals and non-goals

Goals:

- `build` and `run` take `--arch x86_64|aarch64|riscv64`; only riscv64 is runnable. The other two fail with a message naming the chunk that adds them.
- riscv64 boots as ADR 0005 decision 2 says (`-M virt -bios default -kernel <elf>`), prints, and exits within a deadline.
- The link layout and load address are recorded, with how each was read back, and decision 7's question (does `-kernel` place segments by physical or virtual address) is answered for riscv64 by a run.
- QEMU runs under the host-safety limits of §4.5.

Non-goals:

- aarch64 and x86_64 boots (#113, #114); the headless tests in CI (#115). `run` is a developer command here, not a CI step.
- Paging, traps, interrupts, the device tree, more than one hart, an allocator. The entry stub parks nothing beyond what OpenSBI already parks.
- Whether the core can run in HS-mode with the H extension (ADR 0005 consequences name "M2's first riscv64 boot chunk"): deferred to follow-up issue #127 (§10).
- Any crate from outside the workspace (ADR 0011: none admitted). The UART is written by hand.
- Release builds. `build` and `run` build the dev profile only (my call; a flag can come with the first chunk that needs one).

## 3. Guide-level explanation

```sh
cargo xtask build --arch riscv64     # builds target/riscv64imac-unknown-none-elf/debug/kernel-image
cargo xtask run --arch riscv64       # boots it; prints the kernel's line; exit 0 if the marker appeared
cargo xtask run --arch riscv64 --panic   # boots an image built with the `boot-panic` feature; exit 0 if the panic location appeared
cargo xtask run --arch aarch64       # error: aarch64 boot arrives with #113
```

The serial output of every run is also written to `target/run/<arch>.log`.

## 4. Reference-level design

### 4.1 Commands

`build --arch <arch>` and `run --arch <arch> [--panic]`. `--arch` is required, takes one value and is not repeated; any other flag is an error (the rule every command follows). The architecture table lives in `xtask/src/targets.rs` beside `TRIPLES`: the architecture name, its triple, and whether it is runnable. The riscv64 triple is `riscv64imac-unknown-none-elf` (ADR 0005 decision 6).

### 4.2 Building

`build` runs `cargo rustc --locked -p kernel-image --target <triple> --message-format=json-render-diagnostics [--features boot-panic] -- -C link-arg=-T<root>/crates/kernel-image/link/<arch>.ld -C metadata=<hash of the script's bytes>`, taking the ELF's path from cargo's JSON messages, from the repository root found with `git rev-parse --show-toplevel`. It clears the variables the spike builds clear (`spike::compile`'s `REMOVED` and `REMOVED_PREFIXES`: `RUSTUP_TOOLCHAIN`, `CARGO`, `RUSTC`, the wrappers, the `RUSTFLAGS` family, `CARGO_BUILD_*` and `CARGO_TARGET_*`) from the child's environment and sets `RUSTUP_AUTO_INSTALL=0` (lesson xtask-9). *(amended in review, 2026-12-15: `--locked`, the JSON path, `-C metadata` (cargo does not track a link script passed by `-C link-arg`, so a stale image could boot and pass; plan Deviations, step 7) and the shared cleaner)* Unlike a spike, `kernel-image` is a workspace member, so the build runs in the repository root with the repository's toolchain; the clearing is what keeps CI's `RUSTFLAGS` from replacing the link argument. *(main session's call)* The link script is passed by `xtask`, not by a `build.rs` (ADR 0011 decision 7: `cargo deny` does not see a member's own build script) and not by `.cargo/config.toml` (which would reach every host and clippy run). The `boot-panic` feature is a plain Cargo feature of `kernel-image` with no dependencies, so the `--all-features` clippy run covers it.

### 4.3 The image

- **Link script** (a deliberate step beyond ADR 0005 decision 7, which links in the higher half: with the MMU off and no paging code yet, this chunk links at the physical address, VMA = LMA; the higher-half link comes with paging, and the ADR annotation says so) `crates/kernel-image/link/riscv64.ld`: `ENTRY(_start)`, one `PT_LOAD` segment at `0x8020_0000` (the address OpenSBI jumps to on `virt`, as the spikes used), sections `.text` (with `_start` first), `.rodata` (with `.srodata`), `.data` (with `.sdata`), `.bss` and a NOLOAD 16 KiB boot stack, the one segment with flags RWE (`FLAGS(7)`; a W^X split belongs with paging), and the symbols `__image_start`, `__image_end`, `__bss_start`, `__bss_end` and `__stack_top`.
- **Entry stub** (`kernel-image/src/entry.rs`, the approved `unsafe` module): `global_asm!` at `_start`. On entry `a0` is the hart id and `a1` the device-tree address (OpenSBI's convention; the SBI specification v3.0 defines the registers only for a hart started by HSM, so this is unverified, and the boot checks `a0` only by printing it). It loads `sp` from `__stack_top`, zeroes `.bss`, and jumps to a safe Rust function `kmain(hartid, dtb)` that never returns.
- **UART** (`hw/src/riscv64.rs`, approved): a write-only driver for the NS16550A that QEMU `virt` puts at `0x1000_0000`, with `write_byte` (waits for the transmit-holding-register-empty bit for at most 1,000,000 polls, then a volatile write, and returns `Err` if the wait ran out) and a `core::fmt::Write` impl. The fixed address is an assumption about the `virt` machine (§6); reading it from the device tree is later work.
- **Other architectures:** on `x86_64` and `aarch64` the image keeps today's spin stubs, cfg-gated by architecture; no console trait is introduced now, so #113 and #114 decide that shape with their own UART. `boot-panic` compiles on all three and does nothing outside riscv64. *(main session's call)*
- **`kmain`** prints `kernel-image: riscv64 booted, hart <n>, image at <addr>`, where `<addr>` is `&raw const __image_start`, declared in `entry` as `unsafe extern "C" { safe static __image_start: u8; }` and exposed by a safe `image_start()`; the address is computed pc-relative, so it is where the code ran, not what the linker resolved. Then, with `boot-panic`, calls `panic!("deliberate")`; without it, it parks in a `wfi` loop.
- **Panic handler** (`kernel-image/src/panic.rs`, safe): prints `panicked at <file>:<line>:<column>: <message>` over the UART using `PanicInfo::location()` (ADR 0006 decision 12), then parks. It must not allocate and must not panic while printing. The message is formatted by a safe function in `kernel` (`kernel::report`, over `&mut dyn core::fmt::Write`), so that `cargo xtask test` runs its tests on the host, since `kernel-image` is excluded from host runs; the handler only supplies the UART as the writer. *(main session's call)*

### 4.4 Running

`run` builds, then starts `qemu-system-riscv64` with the common flags of `xtask/src/qemu.rs` (`COMMON`) and `-M virt -smp 1 -bios default -kernel <elf>`, through the runner's `run_one`: the marker is `image at 0x80200000` (or `: deliberate` with `--panic`), each the end of an output line so that QEMU is not killed before the rest of the line is printed; with `--panic` the log must also hold `panicked at crates/kernel-image/src/<file>.rs:<line>:` (R6) *(amended in review, 2026-12-15; the first prefix markers killed QEMU before the address and the location were printed, plan Deviations, step 6)*, the log goes to `target/run/riscv64.log`, and the child is killed and reaped whatever happens. Exit status 0 if the marker appeared before the deadline, else non-zero with the last lines of the log. The log lines printed to the terminal have control characters escaped (lesson xtask-10).

### 4.5 Host safety

The guest is confined to what `COMMON` gives it, nothing more: `COMMON` (`-nographic -monitor none -no-reboot -m 256M -nic none`, unchanged, so `doctor` and `spike` boots do not change) plus `-M virt -smp 1 -bios default -kernel <elf>` and nothing else: no `-drive`, `-device`, `-accel`, `-serial` or gdb flag, no host directory shared. The deadline is 20 s, checked before each read so a guest that prints without stopping cannot outlast it (lesson xtask-3), and `ChildGuard` kills the child on every exit path including a panic in `xtask`. `run` writes only under `target/`. `run` does not run in `ci`, and no test in the default `cargo xtask test` starts QEMU; the unit tests build argument lists and parse output only. The builder runs each real boot (normal, `--panic`, the §4.6 experiment) only after `cargo xtask ci --quick` passes, and the main session announces it in the session before it starts; each run's output and commit go in `log.md`. This is not a wait (the maintainer decided, 2026-12-15).

*Amended 2026-12-15 by [chunk 022](../022-boot-x86-64-limine-qemu/spec.md) §4.1, for x86_64 only: the guest sees one read-only host directory under `target/` as a virtio drive and one read-only firmware file as pflash; the deadline, the kill guard, `COMMON` and "writes only under `target/`" hold.*

### 4.6 Link layout and load address, read back

The layout is read from the ELF with `llvm-readobj` (from the `llvm-tools` component the toolchain already has; `llvm-readelf` is not in it): program headers, entry point and symbol addresses go in `log.md` with the command. The load address is read back from the running image: `kmain` also prints the run-time address of `__image_start` (§4.3), which must equal the link address. For decision 7's question, a throwaway second link (a local edit of the link script, reverted before commit) puts the VMA of the segment elsewhere with `AT(0x80200000)` as its LMA, and is booted once through `cargo xtask run --arch riscv64` under R7's flags. The observable is the printed `image at` address against the linked one; an image that prints nothing is recorded as "no output", inconclusive, and the experiment is then redone with an entry that prints from pc-relative assembly alone; the conclusion then rests on the second run (`log.md`, step 7). ADR 0005's decision 7 and its Consequences get a dated annotation with the answer for riscv64.

## 5. Requirements

- **020-R1** `xtask` MUST accept `build --arch <a>` and `run --arch <a> [--panic]` for `a` in `x86_64`, `aarch64`, `riscv64`, and MUST reject a missing, repeated or unknown `--arch`, an unknown flag, and `--panic` on `build`.
- **020-R2** For `x86_64` and `aarch64`, `build` and `run` MUST fail before starting any process, with a message naming #114 or #113.
- **020-R3** `build --arch riscv64` MUST produce an ELF for `riscv64imac-unknown-none-elf` linked with `crates/kernel-image/link/riscv64.ld`, from a child environment without the variables of §4.2.
- **020-R4** The ELF MUST have one `PT_LOAD` segment at `0x8020_0000` and entry point `_start`, and the image MUST print the run-time address of `__image_start`, equal to it.
- **020-R5** `run --arch riscv64` MUST boot the image under QEMU `virt` with OpenSBI and exit 0 only if the serial output contains the marker before the deadline.
- **020-R6** `run --arch riscv64 --panic` MUST exit 0 only if the serial output contains `panicked at crates/kernel-image/src/` followed by a line number.
- **020-R7** The QEMU argument list MUST be exactly `COMMON` followed by `-M virt -smp 1 -bios default -kernel <elf>`, and contain none of the flags §4.5 excludes; the deadline MUST be 20 s; the child MUST be killed and reaped on every path.
- **020-R8** Every `unsafe` block MUST carry a `SAFETY` comment and sit in `kernel-image::entry` or `hw::riscv64`; `cargo xtask check-unsafe` MUST pass without a change to its approved list.
- **020-R9** The panic handler MUST NOT allocate, and MUST reach its park loop even if every UART write fails (`write_byte` is bounded and fallible, and the handler ignores its errors).
- **020-R10** The answer to ADR 0005 decision 7's riscv64 question, and the layout with how it was read back, MUST be in `log.md`, and the ADR annotated.

## 6. Cross-cutting concerns

- **`unsafe`:** `entry` (`global_asm!`, the `#[unsafe(no_mangle)]` symbol) and `hw::riscv64` (volatile MMIO at a fixed address, valid because `virt` maps the 16550 there and nothing else uses it). Both are modules `check-unsafe` already approves.
- **Privilege and trust boundaries:** the guest is trusted code we wrote, in a VM with no host access beyond its serial stream; the host side reads its output, which is escaped before printing. `a1` (the device-tree pointer) is passed on, not dereferenced.
- **Architecture portability:** the architecture table, `run`/`build` plumbing, the panic handler and `kmain`'s shape are shared; the link script, entry stub and UART are per architecture, and the aarch64 and x86_64 chunks add theirs.
- **Concurrency and memory ordering:** one hart (`-smp 1`); no interrupts. n/a beyond that.
- **Interfaces and ABI:** the entry contract with OpenSBI (`a0`, `a1`, S-mode, MMU off). `kmain`'s signature is internal and not frozen.
- **Goals and scenarios (ADR 0003):** no effect: it builds tooling and the first boot on the riscv64 path ADR 0005 already chose.
- **Hardware and specification assumptions:** QEMU `virt` UART at `0x1000_0000` (NS16550A) and RAM at `0x8000_0000`, OpenSBI entering the payload at `0x8020_0000` in S-mode with `a0` = hart id and `a1` = DTB; verified by the boot, not by a manual (the RISC-V SBI specification states the entry contract; the `virt` memory map is QEMU's, read from the running machine). riscv64imac assumes M, A and C (ADR 0005 decision 6, deviation noted there). Checked against ADR 0003's minimum CPU: no mechanism beyond the base ISA is used.
- **Testing level:** host unit tests for argument parsing and the QEMU argument list; one QEMU boot per mode, run once, evidence in `log.md`. The UART's MMIO is not host-tested; the formatting is (R9).
- **Performance:** none measured.
- **Documentation:** `xtask/README.md` (commands, `src/`), the READMEs of `kernel-image` and `hw`, `crates/README.md` if the layering text changes, and the ADR 0005 annotation.
- **Policy changes:** none. No `xtask` check is added or changed, and no ADR but the annotation is touched.

## 7. Alternatives considered

- **Link script in a `build.rs`** (the spikes' way): rejected, ADR 0011 decision 7 (`cargo deny` does not see a member's build script, so review would carry it).
- **`.cargo/config.toml` per-target `rustflags`:** rejected, it also applies to host `check` and clippy runs and to `RUSTFLAGS`-clearing children.
- **A UART crate** (the issue's question): rejected, ADR 0011 admits none for M2, and the write path is under twenty lines.
- **`--panic` as a runtime switch** (a kernel command-line or a device-tree flag): rejected, it needs parsing the core does not have; a feature is one line.
- **Exiting QEMU from the guest** (SBI shutdown or the test finisher): rejected for now, the runner's marker-then-kill already exits cleanly, and a guest-side exit is the headless-tests chunk's (#115) design.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | `xtask` unit tests of `parse` and of the architecture table, one per rejected form |
| R3 | unit test of the `cargo rustc` argument list and cleared variables; `cargo xtask build --arch riscv64` run once |
| R4 | `llvm-readobj` output and the printed `__image_start`, in `log.md` |
| R5, R6 | the two `cargo xtask run` invocations with their serial output, in `log.md`, naming the commit they ran on |
| R7 | unit test of the QEMU argument list (exact set, none of the excluded flags) and of the deadline constant; a runner test with a producer that never stops already exists (xtask-3) |
| R8 | `cargo xtask check-unsafe`; review |
| R9 | review of the handler; host tests in `kernel` of `report` into a fixed buffer, with a writer that always fails |
| R10 | `log.md` entry, the ADR annotation, `git grep` run after staging |

## 9. Done when

- [x] `build` and `run` parse as R1 and R2 say, with tests. (tests in `xtask/src/{cli,image}.rs`; `cargo xtask ci` on b4bce7e)
- [x] `cargo xtask run --arch riscv64` prints the kernel's line and exits 0; its output is in `log.md`. (log, boots on 76c5e47)
- [x] `cargo xtask run --arch riscv64 --panic` prints the panic location and exits 0; its output is in `log.md`. (log, boots on 76c5e47)
- [x] The layout, load address and the physical-or-virtual answer are in `log.md`; ADR 0005 is annotated. (log (step 7 and symbols), ADR 0005 annotations)
- [x] READMEs updated; `cargo xtask ci` passes. (`cargo xtask ci` exit 0 on b4bce7e)

## 10. Open questions

None. Decided with the maintainer (2026-12-15): the HS-mode and H-extension question (ADR 0005 consequences) is deferred, and follow-up issue #127 was opened at close-out and is cited in the ADR 0005 annotation; the marker text and the 20 s deadline stand as the main session's calls.

## 11. Prior art and sources

[ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decisions 2, 6 and 7; [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) decisions 12 and 15; [ADR 0011](../../adr/0011-external-crate-dependencies.md); [`spikes/boot-path/`](../../../spikes/boot-path/README.md) (the earlier riscv64 boot, its link script and QEMU flags, studied not copied: ADR 0001). The RISC-V SBI specification for the entry registers: unverified here (not in `reference/text/`); the entry contract of §4.3 rests on OpenSBI's behaviour as observed in `log.md`.
