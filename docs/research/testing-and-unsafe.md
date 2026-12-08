# Testing and `unsafe`: how the core is checked, tested and debugged

Status: Draft (2026-12-06). Reference: not a decision.

> **Provenance.** Written on 2026-12-06 by `researcher` agents for [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5) from primary sources: the Rust project's own documentation (the rustc book, the Reference, the edition guide, the Cargo book, Clippy's lint explanations), each read on 2026-12-06, and the repositories and papers of the kernels compared, each cited at a pinned commit or by section. "Measured here" means a command was run on the maintainer's machine (Apple M4 Pro, `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `clippy 0.1.100`) and its output is in the chunk's [log.md](../chunks/013-test-strategy-unsafe-policy/log.md) under 2026-12-06, named by the entry's first words. Statements that follow from the sources rather than being stated by them are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. Nothing is taken from the seed conversation, and no code from the projects compared is reproduced. The note records options; the decision is an ADR's.

## 1. `unsafe` practice

### 1.1 What a kernel has to do in `unsafe`

The Rust Reference lists the operations outside the safe subset: dereferencing a raw pointer, reading or writing a mutable static, accessing a union field, calling an `unsafe` function, calling a `target_feature` function from code without that feature, implementing an `unsafe` trait, declaring an `extern` block, and applying an unsafe attribute ([Reference, "Unsafety", `safety.unsafe-ops`](https://doc.rust-lang.org/reference/unsafety.html)). Each kernel task below reaches one of them:

| Kernel task | Why it needs `unsafe` | Source |
|---|---|---|
| Inline assembly (system registers, barriers, TLB and cache maintenance, the exit calls of a test) | `asm!` outside an `unsafe` block is `error[E0133]: use of inline assembly is unsafe and requires unsafe block` | measured here, log "lint experiment", case (l). The Reference's rules for `asm!` (registers not named as outputs keep their values, the stack pointer is restored, no unwinding out) are obligations the compiler does not check: "Adherence to these rules is necessary, but not sufficient" ([Reference, "Inline assembly", `asm.rules`, `asm.validity`](https://doc.rust-lang.org/reference/inline-assembly.html)) |
| Entry code and symbols the linker or firmware jumps to | `#[no_mangle]` and `#[naked]` without `unsafe(...)` fail with "unsafe attribute used without unsafe" in edition 2024 | measured here, case (l) |
| Memory-mapped I/O | a device register is reached through a raw pointer; `core::ptr::write_volatile` is an `unsafe` function | measured here, case (f); the spike's `mmio.rs` wraps one such write ([spikes/testing](../../spikes/testing/README.md); log "lint first") |
| Page tables and address-space switches | *reasoning:* writing a translation entry is a raw-pointer write (above), and changing what an address maps to can break any reference the compiler assumes valid. Asterinas names "misconfiguring page tables" among "architecture-level UBs" that stem from "incorrect use of CPU or hardware devices" | [Peng et al., "Asterinas: A Linux ABI-Compatible, Rust-Based Framekernel OS with a Small and Sound TCB", USENIX ATC 2025](https://www.usenix.org/conference/atc25/presentation/peng-yuke) (PDF read from [the authors' copy](https://zhou-diyu.github.io/files/asterinas-atc25.pdf)), §3 |
| Context switch | saving and restoring another thread's registers is assembly (row 1); Asterinas lists "improperly saving/restoring CPU registers" as the same kind of undefined behaviour | Asterinas paper, §3 |
| DMA and memory a device or guest can change | Asterinas argues that a Rust reference to MMIO memory is unsound because "such references assume no external modifications, which hardware may violate" | Asterinas paper, §2.3 |

The spike bears this out: besides the confined `mmio.rs`, its booted `bin` needs `unsafe` for the entry and exit assembly and for the riscv64 test-finisher write, each with a `SAFETY` comment ([spikes/testing README, Contents](../../spikes/testing/README.md); log "Spike `bin` holds the `unsafe`").

*Reasoning:* so the core cannot be free of `unsafe`; the policy question is where it lives and how it is checked, not whether it exists. The Redox book says the same: "You cannot write a kernel without `unsafe`" (Redox book `src/why-rust.md`, "Unsafes", at commit `4741931d`; log "Redox kernel").

### 1.2 How comparable Rust kernels confine and check it

| Kernel | Where `unsafe` may live | What enforces it | SAFETY comments |
|---|---|---|---|
| **Asterinas** (framekernel) | "Only OSTD (`ostd/`) crates may contain `unsafe` code"; a kernel crate that needs an unsafe operation gets "a safe API in OSTD" ([book source, `for-security/memory-safety.md`, "Deny unsafe code in `kernel/`", at `6b1ee83`](https://github.com/asterinas/asterinas/blob/6b1ee8397bf00630b7db939e32c82ffcc4be9741/book/src/to-contribute/coding-guidelines/for-security/memory-safety.md)). The paper calls the services "de-privileged" and the framework the memory-safety TCB, 14.0% of the codebase against 43.8% for Tock, 62.4% for Theseus and 66.1% for RedLeaf (Asterinas paper, abstract, §1, §6.2) | `#![deny(unsafe_code)]` at each kernel crate root: `kernel/src/lib.rs` line 7, and 49 code-search hits for the attribute, with none for `allow(unsafe_code)` (measured here, log "Asterinas"). Unit of confinement: the crate. The paper counts any crate with `unsafe`, and its dependencies, as TCB, because "a crate's interface naturally forms a trust boundary" (§6.2) | every `unsafe` block has a preceding `// SAFETY:` comment, every `unsafe` function and trait a `# Safety` section, and the unsafe abstraction sits in "the smallest possible module" because its soundness depends on all code that can reach the same private state (same book page). No Clippy safety lint in the workspace `[lints]` (log "Asterinas"). Its UB checker for OSTD, KernMiri, is a retrofitted Miri (paper §1, §6.3) |
| **Tock** | capsules (drivers and services) may not use `unsafe`; the `kernel` and chip crates may | `#![forbid(unsafe_code)]` at the root of `capsules/core` and `capsules/extra` (log "Tock"). Unit: the crate | `kernel/src/lib.rs` denies `clippy::missing_safety_doc` and `clippy::undocumented_unsafe_blocks`, with comments that applying them to all of Tock is the goal and that "as of September 2026" they start with the kernel crate (log "Tock"). Review rule: "All `unsafe` usage MUST be accompanied by Safety comments" stating the invariants relied on ([`doc/CodeReview.md`, "`unsafe` Code", at `68474d1`](https://github.com/tock/tock/blob/68474d1430aa0c8fea1a1a0aecabd913b236fdbd/doc/CodeReview.md#unsafe-code)) |
| **Theseus** | `kernel/` crates "can use unsafe code if necessary, e.g., for directly interacting with hardware"; `applications/` crates "cannot use any unsafe code" ([Theseus book, print edition](https://www.theseus-os.com/Theseus/book/print.html), "Kernel" and "Applications" folders); contributors are told "Never use unsafe code" without review by the maintainers ([book, "How to Contribute"](https://theseus-os.com/Theseus/book/contribute/contribute.html)) | none found: no `unsafe_code` lint setting turned up, and four application crates (`loadc`, `bm`, `heap_eval`, `test_libc`) contain `unsafe` blocks at the last commit, `1fbfe56`, 2024-09-22 (measured here, log "Theseus"). The paper calls unsafe code "an Unfortunate Necessity" (Boos et al., OSDI 2020, §8, as cited in [goals-and-hardware §2](goals-and-hardware.md#2-prior-work)) | no rule found in the book or contribution guide |
| **Redox** | the kernel; "We seek to eliminate the `unsafe`s where we can, and when we use `unsafe`s, we are extremely careful" (Redox book `src/why-rust.md`, "Unsafes"); "When `unsafe` is unnecessary, don't use it" (`src/rusting-properly.md`), both at book commit `4741931d` (log "Redox kernel") | no `unsafe_code` setting; the kernel's `[lints]` deny `clippy::not_unsafe_ptr_arg_deref` and warn on `static_mut_refs` ("FIXME deny once all occurrences are fixed"); edition 2024, nightly `nightly-2026-05-24` (kernel at `85743b6`, measured here, log "Redox kernel") | no safety-comment lint (same entry) |
| **Rust for Linux** (for contrast: Rust modules in a C kernel) | not confined by a lint in the guidelines read | review | a `// SAFETY:` comment "must appear before every `unsafe` block", and unsafe functions document their preconditions under `# Safety`; the guidelines also say to prefer `expect` over `allow` for lints ([kernel docs, "Coding Guidelines", 7.4.0-rc6](https://docs.kernel.org/rust/coding-guidelines.html)) |

The Asterinas paper reports the share of crates using `unsafe` as 55% in Rust for Linux, 93% in Tock, 62% in RedLeaf and 32% in Theseus (§1, Table 1), and attributes much of it to drivers acquiring and accessing MMIO, I/O ports and DMA regions in `unsafe` blocks (§2.3, Table 2). Its measured cost of OSTD's safety checks is at most 6.7%, for frame allocation, and below 3% for the other operations tested (§6.1.3).

*Reasoning:* three patterns appear. Asterinas and Tock confine by crate and enforce it with a lint at the crate root (`deny` and `forbid`); Theseus and Redox state the rule in prose, and Theseus's own tree shows a prose rule drifting. Safety comments are required by review in Asterinas, Tock and Rust for Linux, and by lint only in Tock's kernel crate, which turned the lint on recently.

### 1.3 What rustc and Clippy offer

| Lint | Default at rustc 1.100.0 / Clippy 0.1.100 | What it catches | Source |
|---|---|---|---|
| `unsafe_code` (rustc) | `allow` | `unsafe` blocks, and also declarations that need no `unsafe` block: `unsafe fn`, `unsafe trait` and `unsafe impl`, `unsafe extern` blocks, `no_mangle`, `export_name` and `link_section`, and `global_asm!` ("using this macro is unsafe even though it does not need an `unsafe` block"); not a `static mut` declaration, whose uses need `unsafe` blocks anyway | `rustc -W help`, log "lint defaults"; cases (e), (m) of log "lint experiment"; [rustc book, allowed-by-default lints, `unsafe_code`](https://doc.rust-lang.org/rustc/lints/listing/allowed-by-default.html#unsafe-code) |
| `unsafe_op_in_unsafe_fn` (rustc) | `allow` in the lint table, but on by default as a warning in edition 2024 through `rust_2024_compatibility` | an unsafe operation in an `unsafe fn` body without its own `unsafe` block. The edition guide: the keyword's second role, allowing unsafe operations in the body, "was determined to be too risky without explicit `unsafe` blocks" | case (f); [edition guide, "`unsafe_op_in_unsafe_fn` warning"](https://doc.rust-lang.org/edition-guide/rust-2024/unsafe-op-in-unsafe-fn.html). The workspace is edition 2024 ([`Cargo.toml`](../../Cargo.toml)) |
| `static_mut_refs`, `unused_unsafe` (rustc) | `warn` | a reference to a mutable static; a needless `unsafe` block | log "lint defaults" |
| `clippy::undocumented_unsafe_blocks` | off (restriction group) | `unsafe` blocks and impls without a `// SAFETY:` comment on the line or lines just before | log "lint defaults"; case (h2) |
| `clippy::multiple_unsafe_ops_per_block` | off (restriction) | a block with more than one unsafe operation, so each is justified separately | `cargo clippy --explain`; case (h), (h2) |
| `clippy::missing_safety_doc` | `warn` | a public `unsafe fn` without a `# Safety` doc section | case (h2) |
| `clippy::not_unsafe_ptr_arg_deref` | `deny` | a public safe function that dereferences a raw-pointer argument | case (h2) |

Clippy warns that "`clippy::restriction` is not meant to be enabled as a group", so the restriction lints are named one at a time (case (h2)). The spike's library denies `undocumented_unsafe_blocks` in its Cargo `[lints]` table; the lint failed the build on a block without a comment and passed once the comment was added (log "lint first"). The same library passes under Miri on a pinned nightly, with no undefined behaviour reported (log "Miri ran"); Kani is not installed here and is unverified (log "Kani"). Both tools are in [dev-environment §4](dev-environment.md#4-verification-tools-and-build-std); host testing is covered later in this note.

### 1.4 The lint shape: `deny` with `allow`, or `forbid` per crate

The rustc book: `forbid` "can not be overridden to be anything lower than an error", and once a lint is at `forbid` "it is an error to try to change its level except for `deny`, which is allowed inside a forbid context, but is ignored"; `--cap-lints` still caps it ([rustc book, "Lint Levels"](https://doc.rust-lang.org/rustc/lints/levels.html)). Cargo's `[lints]` table sets the same levels per package, applies only to the package itself, and is respected from Cargo 1.74 ([Cargo book, "The `[lints]` section"](https://doc.rust-lang.org/cargo/reference/manifest.html#the-lints-section)). What the experiment showed (measured here, log "lint experiment"):

| Shape | Result |
|---|---|
| `#![deny(unsafe_code)]` at the root, `#[allow(unsafe_code)]` on one module | builds; `unsafe` anywhere else fails (cases (a), (c)) |
| the same with `unsafe_code = "deny"` in Cargo's `[lints.rust]` instead of the attribute | the same: the `allow` module builds, the other module fails (case (k)) |
| `#![forbid(unsafe_code)]` at the root, or `forbid` in `[lints.rust]`, with an `allow` module | E0453, "allow(unsafe_code) incompatible with previous forbid" (cases (b), (j)) |
| `#![forbid(unsafe_code)]` inside one module (the spike's `ring.rs` form) | that module cannot be relaxed below it (case (d)); other modules are unaffected |
| a `macro_rules!` that expands to `unsafe`, defined in the `allow` module and used elsewhere | flagged at the use site, so a local macro does not carry the `allow` out (case (g)). Macros from another crate were not tried: unverified |
| a crate inheriting `[workspace.lints]` that also sets its own `unsafe_code` | the manifest is rejected: "cannot override `workspace.lints` in `lints`" (case (i)); such a crate lists all its lints itself |

*Reasoning*, the options as they follow from this:

- **`deny` at the crate root plus `allow` on named modules** confines `unsafe` to modules inside one crate, which the confinement-by-module rule needs. Its weakness is that any later `#[allow(unsafe_code)]` is accepted by the compiler, so the list of allowed modules has to be checked another way (review, or a check that lists every `allow(unsafe_code)` against a named list).
- **`forbid` per crate** makes the compiler the check: a crate under `forbid` cannot contain `unsafe` at all. Confinement is then by crate, as in Asterinas and Tock, and depends on the crate layout. A crate that does need `unsafe` gets `deny` with `allow`, or nothing.
- **Both together**: `forbid` on crates with no `unsafe`, `deny` plus `allow` inside the few that have it, and `forbid` as an inner attribute on safe modules within those (the spike's form). Because `unsafe_code` also flags entry symbols, `link_section` and `global_asm!`, entry code has to sit in an allowed module too.
- **Workspace lints:** a `[lints]` table cannot both inherit `[workspace.lints]` and set its own `unsafe_code` (case (i)), but a source attribute can still change the level: with `[workspace.lints.rust] unsafe_code = "deny"` and both members inheriting, a crate with `#![forbid(unsafe_code)]` builds, a crate with `#[allow(unsafe_code)]` on one module builds, and an `unsafe` block in another module fails (measured here: log "workspace lint check re-run", rustc 1.97.0, scratch workspace; the rustc book: attributes in source take precedence over command-line levels except `-F`). So a workspace `deny` plus per-crate attributes is a working option that fails safe for a crate that inherits the table; a crate without `[lints] workspace = true` gets no workspace level (in this repository only `xtask/Cargo.toml` inherits it today), and only a workspace `forbid` cannot be relaxed in source.
- **SAFETY comments** are a Clippy restriction lint, off by default; Tock denies it at the crate root and the spike in its `[lints]` table, and both forms work (log "lint first"; log "Tock").

### 1.5 Fit

The criteria, restated: the goal roles and scenarios of [ADR 0003](../adr/0003-goals-and-minimum-hardware.md) are learning and experiment first (role 1); production use, hostile guests, real multicore performance and new hardware not ruled out (role 2); S1 a crashing guest kernel beside another, S2 record and replay of one guest, S3 a guest driving a network card with little core involvement on several cores, S4 mutually hostile guests sharing a machine and a device; and the trusted roles A (boot code before the core), B (more-privileged resident code), C (firmware services the core calls) and D (other processors and microcode).

*Reasoning*, each point:

- **S1 and S4.** Guests are isolated by the hardware the core programs, not by Rust: Theseus's paper says "unsafe languages require hardware protection or dynamic interposition on memory accesses" for isolation ([goals-and-hardware §2](goals-and-hardware.md#2-prior-work), Theseus). The `unsafe` policy constrains only the core's own code, whatever language guests use. What it protects is the core's correctness, which every isolation guarantee rests on; the errors that break isolation (a wrong page-table entry, a DMA mapping, a register not restored) are the architecture-level undefined behaviour of §1.1, which no lint sees. So confinement narrows where a reviewer looks; it does not check the content.
- **S2.** No direct bearing: recording is an interposition question.
- **S3.** Drivers for fast devices touch MMIO and DMA (§1.1); confinement does not forbid that, it moves it into named modules. Asterinas measured at most 6.7% for its safe-wrapper checks (§1.2), but the policy here does not require safe wrappers, so that cost is a measured upper example, not a cost of this policy.
- **Role 1.** One lint attribute and a comment convention are cheap to learn and are what the spike already followed (log "lint first").
- **Role 2.** Confining `unsafe` keeps open later verification of the confined part, as `vostd` does for OSTD ([dev-environment §4](dev-environment.md#4-verification-tools-and-build-std)); unconfined `unsafe` makes that dearer. Production use needs the confinement to hold over time, which Theseus's tree shows a prose rule alone may not (§1.2).
- **Trusted roles.** Code that reads what role A hands over (a memory map, a devicetree, a stack) and code that calls role C (PSCI, SBI) is `unsafe` by §1.1 (raw pointers, assembly); its `SAFETY` comments are where the trust in A and C is written down. Roles B and D are outside anything a lint can reach.
- **Cost of changing later.** Moving from `deny` plus `allow` to `forbid` per crate is a change of attributes and crate boundaries, not of the code inside the `unsafe` blocks; the dearer direction is adding confinement to code written without it, which is what the policy avoids by starting before the first kernel crate.

## 2. Host tests and verification tools

Measured here at commit `e99b34b9` with `rustc 1.100.0`, `cargo 1.100.0`, `cargo-nextest 0.9.151` and Miri on `nightly-2026-11-12` (`miri 0.1.0 (3ef0c22cdb 2026-11-11)`), unless an entry says otherwise; log entries named "step 4 ...".

### 2.1 Which kernel logic can run on the host

*Reasoning*, from [goals-and-hardware §5](goals-and-hardware.md) ("Keeping the core small and testable on the host"): seL4 reached the hardware through a short list of machine-interface functions and checked the rest of its design against a simulated platform (seL4 2009, §2.2, §4.4, as cited there). The analogue here is the core's architecture-independent logic, written with no hardware access:

| Logic | Host-testable? | Why |
|---|---|---|
| Capability tables, derivation and revocation bookkeeping | yes | plain data structures; [goals-and-hardware §6](goals-and-hardware.md#6-room-to-experiment), "Bounded, restartable revocation", already proposes a host-only model of it with property tests ("Cheap test") |
| Resource accounting (frames, quotas) | yes | arithmetic over tables; the frames themselves are not touched |
| Scheduling decisions (which domain runs next) | yes | a function from state to choice; the context switch that acts on it is not |
| Parsing what boot code hands over (memory map, devicetree) | yes, from a byte slice | the bytes can be a fixture; reading them from physical memory is the `unsafe` part of §1.1 |
| Page-table *encoding* (entry bits from a mapping request) | yes, as values | writing the entry into live tables and the TLB maintenance after it are not |
| Inline assembly, system registers, MMIO, context switch, trap entry | no | they need the target CPU or a device; under QEMU only (§1.1). Miri rejects inline assembly (§2.4) |

The spike follows this split on a small scale: its safe `ring` module and its confined `mmio` module are host-tested, while the entry and exit code stays in the booted `bin` ([spikes/testing README](../../spikes/testing/README.md), "Contents").

*Reasoning:* the split is only as wide as the interface between the two halves allows: logic that reads a system register in the middle of a decision cannot be host-tested without a seam. Where the seam goes is a crate-layout question, #8's.

### 2.2 `no_std` crates under a `std` test harness

- `rustc --test` builds the crate as an executable linked with `libtest`, "the test harness that is part of the standard library", sets `cfg(test)`, and requires the `unwind` panic strategy because "all tests run in the same process" ([rustc book, "Tests"](https://doc.rust-lang.org/rustc/tests/index.html), read 2026-12-06). Custom test harnesses are nightly-only (same page, "Custom test frameworks").
- A crate that is `#![no_std]` with no `cfg_attr` still runs its unit tests this way: the spike's library is `no_std` and `cargo test --lib` passes 4 tests (5 after the stage 5 fix, log "stage 5 fix round 1"; measured here, log "step 4 host harness re-run"; first run in log "lint first"). Its `mmio` test points the register at a local variable instead of a device, which is how a confined `unsafe` module gets a host test.
- **The `bin` pitfall.** In the same package, `cargo test --tests` fails with ``error[E0152]: found duplicate lang item `panic_impl` `` while compiling the `no_std`/`no_main` `bin` as a test (measured here, log "step 4 host harness re-run"; first logged in the entry "lesson? A `bin` that is `no_std`/`no_main`"); `cargo clippy --tests` fails the same way (same entry). `rustc --explain E0152`: "Lang items are already implemented in the standard library" (log "step 4 `rustc --explain E0152`"). *Reasoning:* built as a test, the `bin` links `libtest` and so `std`, whose panic handler clashes with the `bin`'s own `#[panic_handler]`. The spike works around it by running host checks with `--lib`; a kernel's booted binary in its own package, with the logic in libraries, avoids it (#8's layout).
- Doctests: `cargo test --doc` on the spike runs 0 tests (it has none) and passes (log "step 4 host harness re-run").

### 2.3 What `cargo xtask test` and `cargo xtask ci` run today

- `cargo xtask test` runs `cargo nextest run --workspace --all-features`, then `cargo test --doc --workspace --all-features` when any workspace member has a library target, and otherwise prints that it skips doctests ([`xtask/src/main.rs`](../../xtask/src/main.rs), `run_tests`, at `e99b34b9`; log "step 4 sources read"). Doctests are separate because nextest says "Doctests are currently not supported because of limitations in stable Rust" and to run them "in a separate step with `cargo test --doc`" ([nextest, "Running tests"](https://nexte.st/docs/running/), read 2026-12-06). Nextest runs "each test in a separate process" ([nextest, "Why process-per-test"](https://nexte.st/docs/design/why-process-per-test/), read 2026-12-06).
- `cargo xtask ci` runs the tests twice (debug, then `--release` with ignored tests included), then docs, the policy checks, `typos`, `cargo deny` and `cargo xtask spike check` (`xtask/src/main.rs`, `ci_steps`, same commit).
- The workspace has one member, `xtask`, and excludes `spikes` ([`Cargo.toml`](../../Cargo.toml)), so no spike's tests run under `cargo xtask test`. `cargo xtask spike check` checks each spike's metadata and toolchain, builds each variant and runs `cargo deny`; it runs no tests ([`xtask/src/spike.rs`](../../xtask/src/spike.rs), `check_with`, same commit). So the spike's host checks run only by hand (log "step 4 host harness re-run").
- The workspace lint table already denies `clippy::undocumented_unsafe_blocks` ([`Cargo.toml`](../../Cargo.toml), `[workspace.lints.clippy]`), so a kernel crate that inherits `[workspace.lints]` gets that lint; §1.4 covers what inheriting means for `unsafe_code`.

*Reasoning:* a kernel library crate added as a workspace member would be picked up by `cargo xtask test` and clippy with no `xtask` change, as long as it builds for the host; a `no_main` binary member would hit §2.2's pitfall under `--all-targets` (clippy) and nextest, so how the booted binary is kept out of host test runs is for #8 and M2's tooling chunk. Not tried: no kernel crate exists.

### 2.4 Miri

What it claims ([Miri README at master, head `0b704928`](https://github.com/rust-lang/miri/blob/0b704928bf099580349dffceae7866a4b18c9bd3/README.md), read 2026-12-06; also [dev-environment §4](dev-environment.md#miri-kani-and-loom)): an undefined-behaviour detector that "does not catch every violation of the Rust specification" and "tests one of many possible executions of your program"; it has "no access to most platform-specific APIs or FFI"; its weak-memory emulation "is not complete", and it points to `loom` for complicated atomic code; `-Zmiri-many-seeds` repeats a run over seeds `0..64` by default; `cargo miri test` runs the project's tests and takes the same flags as `cargo test`; installed as the nightly `miri` component.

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
- Platforms: x86_64 Linux and x86_64 or arm64 macOS ([dev-environment §4](dev-environment.md#miri-kani-and-loom)).

*Reasoning:* what fits Kani in this core is small, sequential, bounded logic: a capability-table operation or accounting step over symbolic inputs, which is §2.1's "yes" rows. It cannot check the assembly-bearing modules, concurrency, or the aliasing errors Miri targets, so the two tools overlap only partly. Bounded proofs line up with goals-and-hardware §5's note that Hyperkernel kept calls finite for its verifier (as cited there). Whether it installs and runs on this Mac is open until someone runs `cargo install --locked kani-verifier` and `cargo kani setup` outside the sandbox.

### 2.6 `loom` and concurrent logic

`loom` runs a test many times over permuted executions "under the C11 memory model", is "not sound" for some executions, models only code that uses its replacement types, and runs on the host; it is v0.7.3, MIT ([dev-environment §4](dev-environment.md#miri-kani-and-loom), from the `loom` README and crate docs at `9d549cd`). Miri recommends it for complicated atomic code (§2.4). Not run here. *Reasoning:* it applies to the host-runnable concurrent pieces of the core (a lock, a queue between cores) written against `loom`'s types under `cfg(loom)`; how concurrent code is tested overall, with QEMU and real hardware, is in the later part on repeatable and concurrent runs.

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

Items of [open-questions row 3](open-questions.md) this part answers: what runs on the host (§2.1, §2.7); host logic as tests (§2.1 to §2.3); verification tools (Miri measured, Kani unverified, `loom` described: §2.4 to §2.6). Testing concurrent code is started in §2.6 and finished in the later part.

## 3. QEMU boot tests per architecture

QEMU here is 11.1.3 for all three system emulators (measured here, log "step 5 versions"). QEMU documents and source are cited at tag `v11.1.3`, OpenSBI at `v1.8.1` and Limine at `v12.11.2`, each read on 2026-12-06 (log "step 5 QEMU source read", "step 5 OpenSBI", "step 5 Limine"). The spike's QEMU runs are in commit `ac7ea934` (log "step 2 runs", whose "on e035717 plus the working tree" is corrected by log "Miri ran"); its code was unchanged through step 6 (log "step 5 versions"); the stage 5 fix round then changed every spike source file (the lint shape, state checks, `WordReg`), so these runs are of the earlier code and the stage 5 runs (log "stage 5 fix round 1") are of the later. Nothing was booted by hand for this part.

### 3.1 How a run is driven, captured and bounded today

- **Serial capture.** Every boot the runner starts gets `-nographic -monitor none -no-reboot -m 256M -nic none`, and `cargo xtask spike run` adds `-name` and `-kernel <elf>` ([`xtask/src/qemu.rs`](../../xtask/src/qemu.rs), `COMMON`; [`xtask/src/spike.rs`](../../xtask/src/spike.rs), `qemu_args`; log "step 5 repository read"). With `-nographic` "the emulated serial port is redirected on the console and muxed with the monitor (unless redirected elsewhere explicitly)" ([QEMU `qemu-options.hx` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/qemu-options.hx), `-nographic`), and `-monitor none` takes the monitor off it (same file). The runner reads QEMU's stdout and stderr through one pipe and copies every byte to a log file (`qemu.rs`, `run_one_in`, `wait_for_marker`; log "step 5 repository read").
- **Pass or fail.** A run passes when its marker appears in that stream; then the runner kills QEMU (`qemu.rs`, `run_one_in`, whose `ChildGuard` kills and reaps the child). It fails when the deadline passes or the stream ends without the marker (`wait_for_marker`: "`Ok(false)` on the deadline or on end of input without the marker"). So the runner observes the marker, never QEMU's exit status (same functions; log "step 5 repository read").
- **Timeout.** Each run names `deadline_secs`, 1 to 300 ([`xtask/src/spike/metadata.rs`](../../xtask/src/spike/metadata.rs)); the spike uses 20 s ([`spikes/testing/Cargo.toml`](../../spikes/testing/Cargo.toml)). `-no-reboot` means "Exit instead of rebooting" (`qemu-options.hx` at v11.1.3), so a guest reset ends the run instead of looping.
- **The misleading message.** A failed run prints `FAIL spike <topic>/<run>: no "<marker>" within <deadline> s` also when QEMU ended early (`spike.rs`, the `FAIL` line; log "surprise The runner's FAIL text"). The spike's three failure runs each printed `within 20 s`, yet `--arch riscv64` took 0.59 s and `--arch aarch64` 0.44 s in total, so the machine had ended itself; the stub that cannot exit took its full 10 s (log "step 2 runs", "step 2 test first"). The elapsed time is the only way to tell the two apart through the runner today.

### 3.2 Machine and exit mechanism per architecture

| Arch | Machine (ADR 0005 path) | Pass | Fail | Failure code reaches QEMU? | Run here |
|---|---|---|---|---|---|
| aarch64 | `virt`, option C, `-kernel` ([ADR 0005](../adr/0005-boot-path-and-toolchain.md) decision 2) | PSCI `SYSTEM_OFF` over `hvc` | the same call, marker withheld | no (§3.3) | `ok` and `FAIL` as designed, TCG, `-cpu max` (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| aarch64 | same, with `-semihosting` | Arm semihosting `SYS_EXIT`, `ADP_Stopped_ApplicationExit`, status 0 | the same, non-zero status | yes, by the specification (§3.3) | not run: the runner refuses the flag (§3.3) |
| riscv64 | `virt`, `-bios none`, M-mode | test finisher word `0x5555` | `(1 << 16) \| 0x3333` | by QEMU's source, code 1 (§3.4) | `ok` and `FAIL`, TCG, `-cpu rv64,h=false` (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| riscv64 | `virt`, `-bios default` (OpenSBI), S-mode, option C (ADR 0005 decision 2) | SBI SRST shutdown, reason 0 | SRST shutdown, reason 1 ("system failure") | no, by source (§3.4) | `ok` and `FAIL`, TCG (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| x86_64 | `q35` or `pc`, Limine from UEFI or BIOS (ADR 0005 decision 3) | `isa-debug-exit` port write | the same, another value | yes, as `(value << 1) \| 1` by source (§3.5) | not run: no x86_64 runs in the runner, and `-device` is refused (§3.5) |

The `ok` runs show that the guest printed the marker after checking the state it read; they do not test the pass exit, because the runner stops at the marker. The exit statuses of the pass and failure exits were measured by hand outside the runner (§3.9, log "step 6 QEMU exit status by hand" and "stage 5 riscv64 hand runs").

Shared by all three: the serial marker protocol of §3.1. *Reasoning:* the marker is the one signal that works through the runner as it is on every row, so it stays the pass condition, and the exit mechanism's job is to end the machine promptly on failure (which the spike showed for the measured rows, §3.1).

### 3.3 aarch64: PSCI has no failure code; semihosting does

- In QEMU, `SYSTEM_OFF` (function id `0x84000000` + 8) requests a guest shutdown with no exit code, both under TCG and HVF ([`target/arm/tcg/psci.c`](https://github.com/qemu/qemu/blob/v11.1.3/target/arm/tcg/psci.c) and [`target/arm/hvf/hvf.c`](https://github.com/qemu/qemu/blob/v11.1.3/target/arm/hvf/hvf.c) at v11.1.3, the `SYSTEM_OFF` case; `target/arm/kvm-consts.h`; log "step 5 QEMU source read"). The spike's fail run therefore uses the same call and differs only by the withheld marker; `SYSTEM_RESET` would reboot instead (log "aarch64 failure code"). That `SYSTEM_OFF` takes no status argument in Arm's PSCI specification (DEN0022, which QEMU's source names as "ARM DEN 0022D.b") is *unverified*: the document is not in `reference/text/` and Arm's page returned no text (log "step 5 Arm semihosting specification").
- Arm's semihosting `SYS_EXIT` (0x18), called with `HLT #0xF000` on A64, takes a reason and a subcode; with `ADP_Stopped_ApplicationExit` the subcode "is an exit status code", and "A simulator receiving this request must notify a connected debugger, if present, and then exit with the specified status" ([Arm semihosting specification, release 2026Q3](https://github.com/ARM-software/abi-aa/blob/main/semihosting/semihosting.rst), "SYS_EXIT (0x18)", "Entry (64-bit)"; log "step 5 Arm semihosting specification"). QEMU lists Arm among its semihosting targets and says test suites use it "to exit test code while reporting the success state" ([QEMU `docs/about/emulation.rst` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/docs/about/emulation.rst), "Semihosting").
- Its limits, from the same QEMU sources: "Semihosting is only available using TCG emulation", so it does not work under HVF (`emulation.rst`, "Semihosting"); it "inherently bypasses any isolation there may be between the guest and the host" (same section), and `-semihosting` "allows guest direct access to the host filesystem, so should only be used with a trusted guest OS" (`qemu-options.hx`, `-semihosting`).
- The spike runner's allowlist is `-M`, `-machine`, `-cpu`, `-accel`, `-smp`, `-m` and `-bios`, so `-semihosting` cannot be passed today (`metadata.rs`, `QEMU_FLAGS`; log "step 5 repository read"). Semihosting was not tried (log "aarch64 failure code").

*Reasoning:* aarch64 tests have two honest choices: keep the marker as the only verdict and PSCI as the way to end the run (works under TCG and HVF, no failure code), or add semihosting for a failure code under TCG only, as a test-build-only exit whose host access is acceptable for code the project wrote itself. Either way the marker stays, since HVF runs cannot use semihosting.

### 3.4 riscv64: the finisher carries a code, SRST through OpenSBI does not

- QEMU's `virt` test device sits at `0x100000` and is created on every `virt` machine; the devicetree describes it as `sifive,test1`, `sifive,test0`, `syscon`, with a `syscon-poweroff` node whose `value` is the pass word and a `syscon-reboot` node with the reset word ([`hw/riscv/virt.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/hw/riscv/virt.c); log "step 5 QEMU source read").
- A write's low 16 bits select fail (`0x3333`), pass (`0x5555`) or reset (`0x7777`), and its high 16 bits are the code passed to QEMU's shutdown ([`hw/misc/sifive_test.c`](https://github.com/qemu/qemu/blob/v11.1.3/hw/misc/sifive_test.c), `include/hw/misc/sifive_test.h`, at v11.1.3). QEMU exits with that code when it is non-zero, and otherwise with success unless `-action panic=exit-failure` is set for a guest-panic cause ([`system/runstate.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/system/runstate.c); `-action` in `qemu-options.hx`, default `panic=shutdown`). *Reasoning* from these two files: a fail word with a zero code would leave QEMU's status at success, which is why the spike's fail word carries code 1 (`spikes/testing/src/riscv64.rs`, header).
- Under `-bios default` the core is in S-mode and asks OpenSBI to shut down through the SRST extension, `sbi_system_reset(reset_type, reset_reason)`, type `0x0` "Shutdown", reason `0x0` "No reason" or `0x1` "System failure" (`riscv-sbi` 3.0, ratified 2025-07-16, Chapter 10, Tables 26 and 27). OpenSBI v1.8.1 listed `srst` among its extensions here and the SRST runs ended the machine (log "step 2 runs"). OpenSBI's reset drivers are `atcwdt200`, `gpio`, `htif`, `rpmi`, `sg2042_hwmon_mcu`, `sunxi_wdt` and `syscon`, and the `syscon` poweroff ignores `reason` and writes the node's `value` (log "step 5 OpenSBI"; [`lib/utils/reset/fdt_reset_syscon.c` at v1.8.1](https://github.com/riscv-software-src/opensbi/blob/v1.8.1/lib/utils/reset/fdt_reset_syscon.c)). *Reasoning* from that and `virt.c`, whose `syscon-poweroff` node is the one of these that `virt` describes: an SRST shutdown with "system failure" becomes the pass word, so QEMU would exit with success; unverified by a run (log "surprise step 5").
- OpenSBI's region table here shows the finisher page `0x100000-0x100fff` readable and writable from S and U mode, so S-mode may write the finisher directly; not tried (log "riscv64 `-bios default`").

*Reasoning:* on the path ADR 0005 fixes for M2 (`-bios default`), a test kernel that wants a failure code writes the finisher with a non-zero code instead of calling SRST; SRST remains the portable shutdown for real boards, where no finisher exists. Both choices need M2's tooling chunk to run them and read QEMU's status (§3.8).

### 3.5 x86_64: `isa-debug-exit` and Limine headless

- QEMU's `isa-debug-exit` device turns any write to its port into a shutdown with code `(value << 1) | 1`; its port is the `iobase` property, default `0x501`, width `iosize`, default 2 ([`hw/misc/debugexit.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/hw/misc/debugexit.c); log "step 5 QEMU source read"). *Reasoning* from that formula: QEMU's status is always odd, so a test runner maps one chosen value to pass rather than reading status 0 as pass. No QEMU document describing the device was found in the files read; this rests on the source. Not run.
- The device exists only when the command line adds it with `-device isa-debug-exit,...` (same file: a device type, not part of the machine). *Reasoning:* this answers how a test hook is kept out of other builds on x86_64: the production command line has no such device, and a test-only module in the core writes the port. On riscv64 the finisher is always present (§3.4), so there the guard is the core's build, not the machine.
- ADR 0005 boots x86_64 through Limine from UEFI or BIOS (decision 3). QEMU's `-kernel` refuses a bare 64-bit ELF ([boot-path §2.3](boot-path.md#23-option-c-a-bare-elf-and-qemu--kernel)). A headless Limine test boot therefore needs, by [boot-path §5.4 and §5.5](boot-path.md#54-disk-images-on-macos): a FAT volume (an image, or QEMU's `fat:` directory) with Limine's EFI program, `limine.conf` and the core, passed as `-drive`; EDK2 given as pflash for UEFI ([dev-environment §2](dev-environment.md#2-qemu-on-this-mac), "The x86 UEFI image must be pflash"), or SeaBIOS for a BIOS boot after `limine bios-install`.
- Limine's own options for an unattended boot: `timeout: 0` boots the selected entry "instantly, without showing the menu", and `serial: yes` enables "serial I/O for the bootloader", whose baud-rate option is "BIOS only, ignored with Limine UEFI" ([Limine `CONFIG.md` at v12.11.2](https://github.com/Limine-Bootloader/Limine/blob/v12.11.2/CONFIG.md), "Miscellaneous"; log "step 5 Limine"). Both firmware images already print to serial under `-nographic` here (SeaBIOS and EDK2 smoke boots, [dev-environment §2](dev-environment.md#2-qemu-on-this-mac), "Firmware and smoke boots").
- None of this was run: no Limine image has been booted here ([boot-path §2.1](boot-path.md#21-option-a-limine)), and the spike runner boots only aarch64 and riscv64 and refuses `-drive`, `-device` and pflash ([`metadata.rs`](../../xtask/src/spike/metadata.rs), `QEMU_FLAGS`). ADR 0005 decision 9 already names M2's build-and-run tooling chunk as the one that verifies "Limine boots here".

### 3.6 Each ADR 0005 boot path, booted headless

| Path | Command shape (*reasoning*, from the sections cited) | State |
|---|---|---|
| aarch64, option C | `-M virt,gic-version=3 -cpu <explicit> -accel tcg -kernel <elf>` plus §3.1's common flags; PSCI exit, semihosting optional (§3.3) | measured with `-M virt -cpu max`, without `gic-version=3` (log "step 2 runs"; [`spikes/testing/Cargo.toml`](../../spikes/testing/Cargo.toml)); `gic-version=3` is ADR 0005 decision 2's and ran in the boot-path spike ([boot-path §6](boot-path.md#6-what-the-spike-showed)) |
| riscv64, option C | `-M virt -cpu rv64,h=false -bios default -accel tcg -kernel <elf>`; SRST or a direct finisher write (§3.4) | measured (log "step 2 runs", on the code before f888575; the later code, log "stage 5 fix round 1") |
| riscv64, `-bios none` | the same with `-bios none`, M-mode; finisher | measured, but not ADR 0005's path: the core runs in S-mode ([ADR 0005](../adr/0005-boot-path-and-toolchain.md), Context, citing ADR 0004) |
| x86_64, option A (Limine) | `-M q35` with EDK2 as pflash (or SeaBIOS), `-drive` with the FAT volume, `-device isa-debug-exit,...`, `limine.conf` with `timeout: 0` | not run; needs runner support for drives, pflash and one device (§3.5) |
| x86_64, option B (fallback) | as option A without Limine, the own loader as `BOOTX64.EFI` | not run (ADR 0005 decision 4) |

### 3.7 TCG and HVF

- On this Mac only `qemu-system-aarch64` offers `hvf`; x86_64 and riscv64 are TCG only ([dev-environment §2](dev-environment.md#2-qemu-on-this-mac), "Accelerators").
- Every run of this spike used `-accel tcg` (log "step 2 runs"; `Cargo.toml`); HVF was not run (log "step 2 checks"). The boot-path spike ran the aarch64 EL2 entry under both ([boot-path §2.3](boot-path.md#23-option-c-a-bare-elf-and-qemu--kernel)).
- What differs for tests: semihosting is TCG only (§3.3); GitHub's macOS arm64 runners have no nested virtualisation ([GitHub-hosted runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners), read 2026-12-06; log "step 5 GitHub"). *Reasoning:* since those runners are themselves virtual machines, HVF inside them would be nested; whether QEMU's `hvf` accelerator starts there at all is *unverified*.

*Reasoning:* TCG is the accelerator every architecture has, here and on Linux CI, so it is the one CI tests run under; HVF stays a local check on aarch64 (decision 3 of the brainstorm, which this evidence does not contradict).

### 3.8 Can CI run all three architectures on every pull request?

What exists today:

- CI runs eight jobs on `ubuntu-latest` and one on `macos-latest`; none installs or starts QEMU, and the only spike step is `cargo xtask spike check`, which builds spikes and runs `cargo deny` but boots nothing ([`.github/workflows/ci.yml`](../../.github/workflows/ci.yml) and [`xtask/src/spike.rs`](../../xtask/src/spike.rs) at `90d869fd`; log "step 5 repository read"; §2.3). No job sets `timeout-minutes` (same log entry).
- `ubuntu-latest` is Ubuntu 26.04, and its image lists Cargo 1.100.0 and no QEMU ([`actions/runner-images` at `237b61ea`](https://github.com/actions/runner-images/blob/237b61eac51a84fe74d93db2fa0b93a812d3803d/images/ubuntu/Ubuntu2604-Readme.md), image 20261122.9.1; log "step 5 GitHub").
- Ubuntu 26.04 packages QEMU 10.2.1 (`qemu-system-misc` `1:10.2.1+ds-1ubuntu3.3` in resolute-updates); `qemu-system-arm` carries `qemu-system-aarch64`, and `qemu-system-riscv` carries `qemu-system-riscv64` and OpenSBI's `fw_dynamic` image (packages.ubuntu.com, read 2026-12-06; log "step 5 Ubuntu packages"). The x86_64 package and its firmware were not checked.
- The repository is public, so standard Linux runners have 4 CPUs and 16 GB (x64 and arm64) and macOS arm64 runners 3 CPUs and 7 GB; a job may run up to 6 hours, and the Free plan allows 20 concurrent jobs, 5 of them macOS ([runners reference](https://docs.github.com/en/actions/reference/runners/github-hosted-runners); [Actions limits](https://docs.github.com/en/actions/reference/limits); read 2026-12-06; log "step 5 GitHub").
- Locally, the spike's runs took 0.44 s in total for aarch64 (two runs) and 0.59 s for riscv64 (four runs), and the doctor's firmware boots reach their markers in 0 to 6 s ([dev-environment §2](dev-environment.md#2-qemu-on-this-mac), "Firmware and smoke boots"; log "step 2 runs").

*Reasoning:* nothing found rules it out. Three TCG boots of a small test kernel, each bounded by a deadline of seconds, fit easily in a per-pull-request job, as one job per architecture or one job for all three. Costs to weigh: an `apt-get install` of QEMU per job (or a cache), a QEMU on CI one major version behind the 11.1.3 used here (10.2.1), so behaviour measured here must be re-measured there; and runner support for drives, pflash and one device before x86_64 can join. *Unverified* until a CI job runs it: install time, boot times on runner CPUs, and whether 10.2.1 behaves as 11.1.3 for these runs (for example the `rv64,h=false` CPU option). The chunk that adds the job is M2's build-and-run tooling chunk (ADR 0005 decision 9 names it for the Limine boot).

### 3.9 QEMU's exit status: measured for riscv64 and aarch64, unverified for x86_64

What each mechanism should make QEMU return, from the sources above. The riscv64 and aarch64 rows were then measured in step 6 (§4, log "step 6 QEMU exit status by hand"; same ELFs as the spike's runs, QEMU 11.1.3, TCG, run twice with the same result): finisher pass 0, finisher fail 1, SRST pass and fail 0 and 0, PSCI pass and fail 0 and 0. They match the table. Those runs gave QEMU's default riscv64 CPU (`rv64`, H on); the stage 5 hand runs used `-cpu rv64,h=false` and gave the same statuses, on the step 6 ELFs (log "stage 5 riscv64 hand runs") and on the rebuilt ELFs (log "stage 5 hand exit statuses"). The semihosting and `isa-debug-exit` rows are not measured.

| Mechanism | Pass | Fail | Basis |
|---|---|---|---|
| aarch64 PSCI `SYSTEM_OFF` | success | success | §3.3 |
| aarch64 semihosting `SYS_EXIT` | 0 | the given status | §3.3, Arm's specification |
| riscv64 finisher | 0 (code 0) | the code, 1 in the spike | §3.4 |
| riscv64 SRST through OpenSBI | success | success | §3.4 |
| x86_64 `isa-debug-exit` | `(v << 1) \| 1` for the pass value | the same for the fail value | §3.5 |

The runner itself still kills QEMU on the marker and returns only whether it saw it (§3.1), so a pass or fail decided by QEMU's exit status needs a runner that waits for QEMU's exit; the measurements above were by hand. M2's build-and-run tooling chunk verifies the rest and adds a runner that waits for QEMU's exit, together with `-semihosting` if the ADR chooses it for aarch64.

### 3.10 Fit, and the items this part answers

The criteria are restated in §1.5. *Reasoning:*

- **S1 and S4.** Isolation between guests is enforced by page tables and traps, which only QEMU (or hardware) exercises; per-pull-request TCG boots on three architectures are where a regression there is first seen, and a fault that hangs the guest still ends the run at the deadline (§3.1).
- **S2.** TCG is also what record and replay needs (later part); choosing TCG for CI keeps that path open.
- **S3.** Device paths under QEMU use emulated devices, not a real network card; QEMU tests show that the core drives the model, not its performance.
- **Role 1.** The marker protocol and a PSCI or finisher exit already run through the runner on two architectures with no tool change (§3.2).
- **Role 2.** A failure code from the guest is what a production test suite would want; aarch64 needs semihosting (TCG only) for it and riscv64 under OpenSBI a direct finisher write (§3.3, §3.4).
- **Trusted roles.** Role C (PSCI, OpenSBI) is in the exit path: §3.4 shows an SBI reason argument dropped by the firmware, so a test must not trust a firmware call to carry its verdict. Role A on x86_64 (Limine, EDK2) is unexercised until M2's tooling chunk boots it (§3.5).
- **Cost of changing later.** The marker protocol is the cheap, stable part; the exit mechanism per architecture is a few lines of test-only code and a runner flag, so changing it later is cheap. Adding x86_64 needs runner support for drives, pflash and a device, which is the dear step and is already owed by ADR 0005 decision 9.

Items of [open-questions row 3](open-questions.md) this part answers: what runs under QEMU in CI and on which machines (§3.2, §3.6, §3.8); serial capture (§3.1; debugging over serial and GDB are the next part); and, from ADR 0005, how each boot path is booted headless, including Limine on x86_64 (§3.5, §3.6), with the Limine boot itself deferred to M2's build-and-run tooling chunk. Deferred with it: QEMU's exit status per mechanism (§3.9) and CI timings on GitHub's runners (§3.8).

## 4. Debugging, repeatable and concurrent runs

QEMU here is 11.1.3, and its documents and source are cited at tag `v11.1.3`, read on 2026-12-06 (log "step 6 QEMU source and documents read"). Unlike part 3, this part started QEMU by hand, outside the spike runner, each time under a watchdog that kills and reaps it (log "step 6 setup"), on the spike's ELFs as built at commit `0aed6f78`; the spike's code was unchanged since `ac7ea934` until the stage 5 fix round, which changed every spike source file; the statuses were re-measured on the later code (log "stage 5 hand exit statuses"; log "stage 5 riscv64 hand runs" is the `h=false` re-run on the step 6 ELFs). Log entries are named "step 6 ...".

### 4.1 Serial first, and panics

- Every boot the runner starts already captures the guest's serial port on QEMU's stdout (§3.1), and the spike prints its state over it before the marker (log "step 2 runs"). *Reasoning:* serial is the one channel that exists on every machine of §3.2 with no extra QEMU flag, so it is where a test's progress and a panic report go first.
- A `#[panic_handler]` receives a `PanicInfo`; its `location()` returns the file, line and column the panic came from and "will currently always return `Some`", and `message()` the message given to `panic!`, printable with `write!` ([`core::panic::PanicInfo`, core 1.100.1](https://doc.rust-lang.org/core/panic/struct.PanicInfo.html), read 2026-12-06). So a panic can report its file and line over serial with no unwinding and no debug information. The spike's handler prints only `PANIC` ([`spikes/testing/src/main.rs`](../../spikes/testing/src/main.rs), `panic`). *Reasoning:* M2's panic handler (a roadmap item for M2, [roadmap](../roadmap.md)) should print both, then take the failure exit of §3.2 rather than halt, so a panic ends the run at once instead of at the deadline.

### 4.2 GDB through QEMU's gdbstub

What QEMU documents ([`docs/system/gdb.rst` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/docs/system/gdb.rst)):

- `-s` opens a gdbstub on TCP port 1234 and `-S` holds the guest until GDB says continue; `-gdb dev` chooses another device, and "does not pause QEMU execution" without `-S` ([`qemu-options.hx`](https://github.com/qemu/qemu/blob/v11.1.3/qemu-options.hx), `-gdb`, `-s`). One of the devices is stdio, which "allows you to start QEMU from within gdb and establish the connection via a pipe" (same file, `-gdb`). A unix socket is the documented choice "when running several tests in parallel, or if you do not have a known free TCP port" and needs GDB 9.0 or newer (`gdb.rst`, "Using unix sockets").
- Under TCG QEMU advertises "an infinite number of hardware assisted breakpoints and watchpoints"; for other accelerators support depends on the accelerator (`gdb.rst`, "Breakpoint and Watchpoint support"). With several CPUs each CPU is a GDB thread within one inferior per cluster ("Debugging multicore machines"). Single-stepping masks IRQs and timers by default, adjustable through `qqemu.sstep`, and `Qqemu.PhyMemMode` switches GDB to physical memory ("Advanced debugging options").
- The socket "is not protected by authentication, authorization or encryption", and under TCG a connection can run "arbitrary code on the host" ("Security considerations").

What ran here (measured here, log "step 6 gdbstub over a pipe", "step 6 gdbstub aarch64"):

| Run | Result |
|---|---|
| `-S -gdb tcp:127.0.0.1:1234` (riscv64) | refused by the sandbox: `Failed to bind socket: Operation not permitted` (log "step 6 gdbstub over TCP"). `-s` itself was therefore not run |
| `riscv64-elf-gdb` (18.1) starting QEMU through `target remote \| ... -gdb stdio`, riscv64 `virt`, `-bios none`, TCG | stopped before the first instruction at `0x1000`; breakpoint on `_start`, `stepi`, a breakpoint on a Rust function reported as `at src/main.rs:34`, a backtrace with file and line for each Rust frame, and `continue` to the finisher's exit |
| `aarch64-elf-gdb` (18.1), same shape, aarch64 `virt`, `-cpu max`, TCG | stopped at `_start`; the same breakpoint, line and backtrace. GDB did not know a `CurrentEL` register by that name |
| x86_64 | not run: no x86_64 test kernel exists (§3.5) |

*Reasoning:* the GDB builds already on this Mac ([dev-environment §1](dev-environment.md#1-host-tools)) debug both measured architectures under QEMU with no project tooling, and the stdio pipe needs no port, so it works inside the sandbox and in parallel runs. HVF was not tried with the gdbstub; QEMU's document leaves breakpoint support outside TCG to each accelerator (above), so it is *unverified* for HVF here. The spike runner cannot start any of this: it refuses `-gdb`, `-s` and `-serial` (§4.5).

### 4.3 From an address to file and line

- The core targets of [ADR 0005](../adr/0005-boot-path-and-toolchain.md) (decision 6: `x86_64-unknown-none`, `aarch64-unknown-none-softfloat`, `riscv64imac-unknown-none-elf`) and the spike's two targets all have `"panic-strategy":"abort"` in their target specifications, and none sets a `frame-pointer` key (measured here, log "step 6 target specs"). The rustc book: `-C panic=unwind` unwinds, the default depends on the target, and a binary must use `abort` if any crate in its graph does; `-C force-frame-pointers` forces frame pointers, whose default "depends on the target"; `-C debuginfo=line-tables-only` "Generates the minimal amount of debug info for backtraces with filename/line number info" ([rustc book, "Codegen options"](https://doc.rust-lang.org/rustc/codegen-options/index.html), `panic`, `force-frame-pointers`, `debuginfo`, read 2026-12-06).
- With the spike's debug ELF, GDB maps an address to a line with no QEMU running: `info line *0x80000110` gives `Line 63 of "src/riscv64.rs"` and `info symbol` the function and offset (measured here, log "step 6 address to line offline"). Inside a live session GDB's backtrace gave file and line for each Rust frame and stopped at the assembly entry, with "frame did not save the PC" on riscv64 and "previous frame identical to this frame (corrupt stack?)" on aarch64 (log "step 6 gdbstub over a pipe", "step 6 gdbstub aarch64").

*Reasoning:* the core does not need unwinding to find where it failed: `PanicInfo::location()` gives the panic site (§4.1), and a panic handler can print the addresses of the frames above it if the build keeps frame pointers (`-C force-frame-pointers=yes`), for GDB to map to lines afterwards. That frame walk was not built or run here: *unverified*. Unwinding proper (`panic=unwind`) would need unwind tables and an unwinder in the core, against targets whose default is `abort`; nothing here needs it. The two backtrace endings above say only that GDB stops at the hand-written entry, whose frame it cannot describe; marking the outermost frame for GDB is an M2 choice, not tried.

### 4.4 x86_64 triple faults

- The architecture: if a contributory exception or page fault occurs "while attempting to call the double-fault handler, the processor enters shutdown mode", similar to the state after `HLT`, left only on NMI, SMI, hardware reset or INIT; hardware may respond by resetting, among other things (`intel-sdm` 325462-093, Vol. 3A §7.15, "Event 8—Double Fault Exception (#DF)", Table 7-5 and the paragraph after it).
- QEMU under TCG: on a contributory or page fault while the previous exception is a double fault, `check_exception` logs `Triple fault` and requests a guest *reset*; under AMD SVM guest mode it is a `SHUTDOWN` exit to the hypervisor instead ([`target/i386/tcg/excp_helper.c` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/target/i386/tcg/excp_helper.c), `check_exception`). `-no-reboot` ("Exit instead of rebooting") and `-action reboot=shutdown` turn such a reset into a shutdown ([`system/runstate.c`](https://github.com/qemu/qemu/blob/v11.1.3/system/runstate.c), `qemu_system_reset_request`; `qemu-options.hx`, `-no-reboot`, `-action`). `-d int` shows "interrupts/exceptions in short format" and `-d cpu_reset` "CPU state before CPU resets", written to stderr or to `-D logfile` (`qemu-system-x86_64 -d help`, log "step 6 plugins"; `qemu-options.hx`, `-d`, `-D`).
- Measured here with a boot sector of nine code bytes that loads an empty interrupt table and executes `int3`, under SeaBIOS and TCG (log "step 6 x86_64 triple fault"): with `-no-reboot -d int,cpu_reset` the log ends `check_exception old: 0xd new 0xd`, `check_exception old: 0x8 new 0xd`, `Triple fault`, and QEMU exits in 0.11 s **with status 0**; without `-no-reboot` the guest resets and faults again in a loop (64 `Triple fault` lines in 5 s) until killed.

*Reasoning:* the runner's fixed `-no-reboot` (§3.1) already turns an x86_64 triple fault into a prompt end of the run rather than a reboot loop, and the missing marker makes it a `FAIL`; but QEMU's status 0 is the same as a clean exit, so a runner that judged by exit status alone would pass a triple-faulting kernel. A runner that wants the cause adds `-d int,cpu_reset -D <file>` for failed runs. aarch64 and riscv64 have no triple fault in this sense; what a recursive exception does there was not researched or run (*unverified*), and a guest that loops in its trap handler ends at the deadline (§3.1).

### 4.5 What the spike runner refuses

The runner accepts only `-M`, `-machine`, `-cpu`, `-accel`, `-smp`, `-m` and `-bios`, and reports any other flag as not allowed ([`xtask/src/spike/metadata.rs`](../../xtask/src/spike/metadata.rs), `QEMU_FLAGS` and `check_qemu`, at `0aed6f78`; its test `disallowed_flags` names `-gdb`, `-s`, `-serial`, `-device`, `-drive`, `-chardev` among others; log "step 6 sources read"). So every debugging and replay flag of this part is outside it: `-gdb`, `-s`, `-S`, `-d`, `-D`, `-icount`, `-plugin`, `-action`, `-semihosting` and `-serial`. Its fixed flags include `-no-reboot` and `-monitor none` ([`xtask/src/qemu.rs`](../../xtask/src/qemu.rs), `COMMON`). That is why the runs of this part were started by hand. *Reasoning:* the allowlist's comment says each flag is there because it "opens no way to a debugger, monitor, display, disk, network or device" (`metadata.rs`), and the gdbstub's security note (§4.2) is a reason to keep it that way for spikes; an M2 runner that offers debugging is a separate tool decision, M2's build-and-run tooling chunk's.

### 4.6 Record and replay

What QEMU documents ([`docs/system/replay.rst` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/docs/system/replay.rst)): recording writes a log of "non-deterministic events" (keyboard and mouse input, network packets, audio input, serial input and host clocks), and replay re-simulates everything else ("Core idea"); it needs icount mode ("Instruction counting"); serial input is recorded automatically, and record and replay need the same number of serial ports, with any backend ("Serial ports"); RISC-V, AArch64 and x86_64 are among the supported platforms. Instruction counting is "incompatible with multi-threaded TCG" ([`docs/devel/tcg-icount.rst`](https://github.com/qemu/qemu/blob/v11.1.3/docs/devel/tcg-icount.rst)), and icount mode makes system emulation fall back to round-robin scheduling of the vCPUs on one thread ([`docs/devel/multi-thread-tcg.rst`](https://github.com/qemu/qemu/blob/v11.1.3/docs/devel/multi-thread-tcg.rst), "vCPU Scheduling"). Reverse debugging (`reverse-stepi`, `reverse-continue` in GDB) loads a snapshot and replays forward, so it "requires at least one snapshot", which lives in a disk image or a temporary overlay (`replay.rst`, "Reverse debugging", "Snapshotting"). [goals-and-hardware §5](goals-and-hardware.md#5-measuring-and-verifying) and its §6 entry "QEMU record and replay as the core's test harness" already cite these sources; this part adds runs.

Measured here (log "step 6 record and replay"):

| Run | Result |
|---|---|
| riscv64 spike, `-bios none`, TCG, `-icount shift=auto,rr=record,rrfile=...` | exit 0 in 0.05 s, a 1,643-byte log |
| the same with `rr=replay` | exit 0; serial output byte-identical to the recording |
| record with `-accel tcg,thread=multi` | refused: `No MTTCG when icount is enabled` |
| aarch64 with `-accel hvf` and `rr=record` | refused: `-icount is not allowed with hardware virtualization` |
| reverse debugging | not tried: it needs a snapshot, which needs a writable disk image the spike does not have |
| aarch64 and x86_64 replay | not tried: *unverified* here |

*Reasoning:* record and replay works for a small test kernel on riscv64 here with no change to the kernel, but only under single-threaded TCG, so a recorded run interleaves its vCPUs one at a time and cannot show a race that needs truly parallel cores. The spike's run reads no input, so the replay shows determinism of a run with nothing to record, not the capture of real input; a test that reads serial input or a timer is the stronger check. As an option, it suits replaying a failing CI run locally; GDB reverse stepping additionally needs a disk image for the snapshot. Whether the riscv64 replay holds on QEMU 10.2.1 (§3.8) is *unverified*.

### 4.7 TCG plugins and QEMU logs

- Plugins "subscribe to events during translation and execution", "are unable to change the system state", and can observe "down to an individual instruction granularity including potentially subscribing to all load and store operations"; any QEMU with TCG has them enabled by default, and they are loaded with `-plugin <library>` ([`docs/about/emulation.rst` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/docs/about/emulation.rst), "TCG Plugins", "Usage"). Examples relevant to kernel tests: counting interrupts, exceptions and host calls per CPU ("Count traps"), an L1 and L2 cache model ("Cache Modelling"), finding where two runs diverge ("Lockstep Execution"), and stopping at an instruction count or address with a chosen exit code ("Stop on Trigger").
- The Homebrew QEMU 11.1.3 here ships no plugin library, only the header `qemu-plugin.h` (measured here, log "step 6 plugins"; also [goals-and-hardware §5](goals-and-hardware.md#5-measuring-and-verifying)), so a plugin would be built from QEMU's source. No plugin was built or run: everything in this bullet list is *unverified* here.
- Without plugins, `-d` already logs exceptions (`int`), resets (`cpu_reset`), invalid guest accesses (`guest_errors`, `invalid_mem`) and unimplemented features (`unimp`), plus QEMU's trace events (`qemu-system-x86_64 -d help`, log "step 6 plugins"); only `int` and `cpu_reset` were run (§4.4).

*Reasoning:* plugins observe and count; they are for measuring work in the core (goals-and-hardware §5) and for tooling such as "Stop on Trigger", not for routine pass or fail tests, which the marker and the exit of §3.2 already serve. The "Stop on Trigger" plugin's chosen exit code is a way to end a run at a point without guest cooperation; not tried.

### 4.8 Races and failure paths

**Concurrent logic on the host.** Part 2 covers the tools (§2.4 Miri, §2.6 `loom`): Miri detects data races and some weak-memory effects ([dev-environment §4](dev-environment.md#miri-kani-and-loom)) but tests "one of many possible executions", with `-Zmiri-many-seeds` to try more, and recommends `loom` for complicated atomic code; `loom` permutes executions under the C11 memory model, is "not sound" for some, and models only code written against its types. Shuttle is a third kind: it controls the scheduling of the threads it wraps, schedules them randomly with the PCT algorithm among others, reproduces a failing schedule deterministically, and "is not sound", trading that for scaling "to much larger test cases than Loom" ([Shuttle README at `83de06f4`](https://github.com/awslabs/shuttle/blob/83de06f438e520e0deb07d18d64aa14b0db5f1a8/README.md), read 2026-12-06; Apache-2.0 per the README). None of the three was run on concurrent code here (Miri ran on sequential code only, §2.4).

**Concurrent code under QEMU.** The runner allows `-smp` (§4.5). Multi-threaded TCG runs each vCPU on its own host thread when the host's memory model can accommodate the guest's, and names memory barriers as the mechanism for the ordering a guest asks for ([`multi-thread-tcg.rst`](https://github.com/qemu/qemu/blob/v11.1.3/docs/devel/multi-thread-tcg.rst), "vCPU Scheduling", "Memory Consistency", "Memory Barriers"). *Reasoning:* so a multicore QEMU run interleaves real host threads (useful, not repeatable), while a recorded run is single-threaded (§4.6) (repeatable, not parallel); and the ordering a guest sees under TCG is whatever TCG's barriers and the host give, which need not show every reordering the guest architecture permits. Whether QEMU 11.1.3 on the M4 Pro shows any weak-ordering effect for an aarch64 or riscv64 guest was not tested: *unverified*. No multicore run was made here; the spike is single core.

**Failure paths.** *Reasoning*, from what this note measured:

- *Exit on failure.* The spike's failure runs show that a test kernel can end the machine on its failure path and that the runner reports it (§3.2). Measured here by hand, outside the runner (log "step 6 QEMU exit status by hand", re-run on the current code in "stage 5 hand exit statuses"), QEMU's exit status was 1 for the riscv64 finisher failure (code 1) and 0 for every other run, pass or fail, on the riscv64 SRST and aarch64 PSCI paths (log "step 6 QEMU exit status by hand"), which is what §3.9 derived from QEMU's source for those rows; x86_64 and semihosting stay unmeasured. With the triple fault of §4.4 also exiting 0, the serial marker stays the verdict.
- *Fault injection in host tests.* Logic of §2.1 can be driven into its error paths directly: an allocator stand-in that refuses, a capability table that is full, a revocation interrupted between steps. Theseus measured recovery with fault injection (Theseus §7.2, as cited in [goals-and-hardware §4](goals-and-hardware.md#failure-and-restart), "Failure and restart"), which assigns how failure paths are tested to #5.
- *Fault injection under QEMU.* A test-only build of the core can raise the fault itself (an access to an unmapped page, an undefined instruction) and check that its handler reports it over serial; GDB can change registers and memory in a stopped guest (§4.2). No QEMU device or option for injecting guest faults was found in the documents read; none was searched for beyond them.
- *A guest crashing beside another (S1)* is first shown in M4 ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md#decision), "What M4 must show"); fault delivery and restart semantics are #6's ([goals-and-hardware §4](goals-and-hardware.md#failure-and-restart), "Failure and restart"). The shim (#7) is where S2's recording of a guest is decided (goals-and-hardware §4, "Interposition"); none of that is a test-harness question.

### 4.9 What needs real hardware

From [goals-and-hardware §3.5 and §5](goals-and-hardware.md#5-measuring-and-verifying), which this part does not repeat: timing, caches, contention and the memory ordering of real parts; vendor interrupt controllers and firmware; and performance counters. Added by this part, *reasoning*: what a real x86_64 machine does on a triple fault depends on its hardware (the SDM lists resets, NMIs and others, §4.4), while QEMU resets or, with `-no-reboot`, exits; races that need parallel cores cannot be replayed under QEMU (§4.6); and whether a weak-ordering bug appears under TCG is unverified (§4.8). [ADR 0003](../adr/0003-goals-and-minimum-hardware.md) ("Real hardware") has the design run only on QEMU for now, with what QEMU cannot show marked unverified, so these stay open until a board is chosen; no chunk is scheduled for that.

### 4.10 Fit, and the items this part answers

The criteria are restated in §1.5. *Reasoning:*

- **S1 and S4.** A crashed core under test ends the run (triple fault with `-no-reboot`, failure exits) or hits the deadline, and `-d int,cpu_reset` and GDB say why (§4.2, §4.4). Isolation bugs that depend on real parallelism or real ordering are outside QEMU's repeatable runs (§4.6, §4.8).
- **S2.** QEMU's record and replay repeats a whole test machine, which is a debugging aid for the core and needs nothing from its design; recording one guest for S2 is a design question for #6 and #7 (§4.8). Recording ties a run to single-threaded TCG (§4.6).
- **S3.** Multicore device paths need multi-threaded TCG or hardware; neither is repeatable, and performance needs hardware (§4.8, §4.9).
- **Role 1.** Serial, `PanicInfo::location()` and GDB over a pipe need no new tool and ran here on two architectures (§4.1 to §4.3).
- **Role 2.** Plugins and record and replay stay open as options; they need a plugin build and a runner that passes the flags (§4.5 to §4.7).
- **Trusted roles.** GDB stops the guest before its first instruction (at `0x1000` on riscv64, before `_start`, §4.2), so code that runs before the core (roles A and C) is within its reach in principle; stepping through OpenSBI or EDK2 was not tried. Roles B and D are not modelled by QEMU in a way these tests reach.
- **Cost of changing later.** Debugging flags live in the runner, not in the core; the only core-side choices are what the panic handler prints and whether builds keep frame pointers and line tables (§4.1, §4.3), both cheap to change.

Items of [open-questions row 3](open-questions.md) this part answers: GDB and serial (§4.1 to §4.3); record and replay (§4.6: works on riscv64 under single-threaded TCG, an option, reverse debugging and the other architectures unverified); TCG plugins (§4.7: documented, not built, unverified); testing concurrent code (§4.8, with §2.4 and §2.6); testing failure paths (§4.8). Deferred, each to M2's build-and-run tooling chunk: a runner that can pass debugging flags, wait for QEMU's exit status, and run the x86_64 cases of §4.2 and §4.4; and to the chunk that first runs on several cores, a multicore TCG test.

## 5. Items assigned to this chunk, and fit

This part makes no new measurement. It gathers, in one place, every question other documents assign to [#5](https://github.com/SpencerAWill/rust-os-experiment/issues/5), with the section of parts 1 to 4 that answers it, or the chunk or milestone that owns what is left and why; then the unverified claims of parts 1 to 4, each with the chunk that would verify it; then the fit of the whole. The rows were found with `git grep -n '#5' docs/research` (log "step 7 test first").

Chunk names used below: M2's rough chunks in the [roadmap](../roadmap.md) ("Later milestones") are `cargo xtask build/run --arch`, here **M2's tooling chunk** (the one [ADR 0005](../adr/0005-boot-path-and-toolchain.md) decision 9 names "M2's build-and-run tooling chunk"); "serial output and panic handler per architecture", here **M2's serial chunk**; and "headless QEMU boot tests in CI", here **M2's CI chunk**. M3's rough list there names a frame allocator, page tables, a capability table, domain creation and revocation. None of these is an issue yet.

### 5.1 Open-questions row 3

| Item of [row 3](open-questions.md) | Answer | Left over: owner, and why |
|---|---|---|
| What runs on the host | The core's architecture-independent logic (capability tables, accounting, scheduling decisions, parsing boot data from fixtures, page-table encoding as values), and host tests of confined `unsafe` modules against stand-ins for devices; a kernel library crate in the workspace is run by `cargo xtask test` (§2.1, §2.3, §2.7) | How the booted `no_main` binary is kept out of host test runs (§2.2): #8 places it, M2's tooling chunk builds it. No kernel crate exists yet |
| What runs under QEMU in CI | Headless TCG boots, the serial marker as the verdict, an exit mechanism that ends the machine, the runner's deadline as the bound; nothing found rules out three architectures on every pull request (§3.1, §3.2, §3.8) | The CI job, its QEMU install and its timings: M2's CI chunk (or M2's tooling chunk if it adds the job, as §3.8 has it). No CI job starts QEMU today (§3.8) |
| Which QEMU machines | aarch64 `virt` with `gic-version=3` and `-kernel`; riscv64 `virt` with `-bios default`; x86_64 `q35` with Limine from EDK2 as pflash, or SeaBIOS (§3.2, §3.6). TCG in CI, HVF a local extra on aarch64 (§3.7) | The x86_64 boot: M2's tooling chunk ([ADR 0005](../adr/0005-boot-path-and-toolchain.md) decision 9). The runner refuses drives, pflash and devices (§3.5) |
| GDB and serial | Serial first; `PanicInfo::location()` gives file and line with no unwinding; GDB through QEMU's gdbstub over a stdio pipe ran on riscv64 and aarch64 (§4.1 to §4.3) | x86_64 GDB and a runner that passes `-gdb`: M2's tooling chunk, since the runner refuses the flags (§4.5) and no x86_64 kernel exists. What the panic handler prints, and a frame-pointer walk: M2's serial chunk, which owns the panic handler |
| Where `unsafe` may live, and how it is checked | The options and their trade-offs: `deny` at the root with `allow` on named modules, `forbid` per crate, or both (§1.4); the comparable kernels' practice (§1.2); the lints and their defaults (§1.3); already in the workspace: `clippy::undocumented_unsafe_blocks` denied (§2.3). Which shape is the rule is ADR 0006's | A check that lists every `allow(unsafe_code)` against the named modules (§1.4) and where those modules live: the layout is #8's; *reasoning:* the check is an `xtask` change with nothing to list before the first kernel crate, so M2's tooling chunk is the first that can add it |
| Host logic as tests | A `no_std` library runs its unit tests under the `std` harness with no `cfg_attr`; measured on the spike (§2.2); `cargo xtask test` runs nextest and doctests (§2.3) | Nothing beyond the first row |
| Record and replay | Works on riscv64 for a small test kernel, under single-threaded TCG with icount; refused with multi-threaded TCG and with HVF (§4.6). *Reasoning:* an option for replaying a failing run, not the default for CI, since it rules out parallel vCPUs (§4.6) | aarch64 and x86_64 replay, reverse debugging and replay on QEMU 10.2.1: the first chunk whose runner passes `-icount`, at the earliest M2's tooling chunk (the spike runner refuses it, §4.5); if none does, the roadmap's "Later" row |
| TCG plugins | Documented; they observe and count, they do not decide pass or fail; the Homebrew QEMU here has no plugin library (§4.7) | Building one: an experiment issue in the roadmap's "Later" row when measuring work in the core is proposed ([goals-and-hardware §5](goals-and-hardware.md#5-measuring-and-verifying)). No test needs one, and it needs QEMU built from source (§4.7) |
| Verification tools | Miri measured on host tests, on a pinned nightly, rejecting inline assembly and catching an out-of-bounds volatile write that `cargo test` passed (§2.4); Kani documented, not installed (§2.5); `loom` described (§2.6) | Kani's install and first proof: the first M3 chunk with host-testable core logic (the capability table, by the roadmap's list); its install needs the network outside the sandbox (§2.5) and there is nothing to prove before it. Miri in CI: the first chunk that adds a confined `unsafe` module with host tests, at the earliest M2's serial chunk; *reasoning:* before that it has nothing to run |
| Testing concurrent code | Host: Miri's race detection, `loom` and Shuttle for host-runnable concurrent pieces; QEMU: multi-threaded TCG interleaves but does not repeat, a recorded run repeats but is single-threaded; real ordering needs hardware (§2.4, §2.6, §4.8, §4.9) | A multicore TCG test and `loom` or Shuttle on real code: the chunk that first runs on several cores, in M3, where open-questions' assignments table builds *Multicore structure*. Real-part ordering: after a board is chosen, no milestone ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md), "Real hardware") |
| Testing failure paths | A failure exit and a withheld marker; fault injection in host tests by driving logic into its error paths; under QEMU, a test-only build that raises the fault itself, and GDB to change state (§4.8) | Fault injection under QEMU and a guest crashing beside another (S1): M3, where *Failure and restart* is built, and M4, which shows it ([ADR 0003](../adr/0003-goals-and-minimum-hardware.md#decision), "What M4 must show"); fault delivery and restart are #6's. No fault delivery exists yet |

### 5.2 Other rows that name #5

| Row | Answer | Left over |
|---|---|---|
| [Open questions](open-questions.md), "Assigned by M1.7": §4 *Multicore structure*, "#5 (testing concurrent code)" | Row "Testing concurrent code" of §5.1 | As there |
| Same table: §4 *Failure and restart*, "#5 (testing failure paths)" | Row "Testing failure paths" of §5.1 | As there |
| Same table: "§5: questions left for #5", that is [goals-and-hardware §5](goals-and-hardware.md#5-measuring-and-verifying)'s four: which logic builds and runs as host tests; whether repeatable runs use record and replay; whether TCG plugins are built for counting; which verification tools apply to host code | In order: §5.1 rows "What runs on the host" and "Host logic as tests"; "Record and replay" (an option, not the default); "TCG plugins" (not built); "Verification tools" | As there |
| goals-and-hardware §6, "QEMU record and replay as the core's test harness": "§5 leaves to #5 whether repeatable test runs use it" | Not by default; an option (§5.1, "Record and replay") | As there |
| [ADR 0005](../adr/0005-boot-path-and-toolchain.md) decision 1: "the test strategy (#5) decides how each boot path is booted headless in tests" (also [boot-path §7](boot-path.md#7-fit-and-open-items)) | The command shape per path, including Limine on x86_64 with `timeout: 0` and serial output (§3.5, §3.6) | The Limine boot itself: M2's tooling chunk (ADR 0005 decision 9) |
| [privilege-model §5](privilege-model/5-what-qemu-runs.md#5-what-qemu-on-the-m4-pro-runs), aarch64 option A under HVF: "whether CI runs it is #5's" | No: CI runs TCG; GitHub's macOS arm64 runners have no nested virtualisation, and HVF stays a local check (§3.7) | Whether `hvf` starts on those runners at all is unverified (§3.7); only M2's CI chunk would need it, and only if it wants HVF |
| [privilege-model §7.2](privilege-model/7-fit-against-the-goals.md), "SVM guests under TCG": "#5 decides which accelerators CI uses, including whether its KVM can run a VMX guest" | TCG on every architecture (§3.7) | KVM with VMX arises only for option B on x86_64, which [ADR 0004](../adr/0004-privilege-model.md) did not choose: the chunk that adopts it, which privilege-model says has no issue; no milestone |

Every item has an answer or an owner above. *Reasoning:* the items left over share three causes: the spike runner's flag allowlist (§4.5), which M2's tooling chunk replaces with its own runner; the absence of kernel code to test (concurrency, faults, Kani); and the absence of real hardware, which [ADR 0003](../adr/0003-goals-and-minimum-hardware.md) ("Real hardware") accepts.

### 5.3 Claims left unverified, and who verifies them

Every claim parts 1 to 4 mark *unverified* or *not run* that a decision could rest on, with the chunk that would settle it.

| # | Claim | Where | What was tried | Verified by |
|---|---|---|---|---|
| U1 | A macro from another crate that expands to `unsafe` is flagged at its use site, as a local one is | §1.4 | local `macro_rules!` only | M2's tooling chunk, with the first kernel crate's lint shape |
| U2 | Kani installs and runs on this Mac, within its documented limits | §1.3, §2.5 | install refused by the sandbox | the first M3 chunk with host-testable core logic; the install is the maintainer's, outside the sandbox |
| U3 | A kernel library crate in the workspace is run by `cargo xtask test` and Clippy with no `xtask` change; a `no_main` binary member hits the E0152 pitfall under nextest | §2.3 | reasoning from the `xtask` source and the spike; no kernel crate exists | #8 places the crates; M2's tooling chunk adds them |
| U4 | PSCI `SYSTEM_OFF` takes no status argument in Arm's DEN0022 | §3.3 | the document is not in `reference/text/`; Arm's page gave no text. QEMU's behaviour, status 0, is measured (§3.9) | M2's tooling chunk, if aarch64 tests keep PSCI as their exit |
| U5 | An SRST shutdown with "system failure" reaches OpenSBI's syscon driver and becomes QEMU's pass word | §3.4 | read from source; QEMU's status 0 for it was later measured (§3.9, §4.8), the path through the driver was not traced | M2's tooling chunk |
| U6 | S-mode under OpenSBI may write the riscv64 finisher directly, which gives a failure code on ADR 0005's path | §3.4 | OpenSBI's region table read; not tried | M2's tooling chunk |
| U7 | `isa-debug-exit` makes QEMU exit with `(value << 1) \| 1` | §3.5, §3.9 | read from source; not run | M2's tooling chunk |
| U8 | Limine boots headless here from a FAT volume with `timeout: 0` | §3.5, §3.6 | not run | M2's tooling chunk ([ADR 0005](../adr/0005-boot-path-and-toolchain.md) decision 9) |
| U9 | aarch64 semihosting `SYS_EXIT` returns the given status from QEMU | §3.3, §3.9 | the runner refuses `-semihosting`; not tried | M2's tooling chunk, if semihosting is chosen |
| U10 | QEMU's `hvf` accelerator starts on GitHub's macOS arm64 runners | §3.7 | not tried | M2's CI chunk, only if it wants HVF |
| U11 | On `ubuntu-latest`: QEMU's install time, boot times, and QEMU 10.2.1 behaving as 11.1.3 for these runs (for example `-cpu rv64,h=false`); the x86_64 package and firmware | §3.8 | packages read; no CI job run | M2's CI chunk (§3.8 names M2's tooling chunk if it adds the job) |
| U12 | Breakpoints through the gdbstub under HVF | §4.2 | not tried | no chunk needs it for CI; M2's tooling chunk if its runner offers debugging under HVF |
| U13 | GDB on x86_64; the TCP gdbstub (`-s`) | §4.2 | no x86_64 kernel; the sandbox refused the port | M2's tooling chunk |
| U14 | A panic handler can print frame addresses with `-C force-frame-pointers=yes` for GDB to map | §4.3 | not built | M2's serial chunk |
| U15 | What a recursive exception does on aarch64 and riscv64 | §4.4 | not researched or run | the first chunk that installs exception vectors; *reasoning:* M3's page-table chunk at the latest, since the roadmap's M2 list names none |
| U16 | Record and replay on aarch64 and x86_64; reverse debugging; riscv64 replay on QEMU 10.2.1 | §4.6 | riscv64 on 11.1.3 only | the first chunk whose runner passes `-icount` (M2's tooling chunk at the earliest); otherwise "Later" |
| U17 | Everything about TCG plugins | §4.7 | no plugin library in the Homebrew QEMU | "Later", as an experiment issue |
| U18 | Whether TCG on the M4 Pro shows weak-ordering effects to an aarch64 or riscv64 guest | §4.8 | no multicore run | the chunk that first runs on several cores, in M3; real ordering after a board is chosen |
| U19 | Miri on concurrent code, `loom` and Shuttle (described, not run) | §2.6, §4.8 | Miri ran on sequential code only | the same multicore chunk in M3, or the first chunk with a host-runnable concurrent piece |

### 5.4 Fit of the whole

The criteria are restated in §1.5, and each part assessed itself (§1.5, §2.8, §3.10, §4.10). This section assesses the four layers together: the `unsafe` rule, host tests and tools, QEMU boot tests, and debugging. *Reasoning* throughout, from the sections cited.

- **S1, a crashing guest kernel beside another.** Three layers cover it: host tests and Miri check the bookkeeping that keeps guests apart (§2.8); QEMU boots exercise the page tables and traps that enforce it, and a crash ends the run at a failure exit, a triple fault under `-no-reboot`, or the deadline (§3.10, §4.4); `-d int,cpu_reset` and GDB say why (§4.10). What none shows is a bug that needs truly parallel cores (§4.6). Not ruled out; first shown in M4.
- **S2, record and replay of one guest.** Choosing TCG for CI keeps QEMU's whole-machine replay usable on the same runs, at the price of one thread (§4.6); recording one guest is #7's design. Not ruled out.
- **S3, a guest driving a network card on several cores.** The weakest coverage: QEMU shows that the core drives an emulated device, not its performance, and multicore paths are neither repeatable under TCG nor checked for real ordering (§3.10, §4.8, §4.9). The `unsafe` rule does not forbid MMIO or DMA, it names where they live (§1.5). Not ruled out; what is given up, until a board exists, is any performance claim.
- **S4, mutually hostile guests sharing a machine and a device.** As S1: the rule protects the core's correctness, on which isolation rests, but no lint sees a wrong page-table entry or DMA mapping (§1.5), and isolation that depends on real ordering or real devices is outside what these tests show (§4.8, §4.9). Not ruled out.
- **Role 1, learning and experiment first.** The base of each layer ran on this Mac with the tools already installed: stable host tests, the Clippy lint, Miri after one sysroot build outside the sandbox, TCG boots with pass and fail on two architectures, GDB over a pipe (§2.7, §3.2, §4.2). Kani and plugins are the parts that do not run here.
- **Role 2, production, hostile guests, real multicore, new hardware.** Nothing found rules them out. Confined `unsafe` and hardware-free logic keep later proof tools open (§1.5, §2.8) without a commitment to them, which [goals-and-hardware §1](goals-and-hardware.md#1-goals-and-trust) excludes from the goals. What is given up: QEMU's exit status alone cannot be the verdict, since a triple fault and a PSCI or SRST failure all exit 0 (§3.9, §4.4), so the serial marker stays; a failure code on aarch64 needs semihosting, under TCG only (§3.3).
- **Trusted roles.** A, boot code before the core: what it hands over is parsed on the host from fixtures (§2.1), and on x86_64 Limine and EDK2 are unexercised until M2's tooling chunk (§3.10). C, firmware services: calls into them are `unsafe` with their `SAFETY` comments (§1.5), and a test must not trust a firmware call to carry its verdict (§3.4, §3.10). B, more-privileged resident code, and D, other processors and microcode: no layer here reaches them (§1.5, §4.10); they stay assumptions of [ADR 0003](../adr/0003-goals-and-minimum-hardware.md).
- **M2's exit, "tested headless in CI" on three architectures** ([roadmap](../roadmap.md)): aarch64 and riscv64 boots with a pass or fail end ran here through the runner (§3.2); x86_64 waits on runner support for drives, pflash and one device, already owed by M2's tooling chunk (§3.5); nothing found prevents three TCG jobs per pull request (§3.8).
- **Cost of changing later.** Cheap: the lint shape is attributes and crate boundaries (§1.5); the exit mechanism per architecture is a few lines of test-only code and a runner flag (§3.10); debugging flags live in the runner (§4.10); adding Miri or Kani to CI is a tool step (§2.8). Dear: putting a seam between logic and hardware into code written without one (§2.8, #8's), and adding confinement to `unsafe` written without it (§1.5); both are avoided only by deciding before the first kernel crate. Between them: the marker protocol, which every boot test will use; changing it later touches every test kernel, though mechanically.
