# spikes/

Status: Living (2026-12-06). Throwaway code that answers a research question by running it.

## When this applies

- A research chunk's plan has a spike step: code that settles a question faster than reading would (for example, whether QEMU with HVF exposes EL2 to a guest on this Mac).
- You want to re-run the experiment behind a research note.

## Contents

- `README.md`: this file. Each spike lives in its own `<topic>/` directory with a `README.md` (the question, how to run it, what it showed, and the research note or chunk it serves; `cargo xtask check-docs` requires it).
- [`entry-state/`](entry-state/README.md): the CPU state QEMU's `-kernel` leaves a bare ELF in on aarch64 and riscv64; the example spike (M0.4), and the one to copy for a new spike.
- [`privilege-model/`](privilege-model/README.md): the exokernel core in kernel mode versus virtualization mode on aarch64 and riscv64, six runs of four checks each (chunk 009, #3).
- [`boot-path/`](boot-path/README.md): the points ADR 0004 deferred to the boot path: the aarch64 EL2 handover and timer, and the riscv64 SBI timer, Sstc and a second hart; five runs (chunk 012, #4).
- [`testing/`](testing/README.md): which of the `unsafe` policy's host checks run on this Mac (tests, clippy lint, Miri, Kani) and how a QEMU guest exits with pass or fail (chunk 013, #5).
- [`capability-model/`](capability-model/README.md): a host model of capability derivation, stepped revocation, supplied kernel memory and fault routing, with exhaustive checks and a broken variant per property (chunk 014, #6; evidence for [ADR 0007](../docs/adr/0007-exokernel-interface.md)).
- [`crate-layout/`](crate-layout/README.md): a scratch workspace of the candidate crate layouts' shape, measuring `cargo test`, target selection, lint inheritance and feature unification with a `no_main` member (chunk 017, #8).
- [`interleavings/`](interleavings/README.md): a host model of the capability table and domain object with an explorer of core interleavings, checking ADR 0007's serialisation rules (chunk 030, #93).

## Layout

`<topic>` matches `[a-z0-9][a-z0-9-]*`. A spike with code has, in `spikes/<topic>/`:

- a `Cargo.toml` with one binary target, `license = "MIT OR Apache-2.0"` (it cannot inherit the workspace's, and `cargo deny` refuses a crate without one) and its runs (below);
- a committed `Cargo.lock` (builds use `--locked`);
- optionally a `rust-toolchain.toml`, a `.cargo/config.toml`, a `build.rs` and linker scripts. The build runs in the spike's directory, so these apply, and nothing the calling `cargo` set (toolchain, `RUSTFLAGS`) is passed on.

## Runs

A spike declares how it boots in `Cargo.toml`, one table per run. The format is internal to this repository and may change in any chunk.

```toml
[[package.metadata.spike.run]]
name = "riscv64-nobios"                    # [a-z0-9][a-z0-9-]*, unique
arch = "riscv64"                           # aarch64 or riscv64
qemu = ["-M", "virt", "-bios", "none"]     # flag, value, ...
marker = "SPIKE DONE"                      # success when the serial output has it
deadline_secs = 10                         # 1 to 300
features = ["nobios"]                      # optional: cargo features for this run's build
```

Runs with the same `arch` and `features` share one build. `qemu` takes only the flags in `QEMU_FLAGS` and the machine keys in `MACHINE_KEYS` ([`xtask/src/spike/metadata.rs`](../xtask/src/spike/metadata.rs), each with its reason), exactly one `-M` or `-machine`, any other flag at most once, and no value with `/`, `\` or `..`. Anything else is refused. That keeps [CONTRIBUTING's QEMU rules](../CONTRIBUTING.md#host-safety) 1 to 6 by construction. A new flag is a code change, with its reason.

## How to run

- `cargo xtask spike run <topic> [--arch aarch64|riscv64]` builds the spike, then boots each run with `-kernel` under its deadline. Each run's log goes to `target/spike/<topic>/<run>.log` and is printed after the run, then an `ok` or `FAIL` line. The command exits non-zero if any run failed.
- `cargo xtask spike check` builds every spike for each of its builds and runs `cargo deny` on it. Nothing is booted. `cargo xtask ci` and the CI `deny` job run it.

In an agent session (the sandbox):

- **Toolchain:** a spike whose toolchain is not installed fails with the command to install it, and nothing is installed for you. Run it with `!`, which runs outside the sandbox: `! (cd spikes/<topic> && rustup toolchain install)`.
- **Dependencies:** a spike with dependencies needs them fetched outside the sandbox on a cold cache, `! (cd spikes/<topic> && cargo fetch)` ([lesson tooling-18](../docs/lessons/tooling.md); not run, no spike has dependencies yet).
- **Leftover QEMU:** the sweep cannot list processes inside the sandbox, so it warns and kills nothing. To kill leftovers, run `! cargo xtask spike run <topic>` or `! cargo xtask doctor`.

## Rules

- Spike code is never built on. Kernel code starts from an accepted ADR, not from a spike.
- A spike may use `unsafe` and nightly features if the question needs them: they are exempt from the confinement and lint rules of [ADR 0006](../docs/adr/0006-test-strategy-and-unsafe-policy.md), which kernel code follows (a spike may follow them as a trial, as `testing/` does). It is not a workspace member (the root `Cargo.toml` excludes `spikes`), and clippy and rustfmt do not check it. `spike check` builds it, without running it, in `cargo xtask ci`.
- Its result is logged with the command and its output in the chunk's `log.md`, and cited from the research note.
- The chunk's spec says whether the spike is kept after the chunk (to re-run it) or deleted.
- No code copied from other projects ([ADR 0001](../docs/adr/0001-licence-and-originality.md)).
