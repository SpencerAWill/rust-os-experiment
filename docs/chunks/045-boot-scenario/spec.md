# 045: one build-time boot scenario in place of the `boot-*` features

- **Status:** Implemented (PR #275, 2026-12-29)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (the exokernel core) · **Depends on:** none (#127, chunk 044, is merged) · **Decides:** no ADR
- **Issue:** #265
- **Estimated size:** about 350 changed lines, excluding tests, lockfiles and generated files (`kernel-image` `boot.rs`, `entry.rs` and `trap.rs` about 200, `hw` gates about 30, `xtask` `image.rs` about 60, a new `kernel::boot_scenario` module about 60), plus about 60 lines of documents

## 1. Summary

`kernel-image` has five Cargo features (`boot-panic`, `boot-fault`, `boot-entry`, `boot-paging`, `boot-hext`) that choose what the image does after its banner. Features are additive, but these five override each other, so about 40 `cfg` predicates in `boot.rs`, `entry.rs` and `trap.rs` repeat "not panic, not fault, ..." and grow with each scenario. This chunk replaces them with one build-time value, `BOOT_SCENARIO`, read with `option_env!` into a `const`, and selects scenario code with ordinary `match` and `if`. `cargo xtask run` takes the same flags as before and passes the value to the build.

## 2. Goals and non-goals

Goals:

- One value selects the scenario; scenarios cannot be combined, and an unknown value does not compile.
- Every scenario's code is type-checked and linted in every build, so a scenario cannot rot behind a feature that no CI run builds alone ([kernel-9](../../lessons/kernel.md)).
- Each scenario boots to the same result as before, on each architecture that supports it.

Non-goals:

- No new scenario and no change to what a scenario prints or checks.
- No change to the `xtask run` flags, and no `--scenario` flag.
- Combinations the features allowed but `xtask` never built (`boot-paging` with `boot-entry` on x86_64) are not kept; `entry` builds its own tables there already.
- No change to `kernel`'s or `abi`'s own features, or to `hw`'s non-scenario code.

## 4. Reference-level design

### 4.1 The value and its parser

`kernel::boot_scenario` (new, `no_std`, safe, host-tested) holds `enum BootScenario { Normal, Panic, Fault, Paging, Entry, Hext }`, `const NAMES`, one lowercase name per variant (`"normal"`, `"panic"`, ...), and `const fn BootScenario::parse(name: Option<&str>) -> Self`: `None` is `Normal`, a listed name is its variant, anything else is a const-evaluation panic, which is a compile error. The message is a fixed literal that lists the accepted names: on rustc 1.100.0 a const `panic!` takes only a literal or exactly `panic!("{}", s)`, and `panic!("unknown {}; accepted: ...", s)` fails with E0015 (checked in a stub crate, 2026-12-28), so it cannot also show the bad value *(main session's call)*. `&str` equality is not callable in a `const fn`, so `parse` compares bytes in a `while` loop. A test (R7) checks that `NAMES` and the variants correspond: a `match` with no wildcard over every variant, and every name parses to a distinct variant. `kernel-image` has `const SCENARIO: BootScenario = BootScenario::parse(option_env!("BOOT_SCENARIO"));` in `main.rs`.

### 4.2 Selecting code

`kmain` is one `match SCENARIO`. A scenario step that exists on some architectures only (`paging`, `entry` and `hext` here) keeps a `cfg(target_arch = ...)` on the step, never on the scenario; on the other architectures it does what the features did (`paging` and `hext`: nothing and park, as today; `entry`: its own per-architecture step). The `BootScenario` value never appears in a `cfg`. The helpers in `entry.rs` that were gated by `any(boot-paging, boot-entry without panic or fault)` lose that gate and carry only the `target_arch` they need.

### 4.3 `hw` features

`hw`'s `test-fault`, `test-entry` and `test-hext` features, and the `boot-*` features that turned them on, are removed; the test routines they gated are always built. `kernel-image`'s `Cargo.toml` has no `[features]` table afterwards.

### 4.4 `xtask`

`image::build_args` no longer adds `--features`; the build gets `BOOT_SCENARIO=<name>` in its environment (set where the environment is built, after `build_env` strips the parent's, so a value in the maintainer's shell cannot leak into another mode), with `Normal` leaving it unset. The `-C metadata` value is `<script hash>-<scenario name>`, so each scenario keeps its own cached build and switching scenario does not rebuild ([xtask-14](../../lessons/xtask.md)); cargo already rebuilds when `option_env!`'s variable changes, so the metadata is for that cache, not for freshness, and not for a separate output file: the `executable` path in cargo's message is the same uplifted `kernel-image` for every scenario, so two runs at once on one architecture can still overwrite it, as before this chunk (found in review) *(main session's call)*. The mode-to-name table has one copy in `xtask`. `xtask` does not depend on `kernel` (no change to the dependency graph or `cargo deny`); a test reads `crates/kernel/src/boot_scenario.rs` as text and checks that each quoted name of `NAMES` is in the table and the counts are equal ([xtask-15](../../lessons/xtask.md), [kernel-5](../../lessons/kernel.md): two lists from different sources) *(main session's call)*. Every other `cargo` run of `xtask` that can build `kernel-image` (the `ci` clippy, test, doc and build steps) also removes `BOOT_SCENARIO` from its environment, so a value in the maintainer's shell neither fails `ci` nor changes which scenario it lints *(main session's call)*.

## 5. Requirements

- **045-R1** The image MUST take its scenario from `BOOT_SCENARIO`, one of `normal`, `panic`, `fault`, `paging`, `entry`, `hext`; unset MUST mean `normal`; any other value MUST fail the build with a message that lists the accepted values.
- **045-R2** `kernel-image` MUST have no Cargo features, `hw` MUST have no `test-*` features, and no `cfg` in either crate MUST test a scenario or a `boot-*` or `test-*` feature.
- **045-R3** `kmain` and the helpers it calls MUST choose scenario code by `match` or `if` on the `SCENARIO` constant; `cfg` MAY test `target_arch` only.
- **045-R4** Each scenario MUST give the same result as on `main` before the change: for `normal`, `panic`, `fault` and `entry` on riscv64, aarch64 and x86_64, `paging` on x86_64, and `hext` (with and without `--no-h`) on riscv64, `cargo xtask run` MUST pass with the same verdict, and the serial lines MUST be equal to the baseline's except for addresses that depend on the image's size.
- **045-R5** `xtask` MUST pass the scenario through `BOOT_SCENARIO` only, MUST include its name in the build's `-C metadata`, and MUST NOT let `BOOT_SCENARIO` from its own environment reach any build it starts (images and `ci` steps).
- **045-R6** Changing only the scenario MUST rebuild the image (no stale artifact), checked by building two scenarios in turn and reading each ELF; a unit test MUST show that two scenarios give different `-C metadata` values (the R6 build check alone passes even without the metadata, since cargo tracks the variable).
- **045-R7** `BootScenario::parse` MUST have a host test per variant, one for `None`, and one for an unknown name; `xtask`'s names MUST equal `kernel::boot_scenario::NAMES`.
- **045-R8** The change MUST add no `unsafe` outside the modules `check-unsafe` approves, and `cargo xtask ci` MUST pass, including clippy with warnings denied on all three triples.
- **045-R9** Every live document or comment that lists the `boot-*` features or the `hw` `test-*` features MUST say `BOOT_SCENARIO` instead: `book/src/`, every README under `crates/`, `xtask/README.md`, the comment in `crates/kernel-image/link/x86_64.ld` and the `Mode` doc comments in `xtask/src/image.rs` (docs-10). `CHANGELOG.md` gets a new 045 entry; its earlier entries and the folders under `docs/chunks/` are history and are not rewritten. Lessons kernel-9 and docs-10 are edited at close-out.

## 6. Cross-cutting concerns

- **`unsafe`:** none added. The test routines (`hw` fault routine, user program, H-extension probe, the `entry.rs` stubs) are the same `unsafe` as before, now always compiled; they stay in the approved modules.
- **Privilege and trust boundaries:** the normal image now contains the user-mode test program and the deliberate-fault routine, which it did not before. Nothing calls them unless the scenario is built in. `BOOT_SCENARIO` is read at build time only; no runtime input.
- **Architecture portability:** the scenario enum and the match are shared; per-architecture steps keep their `target_arch` gates (4.2). A new architecture adds its arms.
- **Concurrency and memory ordering:** n/a, because the change selects code at build time and adds no shared state.
- **Interfaces and ABI:** `xtask run` flags are unchanged. Anyone building by hand with `--features boot-panic` must use `BOOT_SCENARIO=panic`; no other code builds the image. The `.user_text` section and the test routines are now in every image, so the normal image's layout changes; R4 compares output, and the size change is recorded.
- **Goals and scenarios (ADR 0003):** no effect: it changes how the boot harness is configured, not the kernel's design.
- **Hardware and specification assumptions:** none new.
- **Testing level:** host unit tests for the parser and the `xtask` table; QEMU runs of every scenario on every supported architecture against a baseline captured on `main` first.
- **Performance:** the normal image grows by the test routines' size; recorded (`size` of the ELF before and after), not gated.
- **Documentation:** `book/src/`, READMEs, `CHANGELOG.md` (R9); lessons kernel-9 and docs-10 describe features and are edited at close-out.
- **Policy changes:** none. `check-unsafe`, clippy flags and CI steps are unchanged.

## 7. Alternatives considered

- **`build.rs` emitting `cfg(boot_scenario = "...")`.** Exclusive by construction and keeps test code out of the normal image, but `hw` cannot read it (it needs its own `build.rs` or keeps its features), and `--all-features` no longer reaches the other scenarios, so CI needs a clippy run per scenario per triple (about 15) to keep today's coverage. Rejected: it keeps the lint gap that kernel-9 records.
- **Keep the features and name the predicates once** (a `cfg_aliases` macro or a build-script cfg). Shorter predicates, same override semantics and same linting gap. Rejected for the same reason; it is the fallback only if 4.3 fails to build on a target, which is a stop-and-ask.
- **A `--scenario <name>` flag in `xtask`.** Not needed: the existing flags already name the scenarios.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | host tests of `BootScenario::parse` (R7); a build with `BOOT_SCENARIO=nope` fails with the message (output in `log.toml`) |
| R2, R3 | `git grep -nE 'feature = "(boot\|test)-' crates/kernel-image crates/hw` and `git grep -n 'features\]' crates/kernel-image/Cargo.toml` find nothing; the diff of `boot.rs`, `entry.rs`, `trap.rs` is read for `cfg` on anything but `target_arch` |
| R4 | baseline: on `main` before the first code step, `cargo xtask run` for every scenario/architecture pair of R4, serial lines saved with `--attach`; the same runs after the change; `diff` of the two (specs-10, specs-11: its own plan step) |
| R5 | `xtask` unit tests of `build_args` and the environment; a test with `BOOT_SCENARIO` set in the parent environment |
| R6 | build `panic` then `normal`, then `normal` then `panic`, in one target directory, run each; output matches the scenario |
| R7 | the host tests |
| R8 | `cargo xtask ci`, and `cargo xtask check-unsafe` |
| R9 | `git grep -nE 'boot-(panic\|fault\|entry\|paging\|hext)\|test-(fault\|entry\|hext)' -- . ':!docs/chunks' ':!docs/lessons'` prints only `CHANGELOG.md` entries older than 045, after the last doc edit |

## 9. Done when

- [x] R1 to R9 hold, with the baseline and after-change runs logged (log.toml; `attachments/r4-serial.txt`)
- [ ] `cargo xtask ci` passes (passed locally on the final code commit; the pull request checks are pending)
- [x] The size of each architecture's normal image before and after is in `log.toml`

## 10. Open questions

None.

## 11. Prior art and sources

None studied; a build-time constant in place of features is standard Rust, and no code is taken from elsewhere (ADR 0001).
