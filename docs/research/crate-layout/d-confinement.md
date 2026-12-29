# Crate and workspace layout: D. Confinement

Status: Reference: not a decision (2026-12-13). A part of [the crate and workspace layout note](README.md); the decision is [ADR 0010](../../adr/0010-crate-and-workspace-layout.md).

Which crates are `forbid`, which are `deny` with named `allow` modules, how a crate that inherits `[workspace.lints]` sets its own `unsafe_code` level, what each denied lint checks on the layout, how a later `allow` shows in review, and how this compares with the projects of Part A. Crate names are [Part B](b-units.md)'s working names. The measurements are the spike [`spikes/crate-layout/`](../../../spikes/crate-layout/README.md), scratch copies of it and one scratch workspace, each in [this chunk's log](../../chunks/017-crate-workspace-layout/log.toml), cited by the entry's first words. The options are recorded here; ADR 0010 chooses.

## D.1 What was read

- [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md), re-read in full: decisions 1 to 5 (the `unsafe` rules), 14 and 15 (what CI enforces now and later).
- [testing-and-unsafe §1.4](../testing-and-unsafe/1-unsafe-practice.md#14-the-lint-shape-deny-with-allow-or-forbid-per-crate), the lint experiment behind ADR 0006 decision 2.
- This note's [A.2 and A.3](a-practice.md#a3-what-each-division-costs-or-buys) "`unsafe` confinement", [B.3](b-units.md#b3-the-crates-one-row-each), [C.6](c-seam.md#c6-recommendation) and [E.3](e-workspace.md#e3-the-mechanisms-one-row-each).
- The spike's lint trials, log entries "step 4 expectations", "RESULT `unsafe_code`", "RESULT `#[allow(unsafe_code)]` added later", "RESULT `unsafe_op_in_unsafe_fn`", "RESULT `missing_safety_doc`", "RESULT `undocumented_unsafe_blocks`", "RESULT inheritance" and "surprise (same commit, scratch): an unsafe block in a `pub fn`"; "RESULT step 6 `missing_lints_inheritance`" and "RESULT step 6 `RUSTFLAGS`"; and a scratch run of other attribute spellings (log "RESULT step 8 `allow` spellings").
- The repository's root [`Cargo.toml`](../../../Cargo.toml) `[workspace.lints]` and [`xtask/src/main.rs`](../../../xtask/src/main.rs) line 1, at commit `a8fcc634a73360c770c6ccaf08478e96a2149bd1`.

## D.2 The lint shape of each crate

ADR 0006 decision 2, restated: a crate with no `unsafe` has `#![forbid(unsafe_code)]` at its root; a crate with confined modules has `#![deny(unsafe_code)]`, `#![deny(unsafe_op_in_unsafe_fn)]` and `#![deny(clippy::missing_safety_doc)]` at its root and `#[allow(unsafe_code)]` "on each named module and on nothing smaller"; entry code and assembly sit in an allowed module because `unsafe_code` flags `no_mangle`, `global_asm!` and the rest. Applied to B.3's crates (the shapes are B.3's; the allowed modules follow [C.6](c-seam.md#c6-recommendation)):

| Crate | Shape | Allowed modules (*reasoning*, working names) |
|---|---|---|
| `abi` | `forbid` | none |
| `kernel` (including the interposition hook module and its features) | `forbid` | none |
| `hw` | `deny` plus allowed modules | one per confined concern that is not architecture-specific (for example `mmio`, host-tested), and one per architecture (`x86_64`, `aarch64`, `riscv64`, each gated `all(target_os = "none", target_arch = …)`, C.6) |
| `kernel-image` | `deny` plus allowed modules | `entry`, holding the entry symbol and the per-architecture entry assembly |
| `loader` (only under ADR 0005 decision 4) | `deny` plus allowed modules | its UEFI entry and firmware calls |
| `boot-handover` (only with `loader`) | `forbid` | none |
| `guest-rt` | `deny` plus allowed modules | the call stubs and entry, per architecture as in `hw` |
| each guest | `forbid` | none |
| `xtask` | `forbid` | none (as today, `xtask/src/main.rs` line 1) |
| spikes | exempt (ADR 0006 decision 5) | outside the workspace |

So three crates may hold `unsafe` once the guests exist (`hw`, `kernel-image`, `guest-rt`), four if `loader` is ever created, and every other crate makes any `unsafe` a compile error. Whether ADR 0006's rules bind guest crates is not said by ADR 0006, whose rule 1 speaks of "every kernel crate"; B.3 applies them, and so does this table.

**How a crate that inherits `[workspace.lints]` sets its level.** The manifest cannot: `[lints.rust] unsafe_code = "allow"` beside `workspace = true` fails to load with "cannot override `workspace.lints` in `lints`" (measured here, log "RESULT `#[allow(unsafe_code)]` added later"). A source attribute can, which is how decision 2 is written: on the spike, with `unsafe_code = "deny"` in `[workspace.lints.rust]`, the `forbid` crates and the `deny` crate with one allowed module all build and pass clippy (the spike's [`Cargo.toml`](../../../spikes/crate-layout/Cargo.toml); log "RESULT item 5"), and code outside an allowed module fails with the level named on the command line or at the root (log "RESULT `unsafe_code`"). The repository's `[workspace.lints.rust]` sets no `unsafe_code` today ([`Cargo.toml`](../../../Cargo.toml)), and ADR 0006 decision 2 leaves whether to set it to the chunk that adds the rule 15 check.

## D.3 What each denied lint checks on the layout

From the spike's negative cases, Rust 1.100.0, each on a scratch copy (spikes-5's scope checks included):

| Lint | Fires on private items | Fires in a `no_main` binary | Evidence |
|---|---|---|---|
| `unsafe_code` | yes | yes (outside the allowed module) | log "RESULT `unsafe_code`" |
| `unsafe_op_in_unsafe_fn` | yes | yes | log "RESULT `unsafe_op_in_unsafe_fn`" |
| `clippy::missing_safety_doc` | **no** | **no** | log "RESULT `missing_safety_doc`" |
| `clippy::undocumented_unsafe_blocks` | yes | yes | log "RESULT `undocumented_unsafe_blocks`" |

*Reasoning* from the table: `missing_safety_doc` checks only an exported `unsafe fn` of a library. An `unsafe fn` in `kernel-image` or in a private module of `hw` gets no check from it, as ADR 0006 rule 3 already says for private functions (it leaves `check-private-items` to the rule 15 chunk; not tried here, log "decision step 4: no result contradicted"). So the layout keeps `unsafe fn` declarations in `hw`'s public allowed modules and keeps `kernel-image`'s `entry` to the entry symbol and the assembly, where `undocumented_unsafe_blocks` and `unsafe_op_in_unsafe_fn` still apply. A safe `pub fn` over a raw-pointer argument in an allowed module also draws `clippy::not_unsafe_ptr_arg_deref`, deny by default (log "surprise (same commit, scratch): an unsafe block in a `pub fn`"); such a function is either `unsafe fn` or takes a reference.

## D.4 How a later `allow` shows in review

**In a `forbid` crate the compiler is the check.** An added `#[allow(unsafe_code)]` fails with `error[E0453]: allow(unsafe_code) incompatible with previous forbid` (log "RESULT `#[allow(unsafe_code)]` added later"); so do `#[expect(unsafe_code)]` and `#[allow(dead_code, unsafe_code)]` (log "RESULT step 8 `allow` spellings"). Five of the eight crates of B.3 by M4 (`abi`, `kernel`, the two guests, `xtask`) are in this group.

**In a `deny` crate the compiler is silent.** An `#[allow(unsafe_code)]` added on a new module or on a single function compiles with no diagnostic (log "RESULT `#[allow(unsafe_code)]` added later"). It shows only to a search of the source:

- On the committed spike, `grep -rn --include='*.rs' 'allow(unsafe_code)' .` prints exactly the two named allows, `hw/src/lib.rs:7` and `src/main.rs:10`; a third line is a new one (same entry).
- That pattern misses two spellings that also compile silently under `deny`: `#[allow(dead_code, unsafe_code)]` and `#[expect(unsafe_code)]`. It catches `#[cfg_attr(…, allow(unsafe_code))]`. A pattern of `unsafe_code` alone printed every spelling tried, plus the `deny` and `forbid` roots. `#[warn(unsafe_code)]` compiles with a warning and fails `cargo clippy -- -D warnings`, as `cargo xtask clippy` runs it (all log "RESULT step 8 `allow` spellings").
- A manifest cannot hide one: an `unsafe_code` level in a member's `[lints]` beside `workspace = true` fails to load, and `grep -rn unsafe_code --include=Cargo.toml` lists every manifest that names it (log "RESULT `#[allow(unsafe_code)]` added later").

**A crate that forgets its lint table or its root attribute is the other gap.** A member without `[lints] workspace = true` and without a root attribute compiles `unsafe` with only a Cargo warning, `missing '[lints]' to inherit '[workspace.lints]'` (log "RESULT inheritance"). Raising that lint in `[workspace.lints.cargo]` does not reach the package that does not inherit it, and `RUSTFLAGS="-D warnings"`, as CI sets, does not deny it; `CARGO_BUILD_WARNINGS=deny` does (log "RESULT step 6 `missing_lints_inheritance`", "RESULT step 6 `RUSTFLAGS`").

*Reasoning*, what this asks of the check ADR 0006 rule 15 gives to M2's tooling chunk ("a check that lists every `allow(unsafe_code)` against an approved list, and that each kernel crate carries rule 2's attribute"): match every lint attribute that names `unsafe_code` (`allow`, `expect`, `warn`, combined lists, `cfg_attr`), not the literal `allow(unsafe_code)`; compare the matches with a list of named modules per `deny` crate; check that each crate's root carries `forbid` or the three `deny` attributes; and check that each member inherits `[workspace.lints]` or that warnings are denied for Cargo's own lints. The layout makes the list short: only the `deny` crates of D.2 may appear on it, and a new entry in a `forbid` crate cannot compile. `review-security` names each new `allow` in the pull request (ADR 0006 rule 4).

## D.5 Against Part A

*Reasoning*, from [A.2 and A.3](a-practice.md#a3-what-each-division-costs-or-buys) "`unsafe` confinement":

| Project | How `unsafe` is confined | What the layout here takes or avoids |
|---|---|---|
| **Asterinas** | By crate: only OSTD crates may contain `unsafe`, crates under `kernel/` deny it (31 of 41 roots carry `deny` or `forbid`, the other 10 have no `unsafe` by grep) | Takes confinement by crate for `abi`, `kernel` and the guests, and uses `forbid` rather than `deny` there, so a new `allow` is an error, not a review item. Avoids the one mandatory low-level crate ADR 0006 gave up, at the cost of a second and third `unsafe` crate (`kernel-image`, `guest-rt`; [B.5](b-units.md#b5-the-candidate-layouts-against-the-criteria)) |
| **Tock** | `forbid` at the root of every capsule crate; two chips split into a safe crate and an `-unsafe` crate, the safe halves without a `forbid`, one still holding `unsafe` | Takes `forbid` on every crate with no `unsafe`, and the rule 15 check that each crate carries its root attribute is what Tock's safe chip halves lack. Within a `deny` crate it confines by named module rather than by a further `-unsafe` crate |
| **Theseus, Redox, Hubris, `bootloader`** | No `unsafe_code` lint; confinement by prose or not at all (Hubris forbids `unsafe_op_in_unsafe_fn` in `kern`) | Avoids prose-only confinement, which [testing-and-unsafe §1.2](../testing-and-unsafe/1-unsafe-practice.md#12-how-comparable-rust-kernels-confine-and-check-it) found drifting in Theseus |

Tock's `kernel` crate denies `clippy::missing_safety_doc` and `clippy::undocumented_unsafe_blocks` at its root ([A.2](a-practice.md#a2-how-each-divides-into-crates)), the pair ADR 0006 decisions 2 and 14 also deny; D.3 shows the first checks nothing in a binary or on a private function here.

## D.6 What this part leaves open

- The allowed-module names and the approved list itself: ADR 0010 for the names, M2's tooling chunk for the check (ADR 0006 rule 15).
- Whether `unsafe_code` is set in `[workspace.lints]` and whether `check-private-items` is turned on: the rule 15 chunk, as ADR 0006 decisions 2 and 3 say.
- Whether ADR 0006 binds guest crates: not said by ADR 0006 (D.2).
- *Unverified:* `missing_safety_doc` with `check-private-items = true`, and `pub` items inside a private module (not tried, log "decision step 4: no result contradicted"); an `allow` produced by a macro from another crate (testing-and-unsafe §1.4 left it unverified; none tried here); attribute spellings beyond the five of log "RESULT step 8 `allow` spellings".

## D.7 Architecture mechanisms relied on

None. This part concerns rustc and Clippy lint levels and Cargo manifests; it relies on no instruction, register or manual section of x86_64, aarch64 or riscv64. The per-architecture module names in D.2 follow the triples of ADR 0005 decision 6.
