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
- **Workspace lints:** a single `[workspace.lints]` level for `unsafe_code` cannot differ per crate without that crate giving up inheritance (case (i)); the level can instead be set by an attribute at each crate root, which overrides nothing in Cargo.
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
- A crate that is `#![no_std]` with no `cfg_attr` still runs its unit tests this way: the spike's library is `no_std` and `cargo test --lib` passes 4 tests (measured here, log "step 4 host harness re-run"; first run in log "lint first"). Its `mmio` test points the register at a local variable instead of a device, which is how a confined `unsafe` module gets a host test.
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
| spike library, `cargo +nightly-2026-11-12 miri test --lib` | 4 passed, no undefined behaviour, including the `unsafe` `mmio` test | measured here, log "Miri ran" (on the library of commit `e035717c`, unchanged in `ac7ea934`) and log "step 4 Miri in the sandbox" (at `e99b34b9`) |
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
