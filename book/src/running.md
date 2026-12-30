# Running and checking it

Status: Living (2026-12-30)

## What this is

How to see the system run and how it is tested. Everything goes through `cargo xtask`, and the only output of a boot is the serial log.

## The idea

There is no screen and no shell, so a test is a boot that must print a particular line before a timeout. The same log you read by hand is what CI reads. That keeps the check honest: the evidence is output the code produced.

## How it works

```mermaid
flowchart TD
  A[cargo xtask run] --> B[Build image]
  B --> C[QEMU boots it]
  C --> D[Log in target/run]
  D --> E[Marker line found]
```

Commands, from the repository root:

| Command | Does |
|---|---|
| `cargo xtask run --arch riscv64` | boots the image under QEMU and writes `target/run/riscv64.log` |
| `... --release` | builds and boots the release-profile (optimized) image; combines with the flags below |
| `... --panic` | the image panics on purpose after its banner, and the run expects the panic message |
| `... --fault` | adds a deliberate fault and expects a trap report |
| `... --paging` | x86_64 and aarch64: runs the memory sequence |
| `... --entry` | drops to user mode and makes two calls into the core; riscv64 expects `entry: all checks passed`, x86_64 and aarch64 expect the user program's fault report |
| `... --hext [--no-h]` | riscv64 only: reads `hstatus` and `hgatp` in S-mode and expects `hext: present`; with `--no-h` the core has no H extension and the run expects an illegal-instruction trap at the probe's address |
| `... --repeat <N>` | builds once and boots the image `N` times (1 to 100; plain run only), then prints `repeat <arch>: <passed>/<N> boots passed`; failed boots keep their log as `target/run/<arch>-fail-<i>.log` |
| `cargo xtask test` | host tests and doctests |
| `cargo xtask ci` | every check CI gates on |
| `cargo xtask book` | builds this book into `target/book/` |

`cargo xtask doctor` checks that the host has the tools and firmware, and smoke-boots each architecture. `coverage`, `mutants`, `zizmor` and `install-hooks` are described in `xtask/README.md`.

CI's `boot` job runs each of its boots (plain, `--panic`, `--fault`, `--entry`, and `--paging` on x86_64 and aarch64) twice, with the dev image and with the release image. Integer overflow checks are on in both profiles: arithmetic on addresses and sizes next to `unsafe` code must panic, not wrap. The cost is at least a branch per checked operation (more for multiplication), unmeasured; the setting is revisited when a benchmark shows a cost. Code that wants wrapping says so (`wrapping_*`, `overflowing_*`, `Wrapping`). `xtask` drops every `CARGO_PROFILE_*` variable from the image build, so such a variable in the shell does not change the booted image; a cargo config file still can.

## Terms

| Term | Meaning |
|---|---|
| QEMU | the emulator that runs the image |
| Marker | the log line a test waits for |
| xtask | the repository's own command runner |

## Where it is in the code

| Path | Holds |
|---|---|
| `xtask/README.md` | every command |
| `xtask/src/` | the runner and the checks |

## Governing documents

- [ADR 0006: test strategy and unsafe policy](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0006-test-strategy-and-unsafe-policy.md)
- [ADR 0005: boot path and toolchain](https://github.com/SpencerAWill/rust-os-experiment/blob/main/docs/adr/0005-boot-path-and-toolchain.md)
- [xtask/README.md](https://github.com/SpencerAWill/rust-os-experiment/blob/main/xtask/README.md)
