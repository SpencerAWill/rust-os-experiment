# 045 plan: one build-time boot scenario in place of the `boot-*` features

- **Status:** Historical: executed in PR #275 (2026-12-29); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Capture a baseline from `main` first (step 1), because after the conversion there is nothing to compare with. Then add the parser (2), teach `xtask` to pass the value while the image still uses features (3), so every commit boots, then convert the image and `hw` and drop the features from `xtask` in one step (4). Compare against the baseline (5), update documents (6) and run CI (7). Choices the spec leaves open:

- `cmd::run` (`xtask/src/cmd.rs`) removes `BOOT_SCENARIO` from every child's environment: one place covers every `ci` step. `image::build_env` filters it from the parent and `build_elf` sets it, so the image build is the only place that sets it.
- The metadata value is `format!("{hash}-{name}")`, built in `build_args`, which gains the scenario name from `Mode` through one `Mode::scenario_name() -> &'static str` (`Normal` gives `"normal"`, and the variable is left unset for it).
- In `kmain`, a scenario step for another architecture is a function with `#[cfg(target_arch = ...)]` and a twin that parks, or a `cfg!(target_arch = ...)` condition in the `match` arm where both sides compile; the builder picks per step and keeps `cfg` to `target_arch` (R3).

## 2. Steps

### Step 1: capture the baseline from `main` (R4)

- [x] **Who:** main session (commands only, no product code).
- **Files:** none in the repository; output goes to `log.toml` with `--attach`.
- **Test first:** n/a (it records the behaviour to keep). It must run at the commit before step 2, a tree with no code change.
- **Change:** for each pair of R4 (`normal`, `panic`, `fault`, `entry` on riscv64, aarch64 and x86_64; `paging` on x86_64; `hext` and `hext --no-h` on riscv64): `cargo xtask run --arch <a> <flag> > $TMPDIR/base-<a>-<mode>.txt`, and `cargo xtask build --arch <a>` for the ELF path and its size (`ls -l`) per architecture. Attach each output (`cargo xtask log done '<what>' --attach <file>`); record the sizes in a `done` line; note `git rev-parse HEAD` in the line (specs-4).
- **Verify:** every run exits 0 (`xtask` judges its own verdict); the list of runs in the log equals R4's list (15 runs, with `--no-h`).
- **Commit:** `docs: record the boot scenario baseline (#265)`

### Step 2: `kernel::boot_scenario` (R1, R7)

- [x] **Who:** builder.
- **Files:** `crates/kernel/src/boot_scenario.rs` (new), `crates/kernel/src/lib.rs` (`pub mod boot_scenario;`), `crates/kernel/README.md`.
- **Test first:** host tests in the module: `parse(None)` is `Normal`; one test per variant (`parse(Some(name))` for each of the six names, so six asserts, not a loop over `NAMES`; specs-3); an unknown name (`"Panic"`, `""`, `"panic "`) is rejected, checked through a `const fn try_parse(Option<&str>) -> Option<BootScenario>` that `parse` wraps (a const `panic!` cannot be caught in a test); `NAMES.len()` equals the variant count, taken from a wildcard-free `match` that gives each variant an index; every `NAMES[i]` parses to a distinct variant. Fails first because the module does not exist.
- **Change:** as spec 4.1: `enum BootScenario`, `pub const NAMES: [&str; 6]`, byte-wise `const fn eq`, `try_parse`, `parse` with the fixed literal panic message listing the names. Derive `Clone, Copy, PartialEq, Eq, Debug`. Doc comments on every public item.
- **Verify:** `cargo xtask test` passes with the new tests; `cargo xtask ci --quick` passes. Mutation (specs/xtask-6): change one name in `NAMES` and one `parse` arm; a test fails for each.
- **Commit:** `feat(kernel): add the boot scenario value and its parser (#265)`

### Step 3: `xtask` passes `BOOT_SCENARIO` (R5, R6 part, R7 part)

- [x] **Who:** builder.
- **Files:** `xtask/src/image.rs`, `xtask/src/cmd.rs`.
- **Test first:** in `image.rs` tests: `build_args` for `Panic` and `Fault` give different `-C metadata` values, each `<hash>-<name>`; `build_env` drops a parent `BOOT_SCENARIO` and adds the mode's own for every mode but `Normal`, which has none; the name table equals the names quoted in `crates/kernel/src/boot_scenario.rs` (read as text, compare as sets, counts equal; xtask-15, kernel-5); in `cmd.rs`, `run_with` clears `BOOT_SCENARIO` (test through a helper that builds the `Command` and reads `get_envs`, so a child need not run). They fail first because none of it exists.
- **Change:** `Mode::scenario_name`, the metadata format, the env handling in `build_env`/`build_elf`, `env_remove("BOOT_SCENARIO")` in `cmd`. `--features` stays in `build_args` for this step: the image still reads the features (step 4 removes them). Update the `build_args_are_exactly_the_cargo_rustc_line` expectations.
- **Verify:** `cargo xtask test`; `cargo xtask ci --quick`; `cargo xtask run --arch riscv64 --panic` still passes (image still uses the feature); mutation: drop the `env_remove` and a test fails.
- **Commit:** `feat(xtask): pass the boot scenario in BOOT_SCENARIO and its metadata (#265)`

### Step 4: convert `kernel-image` and `hw`, drop the features (R2, R3, R5, R8)

- [x] **Who:** builder.
- **Files:** `crates/kernel-image/src/main.rs` (the `SCENARIO` constant), `boot.rs`, `entry.rs`, `trap.rs`, `crates/kernel-image/Cargo.toml` (remove `[features]`), `crates/kernel-image/link/x86_64.ld` (comment), `crates/hw/Cargo.toml` (remove `[features]`), `crates/hw/src/*.rs` (remove the `test-*` gates, keep `target_arch`), `xtask/src/image.rs` (remove `--features`, and the doc comments that name features), `Cargo.lock` if it changes.
- **Test first:** in `image.rs`, the `build_args` tests assert no `--features` argument for any mode (fails until the change). For the image: `git grep -nE 'feature = "(boot|test)-' crates/kernel-image crates/hw` prints lines now and must print none (R2); that is the failing check.
- **Change:** spec 4.2 and 4.3. Do it per file in this order: `hw` gates removed and built on all three targets; `entry.rs` helper gates reduced to `target_arch`; `trap.rs`; `boot.rs` `kmain` as one `match SCENARIO`. Each new `unsafe` call stays in `entry.rs` (kernel-9, ADR 0006); no new `unsafe` module. Where a test routine is now always built and nothing outside its scenario calls it, it is still called from its scenario arm, so no `dead_code` allowance is added; if one is needed, say why in the report.
- **Verify:** `cargo clippy -p kernel-image -p hw --target <triple> -- -D warnings` for riscv64gc-unknown-none-elf, aarch64-unknown-none and x86_64-unknown-none (without `--all-features`); `cargo xtask check-unsafe`; `cargo xtask ci --quick`; `cargo xtask run --arch <a>` for each architecture boots; the R2 grep prints nothing. If any target does not build with the test code always on, stop and report: the spec makes that a stop-and-ask.
- **Commit:** `refactor(kernel-image): select the boot scenario with BOOT_SCENARIO (#265)`

### Step 5: compare every scenario with the baseline (R4, R6, R1, R9 size)

- [x] **Who:** main session.
- **Files:** none (output to `log.toml`).
- **Test first:** n/a; the baseline of step 1 is the oracle.
- **Change:** run the same 15 runs as step 1 on the step 4 commit (record its hash), `diff` each against its baseline, allowing only address and size-dependent lines (name each difference in the log, and check it is such a line); record the new ELF sizes next to the baseline's. R6: build `panic`, then `normal`, then `panic` again in one target directory and run `riscv64` for each; each prints its scenario's output. R1: `BOOT_SCENARIO=nope cargo rustc -p kernel-image --target riscv64gc-unknown-none-elf` fails with the message, output attached. Run again on the final code commit if any commit after step 4 touches code before review (specs-11).
- **Verify:** 15 of 15 runs pass and differ from the baseline only as allowed; R6 and R1 outputs attached.
- **Commit:** `docs: record the boot scenario comparison (#265)`

### Step 6: documents (R9)

- [x] **Who:** main session.
- **Files:** `book/src/` pages that list the features (found by grep), `crates/kernel-image/README.md`, `crates/hw/README.md`, `crates/kernel/README.md`, `xtask/README.md`, `CHANGELOG.md` (new 045 entry), and any other file the R9 grep prints.
- **Test first:** the R9 `git grep` of spec §8 prints lines now (docs-10: run it over every README under `crates/` and every page of `book/src/`, not only the files named here).
- **Change:** say `BOOT_SCENARIO` and its six names where the features were listed; describe the match in `kernel-image`'s README contents line; keep `xtask run` flag text unchanged. Mark the `.ld` and `image.rs` comments as done by step 4.
- **Verify:** the R9 grep prints only older `CHANGELOG.md` entries; `cargo xtask check-docs`; `typos` over the chunk folder (docs-4).
- **Commit:** `docs: describe BOOT_SCENARIO in place of the boot features (#265)`

## 3. Final verification

`cargo xtask ci` passes (R8); the spec's Done-when list: R1 to R9 each shown by its §8 row, the baseline and comparison runs in `log.toml`, the before and after image sizes in `log.toml`.

## 4. Lessons

- docs-10: followed (step 6 greps every README under `crates/` and every page of `book/src/`).
- kernel-9: followed in spirit and replaced in effect: no feature-only code remains, so the plain build is the only build; the lesson itself is edited at close-out.
- specs-3: followed (one parser test per variant; one row per requirement in the steps).
- specs-10: followed (the baseline is captured output from `main`, not a fixture).
- specs-11: followed (steps 1 and 5 are the live runs, on named commits).
- kernel-5: followed (the `NAMES` test takes its count from a wildcard-free `match`, and `xtask`'s table is checked against the kernel's file).
- xtask-24: followed (`Mode::scenario_name` is used by `build_elf` in the step that adds it, so no `dead_code` allowance is needed).
- xtask-14: followed (artifact path from cargo's message, unchanged; the metadata keeps a cached build per scenario, it does not give a separate output file).
- xtask-15: followed (one name table in `xtask`, tested against the kernel's file).

## 5. Deviations

- R4's "except for addresses that depend on the image's size" was applied as a mask of every `0x` hex value (addresses and register values, which hold addresses) and of the panic's `boot.rs:<line>:<col>`; no other line may differ, and `frames=255` is compared unmasked (found in review; `attachments/r4-serial.txt`).
- Steps 1 and 5 said 14 runs; R4's list is 15 (12 for normal, panic, fault, entry on three architectures, paging, and two hext). Corrected to 15.
- Module is `kernel::boot_scenario` and the type `BootScenario` (maintainer's renames, 2026-12-28), so neither is confused with ADR 0003's scenarios.
- Step 2: the test's variant count is a constant (`VARIANTS = 6`) next to the wildcard-free `match`, not taken from the match itself; a new variant stops the match compiling, and the constant is then updated by hand.
