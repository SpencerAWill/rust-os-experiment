# 046: split `entry` and `boot` of `kernel-image` into modules

- **Status:** Implemented (PR #279, 2026-12-29)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (the exokernel core) · **Depends on:** none (#265, chunk 045, is merged) · **Decides:** no ADR
- **Issue:** #266
- **Estimated size:** about 150 changed lines, excluding tests, lockfiles and generated files: about 1,250 lines of `entry.rs` and `boot.rs` move unchanged, and about 150 lines are new (module declarations, re-exports, module headers); plus about 40 lines of documents

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

`crates/kernel-image/src/entry.rs` (795 lines) mixes the `_start` stubs, per-architecture glue, the Limine requests and the x86_64 arena and page-table code (about 60% of it), and about two thirds of `boot.rs` (486 lines) is the x86_64 `paging` and `entry` scenario code. This chunk moves each of those into its own submodule, so new boot code has an obvious place and each file has one job. Nothing changes at run time: `cargo xtask ci` passes and every scenario boots to the same output as before.

## 2. Goals and non-goals

Goals:

- `entry` is a directory module whose parts are named for what they hold: the start stubs, the per-architecture glue, the Limine requests and the paging memory.
- The `paging` checks and the user-mode setup are out of `boot.rs`, each in its own file under `boot/`.
- Other modules (`trap.rs`, `panic.rs`, `boot.rs`) keep using `crate::entry::<name>`; the internal layout of `entry` is not their business.
- The x86_64-only code of `entry` (`limine`, `paging`) and the x86_64-only checks of `boot` (`paging_checks`) sit behind one `cfg` on their module, not one `cfg(target_arch = "x86_64")` per item. `boot/user_mode.rs` has per-architecture variants side by side and keeps its per-item `target_arch` gates, as spec 045 §4.2 allows.

Non-goals:

- No change of behaviour, serial output, symbol names or link layout; no new test or scenario.
- No change to the approved `unsafe` list (`xtask/src/check_unsafe.rs`), to any `SAFETY` comment's claim, or to the `hw` or `kernel` crates.
- No new abstraction over the architectures (a per-architecture module tree, a trait): the glue stays four free functions and a constant per architecture, as the README says a new architecture must supply.
- `hext` and `fault` scenario code (about 40 lines) stays in `boot.rs`; only the two scenarios that carry hundreds of lines move.

## 4. Reference-level design

### 4.1 `entry`

`entry.rs` stays as the module root (the 2018 layout, `entry.rs` beside `entry/`), `#[allow(unsafe_code)]` on `mod entry;` in `main.rs` as today; the lint level applies to its submodules, so they need and carry no attribute of their own and `check-unsafe`'s list is unchanged. The root holds the crate-level doc comment, the private `mod` declarations and the `pub(crate) use` lines that re-export the names other modules use; it holds no other code. Submodules are private, so `entry`'s facade is the one place that says what the rest of the image may call.

| File | Holds | Built on |
|---|---|---|
| `entry/start.rs` | the three `global_asm!` stubs with their header comments, `__image_start`, `image_start`, `rust_entry` | all |
| `entry/arch.rs` | `ARCH`, `console`, `park`, `hext_probe` (riscv64), `enter_user`, `install_traps` | all |
| `entry/limine.rs` | the base-revision tag and the Executable Address request, `base_revision_supported`, the raw `executable_address` | x86_64 |
| `entry/arena.rs` | `Arena`, `ARENA` and `ARENA_SIZE`: the `.arena` section is in every image, as now. Items are `pub(super)` so `paging` can use them | all |
| `entry/paging.rs` | `DATA_FRAME_OFFSET`, `TEST_PAGE` (it stays here: `read_test_page` uses it; its doc comment is reworded), `FRAMES`, `ImageMapper`, `ImageLayout`, the link symbols and `image_layout`, the physical-range statics, `arena_tables`, `image_tables`, `switch_tables`, `ImageTables`, `ActiveTables`, `BuildError`, `ActiveMapError`, `write_data_word` and the accessors | x86_64 |

Three details are the author's calls:

- `limine::executable_address` is `pub(super)` and returns Limine's answer raw (it no longer checks `ACTIVE_ROOT`; its `SAFETY` comment says the caller must have checked that the Limine tables are still the active ones, instead of claiming it itself, kernel-4). Rust has no visibility for "this one sibling", so the raw function is reachable from all of `entry`; the rule is that only `paging` calls it, checked by grep (R5). `paging` has a private `executable_address()` with today's signature and result that returns `None` once `ACTIVE_ROOT` is set and otherwise calls the raw one, so the guard "never dereference the response after the switch" (spec 033 §4.2) sits at the one call site every caller uses. This is the one change to a function body in the chunk (R7).
- The arena's type and static are in their own ungated file because they are the one part of this code that every architecture builds; that is what lets `limine` and `paging` be wholly x86_64, with one `cfg` on each `mod` line. Only visibility changes (`pub(super)`); the `unsafe impl Sync` and its `SAFETY` comment move with the type.
- The statics stay private to the file whose functions use them. `ActiveTables` keeps its private fields, so the invariant in lesson kernel-4 (no safe path to edit the live tables) is a property of one file's privacy, as it is now.

### 4.2 `boot`

`boot.rs` keeps `kmain`, the `fault` and `hext` scenarios and the test-fault helpers, and declares two submodules:

| File | Holds |
|---|---|
| `boot/paging_checks.rs` (x86_64 only, `cfg` on its `mod` line) | the `paging` scenario: `scenario`, `fail`, `image_frame_checks`, `user_text_checks`, `paging`, `TEST_VALUE` |
| `boot/user_mode.rs` | the `entry` scenario: `scenario` with its two per-architecture variants, `entry_fail`, `entry_tables`, `enter_user_x86` (x86_64) and `enter_user` (riscv64, aarch64) |

Each file's entry function is `pub(super) fn scenario(console: &mut impl core::fmt::Write) -> !` (renamed from `paging_scenario` and `entry_scenario`; the rename is part of the R7 residue). `entry` keeps its two variants (x86_64, or riscv64 and aarch64) in its file, gated by `target_arch` only (spec 045 §4.2); the `paging` fallback that only parks on aarch64 and riscv64 stays in `boot.rs` beside `kmain`, as a `paging_scenario` gated `not(x86_64)`, so the `paging_checks` module needs no gates inside. `kmain`'s `match` calls them. The scenario functions' bodies, messages and order are unchanged, and `kmain` stays in `boot.rs` so the panic scenario's location text changes only in line and column.

### 4.3 Documents

`crates/kernel-image/README.md` (Contents and the `src/` paragraph), `book/src/boot.md` and `book/src/memory.md` (their file tables) and the comment in `main.rs` name the new files; `CHANGELOG.md` gets one entry. Lesson kernel-9 says a scenario's `unsafe` call goes in "`entry.rs`"; it is edited to "`entry`" at the compound stage (stage 6), not in a code step. Comments that point at "the comment on the aarch64 stub in `entry`" point at `entry::start`.

## 5. Requirements

- **046-R1** `entry.rs` MUST contain only its doc comment, `mod` declarations and `pub(crate) use` re-exports (each with the `target_arch` `cfg` its target needs), and MUST re-export only names that another module of the image uses; its stubs, glue, Limine requests and paging code MUST be in `entry/start.rs`, `entry/arch.rs`, `entry/arena.rs`, `entry/limine.rs` and `entry/paging.rs` as 4.1 says.
- **046-R2** `boot.rs` MUST NOT contain the `paging` checks or the user-mode setup; they MUST be in `boot/paging_checks.rs` and `boot/user_mode.rs`.
- **046-R3** The change MUST add or remove no `unsafe` block or `unsafe impl`, MUST NOT edit `xtask/src/check_unsafe.rs`, and `cargo xtask check-unsafe` MUST pass. The one change allowed in `xtask` is to the test `paging_markers_are_the_literals_the_kernel_prints` in `xtask/src/image.rs`, which reads `boot.rs` for the paging marker strings and MUST also read `boot/paging_checks.rs` after the move (amendment, 2026-12-28: found in step 4; the maintainer approved it), and the doc comment above the `PAGING_*` constants in the same file MUST name `boot/paging_checks.rs` as the place the sequence is printed (second amendment, 2026-12-28: found in review round 1; the maintainer approved it).
- **046-R4** The only `cfg` in a submodule of `entry` or `boot`, on an item or on a `mod` or `use` line of the facade, MUST be `target_arch`; `entry::limine`, `entry::paging` and `boot::paging_checks` MUST carry it once, on their `mod` declaration, and no item in them MUST repeat it.
- **046-R5** `limine::executable_address` MUST be `pub(super)` (not reachable outside `entry`), only `entry::paging` MUST call it, and `paging`'s `executable_address` MUST return `None` once the tables are loaded, as today.
- **046-R6** Each scenario MUST give the same result as on `main` before the change: for `normal`, `panic`, `fault` and `entry` on riscv64, aarch64 and x86_64, `paging` on x86_64, and `hext` (with and without `--no-h`) on riscv64, `cargo xtask run` MUST pass, and the serial lines MUST be equal to the baseline's once every `0x` hex value and the panic's `boot.rs:<line>:<col>` are masked (as in spec 045 R4); `frames=255` is compared unmasked.
- **046-R7** The moved code MUST be unchanged except for paths, visibility, `use` lines, module headers, comments that name a moved item, the rename of the two scenario functions to `scenario` (4.2) and the split of `executable_address` (4.1); no other function body, constant or message differs. A `git diff --color-moved` read, or a comparison of the sorted lines of the old and new files after removing those, MUST show nothing else.
- **046-R8** `cargo xtask ci` MUST pass, including clippy with warnings denied on all three triples, and no `#[allow]` or `#[expect]` for `dead_code` or `unused_imports` MUST be added to make it pass.
- **046-R9** Every document that names `entry.rs` or `boot.rs` as holding something that moved MUST name the new file (4.3).

## 6. Cross-cutting concerns

- **`unsafe`:** none added or removed. Every existing `unsafe` item moves with its `SAFETY` comment into a submodule of the approved `entry`, which `#[allow(unsafe_code)]` covers. The `SAFETY` comments are not rewritten, only given new item paths where they name one.
- **Privilege and trust boundaries:** unchanged. 4.1 narrows one thing: the raw Limine response is reachable only through `paging`'s guarded wrapper.
- **Architecture portability:** the split follows what is shared (`start`, `arch`, `paging`'s arena) and what is x86_64 only (`limine`, most of `paging`). A new architecture still supplies `ARCH`, `console()`, `park()` and its `_start` stub, now in `start.rs` and `arch.rs`.
- **Concurrency and memory ordering:** n/a, because the code is moved, not changed; the atomics keep their orderings.
- **Interfaces and ABI:** `_start`, `rust_entry`, the `.limine_requests` and `.arena` sections and the link symbols keep their names and sections; the link scripts are not edited. Code placement in `.text` may change with the module order; R6 compares output, not addresses.
- **Goals and scenarios (ADR 0003):** no effect, because only the source layout changes.
- **Hardware and specification assumptions:** none new.
- **Testing level:** QEMU runs of every scenario on every supported architecture against a baseline captured on `main` first; `kernel-image` has no host tests (it is `no_main`), so the compile and the runs are the tests.
- **Performance:** none expected; the image size of each architecture before and after is recorded, not gated.
- **Documentation:** 4.3.
- **Policy changes:** none.

## 7. Alternatives considered

- **No re-exports; callers use the full paths** (`crate::entry::paging::ActiveTables`). Explicit, but every caller learns the internal layout, and a later move touches `trap.rs`, `panic.rs` and the boot files again. Rejected: a facade module that decides what is visible is the usual Rust shape for a module with private parts.
- **Top-level modules in place of `entry`** (`start`, `limine`, `paging`, each approved in `check-unsafe`). Flatter, but it edits the approved `unsafe` list, which the issue rules out, and it spreads the one trusted area over four approvals.
- **Per-architecture files first** (`entry/riscv64.rs`, `entry/aarch64.rs`, `entry/x86_64/…`, selected by `cfg`, as `std` does). The usual layout when the architectures share an interface and little else; here the code is mostly shared (`rust_entry`, the arena) or x86_64 only, so it would split the glue into three near-copies for little gain, and the issue asks for a split by function. Rejected for now; a fourth architecture is the time to reconsider.
- **A `boot/` module per scenario, `hext` and `fault` included.** Symmetric, but they are 15 and 25 lines. Rejected: the files would be mostly headers.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | `wc -l` and a read of `entry.rs` and `boot.rs`; `git grep -n 'fn image_frame_checks\|fn enter_user_x86' crates/kernel-image/src` finds each only under `boot/` |
| R3 | `git diff --stat main...HEAD -- xtask` shows only that test's hunk and the one comment line in `xtask/src/image.rs`; the count of `unsafe` tokens in `crates/kernel-image/src` is equal before and after (`git grep -c`, both counts in `log.toml`); `cargo xtask check-unsafe` |
| R4 | `git grep -n 'cfg(' crates/kernel-image/src` is read: only `target_arch`, and the three x86_64-only modules carry it on their `mod` line and nowhere inside |
| R5 | `git grep -n 'executable_address' crates/kernel-image/src` lists the raw function's definition and calls only in `entry/limine.rs` and `entry/paging.rs`; the `paging` and `entry` runs on x86_64 (R6) cover the behaviour |
| R6 | baseline on `main` before the first code step: `cargo xtask run` for each of the 15 scenario and architecture pairs, serial lines saved with `--attach`; the same runs after; masked `diff` (specs-10, specs-11: its own plan step) |
| R7 | `git diff --color-moved=dimmed-zebra main...HEAD` read; the residue (lines not marked moved) is listed in `log.toml` |
| R8 | `cargo xtask ci`; `git grep -n 'allow(dead_code\|allow(unused_imports\|expect(dead_code\|expect(unused_imports' crates/kernel-image` shows no addition (the one existing `dead_code` allowance on `Arena` stays) |
| R9 | `git grep -n 'entry\.rs\|boot\.rs' -- book README.md crates docs/glossary.md CHANGELOG.md` is read; each hit names the right file |

## 9. Done when

- [x] R1 to R9 hold, with the baseline and after-change runs logged (`attachments/`, `masked-diffs.txt`; `review-spec` round 1: all met)
- [x] `cargo xtask ci` passes (full run, exit 0, on the last code commit d0b66cb; the pull request's checks are pending)
- [x] The ELF file size and the `size` section totals of each architecture's image (the profile `cargo xtask run` builds), before and after, are in `log.toml`

## 10. Open questions

None.

## 11. Prior art and sources

None studied; splitting a module into a facade and private submodules is standard Rust, and no code is taken from elsewhere (ADR 0001).
