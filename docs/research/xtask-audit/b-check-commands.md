# xtask audit: repository check commands

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) on `check-workflows`, `check-settings`, `check-unsafe`, `check-commits`, `check-docs`, `changed`, `guard-push` and `install-hooks`.

`file:line` citations are at commit `5c714d4` for `xtask/`; the runs were made at `9462103`, where `xtask/` is the same. Whether each check should stay is not judged here.

Evidence used throughout:

- **Tree runs:** [319-b-repo-runs.txt](../../chunks/051-xtask-audit/attachments/319-b-repo-runs.txt): each command with `--bogus`, and the read-only ones run normally.
- **Clone runs:** [319-b-clone-runs.txt](../../chunks/051-xtask-audit/attachments/319-b-clone-runs.txt): subdirectories, `install-hooks`, and one seeded failure per check, in a scratch clone.
- **Test counts:** [319-b-test-counts.txt](../../chunks/051-xtask-audit/attachments/319-b-test-counts.txt).
- **Coverage** (lines, at `4c48d50`): [319-coverage.txt](../../chunks/051-xtask-audit/attachments/319-coverage.txt). **Step times** (one warm run each): [319-ci-step-timings.txt](../../chunks/051-xtask-audit/attachments/319-ci-step-timings.txt).

## Common to the eight

All eight reject `--bogus` with exit 1 (tree runs). The message is `unknown flag` for the flagless commands (`xtask/src/main.rs:295`) and `unknown argument` for `check-commits` and `changed` (`xtask/src/main.rs:185`, `xtask/src/main.rs:237`).

- **B1.** The two wordings describe the same mistake.

Failures exit 1, except `guard-push`, which exits 2 to block (`xtask/src/main.rs:602-622`). Where findings go and what success prints differ (clone and tree runs):

| Command | Findings on | Success prints |
|---|---|---|
| `check-workflows` | stderr, inside one `xtask:` error | `check-workflows: ok (5 files)` |
| `check-settings` | stdout, summary on stderr | `check-settings: ok` |
| `check-unsafe`, `check-docs` | stdout, summary on stderr | `<name>: 0 problems` |
| `check-commits` | stdout, summary on stderr | nothing |

- **B2.** There is no shared reporting shape: `check-workflows` joins its findings into the error string (`xtask/src/check_workflows.rs:680-711`), so only its first line carries a prefix; the three success forms differ; and a passing `check-commits` cannot be told from one that did not run without the exit status.

`ci` (full, not `--quick`) runs five of the eight, in the order `check-workflows`, then (after `zizmor`) `check-settings`, `check-docs`, `check-unsafe`, `check-commits` (`xtask/src/main.rs:495-518`). In pull request CI, `ci.yml` runs the first four (`.github/workflows/ci.yml:138-167`), `commits.yml` runs `check-commits` (`.github/workflows/commits.yml:42-47`), and `ci.yml`'s `changes` job runs `changed` (`.github/workflows/ci.yml:48`).

## check-workflows

### Options

None. No change: looked at the parser (`xtask/src/main.rs:312`) and the bad-flag run.

### Execution

Finds the repository root, reads every `.yml` and `.yaml` file in `.github/workflows`, and runs three line-based scans on each: the general rules, the `ci-pass` rules and the `tee` rule (`xtask/src/check_workflows.rs:675-711`). There is no YAML parser; the module header says the line reading is enough for the block-style workflows used here (`xtask/src/check_workflows.rs:33-34`). It runs no tool but git and writes nothing. It gave the same result from `docs/` (clone runs), and took 0.35 s (step times). A seeded unpinned workflow gave `file:line: message` findings and exit 1 (clone runs). Findings output: B2.

### Tests

64 tests (test counts); 99.45% of lines covered (coverage). One of them targets reading from the wrong directory (`xtask/src/check_workflows.rs:930`). Gaps in what the `ci-pass` rule looks at are already filed as [#224](https://github.com/SpencerAWill/rust-os-experiment/issues/224). No other gap was looked for beyond reading the rules and coverage.

### Documentation

The README row (`xtask/README.md:31`) matches the rules it names. The seeded run confirms it refuses a workflow with no top-level `permissions:` block.

- **B3.** The row, and the matching bullet in `CONTRIBUTING.md:80`, omit that `ci-pass` must have no `name:` key and that its `needs` must name no unknown job (`xtask/src/check_workflows.rs:460-520`, `xtask/src/check_workflows.rs:405-455`). The row also reads "read-only token permissions" without saying that the top-level block is required.

## check-settings

### Options

None. No change: `xtask/src/main.rs:314`, bad-flag run.

### Execution

Reads `.claude/settings.json` under the repository root, parses it with `serde_json`, collects every finding and prints them all (`xtask/src/check_settings.rs:504-528`). It writes nothing and runs only git for the root. With the file replaced by `{}` it listed 50 findings and exited 1 (clone runs). 0.32 s (step times).

A further finding in this module is filed as [#326](https://github.com/SpencerAWill/rust-os-experiment/issues/326).

### Tests

51 tests (test counts); 96.80% of lines covered (coverage). Most apply one change to the committed file and assert exactly one finding (`xtask/src/check_settings.rs:540-556`).

- **B4.** `every_required_deny_rule_is_in_the_committed_file` (`xtask/src/check_settings.rs:571`) repeats part of `the_committed_file_passes` (`xtask/src/check_settings.rs:559`), which runs the whole check, including the required deny rules (`xtask/src/check_settings.rs:436`).

### Documentation

The README row (`xtask/README.md:33`) and the module header (`xtask/src/check_settings.rs:1-37`) were compared with `check` (`xtask/src/check_settings.rs:417-501`). No change to report beyond the line above.

## check-unsafe

### Options

None. No change: `xtask/src/main.rs:316`, bad-flag run.

### Execution

Runs `cargo metadata --no-deps` from the **current directory**, reads each member's manifest and every `.rs` file, parses them with `syn` and prints sorted problems (`xtask/src/check_unsafe.rs:631-649`, `xtask/src/check_unsafe.rs:659-680`). It runs no code from the repository's crates. 0.87 s, the slowest of the five checks in `ci` (step times).

- **B5.** It is the only one of these commands that takes its tree from the current directory and not from the repository root. From `spikes/boot-path`, which is its own workspace, `cargo xtask` does not run, but the built binary (`../../target/debug/xtask`) does ([log](../../chunks/051-xtask-audit/log.toml), B5 reproduction); it checked that workspace and exited 1 with four problems, two of them on a path printed as `/Cargo.toml`; `check-docs` run from the same directory checked the repository, not the spike: it exited 1 with one problem, the index entry for this folder that did not exist yet ([b5.txt](../../chunks/051-xtask-audit/attachments/b5.txt)); in the clone, run from `spikes/boot-path`, it reported 0 problems ([clone runs](../../chunks/051-xtask-audit/attachments/319-b-clone-runs.txt)). Lesson [xtask-1](../../lessons/xtask.md) asks a command that reads the tree to find the root itself. From `docs/`, inside the root workspace, the result was correct (clone runs).

A file that does not parse is reported as `cannot parse` at its line and the run fails (clone runs; `xtask/src/check_unsafe.rs:266`).

### Tests

38 tests (test counts); 97.12% of lines covered (coverage). `load` is tested from the crate directory, a subdirectory and another member (`xtask/src/check_unsafe.rs:1856-1874`), all inside the root workspace, so B5 is not exercised. Known gaps in the rules are filed: [#120](https://github.com/SpencerAWill/rust-os-experiment/issues/120), [#121](https://github.com/SpencerAWill/rust-os-experiment/issues/121), [#122](https://github.com/SpencerAWill/rust-os-experiment/issues/122), [#124](https://github.com/SpencerAWill/rust-os-experiment/issues/124), [#277](https://github.com/SpencerAWill/rust-os-experiment/issues/277).

### Documentation

- **B6.** The README row (`xtask/README.md:34`) names two rules: the root lint attributes and the `unsafe_code` attributes. The check also reports symbolic links, `#[path]` on a `mod`, `include!`-family macros in core crates, `unsafe_code` in macro tokens, crate roots outside the member directory, a missing `[lints] workspace = true` and stale approved modules (`xtask/src/check_unsafe.rs:5-23`). `crates/README.md:25` describes it too.

## check-commits

### Options

`--range <r>`, `--title-env <VAR>`, `--number-optional`, and `--message-file <path>`, which excludes the first two. Repeats and a missing value are refused (`xtask/src/main.rs:173-195`). `--help` is an unknown argument (tree runs).

- **B7.** `check-commits` names the comparison point as a range (`--range a..b`) and `changed` as a base (`--base <rev>`), though both default to the same `default_base` function (`xtask/src/check_commits.rs:289-312`, `xtask/src/changed.rs:8`).

### Execution

Finds the root; for `--message-file` reads that file only; otherwise checks the title variable, then each non-merge commit of `git log` over the range (`xtask/src/check_commits.rs:345-394`). Offending text is printed quoted and escaped (`xtask/src/check_commits.rs:270-274`). An unset title variable, an unknown range and a bad subject each exit 1; an empty or passing range exits 0 silently (tree and clone runs; B2). 0.37 s (step times). Its callers are `ci`, `commits.yml` and the `commit-msg` hook (`xtask/hooks/commit-msg.sh`).

### Tests

29 tests (test counts); 96.75% of lines covered (coverage). Tables cover the grammar and cases build real repositories (`xtask/src/check_commits.rs:413-1098`). One, `every_accepted_subject_survives_git_commit_and_log`, took about 1.1 s ([319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)).

- **B8.** `resolve_range` refuses a value starting with `-` (`xtask/src/check_commits.rs:289-297`) and a test covers it (`xtask/src/check_commits.rs:831`), but the command line cannot deliver one: `flag_value` refuses it first with a different message, ``--range` needs a value` (`xtask/src/main.rs:161-166`; tree runs). `changed --base` has the same pair (`xtask/src/changed.rs:22-30`, `xtask/src/changed.rs:344`).

### Documentation

The two README rows (`xtask/README.md:35-36`) were compared with the parser, `check` and `check_message` (`xtask/src/check_commits.rs:315-342`). No change: defaults, the empty-variable failure, the accepted `fixup!`, `squash!`, `amend!` and `Merge ` subjects and the escaping match.

## check-docs

### Options

None. No change: `xtask/src/main.rs:315`, bad-flag run.

### Execution

Lists files with `git ls-files --cached --others --exclude-standard`, drops symlinks and deleted paths, reads every Markdown file, runs the rule groups and prints sorted `path:line: message` problems (`xtask/src/check_docs.rs:81-222`). A seeded broken link gave one problem and exit 1; the result did not depend on the directory (clone runs). 0.60 s (step times).

- **B9.** The list includes untracked files that are not ignored (`--others`, `xtask/src/check_docs.rs:149-158`), so a scratch Markdown file fails the check locally and CI does not see it. The module header says the checks run "on the tracked files" (`xtask/src/check_docs.rs:1-3`), and the README row does not say either way.

### Tests

212 tests across `check_docs.rs` and its submodules (test counts). Line coverage is 96% to 100% in the submodules and 85.84% in `check_docs.rs` (coverage). The rules are tested through `check` on in-memory trees (`xtask/src/check_docs.rs:206-260`).

- **B10.** `required_readmes_are_the_new_tree` (`xtask/src/check_docs.rs:371-376`) asserts that the `REQUIRED_READMES` constant contains two strings and not four old ones. It restates the constant and checks no behaviour.

### Documentation

- **B11.** The README row is one table cell of 1,014 characters holding about ten rule groups (`xtask/README.md:41`), which is hard to use as a reference. The limits it states (300 and 1,000 words, chunks 034 on, Dropped and Superseded exempt) match `xtask/src/check_docs/summary.rs:9-39` and `xtask/src/check_docs/book.rs:12`. The required directories are only in the code (`xtask/src/check_docs.rs:34-52`). Not every rule in the row was checked against its submodule here.

Home-directory paths in tracked documents are not checked; that is [#276](https://github.com/SpencerAWill/rust-os-experiment/issues/276).

## changed

### Options

`--base <rev>` only; empty, repeated, `-`-leading and control-character values are refused (`xtask/src/main.rs:229-244`, `xtask/src/changed.rs:22-37`). Name: B7.

### Execution

Takes the paths of `git diff --no-renames --name-only -z <base>...HEAD` and prints `docs-only` or `full`; a failure prints neither and exits 1 (`xtask/src/changed.rs:39-95`; `--base no-such-rev` in the tree runs). Only committed changes count, since the diff ends at `HEAD`. CI treats any output but `docs-only` as full, and also forces full when `xtask/` or `.github/` changed (`.github/workflows/ci.yml:48-55`).

- **B12.** A chunk folder's `metrics.toml` and `log.toml` are in the docs-only set, but its `attachments/*.txt` are not (`xtask/src/changed.rs:105-154`). On this branch, whose changes are all under one chunk folder, it printed `full` (tree runs). Research chunks that attach command output therefore run every CI job.

### Tests

42 tests (test counts); 98.36% of lines covered (coverage). They cover renames in both directions, the merge base, the base fallbacks and the path set (`xtask/src/changed.rs:156` on). B8 applies. A test reading a docs-only file would go unnoticed; that is [#237](https://github.com/SpencerAWill/rust-os-experiment/issues/237).

### Documentation

The README row (`xtask/README.md:40`) matches `changed.rs` and the run. It does not mention the extra `xtask/` and `.github/` rule, which is in `ci.yml` and not in this command; `CONTRIBUTING.md:100` points to the set's definition. No change to the row.

## guard-push

### Options

None (`xtask/src/main.rs:341`). `guard-push --bogus` exits 1, not 2: `main` takes the guard path only when the arguments parse (`xtask/src/main.rs:602-609`; tree runs).

### Execution

Reads a hook's JSON on stdin, takes `tool_input.command` and `cwd`, asks git for the branch, and exits 0 or 2 with the reason on stderr (`xtask/src/guard_push.rs:125-140`, `xtask/src/guard_push.rs:819-852`). Invalid JSON blocked, a harmless command passed and a forced push blocked (tree runs; only the decision was made, nothing was pushed). `.claude/hooks/guard-push.sh` calls it only for input containing `push`, builds it in its own target directory, and has a fallback when `cargo` fails (lines 8-26).

A further finding in this module is filed as [#325](https://github.com/SpencerAWill/rust-os-experiment/issues/325).

The route by which the hook runs code from the writable tree is filed as [#16](https://github.com/SpencerAWill/rust-os-experiment/issues/16).

### Tests

12 tests (test counts), most of them tables of commands; 92.81% of lines covered (coverage).

- **B13.** No test calls `run` or `current_branch`, and no integration test runs the binary or the hook script (the `grep` results at the end of the tree runs). The mapping from a decision to exit status 2, which the hook depends on, is therefore untested.

### Documentation

- **B14.** The README row (`xtask/README.md:57`) says what it "also refuses" (four `git push` options and other repositories) without saying first that it blocks pushes to `main` and force pushes; that is in `.claude/README.md:21` and the module header (`xtask/src/guard_push.rs:1-6`). Neither the row nor the header mentions that it also refuses `gh pr merge --admin` and write calls to a `/merge` path (`xtask/src/guard_push.rs:613-653`), or `git -c` and `git config` settings that reroute a push (`xtask/src/guard_push.rs:655-722`). The exit statuses are not in the row.

## install-hooks

### Options

None. No change: `xtask/src/main.rs:318`, bad-flag run.

### Execution

Refuses when `core.hooksPath` is set, when the hooks directory or target is a symlink, or when another hook is there; otherwise writes a temporary file, makes it executable and renames it over the target (`xtask/src/hooks.rs:62-137`). In the clone it installed, replaced its own copy, and refused both a set `core.hooksPath` and a foreign hook, with exit 0, 0, 1, 1 (clone runs). It was not run against this repository: the maintainer runs it by hand. No change: looked at the code and those four cases.

### Tests

19 tests (test counts); 94.81% of lines covered (coverage). They cover each refusal, a linked worktree, the executable bit and the script itself through `git commit`. Several take 1.1 to 1.4 s each ([319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)). No gap found by reading the test names against the branches of `install`.

### Documentation

The README row (`xtask/README.md:37`) matches the four cases run. That the hook builds and runs `xtask` from the working tree is said in `CONTRIBUTING.md:53`. No change.
