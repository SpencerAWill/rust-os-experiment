# M0.4: A runner for spikes (cargo xtask spike)

- **Status:** Implemented (PR #19, 2026-11-28). Amended (2026-11-28): §4.3 refuses a repeated QEMU flag; §4.7 says the aarch64 link address was chosen, not measured (review round 1, approved by the maintainer). Accepted 2026-11-28.
- **Kind:** build · **Milestone:** M0 (Repository foundations) · **Depends on:** M0.1 (`doctor`'s boot runner), M0.3 (host-safety rules) · **Decides:** no ADR
- **Issue:** #12
- **Estimated size:** about 650 changed lines, excluding tests, lockfiles and generated files (about 250 of them moved from `xtask/src/doctor/boot.rs`)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

M1's research chunks answer questions by running spikes: small bare-metal programs booted under QEMU. This chunk adds `cargo xtask spike run <topic>`, which builds a spike with its own toolchain and boots it with QEMU's `-kernel` under the same deadline, kill guard, log and leftover sweep `doctor` uses, and `cargo xtask spike check`, which builds every spike and runs `cargo deny` on it in CI. At the end, `spikes/entry-state/` boots on aarch64 and riscv64 on this Mac and prints the state the CPU was in when the spike started, which is also the measurement this chunk starts with.

## 2. Goals and non-goals

Goals:

- How `-kernel` loads a bare ELF on `qemu-system-aarch64 -M virt`, `qemu-system-riscv64 -M virt` and `qemu-system-x86_64` is measured and logged before the runner is built (§4.1).
- A spike declares its runs in its `Cargo.toml`; `spike run` builds it and boots each run, and only allowlisted QEMU arguments reach QEMU (§4.3, §4.4).
- `spike check` builds every spike and runs `cargo deny` on its dependencies, in `cargo xtask ci` and in GitHub CI (§4.5).
- `doctor` and `spike` share one runner module (§4.6).
- `spikes/entry-state/` is kept as the example, the template for M1's spikes and the fixture `spike check` builds (§4.7).

Non-goals:

- x86_64 in the runner. The x86_64 measurement is recorded for M1.2; QEMU's x86 `-kernel` needs a boot protocol (Linux, multiboot or a PVH note), which is M1.2's question (maintainer, log 2026-11-28).
- A bootloader, linker-script convention, image format or `cargo xtask build/run` for kernels (M1.2, M2). A spike brings its own linker script and entry code.
- QEMU in CI (M2). `spike check` only builds.
- `virtualization=on`, the RISC-V H extension, or any other M1.1 question. `entry-state` runs the default `virt` machines only.
- Spikes that are not booted under QEMU (host programs). Every spike with a `Cargo.toml` declares at least one run; the first chunk that needs a host spike extends this.
- Installing a spike's toolchain. A spike that names a toolchain other than the repository's needs it installed first (§4.4.3); CI support for such a spike comes with the first chunk that adds one.
- clippy and rustfmt on spikes: they are throwaway code (main session's call).
- Making the leftover sweep work inside the agent sandbox (M0.3 found it cannot; [CONTRIBUTING](../../../CONTRIBUTING.md#host-safety)).

## 3. Guide-level explanation

A research chunk adds `spikes/el-probe/` with a `Cargo.toml`, a `Cargo.lock`, `src/main.rs`, a linker script and a `README.md`. Its `Cargo.toml` says how to run it:

```toml
[package]
name = "el-probe"
version = "0.1.0"
edition = "2024"
license = "MIT OR Apache-2.0"
publish = false

[[package.metadata.spike.run]]
name = "aarch64-tcg"
arch = "aarch64"
qemu = ["-M", "virt", "-cpu", "max", "-accel", "tcg"]
marker = "SPIKE DONE"
deadline_secs = 10
```

```text
$ cargo xtask spike run el-probe
spike el-probe: toolchain 1.100.0-aarch64-apple-darwin (overridden by '.../rust-toolchain.toml')
spike el-probe: built aarch64-unknown-none: target/spike/build/el-probe/aarch64-unknown-none/debug/el-probe
--- aarch64-tcg (target/spike/el-probe/aarch64-tcg.log)
arch=aarch64 CurrentEL=1 x0=0x0000000000000000
SPIKE DONE
ok spike el-probe/aarch64-tcg: "SPIKE DONE" after 0.4 s
```

`--arch riscv64` runs only the riscv64 runs. `cargo xtask spike check` (also run by `cargo xtask ci`) builds every spike for each build variant its runs name and runs `cargo deny` on it.

## 4. Reference-level design

### 4.1 First step: measure `-kernel`

Before the runner is written, the first plan step MUST measure, with QEMU 11.1.3 on this Mac, and log in `log.md` with the commands and their output:

1. Whether `qemu-system-aarch64 -M virt -kernel <elf>` loads a bare aarch64 ELF and enters it at its ELF entry point, with `-cpu max -accel tcg` and with `-cpu host -accel hvf`; the exception level at entry (`CurrentEL`) and `x0`.
2. Whether `qemu-system-riscv64 -M virt -kernel <elf>` does the same with `-bios default` (OpenSBI) and with `-bios none`; the privilege mode at entry and `a0`, `a1`.
3. What `qemu-system-x86_64 -kernel <elf>` does with a bare ELF64 that has no boot-protocol header (the error or the entry), for M1.2.
4. Whether the toolchain a spike's directory selects reaches its build when started from `cargo xtask` (§4.4.3): `rustup show active-toolchain` run from a directory with its own `rust-toolchain.toml`, from inside an `xtask` process, with the environment §4.4.3 sets and with the inherited one; and which of `RUSTUP_TOOLCHAIN`, `RUSTFLAGS`, `CARGO` and a toolchain directory first on `PATH` that inherited environment holds.

Items 1 and 2 use `entry-state` (§4.7) built by hand. If neither aarch64 nor riscv64 enters a bare ELF at its entry point, or if item 4 shows §4.4.3 cannot select the spike's toolchain, the spec is wrong: stop and amend it. A run of §4.7 that does not boot is dropped from `entry-state`, with the reason in `log.md`.

### 4.2 Spike layout

- A spike is a directory `spikes/<topic>/` with a `README.md` (required by `check-docs`, as today) and, if it has code, a `Cargo.toml` with exactly one binary target, `license = "MIT OR Apache-2.0"` (it is outside the workspace, so it cannot inherit the licence, and `cargo deny` refuses a crate without one; `deny.toml` does not change) and a committed `Cargo.lock`. It MAY have a `rust-toolchain.toml`, a `.cargo/config.toml`, a `build.rs` and linker scripts.
- `<topic>` MUST match `[a-z0-9][a-z0-9-]*`.
- The root `Cargo.toml` MUST exclude `spikes` from the workspace (`exclude = ["spikes"]`), so cargo does not treat a spike as a member of the root workspace.
- The `spikes/README.md` rule "it is not a workspace member … so it does not run in `cargo xtask ci`" becomes: not a workspace member, built (not run) by `spike check` in `cargo xtask ci`.

### 4.3 Run metadata

A spike's `Cargo.toml` MUST declare its runs as an array of tables `[[package.metadata.spike.run]]`, at least one. `package.metadata.spike` MUST have no key other than `run`, and a run MUST have these keys and no others (`features` is optional):

| Key | Type | Rule |
|---|---|---|
| `name` | string | matches `[a-z0-9][a-z0-9-]*`; unique within the spike |
| `arch` | string | `aarch64` or `riscv64` |
| `qemu` | array of strings | the extra QEMU arguments, flag then value, from the allowlist below |
| `marker` | string | non-empty; the run succeeds when it appears in the serial output |
| `deadline_secs` | integer | 1 to 300 |
| `features` | array of strings | optional, default empty; cargo features of the spike to build this run with, each matching `[a-z0-9][a-z0-9_-]*`, no duplicates (maintainer, log 2026-11-28) |

A run's **build variant** is its `arch` with its `features`, sorted. Runs with the same variant share one build; runs with different variants get different builds, so a spike can link differently per run (`entry-state`'s riscv64 runs, §4.7).

The target is fixed by `arch`: `aarch64` builds `aarch64-unknown-none` and boots `qemu-system-aarch64`; `riscv64` builds `riscv64gc-unknown-none-elf` and boots `qemu-system-riscv64`.

`qemu` is a sequence of pairs. The allowlist (`QEMU_FLAGS` in the code):

| Flag | Allowed value |
|---|---|
| `-M`, `-machine` | `virt`, optionally followed by `,<key>=<value>` items whose keys are in `MACHINE_KEYS` (initially `virtualization`, `secure`, `gic-version`, `aia`) |
| `-cpu` | a CPU model and optional `,<key>=<value>` items |
| `-accel` | `hvf` or `tcg`, optionally followed by `,<key>=<value>` items |
| `-smp` | a positive integer |
| `-m` | a size such as `256M` or `1G` |
| `-bios` | `default` or `none` |

Every run MUST give `-M` or `-machine` exactly once, and any other allowlisted flag at most once (`-M` and `-machine` count as one flag), so the command line holds one value of each *(amendment, review round 1)*. No value may contain `/`, `\` or `..`. A flag outside the allowlist, a flag without a value, or a value outside its rule MUST be refused with a message naming the spike, the run and the argument; extending an allowlist is a code change in a chunk, with its reason beside the entry. With the fixed flags of §4.4.4, this keeps CONTRIBUTING's QEMU rules 1 to 6 by construction: no gdb stub, monitor, display server, disk, network or device argument can be given.

Unknown keys and wrong types MUST be refused, at each of the two levels (lesson xtask-8).

### 4.4 `cargo xtask spike run <topic> [--arch <arch>]`

#### 4.4.1 Command line

`spike run` takes one topic and an optional `--arch aarch64|riscv64`; `spike check` takes no arguments. Unknown flags, a missing topic, an extra argument and an unknown architecture MUST be refused, as the other commands do.

#### 4.4.2 Order

1. Find the repository root with `git rev-parse --show-toplevel` (lesson xtask-1).
2. Check the topic name (§4.2) and that `spikes/<topic>/Cargo.toml` exists; otherwise fail, listing the topics that have one.
3. Parse and check the metadata (§4.3). Keep the runs whose `arch` matches `--arch`, or all; if none is kept, fail naming the architectures the spike has.
4. Sweep leftover QEMU processes (§4.6) and print its lines.
5. Build once for each build variant the kept runs name (§4.3, §4.4.3). A failed build fails the command before any boot.
6. Boot each kept run in metadata order (§4.4.4), whether or not an earlier run failed.
7. Print one result line per run, and exit non-zero if any run did not see its marker.

#### 4.4.3 Build

- The build MUST run `cargo build --locked --target <triple> --message-format=json-render-diagnostics`, plus `--features <f1>,<f2>` when the variant has features, with the working directory `spikes/<topic>/`, so cargo reads the spike's `.cargo/config.toml` and rustup selects the toolchain that directory names (its own `rust-toolchain.toml`, or else the repository's).
- It MUST NOT pass on what the `xtask` process inherited from its own build: it removes `RUSTUP_TOOLCHAIN`, `RUSTC`, `RUSTC_WRAPPER`, `RUSTC_WORKSPACE_WRAPPER`, `RUSTDOC`, `RUSTFLAGS`, `CARGO_ENCODED_RUSTFLAGS`, `CARGO`, every `CARGO_BUILD_*` and `CARGO_TARGET_*` variable, and any toolchain directory rustup put on `PATH` (whatever §4.1 item 4 finds), and starts `cargo` from `PATH` (the rustup proxy). CI's `RUSTFLAGS=-D warnings` is among them: it would replace the spike's own `rustflags`, such as the one that passes its linker script.
- It MUST set `CARGO_TARGET_DIR` to `<root>/target/spike/build/<topic>/<variant>`, where `<variant>` is the arch, then `+<feature>` for each feature in sorted order (`riscv64`, `riscv64+nobios`): every variant is built before the first boot, so variants sharing a target directory would overwrite each other's ELF *(main session's call)*.
- Before the first build, it MUST print the toolchain the build will use (`rustup show active-toolchain`, same working directory and environment). If that toolchain is not installed, it MUST fail with a message naming the command to run in the spike's directory (`rustup toolchain install`, prefixed with `!` in an agent session, as for cold caches in lesson tooling-18), and MUST NOT install it itself.
- The ELF is the `executable` of the one `compiler-artifact` message with a `bin` target; none, or more than one, is an error. Cargo's diagnostics go to the terminal.

#### 4.4.4 Boot

- The QEMU arguments MUST be, in this order: the common flags `doctor` uses (`-nographic -monitor none -no-reboot -m 256M -nic none`), `-name xtask-spike-<topic>-<run>`, the run's `qemu` arguments, then `-kernel <elf>`. When the run gives its own `-m`, the common `-m 256M` is left out, so the command line holds one memory size *(main session's call)*.
- QEMU MUST run with the working directory `<root>/target/spike/<topic>/`, so any relative path QEMU writes falls under `target/`.
- The boot MUST use the shared `run_one` (§4.6): stdout and stderr on one pipe, every byte written to `target/spike/<topic>/<run>.log` (truncated at the start of the run), the deadline `deadline_secs`, and the child killed and reaped on every path.
- After each run, the command MUST print a header naming the run and its log, then the log's content (at most its last 64 KiB, saying so when it cuts), then the result line: `ok spike <topic>/<run>: "<marker>" after <s> s`, or `FAIL spike <topic>/<run>: no "<marker>" within <n> s, log <path>`, or `FAIL spike <topic>/<run>: <error>, log <path>`.

### 4.5 `cargo xtask spike check`

- For every directory `spikes/<topic>/` that has a `Cargo.toml`, in name order: check the metadata (§4.3), build each build variant its runs name (§4.4.3), then run `cargo deny --manifest-path spikes/<topic>/Cargo.toml --config <root>/deny.toml check` from the repository root (in cargo-deny 0.20.2 both are options of `cargo deny`, before the subcommand).
- Every spike is checked even after one fails; the command prints one line per spike and step and exits non-zero if any failed.
- With no spike that has a `Cargo.toml`, it prints that there is none and succeeds.
- `cargo xtask ci` (full, not `--quick`) MUST run it after `deny`. In `.github/workflows/ci.yml`, the `deny` job MUST run `cargo xtask spike check` as a step after `cargo xtask deny` (maintainer, log 2026-11-28); the job's name and the required checks do not change, so there is no `pulumi up`.
- `--locked` keeps a spike's dependencies inside its committed `Cargo.lock`: cargo refuses to build when the lock would have to change, and a lock covers every target. Lesson xtask-7's `cargo tree` comparison is not needed here *(main session's call)*: it is for a scratch stub checked against another crate's lock, where the stub's own resolution is not the authority; here the spike's lock is. A spike's dependencies are fetched only when its build needs them; in the sandbox a cold cache needs `! cargo fetch` in the spike's directory (lesson tooling-18).

### 4.6 The shared runner

- `ChildGuard`, `run_with_deadline`, `wait_for_marker`, `run_one`, the common flags, `leftovers` and the sweep MUST move from `xtask/src/doctor/boot.rs` into one module used by `doctor`, `refs` and `spike` (main session's call: `xtask/src/qemu.rs`). `doctor` keeps its `BOOTS` table, `command` and `check`.
- The sweep MUST find processes tagged `xtask-doctor-` and `xtask-spike-`: `pgrep -f` with a pattern that matches either, then the per-pid checks of lesson xtask-5, keeping a pid whose `comm` starts with `qemu-system-` and whose arguments contain `-name xtask-doctor-` or `-name xtask-spike-`. Its lines name the calling check (`smoke-boot` for `doctor`, `spike` for `spike`).
- The moved tests MUST keep their assertions, except the ones that name the `pgrep` pattern, which change to the new one; new tests MUST cover a leftover tagged `xtask-spike-` being killed and one tagged `xtask-spikes` (no hyphen after the tag) being left alone. The `doctor` tests that stay in `doctor/boot.rs` MUST pass unchanged.

### 4.7 `spikes/entry-state/`

The example spike, kept after the chunk (maintainer, log 2026-11-28). Its `README.md` follows `spikes/README.md` (the question, how to run it, what it showed, the chunk it serves: this one, and M1.1 as a template).

- `#![no_std]`, `#![no_main]`, no dependencies, the repository's toolchain (no `rust-toolchain.toml` of its own). One source tree for both architectures, with per-architecture entry code. `build.rs` picks the linker script from the target and the `nobios` feature (`CARGO_FEATURE_NOBIOS`) and passes it with `cargo:rustc-link-arg-bins`. riscv64 links at `0x8020_0000` by default (above OpenSBI) and at `0x8000_0000` with `nobios` (the start of DRAM, where QEMU's reset vector is expected to jump without firmware; §4.1 item 2 measures it); aarch64 links inside the `virt` RAM, which starts at `0x4000_0000`: at `0x4020_0000`, 2 MiB in, to stay clear of where QEMU may put the device tree (builder's choice, recorded in its README; where QEMU puts the device tree for a bare ELF was not measured in §4.1) *(amendment, review round 1)*.
- Entry code saves the entry registers before it touches them (aarch64 `x0`; riscv64 `a0`, `a1`), sets up a stack inside the image and calls Rust.
- aarch64 prints `arch=aarch64 CurrentEL=<n> x0=0x<16 hex digits>`. riscv64 prints `arch=riscv64 mode=<M|S> a0=0x<16 hex> a1=0x<16 hex>`, the mode found by reading an M-mode CSR (`mhartid`) with a supervisor trap vector installed first: the read succeeding means M-mode, the trap means S-mode. Then it prints `SPIKE DONE` on its own line and waits forever (`wfi` loop).
- Output goes to the first UART of the `virt` machine: PL011 at `0x0900_0000` on aarch64, NS16550A at `0x1000_0000` on riscv64 (QEMU's `virt` memory maps; not in `reference/text/`, so unverified until the run prints through them).
- Runs: `aarch64-tcg` (`-M virt -cpu max -accel tcg`), `aarch64-hvf` (`-M virt -cpu host -accel hvf`), `riscv64-opensbi` (`-M virt -bios default`), `riscv64-nobios` (`-M virt -bios none`, `features = ["nobios"]`), each with marker `SPIKE DONE` and deadline 10 s, less any §4.1 drops.
- Every `unsafe` block has a `SAFETY:` comment, although the spike is outside the workspace lints.

### 4.8 Documentation

- `spikes/README.md`: the layout (§4.2), the metadata and allowlist (§4.3, linking the code for the lists), `spike run` and `spike check`, and in the sandbox: the toolchain and cold-cache commands to run with `!`, and that the leftover sweep needs `! cargo xtask spike run …` or `! cargo xtask doctor` to kill anything.
- `xtask/README.md`: rows for `spike run` and `spike check`, the `src/` line for the shared module.
- CONTRIBUTING "Host safety" rule 7: `spike run` named beside `doctor`; the sentence "followed by `cargo xtask run` from M2 (no code enforces them yet)" says `spike run` enforces rules 1 to 6 through its allowlist.
- `CHANGELOG.md`: an M0.4 line.

## 5. Requirements

- **M0.4-R1** The first plan step MUST measure and log the four items of §4.1 before any runner code is written.
- **M0.4-R2** The root workspace MUST exclude `spikes` (§4.2).
- **M0.4-R3** A spike's run metadata MUST be checked as §4.3 says: closed key sets at both levels, types, names, `arch`, `deadline_secs` range, `features` names and duplicates, the QEMU flag and value allowlist, exactly one machine flag, each other allowlisted flag at most once *(amendment, review round 1)*, and no `/`, `\` or `..` in a value; each refusal names the spike, run and offending key or argument.
- **M0.4-R4** `spike run` and `spike check` MUST parse and refuse their arguments as §4.4.1 says.
- **M0.4-R5** The build MUST happen once per build variant (§4.3), MUST run in the spike's directory, MUST pass the variant's features, with the environment of §4.4.3 (inherited toolchain and flag variables removed, `CARGO_TARGET_DIR` set per variant), MUST print the selected toolchain, MUST fail with the install hint when it is not installed, and MUST take the ELF from cargo's JSON messages.
- **M0.4-R6** The QEMU command line MUST be the one §4.4.4 gives, in that order, started in `target/spike/<topic>/`.
- **M0.4-R7** Each boot MUST go through the shared `run_one` with the run's deadline and log path, and MUST leave no QEMU running after the command ends, on success, deadline or error.
- **M0.4-R8** `spike run` MUST follow the order of §4.4.2, print the per-run output and result lines of §4.4.4, and exit non-zero exactly when a run failed or an earlier step failed.
- **M0.4-R9** `spike check` MUST check, build and `cargo deny` every spike as §4.5 says, keep going after a failure, and run in `cargo xtask ci` after `deny` and in the `deny` job of `ci.yml`.
- **M0.4-R10** The runner code MUST live in one shared module used by `doctor`, `refs` and `spike`; the sweep MUST cover both tags (§4.6).
- **M0.4-R11** `spikes/entry-state/` MUST be as §4.7 says and MUST boot under `spike run` on aarch64 and riscv64 on this Mac, printing its marker for at least one run of each architecture.
- **M0.4-R12** The documentation of §4.8 MUST be updated.

## 6. Cross-cutting concerns

- **`unsafe`:** `xtask` stays `#![forbid(unsafe_code)]`. `entry-state` uses `unsafe` for its entry assembly, CSR and system-register reads and UART MMIO writes, which spikes may do ([ADR 0002](../../adr/0002-unsafe-policy-undecided.md)); each block names its invariant (the address is the `virt` UART, the register is readable at the current level or traps to the installed vector).
- **Privilege and trust boundaries:** `spike run` turns a spike's `Cargo.toml` into a QEMU command line; the allowlist (§4.3) is what keeps a spike's metadata from opening a network, a debug port, a disk or a display on the host. The spike's own build (`build.rs`, proc macros, dependencies) runs on the host with the caller's rights, as any `cargo build` does; in an agent session that is inside the sandbox. `cargo deny` checks its dependencies' licences and sources (ADR 0001).
- **Architecture portability:** aarch64 and riscv64 only; the target and QEMU binary are fixed per architecture (§4.3). x86_64 is measured, not supported (§2). The host is macOS on arm64 for `spike run` (an `hvf` run fails elsewhere, as it should); `spike check` builds on Linux in CI.
- **Concurrency and memory ordering:** n/a for kernel code. In `xtask`, runs are sequential, and the reader thread of `wait_for_marker` is unchanged.
- **Interfaces and ABI:** the metadata format (§4.3) is an interface between spikes and `xtask`, not frozen; no consumers outside this repository.
- **Hardware and specification assumptions:** QEMU 11.1.3's `virt` machines on aarch64 and riscv64, their UART addresses (§4.7, unverified until §4.1 runs), and QEMU's `-kernel` ELF loading (measured in §4.1). Nothing cited from `reference/text/`.
- **Testing level:** host unit tests for metadata checking, argument parsing, the QEMU command line, the build environment and the moved runner; a QEMU run of `entry-state` on this Mac, logged; `spike check` in CI on Linux.
- **Performance:** n/a: `spike check` adds one no-dependency `no_std` build per architecture to the `deny` job; its time is logged once, not gated.
- **Documentation:** §4.8.
- **Policy changes:** `spike check` becomes part of `cargo xtask ci` and the `deny` CI job; spikes are now built in CI (the `spikes/README.md` rule changes, §4.2). No ruleset, workflow permission or settings change.

## 7. Alternatives considered

- **Run config in the spike's README, or in a separate `spike.toml`.** The README is free text to parse; a separate file is one more format per spike. `Cargo.toml` metadata is already parsed with `toml` (maintainer, log 2026-11-28).
- **QEMU arguments passed through unchecked.** Leaves CONTRIBUTING's QEMU rules to review alone (maintainer chose the allowlist).
- **x86_64 now, through a PVH note or conditionally on the measurement.** Needs a 32-to-64-bit switch in the spike; boot-path work for M1.2 (maintainer).
- **A separate `spikes` CI job.** Needs a required-check change and `pulumi up`; the `deny` job already installs `cargo-deny` (maintainer).
- **One build per architecture, dropping `riscv64-nobios` if it does not boot.** Loses the M-mode entry measurement, and M1.1's spikes (EL1 and EL2 entry code, say) would need the same extension (maintainer chose per-run features).
- **A spike deleted at close-out, or one that prints only a marker.** `spike check` would have nothing to build in CI, and M1.1 would start from less (maintainer).
- **Building from the root with `--manifest-path`.** Cargo and rustup then read the root's configuration and toolchain, not the spike's.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | `log.md` entries for §4.1 items 1 to 4, each with command and output, dated before the first runner commit |
| R2 | `cargo metadata --no-deps` from the root lists only `xtask`; `cargo build` in `spikes/entry-state/` does not complain about the root workspace (logged) |
| R3 | unit tests: one per refusal (unknown key at each level, wrong type, bad name, duplicate name, bad or duplicate feature, bad arch, deadline 0 and 301, each disallowed flag such as `-gdb`, `-s`, `-vnc`, `-drive`, `-netdev`, `-device`, `-serial`, a flag without a value, a machine other than `virt`, a machine key outside `MACHINE_KEYS`, `-bios` with a path, a value with `/`, `\` or `..`, no or two machine flags, a repeated flag), each asserting the message names spike, run and argument; one accepted full example |
| R4 | unit tests of `parse` for both subcommands |
| R5 | unit tests of the build command (working directory, removed and set variables, arguments, `--features`), of grouping runs into variants (two runs sharing one variant build once; feature order does not make a new variant; two variants get two target directories) and of ELF extraction from canned JSON (one bin, none, two); §4.1 item 4 logged; a toolchain that is not installed gives the install hint (unit test with a fake runner, committed; plus one logged run on a temporary, uncommitted `spikes/<topic>/` whose `rust-toolchain.toml` names an uninstalled toolchain, deleted after the run, since a committed one would fail `spike check` in CI *(main session's call)*) |
| R6 | unit test of the QEMU argument list for one aarch64 and one riscv64 run; `every_boot_has_no_network_and_a_name_tag` extended to spike runs |
| R7 | the moved runner tests; a logged `pgrep -fl qemu-system` printing nothing after `spike run entry-state` on success and after a run whose marker never comes (deadline) |
| R8 | unit tests with fake build and boot steps: order, a failed build stops before booting, a failed run does not stop later runs, exit code, output truncation at 64 KiB; a logged `spike run entry-state` and `spike run entry-state --arch riscv64` |
| R9 | unit tests with fakes: every spike checked after one fails, no spikes succeeds; `ci_steps_are_the_ported_set` updated with the new step; `check-workflows` passes with the new step; the pull request's `deny` job runs `spike check` and passes |
| R10 | the module layout in the diff; unit tests of the sweep for both tags and the `xtask-spikes` non-match; `cargo xtask doctor` logged with its smoke boots ok |
| R11 | the logged `spike run entry-state` output; review of the spike against §4.7 |
| R12 | `review-docs`; `cargo xtask check-docs` |

## 9. Done when

- [x] §4.1's measurements are logged, with commands and output (log, step 1 and step 2 entries, on 4346762 and 81157c4).
- [x] `cargo xtask spike run entry-state` boots on aarch64 and riscv64 on this Mac and prints each run's entry line and marker, leaving no QEMU running (`pgrep -fl qemu-system` prints nothing), logged (log, step 8 on 05b59c5 and re-verify on 5826662; the maintainer's `pgrep` outside the sandbox).
- [x] `cargo xtask spike check` builds every spike and runs `cargo deny` on it, as part of `cargo xtask ci` and the `deny` CI job (log, steps 7 and 9; the `deny` job's first run is PR #19's, pending at close-out).
- [x] `doctor`, `refs` and `spike` share one runner module, `doctor`'s remaining tests pass unchanged, and `cargo xtask doctor` still smoke-boots (log, step 3 and the re-verify on f1e8471).
- [x] `cargo xtask ci` passes (log, re-verify on 5826662; GitHub CI pending on PR #19).
- [x] §4.8's documents are updated (log, step 10; `review-docs`).

## 10. Open questions

None.
