# 019: Workspace skeleton: the four crates and their checks

- **Status:** Implemented (PR #126, 2026-12-15)
- **Kind:** build · **Milestone:** M2 (boot skeleton) · **Depends on:** [ADR 0010](../../adr/0010-crate-and-workspace-layout.md) (#110, merged) and [ADR 0011](../../adr/0011-external-crate-dependencies.md) (chunk 018, #109, merged) · **Decides:** no ADR (annotates ADR 0006 decisions 2 and 15, ADR 0010's open items)
- **Issue:** #111
- **Estimated size:** about 800 changed lines excluding tests: crates about 150, `xtask` about 500, manifests and `deny` files about 80, documents about 100

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

Choices the maintainer made are marked *(maintainer)* and are in `log.md`; choices I made myself are marked *(my call)*.

## 1. Summary

This chunk creates the four crates of ADR 0010 (`abi`, `kernel`, `hw`, `kernel-image`) under `crates/`, as empty roots with their lint shape, and the checks that keep them in that shape: the `unsafe` policy check of ADR 0006 decision 15, bare-metal clippy per crate and triple, the `wrappers` bans on a wrong dependency edge, and the allowlist file of ADR 0011. It comes first in M2 because every later chunk adds code to a crate that exists and is checked. At the end `cargo xtask ci` passes with the crates in the workspace, and each of the three triples builds `kernel-image`.

## 2. Goals and non-goals

Goals: ADR 0010's "What M2's first chunk creates", in G.6's order, plus ADR 0011 decisions 4 and 5 (the allowlist file, `--locked`, and the four items ADR 0011 left unverified).

Non-goals, each owned elsewhere:

- Miri ([ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) decision 15: the first chunk with a host-tested confined module).
- `cargo xtask build` and `run --arch`, QEMU, Limine, the runner flags (#112).
- Serial output and a real panic handler (#113 to #115); the boot jobs (#115).
- `guest-rt`, the guests, `loader`, `boot-handover` (M4, or never).
- Any traits in `kernel` for reaching hardware, and any layout in `abi` (ADR 0010: added with the code that needs them).
- Any crate from outside the workspace: none is admitted, so `docs/dependencies.md` gets no row (ADR 0011).
- The check that allow entries, rows and `Cargo.lock` agree (ADR 0011 "Consequences": the first chunk that admits a crate).

## 4. Reference-level design

### 4.1 Toolchain and workspace

- `rust-toolchain.toml` `targets` gains `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf` (ADR 0005 decision 6), keeping the three already listed, which `spike check` builds for.
- The root `Cargo.toml` `members` becomes `xtask` and the four crates; `exclude = ["spikes"]`, resolver 3 and `[workspace.lints]` stay. No `default-members`. Each member has `[lints] workspace = true` and the `[workspace.package]` fields, as `xtask` has. The root `Cargo.toml` has a `[workspace.dependencies]` entry for each of `abi`, `kernel` and `hw` (`{ path = "crates/<name>" }`), and a member names a core crate as `<name>.workspace = true`, so that `[bans.workspace-dependencies] duplicates = "deny"` of §4.5 passes *(maintainer; amended 2026-12-14, step 7 found `workspace-duplicate` for `abi` and `kernel` with plain path dependencies)*.
- The crates sit in `crates/abi`, `crates/kernel`, `crates/hw`, `crates/kernel-image` *(maintainer)*. `crates/README.md` and one README per crate say what the crate owns and its lint shape; `check-docs` requires each.

### 4.2 The crates

| Crate | Root | Dependencies | Contents now |
|---|---|---|---|
| `abi` | `lib.rs`: `#![no_std]`, `#![forbid(unsafe_code)]` | none | a crate doc comment |
| `kernel` | `lib.rs`: `#![no_std]`, `#![forbid(unsafe_code)]` | `abi` | a crate doc comment |
| `hw` | `lib.rs`: `#![no_std]`, `#![deny(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]`, `#![deny(clippy::missing_safety_doc)]` | `abi`, `kernel` | modules `x86_64`, `aarch64`, `riscv64`, each `#[allow(unsafe_code)]` and gated `cfg(all(target_os = "none", target_arch = "…"))`, each empty but for a doc comment; module `host`, gated `cfg(not(target_os = "none"))`, safe (`#![forbid(unsafe_code)]` in the module) |
| `kernel-image` | `main.rs`: `#![cfg_attr(target_os = "none", no_std, no_main)]` *(amended, see below)*, the same three `deny` attributes | `abi`, `kernel`, `hw` | module `entry`, `#[allow(unsafe_code)]`, holding `#[unsafe(no_mangle)] pub(crate) extern "C" fn _start() -> !` that loops; a safe module `panic` with a `#[panic_handler]` that loops. Both stubs are replaced by #113 to #115 *(my call)* |

`hw` and `kernel-image` use the `deny` attributes of ADR 0006 decision 2. The `entry` stub makes the allowed module hold something the lint would otherwise reject (`no_mangle`), so the policy check has a real `allow` to find *(my call)*. `kernel-image`'s per-architecture entry code is gated as ADR 0010 decision 4 says when it arrives; the stub is architecture-independent. *(maintainer; amended 2026-12-14, review round 1 found plain `cargo check --workspace` failing on the host with "unwinding panics are not supported without std", which is also what rust-analyzer runs.)* `kernel-image`'s `no_std` and `no_main`, its `entry` and `panic` modules, and a `fn main() {}` for the host are gated on `target_os = "none"` as ADR 0010 decision 4 does: `#![cfg_attr(target_os = "none", no_std, no_main)]`, the two modules under `cfg(target_os = "none")`, and `fn main() {}` under `cfg(not(target_os = "none"))`. The three `deny` attributes stay unconditional. The table of §4.3 keeps `kernel-image` as `no_main`, so the host `clippy` and `test` still skip it (R4).

### 4.3 The crate-to-triple table

A `const` table in `xtask` gives, for each core crate, whether it is a `no_main` binary and the triples it is built for: `abi`, `kernel`, `hw`, `kernel-image` for `x86_64-unknown-none`, `aarch64-unknown-none-softfloat` and `riscv64imac-unknown-none-elf`. ADR 0010 leaves the table's place to M2's tooling chunk (#112), which reads it; here it lives in `xtask` so #112 can move it to `[package.metadata]` if it wants *(my call)*.

### 4.4 `xtask` commands

- **`clippy`** runs the host run over the workspace without each `no_main` package, then for each triple `cargo clippy -p <crate>… --target <triple> --all-features -- -D warnings` over the table's crates. The triple runs have no `--all-targets`: a bare-metal target has no test harness, and the host run lints the test code *(my call)*.
- **`test`** (nextest and doctests) excludes each `no_main` package, derived from the table. `doc` runs over the whole workspace unless measurement shows rustdoc rejects `kernel-image` on the host, in which case it takes the same exclusion and the log says so.
- **`check-unsafe`**, new, in `ci` after `check-docs` and in the same CI job as it *(maintainer: both checks here)*. It reads the tree from the repository root (xtask-1) and reports sorted problems, each with path and line. It finds:
  1. a workspace member whose manifest lacks `[lints] workspace = true`;
  2. a member that is not in the approved list, or whose root file lacks the attributes its list entry gives (`forbid` or the three `deny`), whether the attribute is missing, a different level, or in a `cfg_attr`;
  3. any attribute whose tokens contain the identifier `unsafe_code`, other than those root attributes, a `forbid(unsafe_code)` (which only tightens, so it is allowed anywhere, such as on `hw`'s `host` module and `kernel-image`'s `panic`), and `#[allow(unsafe_code)]` as the only lint of an outer attribute on a `mod` that the approved list names for that crate. So `#[allow(dead_code, unsafe_code)]`, `#[expect(unsafe_code)]`, `cfg_attr`, an inner `#![allow(…)]`, and an approved `mod` that also carries `#[path]` are findings;
  4. an approved module that is not found (a stale entry).

  The check parses each file with `syn` (a new `xtask` dependency, which ADR 0011 does not cover: it covers core and guest crates) and reads attributes, so `unsafe_code` in a string, a comment or `xtask`'s own list is not a finding *(my call)*. It scans every `.rs` file under each member's directory (`src`, `tests`, `examples`, `benches`, `build.rs`), including `xtask`. A module is named by its path from the crate root (`x86_64`, `entry`); an out-of-line `mod x86_64;` and an inline one are the same module.

  *(maintainer; amended 2026-12-14, review round 1 found each of these passing with 0 problems while the build and clippy passed.)* The check also finds, in every member: (5) `unsafe_code` among the tokens of a macro invocation or a `macro_rules!` body, which `syn` does not parse as attributes; (6) an `include!`-family macro (`include!`, `include_str!`, `include_bytes!`) in a core crate; (7) `path` as an attribute on a `mod` in any form, inside `cfg_attr` as well, whether or not the module is on the approved list; (8) a symbolic link under a member's directory; (9) a crate root other than the main one, namely `src/main.rs` beside `lib.rs`, `src/bin/*.rs`, `tests/*.rs`, `examples/*.rs`, `benches/*.rs` and `build.rs`, that lacks the attributes of its member's approved-list entry (its level, as in item 2). This covers a member's own `build.rs`, which `cargo deny` does not (R8 item (i)).

  *(maintainer; amended 2026-12-14, review round 2 found seven more bypasses, so the check takes closed sets, not lists of spellings.)* The check takes each member's crate roots from `cargo metadata` (`packages[].targets[].src_path`, which `load` already reads), not from the default layout: a `[lib]`, `[[bin]]` or `build =` path moves a root, and a root outside the member's directory is a finding. It compares identifiers after `unraw()` (so `r#path` and `r#include` are the same names), and in a core crate it reports: the identifier of any `include!`-family macro anywhere (a `use … as` rename, an attribute value such as `#![doc = include_str!(…)]`), and in macro tokens at any depth any identifier `path` (so `$a:meta` and `$a:ident` fragments are seen; a core macro cannot use `path` as a name). It skips only cargo's own target directory (`target_directory` of `cargo metadata`), not any directory named `target`. A library root also carries the level for doctests, which do not inherit the crate's attributes: `#![doc(test(attr(forbid(unsafe_code))))]` in every library root, `deny` crates included (a doctest can lift `deny` from inside its own text but not `forbid`; the approved modules are bare-metal only, so no doctest needs `unsafe`); this is item 9's level attribute for doctests, and a missing one is a finding. *Known limits, recorded, follow-up issues:* a path package outside the workspace named like a core crate passes `deny-core.toml`, which matches by name; `unsafe` written in an exported `macro_rules!` body of one core crate expands into another without `unsafe_code` firing.

  The approved list is a `const` in `xtask`: `hw`: `x86_64`, `aarch64`, `riscv64`; `kernel-image`: `entry`; `xtask`, `abi`, `kernel`: `forbid`. A change to it is a diff to `xtask` and shows in review *(my call)*. The inheritance check, not an `unsafe_code` entry in `[workspace.lints]`, is the choice ADR 0006 decision 2 left to this chunk *(my call; it keeps `forbid` possible in the source of a crate that inherits the table)*.
- **`deny`** runs `cargo deny --locked check` with the root `deny.toml`, then `cargo deny --locked --config deny-core.toml check bans`. `spike check` is unchanged.

### 4.5 The `deny` files

- The root `deny.toml` keeps no allow list and gains `[bans] deny` entries with `wrappers`: `kernel` allowed only from `hw` and `kernel-image`; `hw` only from `kernel-image` *(ADR 0010 decision 3)*. No entry for `kernel-image`: a binary package cannot be a Cargo dependency, so no edge to it can be written *(my call)*. The ban matches by package name over the whole graph, and `spikes/crate-layout` has its own package `hw`, so that spike's package is renamed `hw-spike` (the dependency keeps the key `hw` with `package = "hw-spike"`, so its source is unchanged) and `spike check` reads the root `deny.toml` as before *(maintainer; amended 2026-12-14, step 7 found `crate-layout` failing `spike check` with `error[banned]`)*.
- The second file `deny-core.toml` *(my call: name)* has the shape of ADR 0011 decision 4: `[graph] exclude = ["xtask"]`, `exclude-dev = true`, no `targets`; `[bans] allow` listing the four crates by name, each with a `reason`; `allow-workspace = false`; `[bans.build] allow-build-scripts = []`, executables and interpreted denied; `[bans.workspace-dependencies] duplicates = "deny"`.

## 5. Requirements

- **019-R1** `rust-toolchain.toml` MUST list the three triples of ADR 0005 decision 6 and keep the triples it lists today.
- **019-R2** The four crates MUST exist at the paths of §4.1 with the roots, lint shape, dependencies and modules of §4.2, and every workspace member MUST inherit `[workspace.lints]`.
- **019-R3** Each of `abi`, `kernel`, `hw` and `kernel-image` MUST build for each of the three triples (`cargo build -p … --target …`).
- **019-R4** `cargo xtask clippy` MUST pass with warnings denied on the host workspace without the `no_main` package and, for each triple, on each table crate. The host `clippy` and `test` MUST NOT build `kernel-image`, and the exclusion MUST come from the table.
- **019-R5** `cargo xtask check-unsafe` MUST report each finding of §4.4 and MUST pass on this tree. It MUST give the same result on a CRLF copy of the tree (xtask-2) and when run from a subdirectory (xtask-1).
- **019-R6** `cargo xtask deny` MUST run both invocations of §4.4 with `--locked` and MUST fail when `kernel` is a dependency of a crate other than `hw` and `kernel-image`, or `hw` of one other than `kernel-image`.
- **019-R7** `cargo xtask deny` MUST fail when a workspace member is not listed in `deny-core.toml`, and when a core crate depends on an external crate not listed there, and MUST pass with the four crates listed.
- **019-R8** The chunk MUST run the four items of ADR 0011's unverified list ([E.4](../../research/external-crates/e-fit.md#e4-what-111-must-do) item 4, [E.7](../../research/external-crates/e-fit.md#e7-unverified-in-this-part)) and record each result in `log.md` with the commit it ran on. If the second file's shape fails on this tree, or a `wrappers` ban does not fail a wrong edge on this virtual root (ADR 0010 decision 3's unverified point), the chunk MUST stop and ask: a fallback is a check the spec does not name.
- **019-R10** `crates/clippy.toml` MUST set `check-private-items = true` and repeat the root file's two `allow-*-in-tests` lines *(maintainer; amended 2026-12-14, was the root `clippy.toml`)*, so that a private `unsafe fn` without a `# Safety` section fails `cargo xtask clippy` in `hw` and `kernel-image`. The root `clippy.toml` MUST NOT set it: the option is global to the file, and in the root it also turns on the pedantic `missing_errors_doc` and `missing_panics_doc` for every private and test function, 441 errors, nearly all in `xtask` (measured in step 4).
- **019-R9** `check-docs` MUST require a README in `crates` and in each crate directory. The documents of §6 "Documentation" MUST be updated, and no document may still describe the layout as undecided.

## 6. Cross-cutting concerns

- **`unsafe`:** one use, `#[unsafe(no_mangle)] extern "C" fn _start` in `kernel-image`'s `entry`, which only loops. The invariant is that the symbol is the image's only `_start`. Nothing else is `unsafe`; the per-architecture modules of `hw` are empty.
- **Privilege and trust boundaries:** no data crosses a boundary yet. `check-unsafe` reads the repository's own files only and runs no code from them.
- **Architecture portability:** `hw`'s three modules are the per-architecture seam of ADR 0010 decision 4, gated as it says; `abi`, `kernel` and `kernel-image`'s stubs are shared. All three triples build.
- **Concurrency and memory ordering:** n/a, because no code runs.
- **Interfaces and ABI:** none yet. Crate names and the dependency direction are frozen by ADR 0010; `abi` has no layout, so interfaces-6 applies when M3 writes the first.
- **Goals and scenarios (ADR 0003):** no effect: the chunk applies ADR 0010 and ADR 0011, which record their effects.
- **Hardware and specification assumptions:** none beyond the three bare-metal targets, which ship with Rust 1.100.0. That CI's `rustup show` installs the new triples from the toolchain file is unverified until the pull request's CI run (note G.8).
- **Testing level:** host unit tests for `xtask` (each check has a test where the mistake is made and the check fails, xtask-6); `deny` tests on scratch copies; builds for the three triples. No QEMU.
- **Performance:** n/a. One extra clippy run per triple adds CI time; the log records it.
- **Documentation:** `crates/README.md` and four crate READMEs; `xtask/README.md` (the `check-unsafe` row, the table, the `deny` change); `AGENTS.md`, `crates/README.md` and `CONTRIBUTING.md` for the new check; `CHANGELOG.md`; an annotation on ADR 0006 decisions 2, 3 and 15 (the inheritance check chosen; `check-private-items` set; the first item built) and on ADR 0010's open table (disk layout and table place settled), found by `git grep` over all text files (docs-5, docs-8).
- **Policy changes:** a new CI-enforced check, `check-unsafe`; `check-docs` requires READMEs for `crates/**`; `cargo xtask deny` runs `--locked` and a second file; `crates/clippy.toml` sets `check-private-items`, which settles ADR 0006 decision 3's open point. Each is named here, so they are not a stop-and-ask.

## 7. Alternatives considered

- **`unsafe_code` in `[workspace.lints]`** instead of an inheritance check: a crate cannot both inherit the table and set its own level, and a crate that does not inherit gets no level at all, so the check would still be needed (ADR 0006 decision 2).
- **Approved list as a data file** (TOML) rather than a `const`: easier to edit, but a change would not touch a file whose diff CI and `review-security` already treat as policy.
- **One `deny` run with the scope on the command line:** rejected by ADR 0011.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 019-R1 | `git diff main -- rust-toolchain.toml`; `rustup show` lists the triples |
| 019-R2 | `cargo xtask check-unsafe` and `cargo xtask ci`; a test in which a member without `workspace = true` is a finding |
| 019-R3 | `cargo build -p <crate> --target <triple>` for the twelve pairs, output in `log.md` |
| 019-R4 | `cargo xtask clippy`; a unit test that a `no_main` entry in a fake table is excluded from both host commands |
| 019-R5 | unit tests, one per finding of §4.4 and one for each form of item 3; a run in a CRLF copy and in `xtask/` |
| 019-R6 | ignored tests (run by `ci`'s `--include-ignored` run), each on a copy of the workspace in `$TMPDIR`: add a crate that depends on `kernel` (and one on `hw`), regenerate `Cargo.lock` in the copy offline, run `cargo deny --locked check bans` with the root file, and assert a non-zero exit and the `banned` diagnostic naming the ban, so that a stale lock or a licence finding cannot satisfy it; the same copy without the added crate passes. A unit test checks the arguments `cargo xtask deny` builds: both invocations, each with `--locked` |
| 019-R7 | the same shape with the second file and `check bans`: an unlisted member, and an unlisted external crate (a path dependency outside the workspace, so no network and no registry), each asserting the `not-allowed` diagnostic; the listed four pass |
| 019-R8 | log entries with commit hashes: build script in a member, an edge between members under `allow-workspace = false`, `wrappers` on this virtual root, `xtask` excluded with a dev-dependency present |
| 019-R10 | a negative case on a scratch copy: a private `unsafe fn` with no `# Safety` section inside an allowed module of `hw`, `cargo clippy -p hw` fails with `missing_safety_doc`; the same function with the section passes. The error text goes in `log.md` (spikes-5) |
| 019-R9 | `cargo xtask check-docs`; `git grep -n` of the phrases the layout ADRs use for "undecided", over `docs/` and `CONTRIBUTING.md` after the new files are staged (specs-8) |

## 9. Done when

- [x] Every requirement above has the evidence its row names, recorded with a commit in `log.md` (specs-4): Done-when re-run at 38a6f72.
- [ ] `cargo xtask ci` passes (done, exit 0 at 38a6f72), and the pull request's CI run installs the three triples and passes (pending: CI of PR #126).
- [x] Review has found no `allow(unsafe_code)` outside the approved list (three rounds; the two recorded gaps are #120 and #121).

## 10. Open questions

None.
