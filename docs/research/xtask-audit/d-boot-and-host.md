# xtask audit: boot and host commands

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) on `build`, `run`, `fetch-limine`, `spike run`, `spike check`, `doctor` and `refs`.

`file:line` citations are at commit `5c714d4` for `xtask/`; the runs were made at `418a00e`, where `xtask/` is the same.

Evidence used throughout:

- **Tree runs:** [319-d-repo-runs.txt](../../chunks/051-xtask-audit/attachments/319-d-repo-runs.txt): unknown flags, parse errors and `refs`.
- **Clone runs**, in a scratch clone on an Apple M4 Pro inside the agent sandbox, while a mutation run shared the machine (so their times are only rough): [boots](../../chunks/051-xtask-audit/attachments/319-d-clone-boot.txt), [failure paths](../../chunks/051-xtask-audit/attachments/319-d-clone-fail.txt), [spikes](../../chunks/051-xtask-audit/attachments/319-d-clone-spike.txt), [stale lockfile](../../chunks/051-xtask-audit/attachments/319-d-clone-lock.txt), [`doctor` and `refs`](../../chunks/051-xtask-audit/attachments/319-d-clone-doctor.txt).
- **Test counts and callers:** [319-d-tests-callers.txt](../../chunks/051-xtask-audit/attachments/319-d-tests-callers.txt), corrected for call sites by [319-d-callers.txt](../../chunks/051-xtask-audit/attachments/319-d-callers.txt).
- **Coverage** (lines, at `4c48d50`): [319-coverage.txt](../../chunks/051-xtask-audit/attachments/319-coverage.txt).

## Common to the seven

All seven reject `--bogus` with exit 1 (tree runs). Failures exit 1; no flag asks for help, and `--help` is an unknown flag (`run --help`, tree runs).

- **D1.** The README says every command "prints an install hint when a tool it needs is missing" (`xtask/README.md`, "Commands"). `run` does for a missing QEMU (`xtask/src/image.rs:1191-1203`; failure runs). `spike run` without QEMU printed only `cannot start ...: No such file or directory` for each run (failure runs; `xtask/src/spike.rs:291-355`). `fetch-limine` and `refs --fetch` report a missing `curl`, `tar` or `pdftotext` the same bare way (`xtask/src/limine.rs:31-60`, `xtask/src/refs.rs:449-461`, `xtask/src/qemu.rs:39-48`; read, not run).
- **D2.** No test calls `image::run`, `prepare`, `boot_once`, the real `spike` steps (`System`), `doctor::run`, `refs::run` or `limine::run` (callers list). The parts under them are tested with fakes and canned logs. The only end-to-end runs of `run` are CI's `boot` jobs and the nightly `boot-repeat` (`.github/workflows/ci.yml`, `.github/workflows/nightly.yml:106-150`); no workflow runs `spike run`, `doctor` or `refs`. A wrong argument in the real `spike` or `refs` step (D13) is therefore not caught by a test.

None of these modules' tests is among the 20 slowest ([319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)).

## build

### Options

`--arch <x86_64|aarch64|riscv64>` once, `--release` at most once; a mode flag, an unknown architecture and a missing value are refused with the valid names (`xtask/src/image.rs:1395`; tree runs). It shares its parser with `run`.

- **D3.** No workflow, hook or editor task calls `build`: a `git grep` for `xtask build` outside the chunk folders, the changelog and `xtask/` finds only an ADR, research notes and the roadmap ([319-d-build-callers.txt](../../chunks/051-xtask-audit/attachments/319-d-build-callers.txt)), and `.zed/tasks.json` has no entry. CI builds the images through `run` (`.github/workflows/ci.yml`, `boot`), and `ci` runs neither (`xtask/src/main.rs:489-518`), so a link-script break is not seen by local `ci`. That `ci` boots nothing is [#300](https://github.com/SpencerAWill/rust-os-experiment/issues/300).

### Execution

Reads the link script, then runs `cargo rustc --locked` for the triple in the repository root, with an environment cleared of toolchain, flag, profile and `BOOT_SCENARIO` variables, and takes the ELF path from cargo's JSON messages (`xtask/src/image.rs:83-191`). Cargo's stderr is captured and printed, escaped, after the build ends, so a long build shows nothing until then (`xtask/src/image.rs:177-180`; read). All three architectures built, riscv64 also with `--release`, and from `docs/` (boot runs).

No other change: looked at the parser, `build_args`, `build_env` and the five builds.

### Tests

`build_args` and `build_env` are asserted exactly (`build_args_are_exactly_the_cargo_rustc_line`, `build_env_removes_the_named_families_and_keeps_the_rest` and others in `xtask/src/image.rs`). `build_elf` itself is not called by a test (D2). `image.rs` has 185 tests, shared with `run`, and 95.77% line coverage.

### Documentation

The README row matches the arguments built (`xtask/src/image.rs:83-118`) and the runs. No change.

## run

### Options

`--arch`, `--release`, at most one of `--panic`, `--fault`, `--paging`, `--entry`, `--hext`, plus `--no-h` (with `--hext`) or `--repeat <N>` (1 to 100, plain mode only) (`xtask/src/image.rs:1395`). Each refused combination named the rule (tree runs).

- **D4.** The five mode flags are one choice (`BOOT_SCENARIO`) spelled as five switches with their own exclusivity rule. Replacing them with `--scenario <name>` is [#317](https://github.com/SpencerAWill/rust-os-experiment/issues/317).

Missing modes are filed: all boots in one command [#300](https://github.com/SpencerAWill/rust-os-experiment/issues/300), a GDB mode [#296](https://github.com/SpencerAWill/rust-os-experiment/issues/296). `ci.yml` spells out ten boot steps per architecture (`.github/workflows/ci.yml`, `boot`).

- **D5.** No workflow passes `--hext` or `--no-h` (`grep -rn hext .github` finds nothing), so only the verdict's unit tests run in CI, not the boot. Both passed by hand on riscv64 (boot runs).

### Execution

Looks up the architecture's facts, on x86_64 requires the pinned Limine files and firmware, builds, stages the volume, removes the old log, starts QEMU with a 20 s deadline and kills it on the first marker, then judges the whole log (`xtask/src/image.rs:1218-1335`; `xtask/src/qemu.rs:249`). The plain run, `--fault`, `--paging` and `--entry` exited 0 on all three architectures, as did `--panic` and `--repeat 2` (run on aarch64) and both `--hext` forms (riscv64); x86_64 without the Limine files failed before building and named the fix (boot runs).

- **D6.** A failed build leaves the previous boot's log in `target/run/<arch>.log`: after a type error, the riscv64 log was unchanged (failure runs; the log is removed only in `boot_once`, `xtask/src/image.rs:1262-1279`). Filed as [#315](https://github.com/SpencerAWill/rust-os-experiment/issues/315); `ci.yml` removes the log before each step.
- **D7.** A QEMU that exits at once is reported as `the marker did not appear within 20 s`. A stand-in `qemu-system-riscv64` that printed one line and exited gave that message after 0.2 s (failure runs). The wait returns the same value for end of input and for the deadline (`xtask/src/qemu.rs:155`), and QEMU's exit status is not read. `spike run` words it the same way, which [spikes/testing/README.md](../../../spikes/testing/README.md) records. Exit statuses as a verdict are [#200](https://github.com/SpencerAWill/rust-os-experiment/issues/200).
- **D8.** The success line prints the first wait marker, not what was judged. A passing `--fault`, `--entry` or `--hext --no-h` run reads ``marker `trap: stopped` seen``, which looks like a failure, and in `--paging`, `--entry` and `--hext` the marker's newline is printed inside the backticks (boot runs; `xtask/src/image.rs:394`, `xtask/src/image.rs:1336`).
- **D9.** A failure prints the last 10 lines of the log but not its path (`xtask/src/image.rs:1191-1203`; failure runs); `spike run` and `doctor` print the path (`xtask/src/spike.rs:291-355`, `xtask/src/doctor/boot.rs:100`). A passing run does not name it either.
- **D10.** `run`'s QEMU has no `-name` tag (`xtask/src/image.rs:234-256`), and the leftover sweep kills only processes tagged `xtask-doctor-` or `xtask-spike-` (`xtask/src/qemu.rs:91`). If `xtask` is killed without unwinding, a `run` QEMU stays and no later command finds it (from the code; not reproduced).

The boot log and channel are unbounded ([#129](https://github.com/SpencerAWill/rust-os-experiment/issues/129)); the staged `BOOTX64.EFI` is not digest-checked ([#131](https://github.com/SpencerAWill/rust-os-experiment/issues/131)); markers match as substrings ([#132](https://github.com/SpencerAWill/rust-os-experiment/issues/132)). Two runs of one architecture share `target/run/` (lesson [xtask-27](../../lessons/xtask.md)); nothing in `run` enforces one at a time (read `xtask/src/image.rs:1218-1335`).

### Tests

The verdict functions are tested on canned logs, with mutations named in comments, and several tests read kernel sources so that a changed message fails (`xtask/src/image.rs`, for example the `include_str!` of `crates/kernel/src/trap.rs`). Nothing tests the boot itself outside CI (D2).

- **D11.** Some tests add nothing: `runnable_exactly_when_the_table_has_run_facts` cannot reach a false case, since every architecture has a row and `every_architecture_is_runnable` already asserts `Ok` for each (`xtask/src/image.rs:1572-1590`); `entry_flag_parses_for_run_on_the_two_architectures` overlaps `entry_is_accepted_on_all_three_architectures` and its name is out of date (`xtask/src/image.rs:3061`, `xtask/src/image.rs:3084`); `deadline_is_twenty_seconds` and `limine_conf_is_the_spec_text` restate constants (`xtask/src/image.rs:2085`, `xtask/src/image.rs:2388`).

### Documentation

- **D12.** The README row is one table cell of 6,698 bytes (callers attachment) that holds each mode's expected output lines, which the code also holds. It is hard to use as a reference for options.

Its statements on the flags, the 20 s deadline, the log path, `--repeat`'s summary line and the Limine hint match the runs and the code named above. The per-mode line lists were not checked line by line here; the tests read them from the code, not from the README.

- **D13.** [CONTRIBUTING.md](../../../CONTRIBUTING.md#host-safety) rule 7 requires every QEMU child to have "a deadline and a tag that a later run finds and kills", and the text above the rules says `cargo xtask run` follows them. `run` has the deadline and no tag (D10).

## fetch-limine

### Options

None; `--bogus` is refused (`xtask/src/main.rs:329`; tree runs). `fetch-limine` and `refs --fetch` are two spellings of "download a pinned file": a verb in the name, and a flag.

- **D14.** Limine 12.11.2 is pinned twice with no check that the two agree: the binary release in `xtask/src/limine.rs:15-20` and the source archive in the `limine` entry of `reference/manifest.toml`.

### Execution

Read, not run: it needs the network, and the README says it runs outside the sandbox. From the code (`xtask/src/limine.rs:81-190`): it refuses a symlinked `target/` or `target/limine/`, downloads to a `.part` file, checks the SHA-256, lists the archive, extracts the single member named `BOOTX64.EFI` into an empty directory and moves it into place. It downloads again on every call, even when the verified archive is there (`fetch` has no present check; `refs` has one, `xtask/src/refs.rs:342-353`).

### Tests

10 tests with a fake downloader and real `tar` cover the digest, symlinks and member selection; 88.34% line coverage. The real `curl` call is not tested (D2). A guard test in `main.rs` keeps any other command from calling it (`xtask/src/main.rs:786-800`).

### Documentation

The README row matches the code. It says "run once per clone"; the command does not notice a second run. No other change.

## spike run

### Options

`<topic> [--arch aarch64|riscv64]`. A bad topic lists the spikes, and an architecture with no run lists those the spike has (tree runs).

- **D15.** Spikes have their own architecture type, with no x86_64 and with other triples (`aarch64-unknown-none`, `riscv64gc-unknown-none-elf`) than `build` and `run` use (`xtask/src/spike/metadata.rs:13-20`, `xtask/src/targets.rs:12-16`, `xtask/src/targets.rs:147-153`). `--arch x86_64` is "unknown architecture" here and valid for `run`. The softfloat and imac targets are [#83](https://github.com/SpencerAWill/rust-os-experiment/issues/83).

### Execution

Parses the topic's `Cargo.toml`, sweeps leftover QEMU, prints the toolchain, builds each variant with `--locked`, boots each run in order whatever the earlier ones did, prints up to 64 KiB of each log and repeats the result lines when one failed (`xtask/src/spike.rs:224-355`). `entry-state` passed all four runs on both architectures, the HVF one included (spike runs). In the sandbox the sweep prints a two-line `pgrep` warning and continues, as [spikes/README.md](../../../spikes/README.md#how-to-run) says.

- **D16.** A spike cannot declare a run that should fail. `spike run testing` exits 1 by design: its three `-fail` runs withhold the marker, and each waits or ends without it (spike runs; [spikes/testing/README.md](../../../spikes/testing/README.md)). (There the reported "20 s" is D7.)

### Tests

17 tests in `spike.rs` for order, filtering, failures and log cutting with fake steps, plus 33 for the metadata allowlist and 13 for the build command and toolchain message; line coverage 90.54%, 98.31% and 89.11%. The `System` implementation is not tested (D2).

### Documentation

The README row matches the runs. It does not say that the command kills leftover processes; `spikes/README.md` and CONTRIBUTING do.

- **D17.** `spikes/README.md` says a result is logged in the chunk's `log.md`; chunks have used `log.toml` since chunk 043 ([docs/chunks/README.md](../../chunks/README.md)).

## spike check

### Options

None; an extra argument is refused with its own wording, ``spike check` takes no arguments`, not the `unknown flag` of the other flagless commands (`xtask/src/main.rs:118-125`; tree runs).

### Execution

For every `spikes/*/Cargo.toml`: metadata, toolchain, one build per variant, then `cargo deny check`; all spikes are checked after a failure, and it exits 1 naming the count (`xtask/src/spike.rs:106-174`). The clean run passed seven spikes in about 10 s; `ci` took 4.58 s for it warm ([319-ci-step-timings.txt](../../chunks/051-xtask-audit/attachments/319-ci-step-timings.txt)).

- **D18.** The `cargo deny` step can rewrite a spike's committed `Cargo.lock`. The builds pass `--locked`, the deny call does not (`xtask/src/spike.rs:74-85`, `xtask/src/spike/compile.rs:79`; `deny` uses `--locked`, `xtask/src/main.rs:377`). With a stale lockfile in the clone, the three builds failed, deny reported `ok`, and `git status` then showed `spikes/entry-state/Cargo.lock` modified (lock runs). A second run would then pass the builds.
- **D19.** A passing run printed 450 lines, 42 of them `ok` or `FAIL` lines; there were 63 `cargo deny` warnings (unused wrappers and licences, the same ones for each spike), since each spike is checked against the workspace's `deny.toml` (lock runs).

### Tests

The `check` tests use fake steps (`check_builds_each_variant_then_denies`, `check_runs_every_spike_after_one_fails` and others), so they assert the order of the steps and not the arguments of the real `deny` call, which is where D18 is (D2).

### Documentation

The README row matches: it checks metadata, builds, runs `cargo deny`, boots nothing, and `ci` runs it after `deny`. It does not say that each spike's toolchain must be installed; `spikes/README.md` does.

## doctor

### Options

None (`xtask/src/main.rs:328`). No change: looked at the parser and the bad-flag run.

### Execution

Nine checks in a fixed order, one line per item, all run after a failure; exit 1 only when a line is `FAIL` (`xtask/src/doctor.rs:636-712`). It runs `rustup`, each host tool, five smoke boots one after another (logs in `target/doctor/`), and first kills leftover tagged QEMU (`xtask/src/doctor/boot.rs:100-110`). In the clone all boots passed, the whole run took 8.4 s, and it exited 0 with 21 reference documents missing, no hook and no Docker (doctor runs).

- **D20.** It does not check `cargo-nextest`, `cargo-deny` or `typos`, which `ci` needs (`xtask/src/main.rs`, `require_tool` calls; a grep of `doctor.rs` and `doctor/boot.rs` finds none, callers attachment). It does check `zizmor`, `mdbook` and its plugin, and fails on a wrong version.
- **D21.** The minimum QEMU version (11.1.0) is compared for `qemu-system-x86_64` only; the aarch64 and riscv64 binaries are only required to print a version (`xtask/src/doctor.rs:226`, `xtask/src/doctor.rs:304-350`).
- **D22.** It does not report the Limine files `run --arch x86_64` needs (no check in `xtask/src/doctor.rs:664-699`; the clone had none and `doctor` passed).

Its install hints are Homebrew commands, so they suit macOS (`xtask/src/doctor.rs:304-335`). No judgement here: macOS is where the maintainer develops (`.github/workflows/ci.yml`, `macos` job comment).

### Tests

42 tests in `doctor.rs` and 11 in `doctor/boot.rs`, all with canned output through the `Runner` trait, including the order of the checks and each failure kind; line coverage 95.54% and 89.08%. `run` is not called (D2). No change: read the test names against the nine checks.

### Documentation

The README row matches the checks listed, apart from not saying that `doctor` kills leftover QEMU (CONTRIBUTING's host-safety section says it). Its place in setup is `CONTRIBUTING.md` and `AGENTS.md`. See D20 for what "host tools" leaves out.

## refs

### Options

`--fetch` only (`xtask/src/main.rs:330-332`). No change: tree runs.

### Execution

Without `--fetch` it parses `reference/manifest.toml` and prints one state per entry (`ok`, `missing`, `changed`, `no-text`, `unpinned`), offline, writing nothing (`xtask/src/refs.rs:495-513`). It found the root from `docs/`. With `--fetch` (read, not run: it needs the network) it downloads over https with size and time limits, verifies the digest, converts PDF text under a 600 s deadline, refuses symlinked directories, continues after a failure and exits 1 if any entry failed (`xtask/src/refs.rs:342-447`, `xtask/src/refs.rs:449-481`).

- **D23.** Without `--fetch` it exits 0 whatever the states are: a clone with all 21 entries `missing` exited 0 (doctor runs). A script cannot use the status to see whether the library is there.
- **D24.** A `manual` entry without a `sha256` is `unpinned` as soon as its file exists, and `status` returns before it looks for the text, so a missing text is not reported (`xtask/src/refs.rs:184-205`). `--fetch` does regenerate it (`xtask/src/refs.rs:353-362`).

### Tests

30 tests cover the manifest rules, the five states, the download and conversion with fakes, and symlink refusal; 89.65% line coverage. The real `curl` and `pdftotext` calls are not run (D2).

### Documentation

The README row and [reference/README.md](../../../reference/README.md) match the code, except that neither says how `unpinned` differs from `ok` or that the offline form always exits 0 (D23).
