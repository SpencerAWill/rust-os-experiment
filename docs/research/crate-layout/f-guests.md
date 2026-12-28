# Crate and workspace layout: F. Guests

Status: Reference: not a decision (2026-12-13). A part of [the crate and workspace layout note](README.md); the decision is [ADR 0010](../../adr/0010-crate-and-workspace-layout.md).

How the two guest library OSes of M4 and their shared pieces are built: the target triple, one crate per guest or not, what they share with the core only through the interface crate, and how a guest image reaches the core. The guests' internals are out of scope (spec §3). Crate names are [Part B](b-units.md)'s working names. The measurements are a scratch crate and scratch copies of the spike, each in [this chunk's log](../../chunks/017-crate-workspace-layout/log.toml), cited by the entry's first words.

## F.1 What was read

- [ADR 0004](../../adr/0004-privilege-model.md) decision 1 (guests in user mode on all three architectures) and [ADR 0007](../../adr/0007-exokernel-interface.md) decision 2 ("A domain is one address space and one execution context per core it holds time on"), "Entry per architecture" and "Event record and batch".
- [ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decisions 6 and 7, and the targets table of [boot-path §4.1](../boot-path/4-targets-and-channel.md#41-target-triples).
- The rustc book's platform-support pages at the `1.100.0` tag: [`x86_64-unknown-none`][rustc-x86] and [`aarch64-unknown-none`][rustc-a64], both fetched 2026-12-13; the riscv64 pages tried returned HTTP 404 and are not used (log "decision step 7 (researcher").
- `x86-64-psabi` Version 1.0 §3.5.1, and for the FP row of F.2 `arm-arm` (DDI 0487 M.d) §D24.2.35 and `riscv-isa-manual` (20261127) §3.1.6.7 and §4.1.1, from `reference/text/`.
- [exokernel-interface L.1](../exokernel-interface/l-end-to-end.md#l1-boot-the-initial-domain-divides-authority-between-two-guests) and [boot-path §7.1](../boot-path/7-fit-and-open-items.md#71-the-options-against-the-scenarios-role-2-and-the-trusted-roles) for how guest images arrive; [Part A](a-practice.md) for Hubris's tasks and `userlib`.
- One link probe per triple on a scratch crate (log "RESULT step 7 guest link").
- The Rust Reference at 1.100.0, [Type layout][rust-layout], fetched 2026-12-13 (HTTP 200), for F.4's representation rule (log "stage 5 fetches"), and [Behavior considered undefined][rust-ub], fetched 2026-12-13 (HTTP 200), for F.4's rule on fields read from shared memory.

## F.2 The target triple

**Recommendation** (*reasoning*): the guests use the core's three triples, `x86_64-unknown-none`, `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf` (ADR 0005 decision 6), with their own link layout in the lower half. A guest runs in user mode with no operating system under it but the core's calls, which is what a `-none` triple's `no_std` and `no_main` assume; the same triples need no further rustup target, keep the prebuilt `core` and stable (decision 6), and are the ones CI installs for the core anyway ([E.4](e-workspace.md#e4-where-the-target-list-is-declared)).

| Triple | Guest-specific setting | Evidence |
|---|---|---|
| `x86_64-unknown-none` | With `-C relocation-model=static`, a base whose absolute addresses fit in a sign-extended 32 bits (below 2 GiB in the lower half); or the target's default relocation model, which also linked at 4 GiB. `-C code-model=small` changed nothing measured | The target uses "the `kernel` code model by default. You can change this using the `-C code-model=` option to rustc" ([rustc book][rustc-x86]); the psABI defines the kernel code model's symbols as lying from 0xffffffff80000000 to 0xffffffffff000000 and the small model's from 0x00000000 to 0x7effffff (`x86-64-psabi` 1.0 §3.5.1, restated). Measured here (log "RESULT step 7 guest link"): with `-C relocation-model=static`, a link at `0x400000` succeeded under both the default and the small model; at `0x100000000` both failed (`relocation R_X86_64_32S out of range`); the default flags (no `relocation-model`) linked at `0x100000000`; at `0x400000` the entry records only the `relocation-model=static` runs. The small model gave code identical to the default (`kernel`) model at `0x400000` and failed the same way at `0x100000000`, so the relocation model and the address decided, not the code model (log "surprise step 7 guest link"). *Reasoning:* the psABI's small-model range (0 to `0x7effffff`) is the one a lower-half static guest fits, but rustc did not need the model set to link there |
| `aarch64-unknown-none-softfloat` | none | default flags linked at `0x400000` and `0x100000000` (same entry) |
| `riscv64imac-unknown-none-elf` | none | default flags linked at `0x400000` and `0x100000000` (same entry) |

Nothing was run in user mode: the probe shows only that a lower-half guest links.

**A guest that wants floating point.** The core's triples are the soft-float ones ([boot-path §4.1](../boot-path/4-targets-and-channel.md#41-target-triples)); the aarch64 page says the `-none` and `-none-softfloat` targets differ in "whether the FPU is used for passing function arguments" ([rustc book][rustc-a64]). Whether a softfloat build emits any FP or SIMD instruction at all was not checked here. ADR 0007 already lets a guest use FP: "Floating-point and vector state is not in the block: the core keeps them per context across preemption" ("Entry per architecture"). So a guest may later build for `aarch64-unknown-none` or `riscv64gc-unknown-none-elf` (boot-path §4.1 lists both) without changing its crate, once the core enables user-mode FP: on aarch64 `CPACR_EL1.FPEN` traps EL0 and EL1 FP and SIMD accesses (`arm-arm` M.d §D24.2.35), and on riscv64 an access while `FS` is Off "will cause an illegal-instruction exception" (`riscv-isa-manual` 20261127 §3.1.6.7; `sstatus` is "a subset of the `mstatus` register", §4.1.1). On x86_64, boot-path §4.1 lists no hard-float `-none` triple and the x86 enable bits were not read. Which FP triple a guest uses is the guest's chunk's; the operation for FP state is M3's (ADR 0007, "What is left open").

## F.3 One crate per guest

**Recommendation** (*reasoning*): one `no_main` binary crate per guest, plus one shared library, `guest-rt`, holding what every guest needs: the entry, the call stubs for ADR 0007's entry instructions, event-queue access. This is Hubris's shape, where tasks are crates over a shared `sys/userlib` that depends on `sys/abi` ([A.2](a-practice.md#a2-how-each-divides-into-crates)), and its stated principle: "Allow the kernel, and each task of the application, to be compiled separately and then combined" (same row).

- **S1 needs the separation.** The two guests are to be "very different" ([ADR 0003](../../adr/0003-goals-and-minimum-hardware.md), S1). Features unify across the packages of one invocation: `-p bin-x86 -p bin-arm` gave `bin-arm` a feature only `bin-x86` asked for (log "RESULT item 4"). With one crate per guest and one invocation per guest, a guest's features reach neither the other guest nor the core.
- **Adding a guest** adds a crate and a row in the crate-to-triple table of E.4, and changes no existing crate (spec §4.4 criterion 4).
- **One crate for both guests**, chosen by feature or by two `[[bin]]` targets, would share one dependency set and unify features in any build of both, which is the coupling S1 rules out.
- **No shared runtime**, each guest carrying its own entry and stubs, would duplicate the only `unsafe` a guest needs; with `guest-rt` each guest crate can be `forbid` (B.3).

## F.4 What the guests share with the core

Only `abi` (B.4). The guest side of every ADR 0007 layout, the operation numbers and register roles, the event record, the queue frame and the batch entry, is read from `abi`, the same crate the core uses. That alone does not make the two sides agree: the core and each guest build `abi` in separate invocations, possibly for different triples, and the Rust Reference says type layout in general "can be changed with each compilation" ([Rust Reference 1.100.0, Type layout][rust-layout], `[layout.guarantees]`), and of the default representation that "The only data layout guarantees made by this representation are those required for soundness" (`[layout.repr.rust.layout]`; "no other guarantees", `[layout.repr.rust.unspecified]`). So every shared layout is `#[repr(C)]` (a `repr(u*)` for an enum, `#[repr(transparent)]` for a newtype) with `const` assertions of its size and field offsets, which fail the build of whichever side's layout moved (*reasoning*). Those assertions do not cover validity. Producing an invalid value, which includes reading one from a place, is undefined behaviour; a `bool` "must be false (0) or true (1)" and an enum "must have a valid discriminant" ([Rust Reference 1.100.0, Behavior considered undefined][rust-ub], `[undefined.invalid]`, `[undefined.validity.bool]`, `[undefined.validity.enum]`), and field-less enums "can only legally hold the discriminant values" (Type layout, the note closing "`#[repr(C)]` Field-less Enums"). So a field that one side reads out of memory the other side writes (the batch entry, the event record the core writes, the queue-frame words the guest swaps to zero or stores; ADR 0007 decision 9, [G.2](../exokernel-interface/g2-event-queue.md)'s queue-frame table) is an integer type (`u8`, `u32`, `u64`, or a `#[repr(transparent)]` integer newtype), and an enum or `bool` is decoded from it with a checked conversion (`TryFrom`), never read in place; the `repr(u*)` enums above are for layouts no side reads out of memory the other side writes (*reasoning*, from those rules: the other side is a separate build and, for a guest, untrusted, so any byte may be there). A field the other side may change at the same time (the notify word, overflow mark and pending flag, which the core sets or ORs and the guest swaps to zero, G.2) is read and written only with volatile or atomic access (for example `AtomicU64::from_ptr`) inside a confined module, `hw`'s on the core's side and `guest-rt`'s on the guests', never through a `&` to the shared layout, since a plain read racing the other side's write is a data race and so undefined behaviour whatever the field's type ([Rust Reference 1.100.0, Behavior considered undefined][rust-ub], `[undefined.race]`; the module placement is *reasoning*). On x86_64 a guest is a separate Limine module (F.5), so a stale guest image can still be booted with a newer core; that pairing no build catches, and `abi` holding ADR 0007 decision 8's interface version is what a guest can check it against at run time (*reasoning*; while the major version is 0, ADR 0007 promises "no compatibility between its layouts"). `abi` holds types and constants, no behaviour (B.3), so a guest links none of the core's code. The guests never depend on `kernel`, `hw` or `kernel-image`; a `deny.toml` ban with `wrappers` made such an edge fail under `cargo deny --workspace` on the spike ([B.4](b-units.md#b4-dependency-direction), log "RESULT step 7 dependency ban"); that it fails `cargo xtask deny` on this repository's root is unverified ([G.8](g-fit-and-m2.md#g8-conflicts-checked-and-what-is-unverified)).

What `guest-rt` holds that the core does not is user-mode code: the stubs that issue `SYSCALL`, `SVC #0` or `ECALL` (ADR 0007, "Entry per architecture") and the guest's side of the event protocol. ADR 0008 requires the A extension for that protocol on riscv64, which `riscv64imac` includes (decision text; the triple's name).

## F.5 How a guest image reaches the core

- **x86_64 (Limine):** each guest is a Limine module, "the file arriving as bytes, not loaded as an executable", and the initial domain's hand-out gains a frame range per boot module ([L.1](../exokernel-interface/l-end-to-end.md#l1-boot-the-initial-domain-divides-authority-between-two-guests), finding 1). The guests are separate files on the boot volume beside the core.
- **aarch64 and riscv64 (`-kernel`):** "guests are built into the core's image, or passed with `-initrd`, which was not read or run here" ([boot-path §7.1](../boot-path/7-fit-and-open-items.md#71-the-options-against-the-scenarios-role-2-and-the-trusted-roles)). Which is M2's or M3's.

Either way the guest is a separate crate and a separate invocation. *Reasoning:* if a guest is built into the core's image, `xtask` builds the guests first and passes their paths to the `kernel-image` build, because Cargo on stable has no dependency on another crate's binary (`bootloader` uses the unstable `bindeps` for this, [A.3](a-practice.md#a3-what-each-division-costs-or-buys) "Several targets"). That orders invocations in `xtask`; it adds no Cargo edge from the core to a guest, so B.4's direction holds.

## F.6 What this part leaves open

- Which way guest images reach the core on aarch64 and riscv64: M2's or M3's (F.5).
- FP triples for guests and the x86_64 enable bits: the guest's chunk and M3 (F.2).
- Whether ADR 0006's rules bind guest crates: not said by ADR 0006 (B.6).
- *Unverified:* any guest run in user mode (only linked); the riscv64 platform-support page (HTTP 404 at the tag; the triple's defaults rest on the probe); `-initrd` on either architecture (not run, per boot-path §7.1).

## F.7 Architecture mechanisms relied on

| Architecture | Mechanism or document | Section | Used for |
|---|---|---|---|
| x86_64 | Code models, `x86-64-psabi` Version 1.0 | §3.5.1 | The small model's symbol range (0 to `0x7effffff`) and the kernel model's, against which F.2's measured links are read; the measurement, not the model, is what F.2 relies on |
| aarch64 | `CPACR_EL1.FPEN`, `arm-arm` DDI 0487 M.d | §D24.2.35 | A guest built for an FP triple needs the core to enable EL0 FP (F.2) |
| riscv64 | `mstatus.FS` and `sstatus`, `riscv-isa-manual` 20261127 | §3.1.6.7, §4.1.1 | The same for U-mode (F.2) |

The entry instructions in F.4 are quoted from ADR 0007's table, not read in the manuals here. The x86_64 FP enable bits were not read.

[rustc-x86]: https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/x86_64-unknown-none.md
[rustc-a64]: https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/aarch64-unknown-none.md
[rust-layout]: https://doc.rust-lang.org/1.100.0/reference/type-layout.html
[rust-ub]: https://doc.rust-lang.org/1.100.0/reference/behavior-considered-undefined.html
