# M0.4 plan: A runner for spikes (cargo xtask spike)

- **Status:** Historical: executed in PR #19 (2026-11-28); the spec and the code are authoritative. Plan statuses: `Draft (date)`, `Accepted (date)`, `Historical: executed in PR #n (date); the spec and the code are authoritative`.
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Measure first: step 1 writes `entry-state` and boots it by hand, step 2 probes what a process started by `cargo xtask` inherits. Their results fix the linker addresses, the runs `entry-state` keeps and the variables the build removes; if either breaks a spec premise (spec §4.1, last paragraph), the main session stops and amends the spec before step 3. Then the runner moves (step 3), and `spike` is built bottom-up: metadata (4), build (5), `spike run` (6), `spike check` (7). Real QEMU and build evidence is its own step (8, lesson specs-2), then CI wiring (9) and documents (10).

Module layout (main session's call, within spec §4.6): `xtask/src/qemu.rs` (the shared runner), `xtask/src/spike.rs` (command entry points, orchestration, the QEMU command line), `xtask/src/spike/metadata.rs` (§4.3), `xtask/src/spike/compile.rs` (§4.4.3). Orchestration goes through a trait so its order and failure handling are tested with fakes:

```rust
/// The side effects of `spike run` and `spike check`, replaced by fakes in tests.
pub(crate) trait Steps {
    fn sweep(&self) -> Vec<crate::doctor::Line>;
    fn toolchain(&self, spike_dir: &Path) -> Result<String, String>;
    fn build(&self, spike_dir: &Path, variant: &Variant) -> Result<PathBuf, String>;
    fn boot(&self, program: &str, args: &[String], cwd: &Path, run: &Run, log: &Path) -> Result<bool, String>;
    fn deny(&self, manifest: &Path) -> Result<(), String>;
}
```

The builder may adjust signatures while keeping these responsibilities; changes are reported and logged.

The build sets `RUSTUP_AUTO_INSTALL=0` for `rustup show active-toolchain` and `cargo build`, so a missing toolchain is reported and not installed (spec §4.4.3, "MUST NOT install it itself"); step 2 records what rustup prints then, which is what `toolchain` matches.

## 2. Steps

### Step 1: `entry-state` and the `-kernel` measurements (R1 items 1 to 3, R2, R11 code)

- [x] **Who:** builder (spike code, root `exclude`, the hand boots); main session writes the spike's first `README.md` (check-docs requires it) from the builder's report.
- **Files:** `Cargo.toml` (root: `exclude = ["spikes"]`), `spikes/entry-state/{Cargo.toml,Cargo.lock,build.rs,src/main.rs,src/aarch64.rs,src/riscv64.rs,link-aarch64.ld,link-riscv64.ld,link-riscv64-nobios.ld,README.md}` (file split inside `src/` and linker script names are the builder's), `log.md`.
- **Test first:** before the `exclude`, `cargo build` in `spikes/entry-state/` fails with cargo's "believes it's in a workspace when it's not" error; logged.
- **Change:** spec §4.7 in full, including the metadata of its four runs (not yet read by anything). Build each variant by hand in the spike directory (`cargo build --locked --target <triple> [--features nobios]`) and boot each run by hand: `qemu-system-<arch> -nographic -monitor none -no-reboot -m 256M -nic none -name xtask-m0.4-probe <run args> -kernel <elf>`, each bounded to 15 s (this Mac has no `timeout`: `perl -e 'alarm 15; exec @ARGV' qemu-system-...`, or a background job killed by its pid). Also boot a throwaway bare ELF64 for x86_64 (built in the scratchpad from a `hlt` loop for `x86_64-unknown-none`, not committed) with `qemu-system-x86_64 -nographic -monitor none -no-reboot -nic none -name xtask-m0.4-probe -kernel <elf>`. A run that does not boot is debugged once (link address, entry); if it still does not, it is dropped from the metadata with the reason logged.
- **Verify:** `log.md` has, for each of `aarch64-tcg`, `aarch64-hvf`, `riscv64-opensbi`, `riscv64-nobios` and x86_64: the command, the serial output or error, and the commit it ran on (specs-4); `pgrep -fl xtask-m0.4-probe` prints nothing after the last boot; `cargo metadata --no-deps --format-version 1 | jq -r '.packages[].name'` from the root prints only `xtask`; `cargo xtask ci --quick` passes.
- **Commit:** `feat(spikes): add the entry-state spike and measure -kernel entry (M0.4)`

### Step 2: what `cargo xtask` passes on (R1 item 4)

- [x] **Who:** builder (a scratch probe, not committed).
- **Files:** `log.md` only; the probe lives in the scratchpad.
- **Test first:** the expectation is the test: a process started by `cargo run` under the repository's `rust-toolchain.toml` sees `RUSTUP_TOOLCHAIN` set, and `rustup show active-toolchain` run from a directory whose `rust-toolchain.toml` names another installed toolchain (`nightly-2026-11-12`, installed on this Mac) reports the inherited one, not the directory's.
- **Change:** a scratch crate with a copy of the repository's `rust-toolchain.toml`, whose `main` prints `RUSTUP_TOOLCHAIN`, `RUSTUP_HOME`, `RUSTFLAGS`, `CARGO`, `RUSTC` and `PATH`, then runs `rustup show active-toolchain` in a scratch directory with `channel = "nightly-2026-11-12"`, once with the inherited environment and once with the variables of spec §4.4.3 removed (and `PATH` stripped of any toolchain directory), and once more with `channel = "nightly-2099-01-01"` (not installed) and `RUSTUP_AUTO_INSTALL=0`. Run it with `cargo run`, and again with `RUSTFLAGS='-D warnings' cargo run` as CI has it.
- **Verify:** `log.md` has the printed variables, the three `rustup show active-toolchain` outputs and exit codes, and the exact message for the uninstalled toolchain. If the cleaned environment does not select `nightly-2026-11-12`, stop: spec §4.1 says the spec is amended.
- **Commit:** `docs: record what cargo xtask passes on to a spike build (M0.4)`

### Step 3: the shared runner in `xtask/src/qemu.rs` (R10)

- [x] **Who:** builder.
- **Files:** `xtask/src/qemu.rs` (new), `xtask/src/doctor/boot.rs`, `xtask/src/doctor.rs`, `xtask/src/refs.rs`, `xtask/src/main.rs`.
- **Test first:** in `qemu.rs`, `sweep_kills_a_leftover_tagged_xtask_spike` (a `Recording` process `qemu-system-aarch64 ... -name xtask-spike-entry-state-aarch64-tcg` is killed) and `sweep_leaves_xtask_spikes_alone` (`-name xtask-spikes-x` is not); they fail because the sweep matches only `xtask-doctor-`.
- **Change:** move `COMMON`, `ChildGuard`, `run_with_deadline`, `wait_for_marker`, `run_one`, `leftovers`, `sweep`, `sweep_within` and their tests to `qemu.rs`, unchanged but for: `sweep(runner, check: &'static str)` so lines name the caller; `pgrep -f 'xtask-(doctor|spike)-'`; `leftovers` keeps `-name xtask-doctor-` or `-name xtask-spike-`. `Runner`, `Captured` and `Line` stay in `doctor.rs`, imported by `qemu.rs`. `refs.rs` imports `run_with_deadline` from `qemu`. Only the assertions naming the `pgrep` pattern change (spec §4.6); every test left in `doctor/boot.rs` is unchanged (`git diff` shows only removals there, plus imports).
- **Verify:** `cargo xtask test` passes; the two new tests fail against the old pattern (mutation: restore `xtask-doctor-` in `qemu.rs`, both fail, restore); `cargo xtask doctor` shows every smoke boot `ok`, logged (sandboxed, its sweep warns that `pgrep` cannot list processes, as in M0.3; that warning is expected).
- **Commit:** `refactor(xtask): share the QEMU runner and sweep spike tags too (M0.4)`

### Step 4: run metadata (R3)

- [x] **Who:** builder.
- **Files:** `xtask/src/spike/metadata.rs` (new), `xtask/src/spike.rs` (new, `mod metadata;` and nothing else yet), `xtask/src/main.rs` (`mod spike;`).
- **Test first:** the tests of spec §8 R3, one per row (lesson specs-3): `unknown_key_in_spike_table`, `unknown_key_in_run`, `wrong_type_for_each_key` (one assertion per key), `bad_run_name`, `duplicate_run_name`, `bad_arch`, `deadline_0_and_301`, `bad_feature_name`, `duplicate_feature`, `no_runs`, `disallowed_flags` (`-gdb`, `-s`, `-vnc`, `-drive`, `-netdev`, `-device`, `-serial`, `-kernel`, `-name`, `-nic`, `-monitor`, `-qmp`, `-chardev`, `-display`), `flag_without_value`, `machine_not_virt`, `machine_key_outside_machine_keys` (`dumpdtb=x`), `bios_with_path`, `value_with_slash_backslash_or_dotdot`, `no_machine_flag_and_two_machine_flags`, `bad_smp_and_m_values`, `accel_other_than_hvf_or_tcg`, and `accepts_entry_state` (parses `include_str!("../../../spikes/entry-state/Cargo.toml")`). Each refusal asserts the message names spike, run and the key or argument. They fail on a `todo!()` `parse`.
- **Change:**
  ```rust
  pub(crate) enum Arch { Aarch64, Riscv64 }          // triple(), qemu_program(), as_str()
  pub(crate) struct Run { pub name: String, pub arch: Arch, pub qemu: Vec<String>,
                          pub marker: String, pub deadline_secs: u64, pub features: Vec<String> } // features sorted
  #[derive(PartialEq, Eq)] pub(crate) struct Variant { pub arch: Arch, pub features: Vec<String> } // dir_name(): "riscv64+nobios"
  pub(crate) fn parse(topic: &str, manifest: &str) -> Result<Vec<Run>, Vec<String>>; // every finding
  pub(crate) fn variants(runs: &[Run]) -> Vec<Variant>; // first-appearance order, deduplicated
  pub(crate) const QEMU_FLAGS: &[&str]; pub(crate) const MACHINE_KEYS: &[&str]; // each entry with its reason
  ```
  Parsed through `toml::Value` (closed key sets at both levels, lesson xtask-8), not `serde(deny_unknown_fields)`, so every finding is reported at once. `variants` tests: two runs, one variant; `["b","a"]` and `["a","b"]` one variant; two variants, two `dir_name`s.
- **Verify:** `cargo xtask test`; each test checked against one mutation (xtask-6), reported: e.g. drop the `..` check, drop the machine-count check, drop the closed set at the run level.
- **Commit:** `feat(xtask): parse and check spike run metadata (M0.4)`

### Step 5: the spike build (R5)

- [x] **Who:** builder.
- **Files:** `xtask/src/spike/compile.rs` (new), `xtask/src/spike.rs`.
- **Test first:** `build_command_runs_in_the_spike_dir_with_a_clean_env` (from `Command::get_current_dir`, `get_args`, `get_envs`: working directory, `--locked --target <triple> --message-format=json-render-diagnostics`, `--features a,b` only when the variant has features, each variable of step 2's list removed, `CARGO_TARGET_DIR` = `<root>/target/spike/build/<topic>/<variant>`, `RUSTUP_AUTO_INSTALL=0`, `PATH` without the toolchain directory step 2 found); `elf_from_messages` with canned JSON: one `bin` artifact, none, two, and a `build-script` artifact that is ignored; `toolchain_not_installed_gives_the_hint` with the message step 2 recorded. They fail on `todo!()`.
- **Change:** `pub(crate) fn build_command(root: &Path, topic: &str, variant: &Variant) -> std::process::Command`; `pub(crate) fn elf_from_messages(stdout: &str) -> Result<PathBuf, String>`; `pub(crate) fn toolchain_command(...)` and the interpretation of its output (installed name, or the hint naming `rustup toolchain install` in the spike directory, `!`-prefixed for agent sessions). The real `Steps::build` and `Steps::toolchain` use them (cargo's stderr inherited, stdout captured).
- **Verify:** `cargo xtask test`; mutation: keep `RUSTFLAGS` in the env, the test fails.
- **Commit:** `feat(xtask): build a spike with its own toolchain and config (M0.4)`

### Step 6: `cargo xtask spike run` (R4, R6, R7, R8)

- [x] **Who:** builder.
- **Files:** `xtask/src/spike.rs`, `xtask/src/main.rs`.
- **Test first:** in `main.rs`: `spike_run_and_check_parse` (`spike run x`, `spike run x --arch riscv64`, `spike check`; refused: `spike`, `spike run`, `spike run x y`, `spike run x --arch x86_64`, `spike run x --bogus`, `spike check --x`, `spike frob`). In `spike.rs`: `qemu_args_aarch64_and_riscv64` (exact lists, §4.4.4 order; a run with `-m 1G` has no `-m 256M`); `every_spike_run_has_no_network_and_a_name_tag`; with a fake `Steps`: `run_order_sweep_then_builds_then_boots`, `a_failed_build_boots_nothing`, `a_failed_run_does_not_stop_later_runs`, `arch_filter_keeps_matching_runs_and_fails_when_none`, `unknown_topic_lists_topics`, `bad_topic_name_refused`, `exit_status_is_failure_exactly_when_a_run_failed`, `log_tail_is_cut_at_64_kib_and_says_so`, `result_lines` (the three forms of §4.4.4). They fail on `todo!()`.
- **Change:** `Command::Spike(SpikeCommand)` in `main.rs` with `enum SpikeCommand { Run { topic: String, arch: Option<Arch> }, Check }`; `spike::run(topic, arch)` with the real `Steps`: root by `git rev-parse --show-toplevel` (xtask-1), boots through `qemu::run_one` with `cwd` `<root>/target/spike/<topic>/` (needs a `cwd` parameter on `run_one`, or a sibling `run_one_in`; the builder picks, keeping `doctor`'s calls unchanged), log `target/spike/<topic>/<run>.log`.
- **Verify:** `cargo xtask test`; mutations: swap the build and sweep order; skip the `-m 256M` removal.
- **Commit:** `feat(xtask): cargo xtask spike run (M0.4)`

### Step 7: `cargo xtask spike check` and `ci` (R9)

- [x] **Who:** builder.
- **Files:** `xtask/src/spike.rs`, `xtask/src/main.rs`.
- **Test first:** with fakes: `check_runs_every_spike_after_one_fails`, `check_with_no_spike_succeeds_and_says_so`, `check_builds_each_variant_then_denies`, `check_skips_a_topic_without_cargo_toml`; in `main.rs`, `ci_steps_are_the_ported_set` with `Command::Spike(SpikeCommand::Check)` after `Command::Deny` in the full list. They fail before the change.
- **Change:** `spike::check()`; `Steps::deny` runs `cargo deny --manifest-path <manifest> --config <root>/deny.toml check` from the root (needs `cargo-deny`, `require_tool` as `Deny` does); `ci_steps` gains the step.
- **Verify:** `cargo xtask test`; `cargo xtask spike check` passes on this Mac (builds both `entry-state` variants for riscv64 and the aarch64 one, `cargo deny` ok); output logged.
- **Commit:** `feat(xtask): cargo xtask spike check, run by ci (M0.4)`

### Step 8: evidence on this Mac (R5, R7, R8, R11)

- [x] **Who:** main session (commands only; any code fix goes back to a builder).
- **Files:** `log.md`.
- **Test first:** n/a (evidence step, lesson specs-2).
- **Change:** run and log, each with the commit it ran on (specs-4): `cargo xtask spike run entry-state` (all runs `ok`, entry lines printed); `cargo xtask spike run entry-state --arch riscv64`; `pgrep -fl qemu-system` after each (prints nothing); a deadline run (the marker of one run changed in the working tree to `NEVER`, run, `FAIL ... no "NEVER" within 10 s`, `pgrep` empty, change reverted, `git diff --stat` empty); the uninstalled-toolchain run on a temporary `spikes/m04-probe/` (copy of `entry-state` with `rust-toolchain.toml` `nightly-2099-01-01`), showing the hint and no install, then the directory deleted and `git status --short` clean; `time cargo xtask spike check`.
- **Verify:** every item above is in `log.md` with output.
- **Commit:** `docs: record the spike runner evidence (M0.4)`

### Step 9: CI (R9)

- [x] **Who:** main session (configuration).
- **Files:** `.github/workflows/ci.yml`.
- **Test first:** `grep -c 'cargo xtask spike check' .github/workflows/ci.yml` prints 0.
- **Change:** `- run: cargo xtask spike check` after `- run: cargo xtask deny` in the `deny` job. That job has no `aarch64-unknown-none`/`riscv64gc-unknown-none-elf` problem: its `rustup show` installs the repository toolchain with its targets, which `entry-state` uses.
- **Verify:** `cargo xtask check-workflows` passes; the grep prints 1; the pull request's `deny` job passes (checked in stage 7).
- **Commit:** `ci: run spike check in the deny job (M0.4)`

### Step 10: documentation (R12)

- [x] **Who:** main session.
- **Files:** `spikes/README.md`, `spikes/entry-state/README.md`, `xtask/README.md`, `CONTRIBUTING.md`, `CHANGELOG.md`.
- **Test first:** `grep -c 'spike run' spikes/README.md xtask/README.md CONTRIBUTING.md` prints 0 for each.
- **Change:** spec §4.8; `entry-state/README.md` gets "what it showed" from step 1's and step 8's log entries, citing them (lesson docs-3: grep the log before citing). Before editing the `spikes/README.md` rule that spikes are not in `ci`, grep `docs/` and `.claude/` for other copies of it (docs-1).
- **Verify:** `cargo xtask typos` on the chunk folder first (docs-4), then `cargo xtask check-docs` 0 problems; the greps print at least 1.
- **Commit:** `docs: document cargo xtask spike (M0.4)`

## 3. Final verification

`cargo xtask ci` passes on the last commit, and the spec's §9 checklist is ticked from the `log.md` entries of steps 1, 2, 3 and 8.

## 4. Lessons

- xtask-1: followed (root by `git rev-parse --show-toplevel`, step 6).
- xtask-3: followed (the moved `wait_for_marker` and its never-stopping-producer test stay as they are, step 3).
- xtask-4: followed (the moved `run_one` keeps one shared pipe, step 3).
- xtask-5: followed (pid-only sweep with per-pid re-checks, extended to the spike tag, step 3).
- xtask-6: followed (one mutation per new test, catch-all inputs no specific rule handles: `dumpdtb=x`, `-qmp`, steps 4 to 7).
- xtask-7: deviated: `--locked` on the spike's own lock instead of the `cargo tree` comparison, reason in spec §4.5.
- xtask-8: followed (closed key sets at both metadata levels, step 4).
- docs-1, docs-3, docs-4: followed (step 10).
- specs-1: followed (the "prints nothing" checks name their pattern, `pgrep -fl qemu-system`, steps 1 and 8).
- specs-2: followed (step 8 is the evidence step).
- specs-3: followed (one test per refusal row, step 4).
- specs-4: followed (each log entry names its commit, steps 1, 2, 3, 8).
- specs-6: followed in the grill (the `doctor/boot.rs` claims were read against the code).
- tooling-18 (not matched by path; applies to the sandbox notes): followed (the install and fetch hints use `!`, no write path added, step 5 and step 10).

## 5. Deviations

- Step 1: the plan's bound `perl -e 'alarm 15; exec @ARGV' qemu-system-...` does not stop QEMU (the first boot ran until the tool's 120 s timeout and was stopped by hand); the boots used a fork, poll `waitpid`, `SIGKILL` script instead (log 2026-11-28). Step 8's hand checks use the same.
- Step 1: `spikes/README.md` got its `entry-state/` Contents bullet in step 1, not step 10, because `check-docs` requires it as soon as the directory exists.
- Step 3: the plan said both new sweep tests fail against the old pattern; `sweep_leaves_xtask_spikes_alone` cannot (the old pattern is narrower). It is checked by a mutation that loosens the tag to `-name xtask-spike` instead. `Line::new` and the moved test helpers became `pub(crate)` so `qemu.rs` and the tests left in `doctor/boot.rs` can use them.
- Step 4: a flag followed by another allowlisted flag is reported as a flag without a value; `spike.rs` holds `#[allow(dead_code)] mod metadata;` until steps 5 to 7 use the items (removed then); seven tests beyond the plan's list.
- Step 5: test first was not followed in order: the builder wrote the code with its tests, then showed the tests fail by stubbing three bodies with `todo!()`. The runner cannot tell whether it runs in an agent session, so the not-installed message prints both the plain command and the `!` form. `Steps` is not introduced until step 6; `compile::build` and `compile::toolchain` are plain functions.
- Step 6: `qemu_args` was written with its two tests (never seen failing as written; the `-m` mutation fails the first). `run_one_in(.., cwd: Option<&Path>)` added beside `run_one`. `Steps::toolchain` and `build` take `(root, topic)`; `deny` comes in step 7. A failed `spike run` repeats its result lines before exiting.
- Step 7: `ci_steps_are_the_ported_set` was edited with `ci_steps`, not seen failing first. A spike whose metadata fails skips its toolchain query and builds but is still denied; `require_tool("cargo-deny")` runs even with no spikes. `Steps::deny` takes `(root, topic)`.
- Step 8: `pgrep -fl qemu-system` after each run could not list processes in the sandbox; one check by the maintainer outside it, after the last boot, stands for all of them. `spike check` was also timed cold.
