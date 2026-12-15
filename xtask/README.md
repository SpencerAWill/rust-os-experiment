# xtask/

Status: Living (2026-12-15). The task runner: `cargo xtask <command>` is the single entry point for CI and local runs.

## When this applies

- You run a check.
- You change a command, or a check that CI runs.

## Contents

- `Cargo.toml`: the `xtask` package (not published).
- `src/`: `main.rs` parses the command line and holds the `ci` steps; `cmd.rs` runs external tools; `check_docs.rs` (and `check_docs/`), `check_workflows.rs` and `guard_push.rs` are the checks ported from `rust-engine-experiment`, and `check_settings.rs` (M0.3) checks the agent settings; `doctor.rs` (and `doctor/`) and `refs.rs` check and set up the host; `qemu.rs` (M0.4) is the QEMU runner `doctor`, `refs` and `spike` share (deadline, kill guard, log, leftover sweep); `metrics.rs` (010) prints the per-chunk metrics table; `tokens.rs` (011) sums a chunk's tokens from the Claude Code session logs by role and model; `spike.rs` (and `spike/`) builds and boots spikes; `image.rs` (020) builds the kernel image for an architecture and boots it under QEMU (`build`, `run`); `targets.rs` holds the crate-to-triple table and `Arch`.

## Commands

Every command rejects flags it does not know, and prints an install hint when a tool it needs is missing.

| Command | What it does |
|---|---|
| `ci [--quick]` | Every check CI gates on, in order. `--quick`: fmt check, clippy and tests only |
| `fmt [--check]`, `clippy`, `doc` | Formatting, clippy with warnings denied, docs without warnings. `clippy` runs on the host, then once per bare-metal triple over the crates built for it; the crate-to-triple table is `xtask/src/targets.rs`, and `kernel-image` (`no_main`) is excluded from the host runs |
| `test [--release] [--include-ignored]` | nextest plus doctests |
| `deny` | `cargo deny --locked` twice: `deny.toml` (licences, advisories, sources, the `wrappers` bans) over everything, and `deny-core.toml` (`check bans`: the allowlist of the four core crates) over the workspace without `xtask`; `--locked` makes a stale lockfile fail |
| `typos` | Spell-check |
| `check-workflows` | Every GitHub Action pinned to a commit hash, read-only token permissions (a `write` scope only for a job in `WRITE_ALLOWLIST`), no persisted checkout credentials, no `pull_request_target` |
| `check-settings` | `.claude/settings.json` keeps the required deny rules, sandbox switches, read and credential denies, and relaxes the sandbox only by allowlisted entries (`EXCLUDED_ALLOWLIST`, `WRITE_PATH_ALLOWLIST`, `DOMAIN_ALLOWLIST`, `MACH_LOOKUP_ALLOWLIST`), each with a reason; pins the push-guard hook and refuses keys outside its key set; reads only that file |
| `check-unsafe` | Each member's lint attributes (`forbid` in `xtask`, `abi`, `kernel`; the three `deny` attributes in `hw` and `kernel-image`) and every `unsafe_code` attribute against the approved list in `xtask/src/check_unsafe.rs`; parses the sources with `syn` |
| `check-docs` | Required READMEs and their Contents, relative links and anchors, lesson and rule files, skill trials, the length of `AGENTS.md` (the conventions are in [docs/README.md](../docs/README.md#conventions)) |
| `doctor` | Checks the toolchain, host tools, QEMU version, firmware and accelerator, smoke-boots each architecture's firmware (logs in `target/doctor/`), and reports the reference library; non-zero exit on any `FAIL` line |
| `refs [--fetch]` | The reference library's state per entry (offline); `--fetch` downloads missing or changed entries over https, checks each SHA-256 and writes their text ([reference/README.md](../reference/README.md)) |
| `metrics [--fetch]` | One row per chunk folder: review counts from the `## Metrics` block of `log.md` and stage times from commit timestamps, `-` where not recorded, and `tok-main`, `tok-agents` token totals (input + output + cache create) from the block's `[tokens]` tables; `--fetch` fetches `origin main` and each merged chunk's `pull/<n>/head` ref, otherwise offline and read-only |
| `tokens <NNN> [--branch <name>] [--logs <dir>]` | Sums a chunk's tokens (input, output, cache read, cache create) from the Claude Code session logs by role (`main` or the subagent's type) and model, and prints `[tokens."<role>"."<model>"]` TOML for the `## Metrics` block; the chunk's branch comes from the spec's `**Issue:**` line (`chunk/<issue>-`), `--branch` names it exactly, `--logs` names the logs directory (default `~/.claude/projects/<main checkout>`); a snapshot of the logs at the time it runs; reads only `*.jsonl` and `*.meta.json`, the spec and git |
| `spike run <topic> [--arch aarch64\|riscv64]` | Builds `spikes/<topic>/` in its own directory and toolchain, boots each run its `Cargo.toml` declares under QEMU with a deadline (logs in `target/spike/<topic>/`); non-zero exit if a run did not print its marker ([spikes/README.md](../spikes/README.md)) |
| `spike check` | Checks every spike's run metadata, builds it and runs `cargo deny` on it; boots nothing. Run by `ci` after `deny` |
| `build --arch <x86_64\|aarch64\|riscv64>` | Builds `kernel-image` for the architecture's bare-metal triple with its link script (`crates/kernel-image/link/<arch>.ld`) through `cargo rustc`, in a cleaned environment (the variables the spike builds clear: `spike::compile`'s `REMOVED` and `REMOVED_PREFIXES`) with `--locked`, taking the ELF's path from cargo's JSON messages, and prints it. All three architectures have an image; the `x86_64` build also passes `-C relocation-model=static` (rustc links `x86_64-unknown-none` as a static PIE by default) |
| `run --arch <arch> [--panic]` | Builds, then boots the image under QEMU `virt` (x86_64: `q35` through Limine, see below; riscv64: OpenSBI; aarch64: `-M virt,gic-version=3 -cpu cortex-a72`, no firmware, `-kernel` loads the ELF), under the host-safety limits (256M, no NIC, no drives (x86_64: only the one read-only staged volume), a 20 s deadline, the child killed on every path), the serial output in `target/run/<arch>.log`. Exits 0 only if the last line of the banner (`image at 0x80200000` on riscv64, `image at 0x40200000` on aarch64, `image at 0xffffffff80200000` on x86_64) appears; with `--panic` the image panics on purpose (feature `boot-panic`) and the exit is 0 only if `panicked at crates/kernel-image/src/<file>.rs:<line>:` was printed |
| `fetch-limine` | The only command of the build and run path that uses the network, run once per clone and outside the sandbox (the release asset redirects to a host the sandbox does not allow): downloads Limine v12.11.2's `limine-binary.tar.gz` to `target/limine/`, checks its SHA-256 against the pin in `xtask/src/limine.rs` (trust on first use; the `.sig` is not checked), and extracts only `BOOTX64.EFI` with the host `tar`. `build`, `run`, `test` and `ci` never call it |
| `guard-push` | The push guard behind `.claude/hooks/guard-push.sh`; reads a hook's JSON on stdin; also refuses `--exec`, `--receive-pack`, `--repo`, `--recurse-submodules` (any abbreviation) and a repository other than `origin` |

On `x86_64` there is no `-kernel` path: `run` stages the read-only volume `target/run/x86_64-esp/` (`EFI/BOOT/BOOTX64.EFI`, `EFI/BOOT/limine.conf`, `kernel`, nothing else) from the pinned Limine binary, and boots it under `-M q35 -cpu qemu64 -smp 1` with `edk2-x86_64-code.fd` as read-only pflash and the volume as `-drive format=raw,if=virtio,readonly=on,file=fat:<dir>`, with no `-bios`, `-device`, `-accel`, `-serial` or `-kernel`. This amends [chunk 020](../docs/chunks/020-xtask-build-run-riscv64-boot/spec.md) §4.5 for this row only ("no drives"): one read-only host directory under `target/` and one read-only firmware file are shared; the deadline, the kill guard and `COMMON` hold. `fetch-limine` refuses a symlinked `target/` or `target/limine/` and an archive member that is not a regular file. `run` never uses the network; if `target/limine/BOOTX64.EFI` is missing, or `target/limine/limine-binary.tar.gz` is missing or no longer has the pinned digest, it says to run `! cargo xtask fetch-limine`. It also refuses a firmware or volume path that is not UTF-8 or contains `,` or `:` (QEMU's `-drive` syntax cannot carry them).
