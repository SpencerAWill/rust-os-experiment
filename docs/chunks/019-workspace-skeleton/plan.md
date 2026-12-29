# 019 plan: Workspace skeleton: the four crates and their checks

- **Status:** Historical: executed in PR #126 (2026-12-15); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

Keep it short: a plan records the decisions a builder cannot make alone (files, names, signatures, the tests that prove each step). It does not restate the spec.

## 1. Approach

The order keeps `cargo xtask ci --quick` green at every commit. A host `clippy` and `test` that build `kernel-image` would fail, so the table and the exclusion come before the crates (step 1); the per-triple clippy needs the crates (step 3). `check-unsafe` is two commits: the checks as a library of functions with tests, then the command, the `ci` step and the workflow. The `deny` work is two commits: files and arguments, then the scratch-copy tests that make a mistake and expect the failure. Documents come last, once the behaviour is final (docs-5, docs-8).

Choices the spec leaves to implementation:

- **Table:** `xtask/src/targets.rs` holds `const CORE_CRATES: &[CoreCrate]` with `{ name, no_main, triples }` and `const TRIPLES: [&str; 3]`; functions take the table as an argument so a test passes a fake one.
- **Approved list:** a `const APPROVED: &[Approved]` in `xtask/src/check_unsafe.rs`: `{ package, level: Forbid | Deny, modules: &[&str] }` for `xtask`, `abi`, `kernel` (Forbid, none), `hw` (Deny, `x86_64`, `aarch64`, `riscv64`), `kernel-image` (Deny, `entry`).
- **Scratch copies** for the `deny` tests copy only what `cargo deny` reads (`Cargo.toml`, `Cargo.lock`, `deny.toml`, `deny-core.toml`, `rust-toolchain.toml`, `crates/`), not `target/` or `.git`; they run in `$TMPDIR` and use `cargo generate-lockfile --offline` after adding the mistake. Tests are `#[ignore]`, run by `cargo xtask test --include-ignored`.
- **Root:** every command finds the repository root with `git rev-parse --show-toplevel` (xtask-1), as `check-docs` does today; reuse its helper.

## 2. Steps

### Step 1: crate-to-triple table; host clippy, test and doc exclusion (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/targets.rs` (new), `xtask/src/main.rs`
- **Test first:** unit tests in `targets.rs`: with a fake table holding one `no_main` and one library crate, `host_excludes(&table)` returns exactly `["--exclude", "<the no_main one>"]`; a table with no `no_main` crate returns none. Run with `cargo nextest run -p xtask --no-fail-fast targets` and see them fail (the module does not exist), then fail for the right reason with a stub returning `[]` (xtask-6: the mutation is dropping the `no_main` flag).
- **Change:** the table with the four crates (`kernel-image` is the only `no_main`; triples `x86_64-unknown-none`, `aarch64-unknown-none-softfloat`, `riscv64imac-unknown-none-elf`); `Clippy` and `run_tests` add the exclusion arguments from it. Cargo only warns for an `--exclude` that matches nothing, so this lands before the crates; confirm the warning is not an error and say so in the report.
- **Verify:** `cargo xtask ci --quick` passes; `cargo nextest run -p xtask targets` passes.
- **Commit:** `feat(xtask): crate-to-triple table; host clippy and test skip no_main packages (#111)`

### Step 2: toolchain triples, the four crates, workspace members (R1, R2, R3)

- [x] **Who:** builder
- **Files:** `rust-toolchain.toml`, `Cargo.toml`, `Cargo.lock`, `crates/abi/{Cargo.toml,src/lib.rs}`, `crates/kernel/{Cargo.toml,src/lib.rs}`, `crates/hw/{Cargo.toml,src/lib.rs,src/{x86_64,aarch64,riscv64,host}.rs}`, `crates/kernel-image/{Cargo.toml,src/main.rs,src/entry.rs,src/panic.rs}`
- **Test first:** `cargo build -p abi` prints "package ID specification `abi` did not match any packages"; same for the other three (the failure to expect).
- **Change:** exactly §4.1 and §4.2 of the spec. Each manifest: `[package]` with the `workspace = true` fields, `[lints] workspace = true`, and its path dependencies (`abi = { path = "../abi" }`). Doc comments on every module and crate (`missing_docs` is a warning, clippy runs `-D warnings`). The `entry` stub: `#[unsafe(no_mangle)] pub extern "C" fn _start() -> !` looping, with the `SAFETY`-style comment explaining the only-`_start` invariant. Measure, and record in the report: whether `cargo doc --workspace` accepts `kernel-image` on the host (if not, add the exclusion to `doc` through the table and a unit test as in step 1); whether a no_main `kernel-image` links on each triple under `cargo build`; the size of the `Cargo.lock` change.
- **Verify:** `cargo build -p <crate> --target <triple>` for the twelve pairs, each exit 0 (paste the exit codes in the report); `cargo xtask ci --quick`; `cargo xtask doc`.
- **Commit:** `feat: the abi, kernel, hw and kernel-image crates, and the core's triples (#111)`

### Step 3: bare-metal clippy per crate and triple (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/targets.rs`, `xtask/src/main.rs`
- **Test first:** a unit test that `triple_clippy_args(&table)` yields, for each triple in order, `["clippy", "-p", <each table crate>…, "--target", <triple>, "--all-features", "--", "-D", "warnings"]` and never contains `--all-targets`; run it before the function exists. Then a mutation check by hand: add `#[allow(unsafe_code)]`-free `unsafe {}` to `hw/src/x86_64.rs` in the working tree, see `cargo xtask clippy` fail on the x86_64 run only, revert (log the failing line).
- **Change:** `Command::Clippy` runs the host run, then one invocation per triple. Print the triple before each run.
- **Verify:** `cargo xtask clippy` exit 0; the hand mutation fails as above.
- **Commit:** `feat(xtask): clippy each core crate for each bare-metal triple (#111)`

### Step 4: `check-private-items` (R10)

- [x] **Who:** builder
- **Files:** `crates/clippy.toml` (new)
- **Test first:** (the root-file attempt is recorded in `log.md`: 441 errors) on a scratch copy in `$TMPDIR`, add to `crates/hw/src/x86_64.rs` a private `unsafe fn f() {}` with no `# Safety` section; with no `crates/clippy.toml`, `cargo clippy -p hw --target x86_64-unknown-none` passes (the gap, to be reported); then add `crates/clippy.toml` with the option and see `missing_safety_doc` fail; add the section and see it pass. Paste the error text in the report (spikes-5).
- **Change:** `crates/clippy.toml` with `check-private-items = true` and the root file's two `allow-*-in-tests` lines (clippy reads the closest file, not a merge). The root `clippy.toml` is unchanged (spec R10 as amended). Confirm `xtask` still lints clean and that the file is the one read for `crates/hw` (the scratch result shows it).
- **Verify:** `cargo xtask clippy` exit 0 in the real tree; the scratch results above.
- **Commit:** `feat: require # Safety on private unsafe functions too (#111)`

### Step 5: the `unsafe` checks (R2, R5)

- [x] **Who:** builder
- **Files:** `xtask/Cargo.toml` (`syn = { version = "2", default-features = false, features = ["full", "parsing", "printing"] }`, with `proc-macro2` if needed: use `syn::parse_file` and walk items and attributes; the builder picks the smallest feature set that compiles), `Cargo.lock`, `xtask/src/check_unsafe.rs` (new)
- **Test first:** one unit test per finding, each a fixture tree built in `$TMPDIR`-free in-memory form (a `Vec<(path, contents)>` passed to `check(&Tree) -> Vec<Problem>`), run before the function exists, then against a stub returning no problems (xtask-6, each test must catch its mutation): (1) member manifest without `[lints] workspace = true`; (2) member absent from the list; root missing `forbid`; root with `deny` where the list says `forbid`; a root `cfg_attr(…, forbid(unsafe_code))`; `deny` crate missing `unsafe_op_in_unsafe_fn` or `missing_safety_doc`; (3) `#[allow(dead_code, unsafe_code)]`, `#[expect(unsafe_code)]`, `cfg_attr(…, allow(unsafe_code))`, an inner `#![allow(unsafe_code)]`, an approved `mod` with `#[path]`, an `allow` on a module the list does not name, one in `tests/`; (4) a stale approved module. Controls that must pass: `forbid(unsafe_code)` on a module, `unsafe_code` in a string, a comment and a raw string, the approved `allow` as inline `mod` and as `mod x;`. A CRLF variant of the passing tree must pass. An input where a naive grep for `unsafe_code` and the attribute parse disagree is the string case.
- **Change:** the module with `pub(crate) fn check(&Tree) -> Vec<Problem>` and `fn load(root: &Path) -> Tree` reading members from `cargo metadata --no-deps` (member manifest paths) and every `.rs` under each member directory; the `APPROVED` list; no command wiring yet.
- **Verify:** `cargo nextest run -p xtask --no-fail-fast check_unsafe` all pass; `cargo xtask clippy`. Run the loader against a CRLF copy of the real tree in `$TMPDIR` (convert every tracked text file) and from `xtask/` as the working directory; both give the same result as from the root (xtask-1, xtask-2); paste the results.
- **Commit:** `feat(xtask): check the unsafe policy of ADR 0006 over the workspace (#111)`

### Step 6: `check-unsafe` command, `ci` step, workflow (R5)

- [x] **Who:** builder
- **Files:** `xtask/src/main.rs`, `.github/workflows/ci.yml`
- **Test first:** `parse(&["check-unsafe"])` is `Ok(Command::CheckUnsafe)` and `parse(&["check-unsafe", "--x"])` is an error, both fail before the variant exists; `ci_steps(false)` contains `CheckUnsafe` immediately after `CheckDocs` and `ci_steps(true)` does not, tested by running `ci_steps`, not by labels (xtask-6).
- **Change:** the variant, parser arm, `execute` arm, the `ci` step; in `ci.yml`, one `- run: cargo xtask check-unsafe` after `cargo xtask check-docs` in the `check-docs` job, no other change (pinned actions and permissions stay; `check-workflows` must pass).
- **Verify:** `cargo xtask check-unsafe` prints "0 problems" on this tree; with `#[allow(unsafe_code)]` added to the `host` module of the working tree it exits non-zero naming `crates/hw/src/host.rs` (revert); `cargo xtask check-workflows`.
- **Commit:** `feat(xtask): run the unsafe check in ci (#111)`

### Step 7: `deny` files, `--locked`, second file (R6, R7)

- [x] **Who:** builder
- **Files:** `deny.toml`, `deny-core.toml` (new), `xtask/src/main.rs`; by the amendment of 2026-12-14: root `Cargo.toml` (`[workspace.dependencies]`), the member manifests of `kernel`, `hw` and `kernel-image`, `spikes/crate-layout/Cargo.toml` and `spikes/crate-layout/hw/Cargo.toml`, and `Cargo.lock`
- **Test first:** a unit test that `deny_invocations()` returns exactly two argument vectors, `["deny", "--locked", "check"]` and `["deny", "--locked", "--config", "deny-core.toml", "check", "bans"]`, with the second path resolved from the repository root; fails before the change (today one vector, no `--locked`).
- **Change:** the root `[bans] deny` entries with `wrappers` for `kernel` (`hw`, `kernel-image`) and `hw` (`kernel-image`), and `deny-core.toml` as spec §4.5, each allow entry with a `reason`. Run `cargo xtask deny` and `cargo xtask spike check` on the real tree; report both. If `wrappers` does not fail in step 8's tests, or the second file does not pass on this tree, stop and report: it is the spec's stop-and-ask.
- **Amendment (2026-12-14):** the first run failed two ways (log): `workspace-duplicate` for `abi` and `kernel`, fixed by `[workspace.dependencies]` entries and `.workspace = true` in the members; and `error[banned]` for `spikes/crate-layout`'s own `hw`, fixed by renaming that package `hw-spike` with `package = "hw-spike"` on the dependency. Re-run the step-2 builds (twelve pairs) after the manifest change.
- **Verify:** `cargo xtask deny` and `cargo xtask spike check` exit 0.
- **Commit:** `feat: wrappers bans, the core allowlist file and --locked for cargo deny (#111)`

### Step 8: scratch-copy `deny` tests and ADR 0011's unverified items (R6, R7, R8)

- [x] **Who:** builder
- **Files:** `xtask/src/deny_tests.rs` (`#[cfg(test)]`, new), `xtask/src/main.rs` (mod line), `.github/workflows/ci.yml` (`tool: cargo-nextest,cargo-deny` in the `test` job only, so the ignored tests have the tool; `check-workflows` must pass)
- **Test first:** each test is written against a copy that makes the mistake and fails the check; it must fail (as a test) first against the unmodified `deny.toml`/`deny-core.toml` with the relevant entry removed, to show the diagnostic is the one under test (xtask-6). Tests: (a) a new member `crates/guest-x` depending on `kernel`, then on `hw`: root file, `check bans`, exit non-zero and stderr names the ban for that crate; (b) a new member not in `deny-core.toml`: second file fails with `not-allowed`; (c) a core crate with a path dependency outside the workspace: `not-allowed`; (d) the control: the unmodified copy passes both invocations. Each regenerates the lock offline in the copy and asserts that `cargo deny` did not fail on the lockfile.
- **Change:** the tests, `#[ignore = "needs cargo-deny; run by `cargo xtask test --include-ignored`"]`, using `require_tool`. Every cargo command a test starts runs in the copy's directory with `RUSTUP_TOOLCHAIN`, `CARGO`, `RUSTC`, the `RUSTFLAGS` family and `CARGO_BUILD_*`/`CARGO_TARGET_*` removed and `RUSTUP_AUTO_INSTALL=0` set, since nextest runs the test under cargo (xtask-9). Then run ADR 0011's four unverified items on the real tree or a copy and report each result and the commit: (i) a member with a `build.rs` under `allow-build-scripts = []`; (ii) a member depending on another under `allow-workspace = false` (already true: `kernel` → `abi`; report it passes); (iii) `wrappers` on this virtual root (test a); (iv) `xtask` excluded while it holds a dev-dependency (add one in a copy).
- **Verify:** `cargo xtask test --include-ignored` passes; `cargo xtask check-workflows`.
- **Commit:** `test(xtask): a wrong dependency edge and an unlisted crate fail cargo deny (#111)`

### Step 9: READMEs and `check-docs` for `crates/` (R9)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs.rs`, `crates/README.md`, `crates/{abi,kernel,hw,kernel-image}/README.md`
- **Test first:** `REQUIRED_READMES` gains `crates`, `crates/abi`, `crates/kernel`, `crates/hw`, `crates/kernel-image`; run `cargo xtask check-docs` before the READMEs exist: "5 problems", one per README.
- **Change:** each README has a status line, says what the crate owns, its lint shape and dependencies, links ADR 0010 decision 1, and (hw, kernel-image) lists its allowed modules, pointing to the approved list in `check_unsafe.rs`. Update the array length constant.
- **Verify:** `cargo xtask check-docs` prints "0 problems".
- **Commit:** `docs: READMEs for the crates and the check that requires them (#111)`

### Step 10: documents and annotations (R9)

- [x] **Who:** main session
- **Files:** `xtask/README.md`, `docs/README.md`, `CONTRIBUTING.md` (the "What CI enforces" list), `CHANGELOG.md`, `docs/adr/0006-test-strategy-and-unsafe-policy.md` (annotations on decisions 2, 3 and 15), `docs/adr/0010-crate-and-workspace-layout.md` (annotation on the open table: disk layout and table place), `docs/chunks/019-workspace-skeleton/spec.md` (status and any amendment)
- **Test first:** `git grep -n -i 'undecided\|not yet decided\|left to the chunk\|M2.s first chunk' -- docs CONTRIBUTING.md xtask/README.md` run after staging, listing each sentence the chunk settles; the commit leaves none that says it is still open (specs-1: the paths are named; docs-5, docs-8).
- **Change:** the rows and annotations; `xtask/README.md` lists `check-unsafe`, the table, `deny`'s two runs and `--locked`.
- **Verify:** the grep result recorded in `log.md`; `cargo xtask check-docs`; `typos` over the changed files (docs-4).
- **Commit:** `docs: the workspace skeleton in the xtask, contributing and ADR documents (#111)`

### Step 11: review round 1 fixes to the code (spec §4.2 and §4.4 amendments, R5, R6)

- [x] **Who:** builder
- **Files:** `xtask/src/check_unsafe.rs`, `xtask/src/main.rs`, `crates/kernel-image/src/main.rs`, `crates/kernel-image/src/panic.rs`, `crates/kernel-image/src/entry.rs`, `crates/hw/src/lib.rs`, `crates/kernel/src/lib.rs`
- **Test first:** for each of §4.4 items 5 to 9 a test whose input is the bypass that review found (a `macro_rules!` body with `#[allow(unsafe_code)]`; `include!`; `#[cfg_attr(all(), path = "…")]` on an approved `mod`; a symlinked `.rs` file; `tests/t.rs` and `build.rs` in a `forbid` member without the attribute), seen failing for that reason; for `deny`, a unit test that both invocations carry `--manifest-path` and `--config` at the repository root (xtask-1); for R4, functions that build the host clippy, nextest and doctest arguments, with a test that `--exclude kernel-image` is in each (xtask-6). Check the `kernel-image` gate by `cargo check --workspace` on the host exiting 0.
- **Change:** the check, the `deny` invocations and the argument functions as above; the §4.2 gate on `kernel-image`; `use abi as _;` style lines for the unused dependency edges in `kernel-image`, `hw` and `kernel`. A new root attribute the check requires goes on each existing `tests/`, `build.rs` and `src/bin` root of a member, if any.
- **Verify:** `cargo xtask ci` passes; the five hand mutations of the test-first line fail the check on a scratch copy.
- **Commit:** `fix: close the check-unsafe bypasses, root the deny runs, gate kernel-image on target_os (#111)`

### Step 12: review round 1 fixes to the documents

- [x] **Who:** main session
- **Files:** `docs/adr/0006-test-strategy-and-unsafe-policy.md`, `docs/adr/0011-external-crate-dependencies.md`, `docs/dependencies.md`, `AGENTS.md`, `crates/README.md`, `docs/chunks/019-workspace-skeleton/{spec,log}.md`
- **Change:** the decision 2 annotation names the inheritance check chosen; `AGENTS.md` names `check-unsafe`; ADR 0011 gets `deny-core.toml` by name and a pointer to the log's R8 entry; `crates/README.md` states the widened scope and the host gate, and shortens the `build.rs` paragraph; the Done-when evidence is re-run at the final code commit.
- **Verify:** `cargo xtask check-docs`, `typos`, `cargo xtask ci`.
- **Commit:** `docs: review round 1 fixes to the workspace skeleton documents (#111)`

### Step 13: review round 2 fixes to the code (spec §4.4 amendment of round 2, R5)

- [x] **Who:** builder
- **Files:** `xtask/src/check_unsafe.rs`, `xtask/src/main.rs`, `xtask/src/check_docs.rs` (`repository_root` made `pub(crate)`), the library roots of `abi`, `kernel` and `hw`
- **Test first:** one test per bypass of round 2, seen failing for that reason, each with a hand mutation (xtask-6): `#[r#path = "…"] mod`, `cfg_attr(all(), r#path = …)`, `r#include!`, `use core::include as inc; inc!(…)`, `#[path]` inside a macro body and `m!(path = "…")` with a `$a:meta` fragment, `#![doc = include_str!(…)]`, `[lib] path`, `[[bin]] path` and `build =` in a manifest (a scratch workspace copy), a root outside the member directory, `crates/hw/src/target/mod.rs` with an inner `allow`, a library root without the doctest level attribute.
- **Change:** the closed sets of spec §4.4 (round 2 amendment): roots from `cargo metadata`; `unraw()` on every identifier compared by name; the include-family identifier anywhere in a core crate; `path =` in macro tokens; `target` skipped only at a member's top level; the doctest attribute required in the library roots and added to the three real ones. `Command::Deny` uses `check_docs::repository_root` instead of its own `git_toplevel` (xtask-1).
- **Verify:** `cargo xtask ci` passes; each mutation fails its test; a scratch copy of the real tree with CRLF line endings passes `check-unsafe` (xtask-2); `cargo test --doc` still passes.
- **Commit:** `fix: take the roots of check-unsafe from cargo metadata and close the raw-identifier, macro and doctest bypasses (#111)`

### Step 15: review round 3 fixes to the code (done, 38a6f72)

- [x] **Who:** builder; any `path` identifier among macro tokens in core crates, only cargo's `target_directory` skipped, `forbid` doctest attribute everywhere, a `main_root` test (spec §4.4, round 3).

### Step 14: review round 2 fixes to the documents

- [x] **Who:** main session
- **Files:** `crates/README.md`, `crates/kernel-image/README.md`, `docs/chunks/019-workspace-skeleton/{log,spec}.md`
- **Change:** the READMEs state the widened scope, the doctest attribute and the `target_os` gate; the log's R8 entry names the commit of the re-run of items (ii) to (iv) after step 13; the Done-when entry is re-run on the final code commit.
- **Verify:** `cargo xtask check-docs`, `typos`, `cargo xtask ci`.
- **Commit:** `docs: review round 2 fixes to the workspace skeleton documents (#111)`

## 3. Final verification

`cargo xtask ci` (full), then the spec's Done-when checklist: each requirement's evidence from §8 in `log.md` with the commit it ran on, re-run after any later code change (specs-4); the pull request's CI run installs the three triples and passes.

## 4. Lessons

- **xtask-1** followed: `check-unsafe` and `deny` find the root with `git rev-parse --show-toplevel` (§1, step 5 verifies from `xtask/`).
- **xtask-2** followed: step 5 runs the loader and its tests on a CRLF copy of the tree.
- **xtask-6** followed: every step's test names the mutation it must catch; step 6 runs `ci_steps` instead of comparing labels.
- **xtask-7** followed in spirit: step 8 regenerates the lock offline in the copy and asserts that `cargo deny` did not fail on it; no `cargo tree` check is built.
- **xtask-8** not applicable: no third-party config schema is checked.
- **xtask-9** followed: step 8's scratch-copy commands run in the copy with the environment cleared.
- **specs-1** followed: step 10's grep names its paths. **specs-4** followed: §3 re-runs evidence after later code changes. **specs-7** followed: a review fix that changes a rule gets a Deviation or amendment. **specs-8** followed: step 10 greps after staging.
- **docs-1, docs-5, docs-8** followed: step 10 greps all tracked text for each rule it settles. **docs-2** not applicable: no stage adds a header field. **docs-4** followed: step 10 runs `typos`.
- **interfaces-6** not applicable until M3: `abi` has no layout; the `cfg` gate rule is followed by `hw`'s modules (step 2).

## 5. Deviations

- **Step 2:** `_start` is `pub(crate) extern "C"`, not `pub` as spec §4.2 says: `pub` trips `unreachable_pub` inside the private `entry` module. The symbol is `no_mangle` either way, so behaviour is the same; the spec's wording is a visibility detail, not a requirement (R1 to R3 do not name it).
- **Step 3:** also edits `crates/hw/src/x86_64.rs` and `aarch64.rs` (doc comment: `` `x86_64` ``, `` `AArch64` ``), not in the step's file list: the first per-triple run found `clippy::doc_markdown` errors the host run never compiled, and the verify command could not pass otherwise.
- **Step 4:** the option goes in `crates/clippy.toml`, not the root file, and spec R10 is amended: in the root it fails `xtask` with 441 `missing_errors_doc` and `missing_panics_doc` errors. Maintainer's choice of the four offered options.
- **Step 5:** `syn` 3 (not 2): the lock already holds syn 3.0.10 through `serde_derive`, so no second version enters (`deny.toml` has `multiple-versions = "warn"`). Features `full`, `parsing`, `visit`, plus `proc-macro2` with `span-locations` (without it every line is 0). `xtask/src/main.rs` gains `mod check_unsafe;` (not in the file list; the tests cannot compile without it) and the module carries `#![allow(dead_code)]` until step 6, which removes it. `load` takes the root from `cargo metadata`'s `workspace_root` instead of `git rev-parse --show-toplevel` (xtask-1's aim, the same tree from any working directory, is tested). Known limits (the macro-body one is superseded by steps 11 and 13): `unsafe_code` produced by a macro body is not seen; `#[x = <expr>]` values are not walked; an approved module counts as declared whether or not it carries the `allow`.
- **Step 6:** the hand mutation puts `#[allow(unsafe_code)]` on the `pub mod host;` declaration in `crates/hw/src/lib.rs` (the plan said "the `host` module"; the attribute sits on the declaration), reported as `crates/hw/src/lib.rs:21`.
- **Step 7:** the files grow by the root manifest, three member manifests and the `crate-layout` spike's two manifests (spec §4.1 and §4.5 amended, maintainer's choices).
- **Step 7:** `spikes/crate-layout/Cargo.lock` and `spikes/crate-layout/README.md` also change (the rename makes the spike's lock stale under `--locked`; the README line names the package).
- **Step 8:** the scratch copies regenerate the lock with `cargo update --offline --workspace`, not `cargo generate-lockfile --offline`: the latter re-resolves and `sha2 0.11.2` (an `xtask` dependency) is yanked, so it fails; `cargo update --offline --workspace` keeps the locked versions. The helper asserts the update succeeds and that `cargo deny`'s stderr does not mention the lockfile.
- **Step 9:** also edits `xtask/src/check_docs/readme.rs`: its test hard-coded 10 required READMEs and now uses `REQUIRED_READMES.len()`, so `ci --quick` passes. `crates/README.md` says clippy reads the file nearest the package, resting on the step 4 scratch result (`crates/clippy.toml` took effect for `hw`, and `-p xtask` was unaffected).
- **Step 11, 12 (review round 1):** added after the first review; spec §4.2 and §4.4 amended by the maintainer's choice.
- **R8 item (i):** a workspace member's `build.rs` is not caught by `allow-build-scripts = []`. Recorded, not fixed by a `cargo deny` fallback (the maintainer agreed, 2026-12-14); the widened `check-unsafe` (§4.4 item 9) covers the unsafe part, and a follow-up issue covers the rest.
- **§4.2 `_start`:** `pub(crate)`, not `pub`: nothing outside the crate calls it; spec §4.2 amended to match (2026-12-14, step 12).
