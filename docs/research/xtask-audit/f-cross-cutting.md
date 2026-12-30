# xtask audit: cross-cutting findings

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) on what shows only across commands: the command line, execution, module layout and tests.

`file:line` citations are at commit `5c714d4` for `xtask/`; files are in `xtask/src/` unless a directory is given. "A3", "B5", "C2", "D18" are findings of the files [a](a-ci-and-tools.md), [b](b-check-commands.md), [c](c-workflow-tools.md) and [d](d-boot-and-host.md); "E7", "E22a" are checks of [e](e-custom-checks.md). Findings of this file are F1 on.

**Layout data** used below (line counts, imports, helper definitions, temporary directories): [319-f-layout.txt](../../chunks/051-xtask-audit/attachments/319-f-layout.txt), at `5a4c1b1`, where `xtask/` is the same.

## Command line

- **F1. Each command family parses its own arguments.** `parse` handles the flag-only commands through two closures, `has` and `only` (`main.rs:287-361`), and there are separate hand-written parsers for `spike`, `check-commits`, `mutants`, `changed` and `tokens` (`main.rs:118`, `main.rs:170`, `main.rs:199`, `main.rs:232`, `main.rs:248`), for `log`, `chunk status`, `close-out` and `pr-body` (`log.rs:86`, `chunk_status.rs:26`, `close_out.rs:29`, `pr_body.rs:26`) and for `build` and `run` (`image.rs:1395`). The crate has no argument-parsing dependency (`xtask/Cargo.toml`). The visible results:
  - a repeated flag is accepted by some commands and refused by others (A1);
  - an empty value is refused by some and accepted by `tokens` (C8);
  - one mistake has at least four wordings: `unknown flag`, `unknown argument`, `flags are not supported; give a path` and ``takes no arguments`` (B1, C5, `main.rs:121`);
  - one refusal in the code can never be reached from the command line, because the parser refuses first (B8).
- **F2. There is no help.** `--help` is an unknown flag or command (A2), and `lessons` and `trials` treat it as a refused flag (C5). The only usage text is one hand-written string of 1,181 characters, printed for an empty command line (`main.rs:289`; layout data). It is separate from the `match` that dispatches (`main.rs:299-360`) and omits `guard-push`; the test on it asserts one substring (`main.rs:766-767`). A new command can therefore be added without appearing in it.
- **F3. Names and shapes follow no one scheme.**
  - Five checks are named `check-*`; `zizmor`, `deny`, `typos`, `changed` and `guard-push` also check, and one check is `spike check` (`main.rs:299-360`).
  - Three words take subcommands (`spike`, `chunk`, `log`). `log status` and `chunk status` are unrelated, as are `metrics` and `log metrics` (C14).
  - A chunk number is positional for `tokens`, `close-out` and `pr-body` and is `--chunk` for `log` and `chunk status`; `tokens` alone accepts other than three digits (C3; `main.rs:248-285`, `chunk_status.rs:21-23`).
  - The comparison point is `--range` in one command and `--base` in another (B7).
  - A download is a command in `fetch-limine` and a `--fetch` flag in `refs` and `metrics` (d, `fetch-limine` Options; `main.rs:329-335`).
  - Five `run` modes are five exclusive switches (D4; [#317](https://github.com/SpencerAWill/rust-os-experiment/issues/317)).
- **F4. Some surface has no caller in the repository:** `build` (D3), `metrics --fetch` (c, `metrics` Options), `tokens --branch` and `--logs` (c, `tokens` Options). The searches behind these did not cover what the maintainer types by hand, so they do not show that the surface is unused.

## Execution

- **F5. Commands disagree on which tree they act on.** Most find the repository root. `fmt`, `clippy`, `doc`, `test` and `typos` act on the current directory (A3), with a wrong pass shown for `typos` (A17), and `check-unsafe` does too (B5). Lesson [xtask-1](../../lessons/xtask.md) asks for the root.
- **F6. Exit 0 does not mean the thing asked about was checked.** The same shape appears in unrelated commands: `typos` from a subdirectory (A17); `doc` for code behind a bare-metal `cfg` (A11); `lessons` for a mistyped path or a directory (C4); `trials` and `pr-body` against a stale local `main`, which answer about the wrong range (C2); `close-out`, which skips its trial check when `git` fails (C22); `book` for pages in a subdirectory (A15); offline `refs` with every entry missing (D23). Lesson [xtask-28](../../lessons/xtask.md) states the rule for wrapped tools; several of these wrap none.
- **F7. There is no one base ref.** `origin/main`, `main`, and each with the other as fallback are all in use (C1, C2, B7). A shared function for it exists, `default_base` (`check_commits.rs:305-313`), and `changed` is the one other module that imports it (layout data).
- **F8. External programs are started in two ways with different behaviour.** `cmd::run` echoes `$ <line>`, streams output, removes `BOOT_SCENARIO` and words failures one way (`cmd.rs:13-47`; a, "Common to the eleven"). Other modules build their own `Command`, for example `spike.rs:77`, `limine.rs:32`, `refs.rs:451`, `coverage.rs:135` and `check_unsafe.rs:660`. Across these:
  - the README's promise of an install hint for a missing tool holds for some commands only (D1);
  - `deny` passes `--locked` and `spike check`'s `cargo deny` call does not, so it can rewrite a committed lockfile (`main.rs:377-403`, `spike.rs:74-85`; D18);
  - deadlines exist where a module added one: boots, `docker` control calls, PDF conversion and `curl` (`image.rs:196`, `mutants.rs:71`, `refs.rs:76`, `refs.rs:451`; D, "refs"). `cmd::run` has none (`cmd.rs:33`), so no `ci` step run through it is bounded locally. CI job and test timeouts are [#291](https://github.com/SpencerAWill/rust-os-experiment/issues/291).
- **F9. Escaping of untrusted text is implemented several times with different coverage.**

  | Function | Escapes control characters | Escapes format (bidi, zero-width) characters |
  |---|---|---|
  | `chunk_status::escape` (`chunk_status.rs:121`) | yes | yes |
  | `select::show` (`select.rs:46`) | yes | yes |
  | `image::escape_control`, also used by `limine` (`image.rs:143`) | yes, keeps newline and tab | no |
  | inline in `spike/compile.rs:153-163` | yes | no |
  | `pr_body::defang` (`pr_body.rs:46`), an allowlist for Markdown | yes | yes |

  The "no" rows follow from the test being `char::is_control` alone, which is true for the general category `Cc` only ([`char::is_control`](https://doc.rust-lang.org/std/primitive.char.html#method.is_control), read 2026-12-30), while bidi marks are format characters; not run. Some messages also carry a tool's stderr with no escaping (`tokens.rs:338-341`, `check_unsafe.rs:666-668`, `metrics.rs:399-406`), and `log show` prints stored control characters (C16). [#132](https://github.com/SpencerAWill/rust-os-experiment/issues/132) covers the `spike/compile.rs` copy only.
- **F10. Results have no common shape.** Problems go to stdout or stderr and success is silent in one check and worded three ways in the others (B2); `ci` prints no closing summary (A5); a failed Git call names the command in some places and not others (C20); a boot success line quotes a marker that can read as a failure (D8), and a boot failure omits the log path that two sibling commands print (D9).
- **F11. State left behind is handled per command.** File writes use truncate-and-write under a lock (C15), temporary file and rename (b, `install-hooks`), or a `.part` file (d, `fetch-limine`). A failed `run` leaves the previous log (D6), and `mutants` deletes the previous results before it knows it can run (A20). Leftover processes are swept by tag for `doctor` and `spike`, not for `run` (D10), and `mutants` removes every container with its label, a running one included (A21). Nothing but a lesson stops two runs from sharing output files ([xtask-27](../../lessons/xtask.md); A21).
- **F12. `ci`'s order puts the slow steps first.** `fmt` and `clippy` are followed by both test runs (24.27 s and 16.40 s warm), then `doc`, `book`, the repository checks, `typos` and `deny`, which each took under 1.6 s, and `spike check` (4.58 s); the loop stops at the first failure (`main.rs:489-518`, `main.rs:598`; [step times](../../chunks/051-xtask-audit/attachments/319-ci-step-timings.txt)). A typo or a broken link is reported after the tests have run. `--quick` leaves those cheap checks out altogether (A4), `ci` boots nothing (A6), and its list is written a second time in `ci.yml` with no test comparing them (A8).

## Module layout

This section answers spec question Q4: whether boundaries, shared helpers and file sizes make change easy.

### Boundaries and shared helpers

- **F13. The crate is flat, and several modules depend on each other both ways.** There are 30 module files directly in `src/`; only `check_docs`, `doctor` and `spike` have submodules (layout data). Two-way imports (layout data):
  - `log` and `chunk_status` (`log.rs:9`, `chunk_status.rs:10`);
  - `log` and `metrics` (`log.rs:11`, `metrics.rs:10`);
  - `log` and `logfile` (`log.rs:10`, `logfile.rs:11`);
  - `doctor` and `qemu` (`doctor/boot.rs:4`, `qemu.rs:4`).

  All are in one crate, so this compiles; it means neither side of a pair can be moved alone.
- **F14. Shared helpers live inside command modules.** A reader has to know which command got there first:

  | Helper | Lives in | Imported by, for example |
  |---|---|---|
  | `escape` | `chunk_status` | `changed`, `check_commits`, `coverage`, `doctor`, `hooks`, `mutants`, `zizmor`, `close_out` |
  | `git`, `header_line`, `is_chunk_number`, `issue_and_tier` | `chunk_status` | `pr_body`, `close_out`, `log` |
  | `repository_root`, `git_command`, `scrub_git_env` | `metrics` | most commands that run Git |
  | `find_chunk_folder`, `reject_symlink`, `read_locked` | `log` | `chunk_status`, `pr_body` |
  | `Line`, `Runner`, `SystemRunner` | `doctor` | `qemu`, `spike`, `image` |
  | `escape_control` | `image` | `limine` |
  | `files_under`, `member_manifests`, `shown` | `zizmor`, `coverage`, `hooks` | `coverage`, `mutants` |
  | `elf_from_messages`, `is_removed` | `spike/compile` | `image` |

  Source: the `use` lines in the layout data. Lesson [xtask-1](../../lessons/xtask.md) names `metrics::repository_root` as the one root helper, so a command about timing tables owns the crate's Git basics.

### Duplicated code

Each item names both places.

- **F15. Git runners.** Wrappers that run Git and turn the result into a value are written in `metrics.rs:452-465`, `check_commits.rs:276-286`, `chunk_status.rs:262-273`, `hooks.rs:16-34`, `mutants.rs:425-439`, `select.rs:143-163` and inline at `tokens.rs:334-343`. Most build on `metrics::git_command`; `select.rs:143` builds its own command and calls `scrub_git_env` itself. They differ in what an error contains: whole stderr, first line, escaped or not (compare `chunk_status.rs:270-271`, `check_commits.rs:284`, `select.rs:157-161`, `tokens.rs:340`).
- **F16. Other repeats.**
  - `curl_download`: `limine.rs:31-43` and `refs.rs:450-461` (they already share `curl_args`).
  - Symlink refusal: `log.rs:478-486` and `mutants.rs:290-297`. The first passes on any error from `symlink_metadata`, the second only on "not found".
  - Problem types with a path, a line and a message: `check_docs.rs:59-74`, `check_unsafe.rs:106-120`, `check_workflows.rs:46-51`.
  - `cargo metadata` calls: `main.rs:460-470`, `check_unsafe.rs:660-668`, `coverage.rs:66` (the three want different fields).
  - Chunk folder lookup: `log.rs:390-420`, `tokens.rs:297-317` and `metrics.rs:566`, with different rules (C3).
  - Escaping: F9.
  - Test scaffolding: F20.

### File sizes

- **F17. 45 Rust files hold 38,709 lines: 16,739 before the test modules and 21,970 in tests** (layout data; comments and blank lines counted). The largest:

  | File | Total | Before tests | Tests |
  |---|---|---|---|
  | `image.rs` | 4,516 | 1,485 | 3,031 |
  | `log.rs` | 2,478 | 1,099 | 1,379 |
  | `check_unsafe.rs` | 1,878 | 828 | 1,050 |
  | `metrics.rs` | 1,823 | 803 | 1,020 |
  | `doctor.rs` | 1,589 | 712 | 877 |
  | `check_workflows.rs` | 1,448 | 712 | 736 |

  Moving test modules to their own files would leave each of these at between a third and a half of its size. `image.rs` alone holds the flag parser of `build` and `run` (`image.rs:1395`), the build (`image.rs:83-191`), the wait markers (`image.rs:394`), the run (`image.rs:1218-1335`) and an escaping helper another module imports (`image.rs:143`). Splitting `image.rs` and `log.rs` is [#271](https://github.com/SpencerAWill/rust-os-experiment/issues/271), which recorded 2,848 lines for `image.rs` on 2026-12-28; it has 4,516 now.

## Tests

- **F18. The pure parts are tested and the wiring often is not.** Argument builders, parsers and verdicts have tests; functions that start the tool or join the parts mostly do not: the `run` functions behind `book`, `zizmor`, `coverage` and `mutants` (a, "Tests" of each), the arguments of `fmt` and `doc` (a), `guard-push`'s `run` (B13), and `run`, `spike`, `doctor`, `refs` and `fetch-limine`'s real calls (D2). Defects found by this audit sit there, D18 and A20 among them. The lowest line coverage of `xtask` files follows the same line: `cmd.rs` 46.67%, `coverage.rs` 73.95%, `book.rs` 77.48%, `zizmor.rs` 81.53% ([319-coverage.txt](../../chunks/051-xtask-audit/attachments/319-coverage.txt)).
- **F19. Some tests add little or read source text.** Assertions that another test already fixes, or that restate a constant: A9, B4, B10, D11. Tests that search source text for a string, so a change of wording or a call through another module changes their answer without a change of behaviour, or the reverse: the three `never_spawns_gh` copies (E22a), the root and fetch tests (E22b, `metrics.rs:1258`, `main.rs:1004`), and substring assertions on a shell script (a, `mutants`, "Tests").
- **F20. Test scaffolding is rebuilt per module.** `temp_dir()` is called at 32 sites in 24 files, and a `Scratch` directory type is defined five times: `log.rs:1302`, `chunk_status.rs:722`, `pr_body.rs:392`, `close_out.rs:592`, `deny_tests.rs:66` (layout data). There is one shared helper, `qemu::tests::temp` (`qemu.rs:289`), used by the boot modules.
- **F21. Mutation results by module** (cargo-mutants, at `9462103` in a clone with one added line; [log](../../chunks/051-xtask-audit/log.toml), "mutants --file" entries). "Missed" excludes timeouts.

  | Module | Missed | Tested |
  |---|---|---|
  | `guard_push.rs` | 141 | 421 |
  | `book.rs` | 16 | 60 |
  | `check_docs.rs` | 6 | 23 |
  | `zizmor.rs` | 5 | 22 |
  | `check_workflows.rs` | 25 | 240 |
  | `check_unsafe.rs` | 12 | 128 |
  | `check_docs/*.rs` | 48 | 572 |
  | `check_commits.rs` | 2 | 65 |
  | `changed.rs` | 1 | 35 |
  | `check_settings.rs` | 1 | 42 |
  | `spike/metadata.rs` | 0 | 110 |

  In all 257 of 1,718 were missed, 141 of them in `guard_push.rs`. No other module was measured, so nothing here says how good the tests of `image`, `log`, `metrics` or the rest are. The measurement needed a patch: on an unmodified tree the baseline fails and `mutants` cannot test any `xtask` file (A19).
- **F22. Test time is not set by `xtask`.** One kernel model test (23.48 s, debug) spans the whole 23.52 s nextest run. The slowest `xtask` tests take 1.0 to 2.8 s and are in `close_out`, `metrics`, `hooks` and `check_commits`, whose tests build Git repositories, and in the `log_concurrent` lock test ([319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)). No change is proposed for speed.
