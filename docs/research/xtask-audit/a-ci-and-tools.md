# xtask audit: ci and tool wrappers

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) on `ci`, `fmt`, `clippy`, `doc`, `test`, `book`, `deny`, `typos`, `zizmor`, `coverage` and `mutants`.

`file:line` citations are at commit `5c714d4` for `xtask/`; the runs were made at `6b1c755` or earlier commits where `xtask/` is the same. Whether each custom check inside these commands should stay is not judged here.

Evidence used throughout:

- **Tree runs:** [319-a-repo-runs.txt](../../chunks/051-xtask-audit/attachments/319-a-repo-runs.txt): unknown flags, the usage line, `zizmor` over `.github`, test counts.
- **Clone runs:** [319-a-clone-runs.txt](../../chunks/051-xtask-audit/attachments/319-a-clone-runs.txt): seeded failures and directory dependence, in a scratch clone.
- **Step times** (one warm run of each `ci` step, Apple M4 Pro, at `4c48d50`): [319-ci-step-timings.txt](../../chunks/051-xtask-audit/attachments/319-ci-step-timings.txt). Every command in it exited 0.
- **Coverage** (lines, at `4c48d50`): [319-coverage.txt](../../chunks/051-xtask-audit/attachments/319-coverage.txt). **Slowest tests:** [319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt).

## Common to the eleven

Each command was run with `--bogus`: exit 1 and `unknown flag` (tree runs), or for `mutants`, run at `6588d72`, `unknown argument` ([319-a-mutants-bogus.txt](../../chunks/051-xtask-audit/attachments/319-a-mutants-bogus.txt)). The arguments are parsed before any command runs (`xtask/src/main.rs:613`), so that run started nothing else.

- **A1.** The commands parsed through `only` accept a repeated flag (`fmt --check --check` exits 0, tree runs; `xtask/src/main.rs:293-298`), while `mutants` refuses one with `given twice` (`xtask/src/main.rs:200-215`).
- **A2.** No command has its own help. `cargo xtask fmt --help` is an unknown flag and `cargo xtask --help` an unknown command; the only usage text is one line naming every command, printed when there is no argument (tree runs).
- **A3.** `fmt`, `clippy`, `doc`, `test` and `typos` start their tool in the current directory with no `--manifest-path` or path (`xtask/src/main.rs:522-563`); `deny`, `book`, `zizmor`, `coverage` and `mutants` find the repository root. Lesson [xtask-1](../../lessons/xtask.md) asks for the latter. In effect: the `cargo xtask` alias does not exist inside a spike's workspace (clone runs), and the four cargo commands cover the root workspace from any directory inside it, so the visible fault is in `typos` (A17).

Tool output streams through, each external command is echoed as `$ <line>`, and a failure becomes `xtask: command failed (<status>): <line>` with exit 1, whatever the tool's status was (`xtask/src/cmd.rs:13-30`, `xtask/src/main.rs:613`; clone runs). `BOOT_SCENARIO` is removed from every child (`xtask/src/cmd.rs:36-47`). No change to this shape for these eleven.

`cmd.rs` has 2 tests (tree runs) on the `Command` it builds and 46.67% of its lines covered (coverage); `run`, `run_with`'s failure messages and `require_tool` are not tested.

## ci

### Options

`--quick` only (`xtask/src/main.rs:356`): `fmt --check`, `clippy` and `test` (`xtask/src/main.rs:489-518`).

- **A4.** `--quick` leaves out checks that each took under 1 s (`check-docs` 0.60, `typos` 0.38, `check-unsafe` 0.87, `check-workflows` 0.35) and keeps `test`, at 24.27 s (step times).

### Execution

The full run adds, in order, `test --release --include-ignored`, `doc`, `book`, `check-workflows`, `zizmor`, `check-settings`, `check-docs`, `check-unsafe`, `check-commits`, `typos`, `deny` and `spike check` (`xtask/src/main.rs:497-515`). Steps run in the `xtask` process and stop at the first failure (`xtask/src/main.rs:598`). The 15 steps summed to 53.09 s, of which the two test steps were 40.67 s and `spike check` 4.58 s; this is not a cold build and not one `ci` process (step times). The test step's time is set by one kernel model test, 23.48 s in debug ([slowest tests](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)).

- **A5.** There is no closing summary and no per-step time or heading: the loop is a bare `try_for_each` (`xtask/src/main.rs:598`). Logging the result is filed as [#45](https://github.com/SpencerAWill/rust-os-experiment/issues/45).
- **A6.** `ci` boots nothing. The `boot` job (five scenarios, dev and release, on three architectures) is needed by the required `ci-pass` check and has no counterpart in `ci_steps` (`.github/workflows/ci.yml:198-286`, `xtask/src/main.rs:489-518`). Filed as [#300](https://github.com/SpencerAWill/rust-os-experiment/issues/300).
- **A7.** CI sets `RUSTFLAGS: -D warnings` for every job (`.github/workflows/ci.yml:20`); `xtask` sets no `RUSTFLAGS` (`xtask/src/main.rs:520-600`). Clippy's `-D warnings` runs cover the dev profile only (`xtask/src/main.rs:406-414`), so a compiler warning that appears only in a release build fails CI's `test --release` job and not a local `ci`. Not demonstrated by a run.
- **A8.** The list of checks is written twice: `ci_steps`, which the nightly runs (`.github/workflows/nightly.yml:93`), and the separate jobs of `ci.yml`, which call the commands one by one. No test compares them (the only `ci_steps` tests compare it with a literal list, `xtask/src/main.rs:1168-1245`).

### Tests

`ci_steps_are_the_ported_set` asserts the whole list (`xtask/src/main.rs:1168-1197`). `main.rs` has 30 tests (tree runs).

- **A9.** `check_unsafe_follows_check_docs_in_the_full_run_only`, `zizmor_follows_check_workflows_in_the_full_run_only` and `check_commits_follows_check_unsafe_in_the_full_run_only` (`xtask/src/main.rs:1200-1245`) assert facts the exact-list test already fixes.

Nothing runs `execute` for `ci`, so stopping at the first failure is untested (no test calls it with `Command::Ci`; 90.11% of `main.rs` lines, coverage).

### Documentation

- **A10.** The README row "Every check CI gates on, in order" (`xtask/README.md:25`) is wrong by A6, and `AGENTS.md:8` and `CONTRIBUTING.md:45` say the same. CI also checks the pull request title (`.github/workflows/commits.yml:44`), which a local `ci` has no title for, and runs `clippy` and `test` on macOS (`.github/workflows/ci.yml:267-281`).

## fmt

### Options

`--check` only (`xtask/src/main.rs:300`). No change beyond A1 and A2.

### Execution

`cargo fmt --all`, with `-- --check` when asked (`xtask/src/main.rs:522-528`). In the clone, `--check` exited 1 on an unformatted line and plain `fmt` rewrote it (clone runs). 0.65 s (step times). CI runs `fmt --check` in its own job, docs-only pull requests included (`.github/workflows/ci.yml:57-65`). No change: looked at the arguments and both runs. `spikes/` are separate workspaces (`spikes/boot-path/Cargo.toml`, clone runs), so `--all` does not format them; `spike check` was not checked here for formatting.

### Tests

The parser and `ci_steps` tests only; nothing asserts the arguments `execute` passes, unlike `clippy`, `test` and `deny`, whose argument builders have tests (`xtask/src/main.rs:624-675`).

### Documentation

The README row (`xtask/README.md:26`) says "Formatting". It does not say that plain `fmt` rewrites files. No other change.

## clippy

### Options

None (`xtask/src/main.rs:303`). There is no way to lint one crate or one triple. No change proposed here.

### Execution

One host run over the workspace with `--all-targets --all-features`, `kernel-image` excluded, then one run per bare-metal triple over the core crates, each with `-D warnings` (`xtask/src/main.rs:406-414`, `xtask/src/main.rs:529-537`, `xtask/src/targets.rs:234-260`). 0.61 s with nothing to compile (step times). CI runs it on Linux and macOS (`.github/workflows/ci.yml:77`, `.github/workflows/ci.yml:280`). No change.

### Tests

`host_runs_exclude_the_no_main_crate` covers the host arguments (`xtask/src/main.rs:654-672`); the per-triple arguments are tested in `targets.rs`. No gap found by reading them.

### Documentation

The README row (`xtask/README.md:26`) matches the runs shown in the step times. No change.

## doc

### Options

None (`xtask/src/main.rs:308`). No change beyond A2.

### Execution

`cargo doc --workspace --no-deps --all-features` with `RUSTDOCFLAGS=-D warnings`, for the host only (`xtask/src/main.rs:542-546`). 1.57 s warm (step times).

- **A11.** Code behind a bare-metal `cfg` is not documented, so its doc errors pass. In the clone, a broken intra-doc link added to `crates/hw/src/riscv64.rs` passed `cargo xtask doc` with exit 0, and `cargo doc -p hw --target riscv64imac-unknown-none-elf` with the same flags failed on it (clone runs). [#123](https://github.com/SpencerAWill/rust-os-experiment/issues/123) asks exactly this question for `kernel-image`; the run shows the gap is real and also covers `hw`.

### Tests

The parser and `ci_steps` tests only. Nothing asserts `-D warnings` is set.

### Documentation

"docs without warnings" (`xtask/README.md:26`, `CONTRIBUTING.md:79`) holds for host-compiled code only (A11).

## test

### Options

`--release` and `--include-ignored` (`xtask/src/main.rs:304-307`). There is no test-name filter; that is [#164](https://github.com/SpencerAWill/rust-os-experiment/issues/164).

### Execution

Requires `cargo-nextest`, runs `cargo nextest run --workspace --all-features` without `kernel-image` (with `--release` and `--run-ignored all` as asked), then doctests (`xtask/src/main.rs:416-458`). Debug: 1538 tests run, 6 skipped, nextest 23.52 s; release with ignored: 1544 run, 6.78 s plus the build ([slowest tests](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt), step times).

- **A12.** `test --release` runs the doctests in the dev profile: `host_doctest_args` takes no `release` (`xtask/src/main.rs:431-437`, `xtask/src/main.rs:452`).
- **A13.** `workspace_has_library` runs `cargo metadata` to skip doctests in a workspace without a library (`xtask/src/main.rs:450-484`). The workspace has libraries (`crates/abi/src/lib.rs`), so the skip branch cannot be taken now.

### Tests

The argument builders and `has_library_target` are tested (`xtask/src/main.rs:654-672`, `xtask/src/main.rs:1095-1105`); `run_tests` is not.

`deny_tests.rs` holds 5 tests, all `#[ignore]` with "needs cargo-deny" (`xtask/src/deny_tests.rs:160-217`), so only `--include-ignored` runs them; CI's `test` job installs `cargo-deny` and does (`.github/workflows/ci.yml:91-93`). See also A16.

Slowest `xtask` tests: one `close_out` symlink test at 2.85 s, then `close_out`, `metrics` and `hooks` tests between 1.1 and 1.5 s ([slowest tests](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)).

### Documentation

"nextest plus doctests" (`xtask/README.md:27`) is right. It does not say that the ignored tests need `cargo-deny`, or that `kernel-image` is left out (said in the `clippy` row only).

## book

### Options

None (`xtask/src/main.rs:309`). It has no option to open or serve the book; `book --open` is refused (`xtask/src/main.rs:764-772`). No change.

### Execution

Finds the root, requires `mdbook` on `PATH`, checks both pins, runs `mdbook build book`, then checks the built pages and prints the index path or the problems (`xtask/src/book.rs:105-130`). 0.48 s (step times). The page check is a custom check.

- **A14.** The pin check reads cargo's install list (`$CARGO_HOME/.crates.toml`, `xtask/src/book.rs:140-147`), not the program that runs. An `mdbook` earlier on `PATH` from another installer is run while the check reports on cargo's copy; an install of the pinned version by another installer alone is refused. `zizmor` instead asks the binary for its version (`xtask/src/zizmor.rs:98-108`). From the code; not run.
- **A15.** Only `book/src/*.md` is read, not subdirectories (`xtask/src/book.rs:150-163`). `book/src` is flat today (tree runs), so a page added in a folder would be built and not checked.

### Tests

22 tests (tree runs), mostly `check_built_page` over fixtures and the version parser; 77.48% of lines covered (coverage). `run` and `check_pages` have no test (`xtask/src/book.rs:182-376`).

### Documentation

The README row (`xtask/README.md:28`) was compared with `run` and `check_built_page`: pins, the `.crates.toml` source and the four page conditions match. No change to the row beyond saying that subdirectories are skipped (A15).

## deny

### Options

None (`xtask/src/main.rs:310`). No change.

### Execution

Requires `cargo-deny`, then runs `cargo deny --locked` with `deny.toml` (all checks) and with `deny-core.toml` (`check bans`), both with absolute manifest and config paths (`xtask/src/main.rs:377-403`, `xtask/src/main.rs:548-554`). 1.23 s (step times). CI's job runs it on every pull request (`.github/workflows/ci.yml:182-193`). No change.

### Tests

`deny_runs_two_locked_invocations` fixes the arguments (`xtask/src/main.rs:624-650`). The `deny_tests.rs` cases seed a banned edge or an unlisted crate in a copy of the workspace.

- **A16.** They build their own `cargo deny` command line (`check bans`, relative `--config`, `xtask/src/deny_tests.rs`, `fn deny`) and not the one `deny_invocations` returns, and seed only `bans` mistakes: nothing tests that the licence or source rules of `deny.toml` reject anything (`deny.toml:1-14`).

### Documentation

The README row (`xtask/README.md:29`) matches the invocations and the sections of `deny.toml` (tree runs). No change.

## typos

### Options

None (`xtask/src/main.rs:311`). No way to pass paths or to apply fixes. No change proposed beyond A2.

### Execution

Requires `typos` and runs it with no arguments (`xtask/src/main.rs:555-558`). 0.38 s (step times). Configuration is `_typos.toml`, which excludes `docs/research/sources/` and chunk attachments.

- **A17.** It checks the current directory, and outside the root the exclusions stop applying. With a misspelling in the root `README.md`: from `xtask/` it exited 0; from `docs/` it missed it and reported errors inside the excluded `chunks/*/attachments/`; from the root it reported it and exited 1 (clone runs). A wrapper that passes on an input it never looked at is what lesson [xtask-28](../../lessons/xtask.md) warns about.

Scoping two global word exceptions is filed as [#193](https://github.com/SpencerAWill/rust-os-experiment/issues/193).

### Tests

None beyond the parser and `ci_steps` tests.

### Documentation

The README row is "Spell-check" (`xtask/README.md:30`). It names neither the config file nor the exclusions.

## zizmor

### Options

None (`xtask/src/main.rs:313`). No change.

### Execution

Finds the root, requires `zizmor --version` to be exactly 1.31.1, refuses any `zizmor: ignore` text in a file under `.github/workflows`, then runs zizmor offline, with no config file, `--strict-collection` and `--collect=all` over that directory (`xtask/src/zizmor.rs:13-41`, `xtask/src/zizmor.rs:98-132`). A seeded ignore comment gave `file:line: message` and exit 1 (clone runs). 0.40 s (step times). CI runs it in its own job, docs-only included (`.github/workflows/ci.yml:143-156`).

- **A18.** `.github/dependabot.yml` is not audited. zizmor also takes Dependabot configs, composite actions and pre-commit files as input ([zizmor usage](https://docs.zizmor.sh/usage/), read 2026-12-30), and given `.github` it audits `dependabot.yml`; `xtask` passes `.github/workflows` only. At `6b1c755` the wider run had no finding, with 23 suppressed by the default persona (tree runs). The repository has no action file under `.github/` today.

Sharing one escaping helper is [#132](https://github.com/SpencerAWill/rust-os-experiment/issues/132); it was not assessed here.

### Tests

11 tests (tree runs) on the pin, the arguments, the scan and the messages; 81.53% of lines covered (coverage). `run` and `require_pin` have no test.

### Documentation

The README row (`xtask/README.md:32`) matches the code and the run: "over `.github/workflows`" is accurate. No change.

## coverage

### Options

None (`xtask/src/main.rs:317`). No per-crate or per-file selection, no report format. No change proposed.

### Execution

Requires `cargo-nextest` and `cargo-llvm-cov`, finds the root, cleans old profile data, runs the host tests under `llvm-cov nextest` without `kernel-image`, prints the summary table, then lists the workspace `src/` files that the JSON report lacks (`xtask/src/coverage.rs:100-170`). It ran with exit 0 and listed 24 unmeasured files (coverage). Ignored tests and doctests are not run (`xtask/src/coverage.rs:105-116`). No threshold, and neither `ci_steps` nor `ci.yml` calls it (`xtask/src/main.rs:489-518`, `.github/workflows/ci.yml`). No change.

### Tests

10 tests (tree runs) on the report parser, the file list and the invocation vectors; 73.95% of lines covered (coverage), with `run` and the cargo calls untested.

### Documentation

The README row (`xtask/README.md:38`) matches the code. It does not say that ignored tests are excluded.

## mutants

Read, not run: it needs Docker and a long run, and one was in progress for the audit's own measurements.

### Options

Exactly one of `--file <glob>` and `--diff <base>`, and `--minutes <n>` (default 30, above 0); repeats, unknown arguments and values starting with `-` are refused (`xtask/src/main.rs:198-226`). No change: the parser has tests for each.

### Execution

In order: find the root, remove the previous `target/mutants/mutants.out`, write the diff for `--diff`, check Docker, remove containers with the label `xtask-mutants`, build the image, fetch dependencies in a container with network and only the manifests, then run cargo-mutants offline with memory and process limits and the repository read-only, copy the results out and report (`xtask/src/mutants.rs:520-600`). Missed mutants and mutant timeouts exit 0; a failed baseline, a kill or a `--file` that matches no mutant exit 1 (`xtask/src/mutants.rs:208-236`).

- **A19.** The baseline fails for `xtask/` files, so no mutant of `xtask` can be tested. At `9462103` `check_commits::tests::every_variable_git_lists_is_scrubbed` failed in the container: `GIT_INTERNAL_SUPER_PREFIX is not removed by metrics::git_command` ([log excerpt](../../chunks/051-xtask-audit/attachments/319-a-mutants-baseline.txt)). The test asks the installed git for `rev-parse --local-env-vars` and looks each name up in `metrics.rs` (`xtask/src/check_commits.rs:1083-1097`); `scrub_git_env` does not list that name (`xtask/src/metrics.rs:364-387`). git 2.39.5 lists it, as `GIT_SUPER_PREFIX_ENVIRONMENT` ([cache.h](https://github.com/git/git/blob/v2.39.5/cache.h), [environment.c](https://github.com/git/git/blob/v2.39.5/environment.c)); the image is Debian bookworm with its packaged git (`xtask/mutants/Dockerfile`), whose version was not checked. The host's git 2.50.1 does not list it. `metrics.rs` has a second test of the same property (`xtask/src/metrics.rs:1355-1380`). The first real runs of the command targeted `crates/kernel/src/poll.rs` ([chunk 048 log](../../chunks/048-try-dev-tools/log.toml)), and nothing in CI runs it.
- **A20.** Earlier results are deleted before Docker is known to be available: `results_dir` removes `mutants.out` at `xtask/src/mutants.rs:523`, and the Docker check is at `xtask/src/mutants.rs:540`. A `--diff` with no changed Rust file also deletes them and then stops.
- **A21.** A second `mutants` would end a running one. `remove_leftovers` force-removes every container carrying the label, running or not, and both runs share `target/mutants/` and the image tag (`xtask/src/mutants.rs:498-506`, `xtask/src/mutants.rs:520-544`). From the code; not tried.
- **A22.** `--minutes` bounds only the run container. The image build and the dependency fetch before it have no limit (`xtask/src/mutants.rs:540-577`).

### Tests

46 tests (tree runs); 85.95% of lines covered (coverage). They cover the argument vectors, the exit mapping, the watchdog, link handling in the results and the diff. `run` itself is not tested, so A20 and A21, which are about its order and its leftovers, have no test. Some tests assert substrings of the embedded shell script (`xtask/src/mutants.rs:674-686`), which a rewording changes without a behaviour change.

### Documentation

The README row (`xtask/README.md:39`) matches the limits, the exclusions and the exit statuses in the code.

- **A23.** It does not say that a run deletes the previous results and removes other `mutants` containers (A20, A21), or that the time limit excludes the build and fetch (A22).

## Tool versions

- **A24.** Versions are pinned three different ways, or not at all. `zizmor` and the two book tools are pinned in `xtask` and written again in `ci.yml` and `nightly.yml` (`.github/workflows/ci.yml:120-154`, `.github/workflows/nightly.yml:79-87`), with no test comparing them. `cargo-nextest`, `cargo-deny` and `typos` are installed by name with no version (`.github/workflows/ci.yml:91`, `.github/workflows/ci.yml:179`; the nightly says "latest versions on purpose"), and local runs accept any version (`xtask/src/cmd.rs:50-63`), while `mutants` pins nextest 0.9.151 in its image (`xtask/mutants/Dockerfile`). Nightly drift checking is in [#291](https://github.com/SpencerAWill/rust-os-experiment/issues/291).
