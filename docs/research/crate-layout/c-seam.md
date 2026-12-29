# Crate and workspace layout: C. The seam

Status: Reference: not a decision (2026-12-13). A part of [the crate and workspace layout note](README.md); the decision is [ADR 0010](../../adr/0010-crate-and-workspace-layout.md).

Where host-testable logic ends and hardware access begins, per architecture: traits, a crate per architecture, or `cfg` inside one crate, compared by what a host test can reach through each. Crate names are [Part B](b-units.md)'s working names (`abi`, `kernel`, `hw`, `kernel-image`). The measurements are the spike [`spikes/crate-layout/`](../../../spikes/crate-layout/README.md), scratch copies of it and one scratch workspace, each in [this chunk's log](../../chunks/017-crate-workspace-layout/log.toml), cited by the entry's first words. The options are recorded here; ADR 0010 chooses.

## C.1 What was read

- [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md), re-read in full: decision 6 (host tests of "the architecture-independent core ... and the confined `unsafe` modules, against stand-ins for devices", the booted `no_main` binary kept out), decision 7 (Miri on the confined modules' host tests; "Miri rejects inline assembly, so the assembly is tested only under QEMU"), decisions 9 to 11 (headless QEMU boots per architecture), and the consequence "Dear: adding a seam between logic and hardware to code written without one".
- [testing-and-unsafe §2.1](../testing-and-unsafe/2-host-tests-and-tools.md#21-which-kernel-logic-can-run-on-the-host) (which logic can run on the host, and "Where the seam goes is a crate-layout question"), [§2.2](../testing-and-unsafe/2-host-tests-and-tools.md#22-no_std-crates-under-a-std-test-harness) and [§2.4](../testing-and-unsafe/2-host-tests-and-tools.md#24-miri).
- This note's [A.2 and A.3](a-practice.md#a3-what-each-division-costs-or-buys) "Per-architecture code", [B.3 and B.4](b-units.md#b4-dependency-direction) (the crates and their dependency direction), [E.3](e-workspace.md#e3-the-mechanisms-one-row-each) and [E.5](e-workspace.md#e5-what-cargo-xtask-test-clippy-doc-and-deny-do-with-a-no_main-member).
- The spike's log entries "RESULT item 1", "RESULT item 2", "surprise item 2", "RESULT item 4", "RESULT item 5", "RESULT `unsafe_code`", "RESULT `missing_safety_doc`" and "surprise builder: with `unsafe_code = "deny"` inherited". The spike's `hw` holds no assembly and no `cfg(target_arch)`, so those entries do not measure the seam itself; a scratch workspace does (log "RESULT step 8 seam", expectations in "EXPECT step 8 seam").
- GitHub's runner reference, for the CI host's architecture ([GitHub-hosted runners][gh-runners], read 2026-12-13, unversioned; log "step 8 fetch").

## C.2 Two questions, not one

The three shapes the question names answer two different things (*reasoning*):

1. **How `kernel` reaches hardware.** [B.4](b-units.md#b4-dependency-direction) has `hw` depend on `kernel`, not the reverse, so `kernel` cannot call `hw` by name. What is left is a **trait** (or a set of them) that `kernel` defines for what its logic needs from hardware, which `hw` implements and `kernel-image` instantiates. A host test then passes a fake. If the direction were reversed (`kernel` calling `hw`'s functions directly, as Asterinas's kernel crates call OSTD, [A.2](a-practice.md#a2-how-each-divides-into-crates)), `kernel`'s host tests would link `hw`'s host build, and what they reach would be whatever `hw` compiles for the host.
2. **Where each architecture's implementation lives.** Modules of `hw` chosen by `cfg` (Asterinas's `ostd`, Redox, Hubris's `kern`), or one crate per architecture (Tock's `arch/*`, Theseus's suffixed crates), as [A.3](a-practice.md#a3-what-each-division-costs-or-buys) "Per-architecture code" records.

The first decides what `kernel`'s host tests reach; the second decides what `hw`'s host tests, clippy runs and Miri runs reach.

## C.3 The `cfg` gate decides what a host test sees

Measured here (log "RESULT step 8 seam"), on a scratch workspace with `kernel` (`forbid`, a `Clock` trait and a function generic over it), `hw` (`deny`, one allowed module per architecture holding inline assembly, a host stand-in) and `hw-a64` (a per-architecture crate):

- **`target_os` separates host from bare metal; `target_arch` does not.** `rustc --print cfg` gives `target_os="none"` for all three core triples, and `target_arch="aarch64"` with `target_os="macos"` for the development host. For `x86_64-unknown-linux-gnu` it gives `target_arch="x86_64"`, `target_os="linux"`; CI runs on `ubuntu-latest` ([`.github/workflows/ci.yml`](../../../.github/workflows/ci.yml)), which GitHub lists as x64 ([GitHub-hosted runners][gh-runners]).
- **An architecture gate alone leaks into host tests.** A module gated only `cfg(target_arch = "aarch64")` holding `asm!` compiled into the host build on this machine, and its host test ran and passed under `cargo test`. Under `cargo +nightly-2026-11-12 miri test` the same test failed with "unsupported operation: inline assembly is not supported". Regated `cfg(all(target_os = "none", target_arch = "aarch64"))`, the module left the host build, `cargo test -p hw` ran only the stand-in's test, and `miri test -p hw` passed. By the cfg printed above, the same would happen to an `x86_64`-gated module on CI's x86_64 runner (*reasoning*; not run on a runner).
- **The same holds for a per-architecture crate.** As a dependency under `[target.'cfg(target_arch = "aarch64")'.dependencies]`, `hw-a64` appeared in `cargo tree -p hw` on the host; under `cfg(all(target_os = "none", target_arch = "aarch64"))` it did not, and it did for `--target aarch64-unknown-none-softfloat`.
- **Each core triple builds its own module.** `cargo build -p hw --target <triple>` and `cargo clippy -p hw --target <triple> -- -D warnings` finished on all three; `llvm-nm` on each library showed only that architecture's function (and the aarch64-only `loose` one on aarch64). The host build held the stand-in's `Clock` implementation and none of the gated modules.
- **A trait seam is host-testable from a `forbid` crate.** `kernel`'s test passed a fake `Clock` to the generic function and passed; `hw`'s host stand-in implemented the same trait and its test passed under `cargo test` and Miri.

Hubris draws the line the same way: its `kern` picks its `host` architecture module when `target_os` is not `none` ([A.2](a-practice.md#a2-how-each-divides-into-crates)). *Reasoning:* on this project's hosts, one of the three architectures is always the host's own (aarch64 locally, x86_64 in CI), so a gate that omits `target_os = "none"` puts that architecture's assembly into the host test run, and ADR 0006 decision 7's Miri run on `hw` then fails on it.

## C.4 The three shapes compared by what a host test reaches

*Reasoning* in every cell, from C.3 and the entries cited.

| Shape | What a host test reaches | What it does not reach | Cost |
|---|---|---|---|
| **Traits** defined in `kernel`, implemented in `hw` | All of `kernel`'s logic, driven by fakes (C.3, `fake_clock`); `hw`'s host stand-in, if it has one, under `cargo test` and Miri | The real implementations of the trait | A trait for each hardware service `kernel` uses; generic or `dyn` calls. Needed in any case under B.4's direction (C.2) |
| **`cfg` modules in one `hw`**, gated `all(target_os = "none", target_arch = …)`, plus a stand-in gated `not(target_os = "none")` | `hw`'s architecture-independent confined modules against local variables in place of devices, as the spike's `mmio` test does with a local `u32` ([`hw/src/lib.rs`](../../../spikes/crate-layout/hw/src/lib.rs), `reads_a_live_value`; it passes, log "RESULT item 5"), under `cargo test` and Miri; the stand-in | Every per-architecture module: on the host it is configured out; under `--target` it is compiled and linted but not run (C.3) | One crate and one `deny` root; every architecture's code in it, chosen by attributes (the Asterinas cost [A.3](a-practice.md#a3-what-each-division-costs-or-buys) names) |
| **A crate per architecture** (`hw-x86_64`, `hw-aarch64`, `hw-riscv64`) as target-specific dependencies of `hw` or `kernel-image` | The same as the `cfg` modules: the per-architecture crate leaves the host build only under the same `target_os` gate (C.3) | The same | Three more manifests and `deny` roots; the gate moves from a source attribute to a `[target.'cfg(…)'.dependencies]` table; each crate needs its own `-p --target` clippy invocation, since `--target` is per invocation (log "RESULT item 2", "surprise item 2") |

So the two placements of per-architecture code reach exactly the same in a host test; they differ in manifests, lint roots and where the gate is written. What a host test reaches is decided by the trait seam (C.2, first question) and by putting architecture-independent confined code in modules that are not gated by architecture.

Three measured constraints hold whatever the shape:

- **The binary stays out of host commands.** A `no_main` binary with a `#[panic_handler]` fails `cargo test --workspace`, nextest and `clippy --tests` with E0152 (log "RESULT item 1"); so `kernel-image`, which owns the entry and the panic handler (B.3), is reached only by `--target` builds and QEMU, and any logic in it is not host-tested. *Reasoning:* the binary should hold wiring only.
- **Architecture is not a Cargo feature.** Features unify across the packages of one invocation (log "RESULT item 4"), and `cargo xtask test` passes `--all-features` (E.5), so a feature-selected architecture module would be on for every host test. Target `cfg` is per invocation and set by `--target` (log "RESULT item 2").
- **A test that needs `unsafe` sits inside the allowed module.** With `deny` at the root, a test using `unsafe` outside the module carrying the `allow` fails to compile (log "surprise builder: with `unsafe_code = "deny"` inherited"); the spike's `mmio` tests sit in `mmio`.

## C.5 Per architecture

What a host test reaches, what a bare-metal build checks without running, and what needs QEMU, under the shape C.6 recommends (traits in `kernel`, per-architecture modules of `hw` gated with `target_os = "none"`, a host stand-in). The three rows are the same by construction: the gate does not depend on which architecture is the host's (C.3).

| Architecture | Host test reaches (`cargo test`, Miri) | Built and linted, not run (`-p <crate> --target`) | Needs QEMU (ADR 0006 decisions 7, 9 to 11) |
|---|---|---|---|
| **x86_64** (`x86_64-unknown-none`) | `kernel`'s logic through fakes; `abi`; `hw`'s architecture-independent confined modules and stand-in. None of `hw::x86_64`, although CI's host is x86_64 (C.3) | `hw`'s x86_64 module, `kernel-image` for the triple (log "RESULT item 2"; log "RESULT step 8 seam") | The assembly, trap entry, context switch, page-table register loads, real device registers, the entry and boot on `q35` with Limine (ADR 0006 decision 11) |
| **aarch64** (`aarch64-unknown-none-softfloat`) | The same. None of `hw::aarch64`, although the development host is aarch64: measured, a module gated by `target_arch` alone ran in host tests and failed Miri, and with `target_os = "none"` it did not (C.3) | `hw`'s aarch64 module, `kernel-image` for the triple (same entries) | The same, on `virt` with `-kernel` (decision 11) |
| **riscv64** (`riscv64imac-unknown-none-elf`) | The same. Neither host is riscv64, so `hw::riscv64` is out of host builds under either gate (C.3: the riscv64 module appeared only in the riscv64 build) | `hw`'s riscv64 module, `kernel-image` for the triple (same entries) | The same, on `virt` with OpenSBI and `-kernel` (decision 11) |

Bare-metal builds of a module for the wrong architecture are not prevented by Cargo: a `no_main` binary with no architecture code builds for any bare-metal triple (log "surprise item 2"). With `hw`'s modules gated by `target_arch`, building for the wrong triple compiles the other module, not the wrong one; the binding of crate to triple is `xtask`'s table ([E.4](e-workspace.md#e4-where-the-target-list-is-declared)).

## C.6 Recommendation

*Reasoning*, not a decision; ADR 0010 chooses.

- **Traits in `kernel`** for each hardware service its logic uses, implemented by `hw` and wired by `kernel-image`. Under B.4's direction it is the only way `kernel` reaches hardware, and it is what lets every line of `kernel` be host-tested with fakes; ADR 0006's consequences name a seam added later as the dear change.
- **Per-architecture code as modules of `hw`**, each gated `cfg(all(target_os = "none", target_arch = "…"))` and each its own allowed module, plus a host stand-in gated `cfg(not(target_os = "none"))`. It reaches the same as a crate per architecture (C.4) with one manifest and one `deny` root instead of four; adding an architecture adds a module in `hw` and one in `kernel-image`'s `entry`, each with one `mod` line in its parent, and changes no existing module's code. A crate per architecture remains the move if one architecture's code grows large enough to want its own lint root or owner; the gate then moves to the dependency table unchanged (C.3).
- **Architecture-independent confined code** (access through a pointer the caller supplies, such as the spike's `mmio`) stays in modules of `hw` that are not gated by architecture, so `cargo test` and Miri run on it, as ADR 0006 decisions 6 and 7 ask.
- **The gate includes `target_os = "none"`** wherever architecture selects code or a dependency for the core's and the guests' triples (`loader`: [G.5](g-fit-and-m2.md#g5-rules-for-adding-a-crate) rule 6), so that neither the aarch64 development host nor the x86_64 CI host pulls its own architecture's assembly into host tests or Miri.

## C.7 What this part leaves open

- Which traits `kernel` defines: M3's, with the code that needs them. This part fixes only that the seam is a trait set in `kernel`.
- Whether `kernel-image`'s entry is per-architecture modules of one crate (assumed above) or split: ADR 0010, with Part D's lint shape.
- *Unverified:* the x86_64 leak on a CI runner (inferred from `--print cfg` and GitHub's table, not run there); a trait seam's cost in code size or speed on the targets (not measured, no benchmark); host stand-ins for devices richer than a `u32` (the scratch stand-in implements one method).

## C.8 Architecture mechanisms relied on

None. This part relies on no instruction, register or manual section of x86_64, aarch64 or riscv64. The scratch assembly was a `nop` used only to have an `asm!` to configure in or out; the cfg values are rustc's output (log "RESULT step 8 seam"); the machines and boot paths in C.5 are quoted from ADR 0006 decision 11; the triples are ADR 0005 decision 6's.

[gh-runners]: https://docs.github.com/en/actions/reference/runners/github-hosted-runners
