# Testing and `unsafe`: 2. Host tests and verification tools

Status: Draft (2026-12-06). Reference: not a decision. A part of [the testing and `unsafe` note](README.md).

## 2. Host tests and verification tools

Measured here at commit `e99b34b9` with `rustc 1.100.0`, `cargo 1.100.0`, `cargo-nextest 0.9.151` and Miri on `nightly-2026-11-12` (`miri 0.1.0 (3ef0c22cdb 2026-11-11)`), unless an entry says otherwise; log entries named "step 4 ...".

### 2.1 Which kernel logic can run on the host

*Reasoning*, from [goals-and-hardware §5](../goals-and-hardware/5-measuring-and-verifying.md) ("Keeping the core small and testable on the host"): seL4 reached the hardware through a short list of machine-interface functions and checked the rest of its design against a simulated platform (seL4 2009, §2.2, §4.4, as cited there). The analogue here is the core's architecture-independent logic, written with no hardware access:

| Logic | Host-testable? | Why |
|---|---|---|
| Capability tables, derivation and revocation bookkeeping | yes | plain data structures; [goals-and-hardware §6](../goals-and-hardware/6-room-to-experiment.md#6-room-to-experiment), "Bounded, restartable revocation", already proposes a host-only model of it with property tests ("Cheap test") |
| Resource accounting (frames, quotas) | yes | arithmetic over tables; the frames themselves are not touched |
| Scheduling decisions (which domain runs next) | yes | a function from state to choice; the context switch that acts on it is not |
| Parsing what boot code hands over (memory map, devicetree) | yes, from a byte slice | the bytes can be a fixture; reading them from physical memory is the `unsafe` part of §1.1 |
| Page-table *encoding* (entry bits from a mapping request) | yes, as values | writing the entry into live tables and the TLB maintenance after it are not |
| Inline assembly, system registers, MMIO, context switch, trap entry | no | they need the target CPU or a device; under QEMU only (§1.1). Miri rejects inline assembly (§2.4) |

The spike follows this split on a small scale: its safe `ring` module and its confined `mmio` module are host-tested, while the entry and exit code stays in the booted `bin` ([spikes/testing README](../../../spikes/testing/README.md), "Contents").

*Reasoning:* the split is only as wide as the interface between the two halves allows: logic that reads a system register in the middle of a decision cannot be host-tested without a seam. Where the seam goes is a crate-layout question, #8's.

### 2.2 `no_std` crates under a `std` test harness

- `rustc --test` builds the crate as an executable linked with `libtest`, "the test harness that is part of the standard library", sets `cfg(test)`, and requires the `unwind` panic strategy because "all tests run in the same process" ([rustc book, "Tests"](https://doc.rust-lang.org/rustc/tests/index.html), read 2026-12-06). Custom test harnesses are nightly-only (same page, "Custom test frameworks").
- A crate that is `#![no_std]` with no `cfg_attr` still runs its unit tests this way: the spike's library is `no_std` and `cargo test --lib` passes 4 tests (5 after the stage 5 fix, log "stage 5 fix round 1"; measured here, log "step 4 host harness re-run"; first run in log "lint first"). Its `mmio` test points the register at a local variable instead of a device, which is how a confined `unsafe` module gets a host test.
- **The `bin` pitfall.** In the same package, `cargo test --tests` fails with ``error[E0152]: found duplicate lang item `panic_impl` `` while compiling the `no_std`/`no_main` `bin` as a test (measured here, log "step 4 host harness re-run"; first logged in the entry "lesson? A `bin` that is `no_std`/`no_main`"); `cargo clippy --tests` fails the same way (same entry). `rustc --explain E0152`: "Lang items are already implemented in the standard library" (log "step 4 `rustc --explain E0152`"). *Reasoning:* built as a test, the `bin` links `libtest` and so `std`, whose panic handler clashes with the `bin`'s own `#[panic_handler]`. The spike works around it by running host checks with `--lib`; a kernel's booted binary in its own package, with the logic in libraries, avoids it (#8's layout).
- Doctests: `cargo test --doc` on the spike runs 0 tests (it has none) and passes (log "step 4 host harness re-run").

### 2.3 What `cargo xtask test` and `cargo xtask ci` run today

- `cargo xtask test` runs `cargo nextest run --workspace --all-features`, then `cargo test --doc --workspace --all-features` when any workspace member has a library target, and otherwise prints that it skips doctests ([`xtask/src/main.rs`](../../../xtask/src/main.rs), `run_tests`, at `e99b34b9`; log "step 4 sources read"). Doctests are separate because nextest says "Doctests are currently not supported because of limitations in stable Rust" and to run them "in a separate step with `cargo test --doc`" ([nextest, "Running tests"](https://nexte.st/docs/running/), read 2026-12-06). Nextest runs "each test in a separate process" ([nextest, "Why process-per-test"](https://nexte.st/docs/design/why-process-per-test/), read 2026-12-06).
- `cargo xtask ci` runs the tests twice (debug, then `--release` with ignored tests included), then docs, the policy checks, `typos`, `cargo deny` and `cargo xtask spike check` (`xtask/src/main.rs`, `ci_steps`, same commit).
- The workspace has one member, `xtask`, and excludes `spikes` ([`Cargo.toml`](../../../Cargo.toml)), so no spike's tests run under `cargo xtask test`. `cargo xtask spike check` checks each spike's metadata and toolchain, builds each variant and runs `cargo deny`; it runs no tests ([`xtask/src/spike.rs`](../../../xtask/src/spike.rs), `check_with`, same commit). So the spike's host checks run only by hand (log "step 4 host harness re-run").
- The workspace lint table already denies `clippy::undocumented_unsafe_blocks` ([`Cargo.toml`](../../../Cargo.toml), `[workspace.lints.clippy]`), so a kernel crate that inherits `[workspace.lints]` gets that lint; §1.4 covers what inheriting means for `unsafe_code`.

*Reasoning:* a kernel library crate added as a workspace member would be picked up by `cargo xtask test` and clippy with no `xtask` change, as long as it builds for the host; a `no_main` binary member would hit §2.2's pitfall under `--all-targets` (clippy) and nextest, so how the booted binary is kept out of host test runs is for #8 and M2's tooling chunk. Not tried: no kernel crate exists.

### 2.4 Miri

What it claims ([Miri README at master, head `0b704928`](https://github.com/rust-lang/miri/blob/0b704928bf099580349dffceae7866a4b18c9bd3/README.md), read 2026-12-06; also [dev-environment §4](../dev-environment.md#miri-kani-and-loom)): an undefined-behaviour detector that "does not catch every violation of the Rust specification" and "tests one of many possible executions of your program"; it has "no access to most platform-specific APIs or FFI"; its weak-memory emulation "is not complete", and it points to `loom` for complicated atomic code; `-Zmiri-many-seeds` repeats a run over seeds `0..64` by default; `cargo miri test` runs the project's tests and takes the same flags as `cargo test`; installed as the nightly `miri` component.

What ran here:

| Run | Result | Source |
|---|---|---|
| spike library, `cargo +nightly-2026-11-12 miri test --lib` | 4 passed, no undefined behaviour, including the `unsafe` `mmio` test (5 passed after the stage 5 fix added the `WordReg` test: log "stage 5 Miri re-run") | measured here, log "Miri ran" (on the library of commit `e035717c`, unchanged in `ac7ea934`) and log "step 4 Miri in the sandbox" (at `e99b34b9`) |
| a test calling `asm!("nop")` | `error: unsupported operation: inline assembly is not supported` (plain `cargo test` passes) | measured here, log "step 4 Miri limits", (1) |
| a test whose `write_volatile` goes one byte past a `[u8; 4]` | Miri: `Undefined Behavior: memory access failed ... at or beyond the end of the allocation`; plain `cargo test` passes it | measured here, same entry, (2) |

Setting up: the first run installs the `miri` and `rust-src` components and builds a sysroot, which needs crates.io; the sandbox blocks that, so the maintainer ran it outside (log "Miri ran"; earlier attempt in log "dead-end Miri"). Once the sysroot exists, later runs work inside the sandbox (log "step 4 Miri in the sandbox"; "surprise step 4 Miri runs inside the sandbox").

Limits for a kernel, *reasoning* from the rows above: Miri checks host-runnable code only, so it covers §2.1's "yes" rows and the confined modules' host tests (which use stand-ins for devices), not the code that touches hardware; any path through inline assembly stops the run. A test that passes under `cargo test` can still contain undefined behaviour that Miri reports, which is the case for running it on `unsafe` modules. It needs nightly, which the policy allows for host-side tools only; the pinned date here is `nightly-2026-11-12` (log "Miri ran").

### 2.5 Kani

Unverified here: `cargo-kani` is not installed and its install was refused by the sandbox (`deny network-outbound index.crates.io:443`) (log "dead-end Kani"; re-checked in log "step 4 Kani re-checked"). Nothing below was run.

What Kani's own documentation claims (read 2026-12-06):

- It "uses model checking to analyze Rust programs", checks undefined behaviour, panics, arithmetic overflows and custom assertions or contracts, and "will either prove the property, disprove the property (with a counterexample), or may run out of resources"; proof harnesses "are similar to test harnesses, especially property-based test harnesses"; it "releases every month" and follows a recent nightly ([Kani book, "Getting started"](https://model-checking.github.io/kani/)). Latest release `kani-0.68.0`, 2026-09-16 (log "step 4 Kani re-checked").
- Limits ([Kani book, "Rust feature support"](https://model-checking.github.io/kani/rust-feature-support.html)): "Kani does not support assembly code for now"; "Concurrent features are currently out of scope", and on concurrent code Kani "compiles as if it was sequential code"; data races are not checked; it does not detect dereferencing unaligned raw pointers or breaking pointer aliasing rules; it does not support stack unwinding.
- Loops ([Kani book, "Loops, unwinding, and bounds"](https://model-checking.github.io/kani/tutorial-loop-unwinding.html)): it cannot handle "unbounded" loops, takes bounds with `#[kani::unwind]`, and "frequently needs to do 'bounded proof'".
- Platforms: x86_64 Linux and x86_64 or arm64 macOS ([dev-environment §4](../dev-environment.md#miri-kani-and-loom)).

*Reasoning:* what fits Kani in this core is small, sequential, bounded logic: a capability-table operation or accounting step over symbolic inputs, which is §2.1's "yes" rows. It cannot check the assembly-bearing modules, concurrency, or the aliasing errors Miri targets, so the two tools overlap only partly. Bounded proofs line up with goals-and-hardware §5's note that Hyperkernel kept calls finite for its verifier (as cited there). Whether it installs and runs on this Mac is open until someone runs `cargo install --locked kani-verifier` and `cargo kani setup` outside the sandbox.

### 2.6 `loom` and concurrent logic

`loom` runs a test many times over permuted executions "under the C11 memory model", is "not sound" for some executions, models only code that uses its replacement types, and runs on the host; it is v0.7.3, MIT ([dev-environment §4](../dev-environment.md#miri-kani-and-loom), from the `loom` README and crate docs at `9d549cd`). Miri recommends it for complicated atomic code (§2.4). Not run here. *Reasoning:* it applies to the host-runnable concurrent pieces of the core (a lock, a queue between cores) written against `loom`'s types under `cfg(loom)`; how concurrent code is tested overall, with QEMU and real hardware, is in the later part on repeatable and concurrent runs.

### 2.7 Which check runs where

| Check | Where it runs | State on this Mac | Source |
|---|---|---|---|
| unit tests and doctests (`cargo xtask test`) | host, stable | runs; covers `xtask` only today | §2.3 |
| spike host tests (`cargo test --lib`) | host, stable | runs by hand | log "step 4 host harness re-run" |
| Clippy `undocumented_unsafe_blocks` | host, stable | denied in workspace and spike | §1.3; log "lint first" |
| Miri | host, nightly | runs (sysroot built outside the sandbox) | §2.4 |
| Kani | host, its own nightly | not installed: unverified | §2.5 |
| `loom` | host, stable | not run | §2.6 |
| anything with assembly, MMIO, traps | QEMU | see the QEMU part | §2.1 |

### 2.8 Fit, and the items this part answers

The criteria are restated in §1.5. *Reasoning:*

- **S1 and S4.** Host tests and Miri check the core's bookkeeping (capabilities, accounting) that keeps guests apart; they do not check the page-table writes and traps that enforce it, which need QEMU.
- **S2.** Host tests are repeatable by construction; record and replay of a guest is a QEMU question (later part).
- **S3.** Multicore and device paths are mostly outside host tests; `loom` covers host-runnable concurrent pieces only, and Kani does not cover concurrency (§2.5).
- **Role 1.** `cargo test` on the host is the cheapest loop available, and it already runs through `cargo xtask test` once kernel crates are workspace members (§2.3).
- **Role 2.** Host-runnable logic is also what Kani and later proof tools could take; keeping it free of hardware access keeps that open, at the price of a seam between logic and hardware (§2.1).
- **Trusted roles.** What role A hands over can be parsed on the host from fixtures (§2.1); calls into role C, and roles B and D, are outside host tests.
- **Cost of changing later.** Adding Miri or Kani to CI later is a tool step; splitting hardware access out of logic written without a seam is dearer, so the seam is the decision to make early (#8).

Items of [open-questions row 3](../open-questions.md) this part answers: what runs on the host (§2.1, §2.7); host logic as tests (§2.1 to §2.3); verification tools (Miri measured, Kani unverified, `loom` described: §2.4 to §2.6). Testing concurrent code is started in §2.6 and finished in the later part.
