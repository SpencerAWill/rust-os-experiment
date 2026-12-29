# Dependencies from outside the workspace: B. Candidates

Status: Reference: not a decision (2026-12-14). A part of [the external-crates note](README.md); the decision is [ADR 0011](../../adr/0011-external-crate-dependencies.md).

Each crate the boot path and M2's first chunks (#111 to #115) might use, read at a pinned version from crates.io and measured here: licence, `unsafe` surface, architectures, MSRV, transitive dependencies, build-time code, maintenance, a verdict, and what writing the equivalent ourselves would involve. This file covers `limine`, `bitflags` and `spin` (B.1 to B.5), the serial-port crates (B.6 to B.11), and writing the serial drivers ourselves (B.12). Crate text was read as data; no code from the crates is reproduced ([ADR 0001](../../adr/0001-licence-and-originality.md)). "(log ...)" names an entry in [the log of chunk 018 (#109)](../../chunks/018-kernel-external-crates/log.toml) by its first words; all are dated 2026-12-14.

## B.1 What was examined

- **Versions.** The newest release of each on 2026-12-14: `limine` 0.6.5, `bitflags` 2.13.2, `spin` 0.12.3. `spin` 0.9.8, the version Redox's kernel requires (log "RESULT Part A Redox kernel"), is yanked, and 0.12.3 is the version a new dependency would resolve to (log "decision step 3 (researcher, Part B)", "RESULT Part B maintenance"). `limine` 0.5.0 was also read, because 0.6.5 does not build on this toolchain (B.3).
- **Fetch.** Each `.crate` file from `static.crates.io` into its own empty scratch directory, its SHA-256 equal to the sparse index's `cksum` (log "RESULT Part B fetch").
- **Tools and commit.** `rustc` and `cargo` 1.100.0 (the repository's `rust-toolchain.toml`), `cargo-deny` 0.20.2, the toolchain's `llvm-objdump`; repository commit `e89e75518b93f695cad0196d6bfa34f67da2cb4f` (log "decision step 3 (researcher, Part B)").
- **Workspace values compared against.** Licences: `deny.toml` line 5, `allow = ["MIT", "Apache-2.0", "Apache-2.0 WITH LLVM-exception", "BSD-2-Clause", "BSD-3-Clause", "ISC", "Zlib", "Unicode-3.0"]`. Toolchain: `rust-toolchain.toml` line 2, `channel = "1.100.0"`, and the root `Cargo.toml` line 9, `rust-version = "1.100"`. Stable only, "no nightly feature" ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 6).
- **Architectures.** Each crate was built for the three triples in `rust-toolchain.toml` (`x86_64-unknown-none`, `aarch64-unknown-none`, `riscv64gc-unknown-none-elf`) and for ADR 0005 decision 6's core targets (`aarch64-unknown-none-softfloat`, `riscv64imac-unknown-none-elf`), in a scratch workspace with one `#![no_std]` library per crate (log "RESULT Part B builds", "RESULT Part B ADR 0005 targets"). A build shows that the crate compiles for the target; it does not show that its code is correct there. Only `spin`'s atomics were inspected in the emitted code (B.5).
- **`unsafe` count.** A `grep` script over every `*.rs` under `src/`, comment lines dropped; patterns for blocks (`unsafe[[:space:]]*\{`), functions (`unsafe[[:space:]]+(extern[[:space:]]+"[^"]*"[[:space:]]+)?fn[[:space:]]`), impls, traits and `#[unsafe(...)]` attributes, plus every word `unsafe` as a cross-check. It misses an `unsafe` whose `{` is on the next line, counts a macro template once however often it expands, and counts code in test modules and behind features that are off (log "RESULT Part B unsafe count").

## B.2 The candidates

| | `limine` | `bitflags` | `spin` |
|---|---|---|---|
| **Version examined** | 0.6.5 (2026-06-07); 0.5.0 also read | 2.13.2 (2026-09-10) | 0.12.3 (2026-08-17) |
| **Licence** | `MIT OR Apache-2.0` (manifest); both on `deny.toml`'s list | `MIT OR Apache-2.0`; both on the list | `MIT`; on the list |
| **`cargo deny`** with a copy of the repository's `deny.toml`, one run over all three and their dependencies: `advisories ok, licenses ok, sources ok` (log "RESULT Part B cargo deny") | no advisory for `limine` | no advisory for `bitflags` | three `spin` advisories (2019, 2023), none affecting 0.12.3; one for `lock_api` below 0.4.2 |
| **`unsafe` (blocks / functions / impls)** | 0.6.5: 52 / 2 / 6, plus 2 `unsafe extern "C" fn` pointer types; 0.5.0: 37 / 0 / 34 | 0 / 0 / 2; both impls in a macro template behind the optional `bytemuck` feature; the crate itself sets `forbid(unsafe_code)` outside tests (`src/lib.rs` line 273) | Whole crate 49 / 26 / 35; the files that `spin_mutex` and `once` compile 27 / 12 / 12. Default features add `lock_api` 0.4.14, 208 / 43 / 32 and 14 `unsafe` traits |
| **Architectures** | 0.6.5 fails to build on all five targets on stable (`#![feature(ptr_metadata)]`, `src/lib.rs` line 6); its source covers x86_64, aarch64, riscv64 and loongarch64 and refuses any other (`src/mp/mod.rs` lines 13 to 20). 0.5.0 builds on all five. Used on x86_64 only ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decisions 3 and 5) | Builds on all five, also with the macro used under `#![forbid(unsafe_code)]`; no `target_arch` gate in `src/` | Builds on all five; no `target_arch`, `target_has_atomic` or `asm!` in `src/`; riscv64 atomics in B.5 |
| **MSRV** against 1.100 | 0.6.5: none declared, edition 2024, needs nightly; 0.5.0: 1.77 | 1.56.0 | 1.71 (`lock_api` 1.71.0) |
| **Transitive dependencies** (`cargo tree -e normal,build`, same on every target) | 0.6.5: none (optional `uuid`); 0.5.0: `bitflags` | none | default features: `lock_api`, `scopeguard`; `default-features = false` with `spin_mutex`, `once`: none |
| **Build script, proc-macro** | none (`build = false`, no `build.rs`, no `proc-macro`) | none | none (`lock_api`: `build = false`) |
| **Maintenance** | 0.6.2 to 0.6.5 published from `robotman2412/limine-boot-rust` (2026-03-27 to 2026-06-07); 0.5.0 (2025-06-05) from the earlier repository, now `jasondyoungberg/limine-rs`; neither repository archived | releases 2.12.1 to 2.13.2 between 2026-06-02 and 2026-09-10; repository pushed 2026-10-17, not archived | 0.12.3 2026-08-17; three unsoundness fixes in 2026 (0.12.0, 0.12.1, 0.12.2); moved to Codeberg in 0.12.0; not archived |
| **Verdict** | **Rejected for M2** (#114): 0.6.5 needs nightly; 0.5.0 defaults to a deprecated base revision and is off the line the name now publishes. #114 writes the requests it uses (B.3) | **Left to the first chunk that declares a flags type**; none of #111 to #115 does. It meets every criterion measured here | **Left to the first chunk that shares state between harts or with an interrupt handler**; none of #111 to #115 does. If admitted, with `default-features = false` (B.5) |

Sources for each row are in the crate's section below.

## B.3 `limine`

**What it is.** Rust types for the Limine boot protocol: the base revision tag, the request start and end markers, one request type per feature with its ID, and the response types (`limine` 0.6.5 `src/lib.rs` lines 24 to 92, `src/request.rs`). Manifest: `license = "MIT OR Apache-2.0"`, `edition = "2024"`, no `rust-version`, `build = false`, one optional dependency `uuid` (log "RESULT Part B manifests").

**Stable Rust.** 0.6.5's `src/lib.rs` line 6 is `#![feature(ptr_metadata)]`, used for `core::ptr::from_raw_parts` in `src/framebuffer.rs` lines 54, 58 and 62. On rustc 1.100.0 every build fails with "error[E0554]: `#![feature]` may not be used on the stable release channel", on all five targets; 0.6.2 has the same line (log "RESULT Part B builds", "RESULT Part B ADR 0005 targets"). ADR 0005 decision 6 rules out a nightly feature, so no 0.6.x release can be used. The manifest declares no `rust-version` that would have shown this.

**The earlier line.** 0.5.0 (2025-06-05, `rust-version = "1.77"`, depends on `bitflags` 2) builds on stable for all five targets (log "RESULT Part B builds", "RESULT Part B ADR 0005 targets"). Its `BaseRevision::new()` requests base revision 3 (`limine` 0.5.0 `src/lib.rs` lines 87 to 90), and the protocol says "Base revision 0 through 5 are considered deprecated" (`limine` 12.11.2, `limine-protocol/PROTOCOL.md`, "Base Revisions"); revision 6 changes the aarch64, riscv64 and loongarch64 entry state ("Base Revision 6"), which ADR 0005's boot-path note relies on. Whether 0.5.0's types can request revision 6 and still match its responses was not checked: *unverified*. The crate name's newer releases come from a different repository than 0.5.0 (log "RESULT Part B maintenance"), so staying on 0.5.0 means a line that gets no further releases under that name. *Reasoning.*

**Against the protocol.** The protocol text is `limine` 12.11.2 in `reference/`; it is not in `reference/text/` because the entry is a release archive, so `limine-protocol/PROTOCOL.md` was read from the archive, its checksum equal to the manifest's (log "RESULT Part B Limine protocol"). What the crate replaces, per the protocol:

- A **base revision tag**, "a set of 3 64-bit values ... on an 8-byte aligned boundary", the third set to 0 by a bootloader that supports the revision ("Base Revisions"). 0.6.5 provides it with `MAX_SUPPORTED = 6` (`src/lib.rs` line 40) and reads the result with a volatile read (lines 56 to 68).
- **Start and end markers**, which base revision 2 made binding rather than hints ("Requests Delimiters"); 0.6.5 `src/lib.rs` lines 71 to 92.
- **Requests**: an ID of four 64-bit values, the first two common to all, a `revision`, and a `response` pointer the bootloader fills or leaves untouched ("Request"); responses start with a `revision` ("Response"). 0.6.5 defines one generic request type with a constant ID per feature (`src/request.rs` lines 20 to 45 and the constructors to line 665). Of the protocol's features, "TPM Event Log" and "Entropy" have no request in 0.6.5 (log "RESULT Part B Limine protocol").
- **Pointer rules**: response pointers carry the HHDM offset ("General Notes"). The crate turns them into references and slices, which is where its 52 `unsafe` blocks are (`src/request.rs`, `src/framebuffer.rs`, `src/file.rs`, `src/flanterm.rs`; log "RESULT Part B unsafe count").

**`unsafe`.** 0.6.5: 52 blocks, 2 `unsafe fn` (`Request::new_raw`, `src/request.rs` line 37; `as_slice_mut`, `src/framebuffer.rs` line 61), 6 `unsafe impl` of `Send` and `Sync` (`src/lib.rs` lines 35 and 36, `src/request.rs` lines 31, 32, 74, 75), and the function-pointer types `EntryPoint` and `MpGotoFunction` (log "RESULT Part B unsafe count"). 0.5.0: 37 blocks, 34 impls.

**Writing it ourselves** (*reasoning*). M2's x86_64 boot (#114) needs the base revision tag, the two markers and the requests its boot-information adapter reads: memory map and HHDM at least, and RSDP and MP when later chunks need them ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 1). Each is a `#[repr(C)]` structure whose IDs and fields are written from `PROTOCOL.md`, a specification, not from the crate. The `unsafe` is the same as the crate's: volatile reads of the tag and of each `response` field, and turning response pointers into references or slices. It sits in the module that #114 chooses for the response walk (`kernel-image`'s `entry` or an allowed module of `hw`, per [ADR 0010](../../adr/0010-crate-and-workspace-layout.md)'s open item), which needs `unsafe` either way. The requests must also survive the linker's garbage collection ([boot-path §5](../boot-path/5-linker-scripts-and-images.md)), with or without the crate. The cost is a few `#[repr(C)]` structures per request; when Limine adds a feature, we add it ourselves.

**Verdict.** Rejected for M2. 0.6.5 is excluded by ADR 0005's stable-only toolchain; 0.5.0 builds, but it defaults to a deprecated base revision, its fit with revision 6 is unverified, and it is off the line the crate name now publishes. If a later stable 0.6.x release appears, it is a new candidate.

## B.4 `bitflags`

**What it is.** A `macro_rules!` macro, `bitflags!`, that generates a flags type over an integer, with set operations, iteration and text formatting (`bitflags` 2.13.2 `src/lib.rs`, `src/public.rs`, `src/internal.rs`, `src/traits.rs`). Manifest: `license = "MIT OR Apache-2.0"`, `rust-version = "1.56.0"`, `build = false`, no default features, optional `arbitrary`, `bytemuck`, `serde_core` (log "RESULT Part B manifests").

**`unsafe`.** None in the crate's own code: `src/lib.rs` line 273 sets `forbid(unsafe_code)` except under `test`, and line 272 makes it `no_std` without the `std` feature. The two `unsafe impl` (`bytemuck::Pod`, `Zeroable`) are in a macro template in `src/external.rs` lines 236 and 243, used only with the `bytemuck` feature (log "RESULT Part B unsafe count"). The macro expands into the user's crate, so a crate under `#![forbid(unsafe_code)]` can use it: a `bitflags!` type of `u64` built under `forbid` on all five targets (log "RESULT Part B builds"). *Reasoning:* expanded code is ours for the lints, so ADR 0006's `forbid` and `deny` apply to it, unlike a dependency's own code, which is built with `--cap-lints allow` ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)).

**Architectures.** No `target_arch` or `target_os` gate in `src/` (only feature gates); builds on all five targets (log "RESULT Part B builds", "RESULT Part B ADR 0005 targets").

**Maintenance.** Releases about monthly from 2026-05-29 to 2026-09-10; 2.12.0 was yanked for a macro-recursion regression and replaced four days later (CHANGELOG at 2.13.2; log "RESULT Part B maintenance"). Hubris's, Redox's and Asterinas's kernels depend on it ([A.3](a-practice.md#a3-what-the-practice-shows)).

**Writing it ourselves** (*reasoning*). One flags type is a newtype over the integer, named constants, `BitOr`, `BitAnd`, `Not` and `contains`, `insert`, `remove`: no `unsafe`, a few dozen lines per type, or one small `macro_rules!` shared by them. Our own types would lack the crate's iteration over named flags, parsing and formatting unless we wrote those too. The risk is low either way; the trade is lines against a table row.

**Verdict.** Left to the first chunk that declares a flags type. #111 to #115 (the skeleton, the three boots with serial and a panic handler, and the CI boot tests, per their issue text) declare none; *reasoning:* page-table and capability flags come later. The crate meets every criterion measured here (licence, no `unsafe` in its own code, no dependency, no build-time code, all targets, MSRV), so that chunk adds one row with `default-features = false`.

## B.5 `spin`

**What it is.** Spinning locks for `no_std`: `Mutex` (a spin, ticket or fair variant), `RwLock`, `Once`, `LazyLock`, `Barrier`, each behind a feature, plus `lock_api` implementations (`spin` 0.12.3 `src/lib.rs` lines 72 to 251). Manifest: `license = "MIT"`, `rust-version = "1.71"`, `build = false`; default features are `lock_api`, `mutex`, `spin_mutex`, `rwlock`, `once`, `lazylock`, `barrier` (log "RESULT Part B manifests").

**`unsafe` and dependencies.** The whole crate has 49 blocks, 26 functions and 35 impls; the five files the features `spin_mutex` and `once` compile have 27, 12 and 12 (log "RESULT Part B unsafe count"). With default features `cargo tree` adds `lock_api` 0.4.14 (208 blocks, 43 functions, 32 impls, 14 `unsafe` traits) and `scopeguard` 1.2.0; with `default-features = false` and those two features, no dependency at all (log "RESULT Part B cargo tree").

**Soundness record.** The crate's CHANGELOG at 0.12.3 records three unsoundness fixes in 2026: `FairMutex` (0.12.0), `RwLock`'s `try_upgrade` through `lock_api` (0.12.1), and `Once`'s `force_into_inner`, `try_into_inner` and `into_inner_unchecked` (0.12.2, 2026-07-13). On 2026-07-13 releases 0.11.1, 0.10.1, 0.9.9, 0.8.1 and 0.7.2 were published and 0.12.1, 0.12.0, 0.11.0, 0.10.0 and 0.9.8 are yanked (log "RESULT Part B maintenance"); *reasoning:* the same day as the `Once` fix suggests a backport to each line, which the CHANGELOG does not say. The advisory database holds three earlier `spin` advisories (2019 and 2023), none affecting 0.12.3 (log "RESULT Part B cargo deny").

**riscv64 atomics** ([ADR 0008](../../adr/0008-riscv64-atomics.md)). `spin` uses `core::sync::atomic` (or `portable-atomic`, off by default) and has no `target_arch` code (`src/lib.rs` lines 72 to 78; log "RESULT Part B spin on riscv64"), so the riscv64 instructions are what rustc's LLVM emits for those calls, as it would for our own lock. Measured in a release build of a lock and a `Once` (log "RESULT Part B spin on riscv64", "RESULT Part B ADR 0005 targets"):

- **`Mutex::lock`** on `riscv64gc` and `riscv64imac`: an `amoor.w.aq` (Zaamo) and a `pause` while waiting. An AMO needs no loop (ADR 0008, Context).
- **`Once`'s `compare_exchange`** on a byte: an LR/SC loop on the containing word, `lr.w.aq`, `and`, a forward branch out, `xor`, `and`, `xor`, `sc.w`, a backward branch. The manual's constrained loop allows at most 16 instructions, only base-ISA instructions between LR and SC excluding "loads, stores, backward jumps, taken backward branches, JALR, FENCE, and SYSTEM instructions", and needs "a memory region with the LR/SC eventuality property" (`riscv-isa-manual` 20261127, Vol. I §5.2.1). *Reasoning:* the emitted loop meets the instruction rules; whether the memory region has the eventuality property is the platform's to state, as ADR 0008 leaves the PMA question open, and it applies equally to our own code.
- **`pause`** is "a HINT"; it "is encoded as a FENCE instruction with pred=W, succ=0" (`riscv-isa-manual` 20261127, Vol. I §4.19); "Because the successor set is null, however, PAUSE does not mandate any particular memory ordering—hence, it truly is a HINT" (same section). It lies outside the LR/SC sequences above.

ADR 0008 requires the A extension (Zaamo and Zalrsc) on riscv64, so both shapes are within the minimum. On aarch64 the same calls emit `ldaxrb` / `stxrb` loops, and on x86_64 `lock cmpxchgb` (log "RESULT Part B spin on riscv64").

**Interrupts.** `spin`'s source and README never mention interrupts (log "RESULT Part B spin on riscv64"); its locks do not mask them. *Reasoning:* a lock a handler can also take needs interrupts masked while held, on the same core, or it deadlocks; a kernel wraps `spin`'s lock for that, or writes its own.

**Writing it ourselves** (*reasoning*). A spin mutex is an atomic flag, an `UnsafeCell`, an `unsafe impl Sync` and a guard whose `Drop` releases with `Release` ordering; `Once` is a small state machine on one atomic byte. The `unsafe` is a handful of lines in whichever ADR 0006 named module holds the core's synchronisation, and the same atomics are emitted. The hard part is not the size but the edge cases `spin`'s own fixes show: panics during initialisation, guard lifetimes, and the orderings. Our version would also mask interrupts, which `spin` does not.

**Verdict.** Left to the first chunk that shares state between harts or with an interrupt handler. #111 to #115 boot one hart, write to the serial port and print a panic, per their issue text; *reasoning:* none of these needs a lock. If a later chunk admits `spin`, the row names version 0.12.3 or later (0.9.8 is yanked), `default-features = false` with only the features used (no `lock_api`, so no dependency), and the interrupt-masking wrapper; the riscv64 code it emits is within ADR 0008's minimum.

## B.6 The serial candidates and how they were chosen

#112 (riscv64), #113 (aarch64) and #114 (x86_64) each write to a serial port. Measured with QEMU 11.1.3, the devices are an NS16550A by MMIO at 0x1000_0000 on riscv64 `virt`, a PL011 by MMIO at 0x0900_0000 on aarch64 `virt`, and a 16550-compatible ISA serial port at I/O port 0x3F8 on x86_64 `q35` ([chunk 014 log](../../chunks/014-exokernel-interface/log.toml), "console devices measured here"). So a 16550 crate must offer **both** MMIO (riscv64) and port I/O (x86_64), or two crates are needed. The riscv64 node has no `reg-shift` and a `clock-frequency` of 3686400 (log "RESULT Part B serial riscv64 devicetree"). For an `ns16550` node, `reg-shift` "Specifies in bytes how far the discrete device registers are separated from each other" and "If unspecified, the default value is 0." (`devicetree` 0.4, §4.2.2, Table 4.6). So the registers are one byte apart.

**Finding them.** Three web searches, with their result URLs, and the sparse index entry of each name found (log "Part B serial web searches"). At most two per device were chosen (log "decision step 4"):

- **16550.** `uart_16550` 0.10.0 is the only one found with both port I/O and MMIO. `ns16550a` 1.0.1 has no dependency at all. `uart8250` was not examined: MMIO only, with a dependency more than `ns16550a`.
- **PL011.** `arm-pl011-uart` 0.6.0 is published by Arm. `pl011-uart` 0.2.0 turned out deprecated and empty once fetched, so `arm_pl011` 0.1.1 was examined in its place.

Use in Hermit or Asterinas ([A.3](a-practice.md#a3-what-the-practice-shows)) was not a reason for the choice.

**Method.** As B.1, on repository commit `8fbd6660da94c6f033c7b61ec24da7ec1190b398` with the same tools, in a new scratch workspace (log "decision step 4", "RESULT Part B serial fetch"). Two additions:

- **Probes.** A probe per access kind calls the constructor a kernel would call, so a build shows whether that path exists on each target. The emitted loads and stores were then read with `llvm-objdump` (log "RESULT Part B serial port I/O and MMIO").
- **Datasheets.** `reference/text/` has no 16550 or PL011 document. Register facts are checked against the publishers' datasheets (log "RESULT Part B serial datasheets"):
  - **16550.** TI's TL16C550C datasheet, SLLS177I (March 2021), [ti.com/lit/ds/symlink/tl16c550c.pdf](https://www.ti.com/lit/ds/symlink/tl16c550c.pdf). This is TI's 16550-compatible part: TI's PC16550D datasheet could not be downloaded (404).
  - **PL011.** Arm's *PrimeCell UART (PL011) Technical Reference Manual*, ARM DDI 0183G, r1p5, [documentation-service.arm.com](https://documentation-service.arm.com/static/5e8e36c2fd977155116a90b5).

## B.7 The serial candidates in a table

| | `uart_16550` | `ns16550a` | `arm-pl011-uart` | `arm_pl011` |
|---|---|---|---|---|
| **Device, access** | 16550; port I/O and MMIO | 16550; MMIO only | PL011; MMIO | PL011; MMIO |
| **Version examined** | 0.10.0 (2026-12-07) | 1.0.1 (2026-04-12) | 0.6.0 (2026-11-13) | 0.1.1 (2026-09-14) |
| **Licence** (manifest; log "RESULT Part B serial manifests") | `MIT OR Apache-2.0`; both on `deny.toml`'s list | `MIT`; on the list | `MIT OR Apache-2.0`; both on the list | `GPL-3.0-or-later OR Apache-2.0 OR MulanPSL-2.0`; passes through `Apache-2.0` |
| **`cargo deny`**, the repository's `deny.toml`, one run over all four and their trees: `advisories ok, licenses ok, sources ok` (log "RESULT Part B serial cargo deny") | no advisory | no advisory | one `zerocopy` advisory (RUSTSEC-2023-0074), patched from 0.7.31, so not 0.8.66 | no advisory |
| **`unsafe`** (blocks / functions / impls; log "RESULT Part B serial unsafe count") | 55 / 19 / 1, of which 10 blocks are in test modules | 6 / 0 / 0 | 0 / 0 / 1. With `default-features = false`, its tree adds `safe-mmio` 0.4.2 at 105 / 62 / 1 and `zerocopy` 0.8.66 at 325 / 68 / 112, with 30 `unsafe` traits | 1 / 0 / 2. `tock-registers` 0.8.1 adds 8 / 0 / 0 |
| **Architectures** (log "RESULT Part B serial builds", "RESULT Part B serial port I/O and MMIO") | Builds on all five. Port I/O exists only on x86 by `cfg`: the probe fails on aarch64 and riscv64 with E0599. MMIO is byte-wide with a stride, so it is usable for riscv64 | Builds on all five. MMIO only, so no use for x86_64's COM1. Stride fixed at 1 | Builds on all five; used on aarch64 only | Fails on all five on stable (E0554) |
| **MSRV** against 1.100 | 1.91.0 | none declared; builds on 1.100.0 | 1.88 | needs nightly |
| **Transitive dependencies** (`cargo tree -e normal,build`, the same on every target; log "RESULT Part B serial cargo tree") | `bitflags` | none | Default: 15 packages. `default-features = false`: `bitflags`, `safe-mmio`, `zerocopy`, `zerocopy-derive`, `thiserror`, `thiserror-impl`, `proc-macro2`, `quote`, `syn` 2 and 3, `unicode-ident` | `tock-registers` |
| **Build script, proc-macro** (log "RESULT Part B serial build-time code") | none | none | none in the crate. Its tree runs four build scripts (`proc-macro2`, `quote`, `thiserror`, `zerocopy`) and two proc-macros (`thiserror-impl`, `zerocopy-derive`), also without default features | none |
| **Maintenance** (log "RESULT Part B serial maintenance") | Seven releases since 2026-03-20, six of them new 0.x minor versions. Repository not archived, pushed 2026-12-08 | 1.0.1 2026-04-12. Repository not archived, last push that day | Releases from 0.2.0 (2025-02-25) to 0.6.0, three of them in 2026. The repository's state could not be read: *unverified* | 0.1.1 2026-09-14, after a yanked 0.3.0 |
| **Verdict** | **Rejected for M2** (#112, #114) in favour of our own transmit path; a candidate again for a chunk that needs receive or interrupts (B.8) | **Rejected** (B.9) | **Rejected for M2** (#113) (B.10) | **Rejected** (B.11) |

`pl011-uart` 0.2.0 (`MIT OR Apache-2.0`) is not in the table: it has no code (B.11).

## B.8 `uart_16550`

**What it is.** A 16550 driver over a `Backend` that reads and writes one register by offset: `PioBackend` for port I/O and `MmioBackend` for MMIO, plus a `Uart16550Tty` wrapper (`uart_16550` 0.10.0 `src/backend/`, `src/lib.rs`, `src/tty.rs`). Manifest: `license = "MIT OR Apache-2.0"`, `rust-version = "1.91.0"`, `edition = "2024"`, `build = false`, no default features (log "RESULT Part B serial manifests").

**Port I/O against MMIO.**

- **Port I/O.** `PioBackend` uses `asm!` with `inb` and `outb` (`src/backend/pio.rs` lines 38 and 53). It and `Uart16550::new_port` are compiled only under `cfg(any(target_arch = "x86", target_arch = "x86_64", doc))` (`src/backend/mod.rs` lines 48 and 52, `src/lib.rs` line 339).
- **MMIO.** `MmioBackend` takes a base address and a stride (`new_mmio`, `new_mmio_from_address`, `src/lib.rs` lines 404 and 448). Each access is one byte: `read_volatile` and `write_volatile` on riscv64, and `asm!` with `ldrb` and `strb` on aarch64 (`src/backend/mmio.rs` lines 13 to 56).
- **Measured.** On x86_64 the port-I/O probe has 44 `inb` and 13 `outb`. On riscv64gc and aarch64 it fails, "error[E0599]: no associated function or constant named `new_port` found". The MMIO probe on `riscv64gc` and `riscv64imac` has only `lbu` and `sb` (log "RESULT Part B serial port I/O and MMIO").

So one crate covers #112's riscv64 device, with stride 1 (`reg-shift` 0, B.6), and #114's COM1. The constructors are `unsafe fn` (`src/lib.rs` lines 377, 404, 448), so the caller states that the address is the device's.

**Against the datasheet.** The register map is the 16550's. The LSR is at A2..A0 = HLH, and the divisor latch LSB and MSB are at LLL and LLH with DLAB set (SLLS177I, §7.7, Table 7-1). "Bit 7 must be set to access the divisor latches" (§7.7.7). LSR bit 5 is set when the transmitter holding register is empty (§7.7.8).

`init` (`src/lib.rs` line 566) does the following in order:

1. checks the device is present;
2. clears LCR and IER;
3. sets DLAB and writes the two divisor bytes one byte each;
4. writes LCR without DLAB, then FCR;
5. drains the receiver;
6. writes MCR;
7. waits for the transmitter.

That follows the datasheet's register selection; whether each step suits a given board was not checked.

**`unsafe`.** 55 blocks, 19 functions and one `unsafe impl Send for MmioBackend` (`src/backend/mmio.rs` line 80). 10 of the blocks are in `#[cfg(test)]` modules, which leaves 45 blocks outside them (log "RESULT Part B serial unsafe count"). The crate denies `clippy::undocumented_unsafe_blocks` and `clippy::missing_safety_doc` (`src/lib.rs` lines 165 to 173). That is its own rule: a dependency is built with `--cap-lints allow`, so the workspace's lints do not reach it ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)).

**Maintenance.**

- **Releases.** Seven releases from 0.5.0 (2026-03-20) to 0.10.0 (2026-12-07) by one publisher; 0.4.0 (2025-07-24) by another.
- **Changes.** The CHANGELOG lists breaking changes in 0.9.0 and 0.10.0. 0.9.0 raised the MSRV to 1.91.0 and says tests "found 12 bugs, all fixed now".
- **Repository.** Not archived, pushed 2026-12-08 (log "RESULT Part B serial maintenance").

*Reasoning:* a 0.x crate that breaks about every two months makes each update a reviewed diff in `hw`.

**Verdict.** **Rejected for M2** (#112, #114). It meets the licence, build-time and architecture criteria, and has one dependency, `bitflags`. Against it, *reasoning* by two admission criteria, that the audit stays tractable and that the choice stays reversible:

- **Audit.** M2's three chunks only transmit bytes. For that, the crate adds 45 non-test `unsafe` blocks and assembly to role 2's audit, where our own transmit path has a handful (B.12).
- **Updates.** Its frequent breaking releases add update work.
- **Reversibility.** Replacing it later would touch only `hw` either way.

It is the first candidate to re-examine when a chunk needs receive, interrupts, modem lines or real 16550 hardware. That is where its `init`, the loopback self-test its `Uart16550Tty` runs and its bug fixes (CHANGELOG 0.9.0) are worth more than their audit cost.

## B.9 `ns16550a`

**What it is.** A 16550 driver over a base address, with transmit, receive and configuration (`ns16550a` 1.0.1 `src/lib.rs`). Manifest: `license = "MIT"`, `edition = "2024"`, no `rust-version`, `build = false`, no dependencies (log "RESULT Part B serial manifests").

**Port I/O against MMIO.** MMIO only, with the registers one byte apart: every access is `base_address` plus a fixed offset (`src/lib.rs` lines 255 to 440). It cannot drive x86_64's COM1, and it would not fit a board whose `reg-shift` is not 0.

**Soundness** (*reasoning*). `Uart::new(base_address: usize)` is a safe `const fn` (`src/lib.rs` line 255), and the safe methods write through that address. Safe code can therefore write to any address, which is unsound by Rust's rules. ADR 0006 rule 3 asks every `unsafe` to carry a `SAFETY` comment; the crate's six blocks have none, and it sets only `#![warn(missing_docs)]` (line 44).

**Against the datasheet.**

- **The divisor store.** `init` stores the divisor with one 16-bit write (line 303). The emitted code is `sh` at offset 0 (log "RESULT Part B serial port I/O and MMIO"). The datasheet gives the divisor latch LSB and MSB as two separate register addresses (SLLS177I, Table 7-1).
- **What is left unwritten.** `init` never writes IER or MCR (lines 290 to 314).
- **The clock.** Its divisors assume a fixed input clock (`BAUD115200 = 0x00_01`, line 154), while QEMU's node gives 3686400 Hz (B.6).

Whether QEMU's or a real 16550 accepts the 16-bit store is *unverified*: not run.

**Maintenance.** 1.0.1 (2026-04-12) after 1.0.0 five days earlier; first release 2021-08-29. Repository not archived (log "RESULT Part B serial maintenance").

**Verdict.** **Rejected.**

- **Soundness.** It offers a safe constructor over a raw address.
- **Coverage.** It has no port I/O, so x86_64 would need a second crate anyway.
- **Hardware.** Its divisor write is not byte-wide.

## B.10 `arm-pl011-uart`

**What it is.** A PL011 driver over a `safe-mmio` pointer to the register block. Manifest: `license = "MIT OR Apache-2.0"`, `rust-version = "1.88"`, `edition = "2024"`, `build = false`; dependencies `bitflags`, `safe-mmio`, `thiserror`, `zerocopy` with `derive`, and optionally `embedded-hal-nb` and `embedded-io`, both on by default (log "RESULT Part B serial manifests"). `Uart::new` is a safe `const fn` taking a `UniqueMmioPointer` (`src/lib.rs` line 352), so the `unsafe` claim that the address is the device's is made by whoever creates that pointer. The register offsets in its comments match the TRM: UARTFR at 0x018 and UARTCR at 0x030 (`src/lib.rs` lines 214 and 226; ARM DDI 0183G, §3.2, Table 3-1). Its TXFF bit is `1 << 5` (`src/lib.rs` line 118), as the TRM gives it: "the TXFF bit is set when the transmit FIFO is full" (§3.3.3).

**`unsafe` and build-time code.**

- **The crate itself.** Its own code has no `unsafe` block and one `unsafe impl Sync for Uart` (`src/lib.rs` line 539). It denies `clippy::undocumented_unsafe_blocks` and `unsafe_op_in_unsafe_fn` (lines 6 and 7).
- **Its `unsafe` dependencies.** The `unsafe` is in its dependencies. `safe-mmio` 0.4.2 has 105 blocks, 62 functions and 8 `#[unsafe(...)]` attributes, with an aarch64 assembly backend. `zerocopy` 0.8.66 has 325 blocks, 68 functions, 112 impls and 30 `unsafe` traits (log "RESULT Part B serial unsafe count").
- **Without default features.** With `default-features = false` the tree is still eleven packages. It runs four build scripts and compiles two proc-macros, `thiserror-impl` and `zerocopy-derive`, with `syn` 2 and `syn` 3 (log "RESULT Part B serial cargo tree", "RESULT Part B serial build-time code").

**Maintenance.** Releases from 0.2.0 (2025-02-25) to 0.6.0 (2026-11-13), three of them in 2026. The repository is on git.trustedfirmware.org, whose log could not be read here, so whether it is active is *unverified* (log "RESULT Part B serial maintenance").

**Verdict.** **Rejected for M2** (#113).

- **Criterion (3).** Its tree runs four build scripts and two proc-macros at build time. Each would have to be named and admitted for a PL011 transmit path.
- **Criterion (1).** The audit surface is `safe-mmio` and `zerocopy`, several hundred `unsafe` blocks, against a few lines of our own (B.12).

*Reasoning:* the crate's own code is careful, and the cost is its tree, not the crate.

## B.11 `arm_pl011` and `pl011-uart`

**`arm_pl011` 0.1.1.** A PL011 driver over `tock-registers` (`src/pl011.rs`), with the licence `GPL-3.0-or-later OR Apache-2.0 OR MulanPSL-2.0`, which `cargo deny` passes through `Apache-2.0` (log "RESULT Part B serial cargo deny").

- **Stable Rust.** `src/lib.rs` lines 2 and 3 are `#![feature(const_option)]` and `#![feature(const_nonnull_new)]`. Every build on rustc 1.100.0 fails with E0554, on all five targets (log "RESULT Part B serial builds"). ADR 0005 decision 6 excludes it.
- **Soundness** (*reasoning*). `Pl011Uart::new(base: *mut u8)` is a safe `const fn` (`src/pl011.rs` line 51), which is unsound like `ns16550a`'s constructor.
- **Its `init`.** It unmasks the receive interrupt (`src/pl011.rs` line 72).

Maintenance: 0.1.1 published 2026-09-14, after a 0.3.0 that is yanked. **Rejected.**

**`pl011-uart` 0.2.0.** Its `src/lib.rs` is only a licence header. Its README says "This crate is deprecated. Please use" `arm-pl011-uart`, and its CHANGELOG for 0.2.0 says "Deprecated in favour of `arm-pl011-uart` crate." (log "RESULT Part B serial unsafe count", surprise entry). **Rejected:** there is nothing to use.

## B.12 Writing the serial drivers ourselves

*Reasoning*, priced from the datasheets.

**16550, transmit only** (#112, #114):

- **Sending a byte.** Wait until LSR (offset 5) bit 5 is set (transmitter holding register empty), then write the byte to the transmitter holding register (offset 0) (SLLS177I, Table 7-1, §7.7.8).
- **Optional initialisation.** About six byte writes, from a constant table:
  1. IER = 0;
  2. LCR with DLAB set, then the two divisor bytes (§7.7.7);
  3. LCR for 8N1;
  4. FCR.
- **Register access.** One trait method with two implementations:
  - **x86_64.** `in` and `out` by inline assembly on port 0x3F8 plus the offset (`intel-sdm` 325462-093, Vol. 2A "IN—Input From Port", Vol. 2B "OUT—Output to Port").
  - **riscv64.** A volatile byte read and write at the base plus the offset shifted by `reg-shift`.

About 40 to 80 lines with the trait. Receive and interrupts are left for later.

**PL011, transmit only** (#113):

- **Sending a byte.** Wait while UARTFR (0x018) bit 5, TXFF, is set, then write UARTDR (0x000) (ARM DDI 0183G, Table 3-1, §3.3.3).
- **Initialisation.** UARTCR resets to 0x0300 with UARTEN clear, and "0 = UART is disabled" (Table 3-1, §3.3.8). So outside QEMU the driver writes UARTIBRD, UARTFBRD and UARTLCR_H, then sets UARTEN and TXE in UARTCR.

About 30 to 60 lines. The spikes already write one byte with a single volatile store and no initialisation on both `virt` machines, and printed their markers under QEMU 11.1.3 (`spikes/entry-state/src/main.rs` lines 15 to 29; [spikes/entry-state/README.md](../../../spikes/entry-state/README.md), "What it showed"). *Reasoning:* QEMU's model is more forgiving than hardware there.

**Where the `unsafe` lives, either way.** In `hw`'s module for the architecture, gated `cfg(all(target_os = "none", target_arch = …))` and allowed by name ([ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decisions 1, 4 and 5; [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) rules 1 and 2).

- **With a crate.** The module still holds the `unsafe` calls that name the device's address (`new_port` or `new_mmio` for `uart_16550`, `UniqueMmioPointer::new` for `arm-pl011-uart`). The crate's own `unsafe` sits outside the workspace's lints (C.5).
- **Without one.** The module holds a few volatile accesses or two `asm!` statements, each with a `SAFETY` comment under ADR 0006 rule 3. The rest of the driver (the polling loop, the init sequence) is safe code above a register-access trait. That code can be host-tested against a stand-in, as ADR 0006 rule 6 and ADR 0010 decision 4 provide.
- **What Miri and QEMU cover.** Miri does not run assembly (ADR 0006 rule 7). So the x86_64 port I/O is tested under QEMU only, with or without the crate.

**Summary.** For M2's transmit-only serial, our own code is two small modules: about 70 to 140 lines in all, under a dozen `unsafe` blocks, no dependency and no build-time code. The crates bring 45 (`uart_16550`) or several hundred (`arm-pl011-uart`'s tree) `unsafe` blocks into role 2's audit. They also bring receive, interrupt and error handling that M2 does not use.
