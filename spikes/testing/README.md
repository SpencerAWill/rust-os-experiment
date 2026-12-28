# spikes/testing/

Status: Living (2026-12-06). Which of the `unsafe` policy's checks run on this Mac, and how a QEMU guest ends the machine with a pass or a fail, on aarch64 and riscv64. Serves [chunk 013](../../docs/chunks/013-test-strategy-unsafe-policy/spec.md) (spec §4.3, R4, R8) and [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5).

## When this applies

- You want to re-run the host checks (tests, clippy, Miri, Kani) behind the test strategy note.
- You want to see how a QEMU guest ends the machine with a pass or a fail on aarch64 and riscv64.

## Contents

- `Cargo.toml`: the package, a lint table (`unsafe_op_in_unsafe_fn` and clippy's `undocumented_unsafe_blocks` and `missing_safety_doc` denied), the features (`psci`, `finisher`, `srst` name the exit mechanism, `fail` withholds the marker and takes the failure exit) and the six runs.
- `Cargo.lock`: committed; no dependencies.
- `build.rs`: picks the linker script from the target and the `finisher` feature.
- `link-aarch64.ld`: aarch64 at `0x4020_0000`; one load segment with the 16 KiB stack inside it.
- `link-riscv64.ld`: riscv64 at `0x8020_0000`, where OpenSBI jumps (`srst` runs); same layout.
- `link-riscv64-nobios.ld`: riscv64 at `0x8000_0000`, the start of RAM (`finisher` runs, `-bios none`); same layout.
- `src/lib.rs`: `no_std` library; `#![deny(unsafe_code)]` at the root, `#[allow(unsafe_code)]` on `mmio` only, and `clippy::undocumented_unsafe_blocks` denied crate-wide.
- `src/ring.rs`: safe logic (a byte ring and a hex formatter), `#![forbid(unsafe_code)]`, with unit tests.
- `src/mmio.rs`: the one library module with `unsafe` (volatile byte and 32-bit registers), each block with a `// SAFETY:` comment, with a unit test. The booted `bin` writes the serial port through it.
- `src/main.rs`, `src/guest.rs`, `src/aarch64.rs`, `src/riscv64.rs`: the `bin`: entry code, the state read and the exit call. `unsafe` is confined as [ADR 0006](../../docs/adr/0006-test-strategy-and-unsafe-policy.md) rule 2 says: `deny(unsafe_code)` at the root of `main.rs` (which holds none), `#[allow(unsafe_code)]` on `guest` (serial output, `halt`, `entry_rust`) and the two arch modules (inline assembly, `global_asm!`); each block has a `SAFETY` comment. A scratch copy with an `unsafe` block added outside an allowed module fails `cargo clippy` with `usage of an unsafe block` (chunk log).

## How to run

```sh
cd spikes/testing
cargo test --lib                 # host unit tests
cargo clippy --lib --locked      # the lint gate
cargo +nightly-2026-11-12 miri test --lib   # needs the miri and rust-src components; see "Host checks" below
cargo xtask spike check          # from the repository root: builds and runs cargo deny
cargo xtask spike run testing    # from the repository root: the six QEMU exit runs
```

## What it showed

QEMU 11.1.3 on an Apple M4 Pro, TCG only, 2026-12-06. Commands and full output summaries are in the [chunk log](../../docs/chunks/013-test-strategy-unsafe-policy/log.toml).

| Run | QEMU arguments | Guest line | Runner |
|---|---|---|---|
| `aarch64-psci-ok` | `-M virt -cpu max -accel tcg` | `CurrentEL=1 psci_version=0x10001`, then `SPIKE DONE` | `ok` |
| `aarch64-psci-fail` | same | the line, no marker | `FAIL` |
| `riscv64-finisher-ok` | `-M virt -cpu rv64,h=false -bios none -accel tcg` | `mode=M mhartid=0`, then `SPIKE DONE` | `ok` |
| `riscv64-finisher-fail` | same | the line, no marker | `FAIL` |
| `riscv64-srst-ok` | `-M virt -cpu rv64,h=false -bios default -accel tcg` | OpenSBI v1.8.1 banner, `mode=S`, SRST probe = 1, `SPIKE DONE` | `ok` |
| `riscv64-srst-fail` | same | the line, no marker | `FAIL` |

- A failure run's `FAIL` comes in well under a second, not at the 20 s deadline: the machine ended on its own (the placeholder stub, which cannot exit, took its whole deadline). The runner's message says "within 20 s" for end of input too.
- aarch64: PSCI over `hvc` works for a guest entered at EL1 (version 1.1). `SYSTEM_OFF` has no status argument, so there is no failure code without semihosting; the fail run differs from the pass run only by the missing marker.
- riscv64 `-bios none`: the guest writes the test finisher a pass (`0x5555`) or a fail (`(1 << 16) | 0x3333`) word; the `-ok` run shows the guest read M-mode state, not that the pass exit works (its exit status was measured by hand, below). The exit call returns: QEMU stops the machine a moment after the write, so the guest can print a stray byte of `EXIT RETURNED` (a stray `E` usually follows the last line with `-serial stdio` on the finisher runs; log "stage 5 round 3 stray byte"); the runner is not affected, because the marker was already printed.
- riscv64 `-bios default`: OpenSBI v1.8.1 lists the `srst` extension and SRST shutdown ends the machine; reason 1 (system failure) is passed, whether OpenSBI turns it into a status is not observed. OpenSBI's own region table shows the finisher page (`0x10_0000`) as S/U read-write, so S-mode may reach it; not tried.
- Host checks: `cargo test --lib` (5 passed), clippy with `undocumented_unsafe_blocks` denied, and Miri (`nightly-2026-11-12`, 5 passed, no undefined behaviour, on commit f888575) pass on the lib. Miri needs the `miri` and `rust-src` components and builds its sysroot, which needs network access to crates.io; the sandbox blocks that, so run it with the `!` prefix. Kani is not installed (the sandbox blocks its install) and is unverified.
- The `-ok` runs show only that the marker was printed and the guest read the checked state (it withholds the marker with `state mismatch` otherwise); the runner stops QEMU at the marker, so they do not show that the pass exit works. The pass and fail exit statuses were measured by hand (chunk log, "step 6 QEMU exit status by hand" on older code, then "stage 5 hand exit statuses" on the current code with `-cpu rv64,h=false`; note §3.9).
- Not measured, so unverified: semihosting, `isa-debug-exit` and HVF (aarch64 only, not run).

## What the entry code does not set up

Do not copy the entry code without this list ([lesson spikes-2](../../docs/lessons/spikes.md)). Details are in the headers of `src/aarch64.rs` and `src/riscv64.rs`.

- One core or hart (no `-smp`); under `-bios none` every hart would enter `_start` on one stack.
- No MMU or caches, no exception or trap vectors (any exception or trap hangs), `.bss` not zeroed (QEMU's loader zero-fills it).
- FP is turned on before Rust runs (aarch64 `CPACR_EL1.FPEN`; riscv64 `FS` in `mstatus` or `sstatus`) and nothing else about FP; no EL2 or H extension setup (the H extension is off in every riscv64 run).
- No devicetree is read; serial and finisher addresses are fixed `virt` values.
