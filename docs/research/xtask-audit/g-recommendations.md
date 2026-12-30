# xtask audit: recommendations

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) that lists what to change, ranked. The Decision column is the maintainer's and is empty until decided.

Findings are cited by the IDs of [a](a-ci-and-tools.md) (A), [b](b-check-commands.md) (B), [c](c-workflow-tools.md) (C), [d](d-boot-and-host.md) (D), [e](e-custom-checks.md) (E, the custom checks) and [f](f-cross-cutting.md) (F); the `file:line` evidence is there. Open issues were searched on 2026-12-30 with `gh issue list --state open`, by the label `area:xtask` and without it; "part" means the issue covers only some of the row. [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) asks for the check verdicts and the removals.

How to read the table:

- The row order is the rank, by benefit against cost. Rank, cost and "Breaks" are judgement; nothing was built or timed to get them.
- **Serves:** `less` code, `easier` to change, `trust` (trustworthy checks), `nicer` to use.
- **Cost:** S, M or L, as the Project's Size.
- **Policy:** `yes` when the change alters what a required check (`ci-pass`, `commits`) asks of the repository, or a rule or command written in `AGENTS.md` or `CONTRIBUTING.md`.

Issues that files a to f name without a numbered finding (for example [#129](https://github.com/SpencerAWill/rust-os-experiment/issues/129)) have no row here unless a row below covers them.

## Table

| ID | Change | Findings | Serves | Cost | Breaks | Open issue | Policy | Decision |
|---|---|---|---|---|---|---|---|---|
| X1 | Scrub `GIT_INTERNAL_SUPER_PREFIX` with the other `git` variables, so `mutants` can test `xtask` files | A19, F21 | trust | S | nothing | none | no | |
| X2 | Run `fmt`, `clippy`, `doc`, `test`, `typos` and `check-unsafe` from the repository root | A3, A17, B5, F5 | trust | S | running them from a spike's binary no longer checks the spike | none | no | |
| X3 | One base-ref function (`origin/main`, then `main`) for `trials`, `pr-body`, `close-out`, `chunk status`, `log` and `metrics` | C1, C2, F7 | trust, easier | S | answers change where local `main` is stale | none | no | |
| X4 | Pass `--locked` to `spike check`'s `cargo deny` call | D18, F8 | trust | S | a stale spike lockfile is no longer rewritten | none | no | |
| X5 | Build the docs for each bare-metal triple as well as the host | A11 | trust | S | existing doc errors in gated code start to fail | [#123](https://github.com/SpencerAWill/rust-os-experiment/issues/123) | yes | |
| X6 | Make a failed `run` legible: remove the old log before the build, report an early QEMU exit as such, name the log path, word the success line by what was judged | D6, D7, D8, D9, F10, F11 | trust, nicer | S | output lines change; tests that match them | [#315](https://github.com/SpencerAWill/rust-os-experiment/issues/315) (part); [#200](https://github.com/SpencerAWill/rust-os-experiment/issues/200) (part) | no | |
| X7 | Strengthen `guard-push`'s tests: the exit status for each decision, then the areas where mutants survived (141 of 421 missed) | B13, F18, F21, E16 | trust | M | nothing | [#16](https://github.com/SpencerAWill/rust-os-experiment/issues/16) (related design, not tests) | no | |
| X8 | `close-out` refuses, or at least lists in its `todo:` lines, unticked plan steps, a missing review and a replaced pull request number; and refuses on a skipped trial check, which it now only lists, as it does unticked spec done-when items | C21, C22, E20, F6 | trust | S | closing an unfinished chunk needs an override if it refuses | [#169](https://github.com/SpencerAWill/rust-os-experiment/issues/169) (point 2, related) | no | |
| X9 | Replace the `zizmor: ignore` text scan with zizmor's `--no-ignores` | E11 | less | S | a stale comment that silences nothing passes; CONTRIBUTING wording | [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) | yes | |
| X10 | Run the checks that take under 2 s before the tests in `ci`, and put them in `--quick` | A4, F12 | nicer | S | the order tests in `main.rs`; the `--quick` line of `AGENTS.md` and CONTRIBUTING; `--quick` would then need `mdbook` and its `mdbook-mermaid-mmdr` plugin (`xtask/src/book.rs:105-110`), `zizmor` (`xtask/src/zizmor.rs:98`), `typos` and `cargo-deny` installed | none | yes | |
| X11 | `lessons` and `trials` say when an argument is a directory or names nothing under the root | C4, F6 | trust, nicer | S | a path typed for a file not yet written needs a note, not an error | none | no | |
| X12 | Delete the three `never_spawns_gh` source-text tests | E22a, F19 | less | S | a new `gh` call is left to review | [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) | yes | |
| X13 | Delete tests that repeat another test or restate a constant, and rename the out-of-date one | A9, B4, B10, D11, F19 | less | S | nothing | none | no | |
| X14 | Delete the book pages' title, status, heading and word-count rules; keep the diagram keyword and `SUMMARY.md` rules | E7 | less, easier | S | page shape is left to review; the conventions text | [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) | yes | |
| X15 | Cut the skill-trial check to: a skill has a trial, the header fields `trials` reads, the safe ref and the three headings | E4, E19 | less, easier | S | the gap grammar is no longer checked; lesson tooling-7's enforcement must stay | [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) | yes | |
| X16 | Delete the `check-workflows` rules zizmor covers (tag pin, permissions block, `persist-credentials`, `pull_request_target`), after testing more zizmor cases per rule | E12 | less | M | a case zizmor misses would pass; CONTRIBUTING wording | [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270); [#224](https://github.com/SpencerAWill/rust-os-experiment/issues/224) adds to a rule that stays | yes | |
| X17 | One escaping function for control and format characters, used by `log show` and for tool error text too | C16, F9 | trust, less | S | messages with such characters print differently | [#132](https://github.com/SpencerAWill/rust-os-experiment/issues/132) (part) | no | |
| X18 | Write `log.toml` and `metrics.toml` through a temporary file and a rename, keeping the lock | C15, F11 | trust | S | the lock needs a file the rename does not replace | none | no | |
| X19 | Replace the hand-written parsers with one declarative one, giving `--help` and one wording per mistake. The crate `clap` documents [derived subcommands](https://docs.rs/clap/4.6.10/clap/_derive/index.html) and [generated help, usage and suggestions](https://docs.rs/clap/4.6.10/clap/_features/index.html) (4.6.10, read 2026-12-30); it was not tried, and the lines saved are unverified | A1, A2, B1, B8, C5, C8, C13, F1, F2, F3 | less, easier, nicer | M | parser tests and error texts; `guard-push`'s exit statuses must be kept; a new dependency that `cargo deny` must pass | [#317](https://github.com/SpencerAWill/rust-os-experiment/issues/317) (part) | no | |
| X20 | Choose the boot scenario with `--scenario <name>`, preferably on top of X19 | D4, F3 | less, nicer | S | the five flags, `ci.yml`, CONTRIBUTING's boot line | [#317](https://github.com/SpencerAWill/rust-os-experiment/issues/317) | yes | |
| X21 | One command for every boot; then `ci` runs it, or the README, `AGENTS.md` and CONTRIBUTING say `ci` boots nothing | A6, A10, D3, F12 | trust, nicer | M | `ci` takes longer if it boots; `ci.yml`'s boot steps | [#300](https://github.com/SpencerAWill/rust-os-experiment/issues/300) | yes | |
| X22 | Move the shared helpers (git runner, root, escaping, chunk-folder lookup, symlink refusal) out of command modules, ending the two-way imports | C3, C20, F13, F14, F15, F16 | easier, less | M | chunk-number rules and error texts become uniform; wide `use` churn | [#132](https://github.com/SpencerAWill/rust-os-experiment/issues/132) (escaping), [#163](https://github.com/SpencerAWill/rust-os-experiment/issues/163) (item 1, folder lookup) | no | |
| X23 | Split `image.rs` and `log.rs`, tests in their own files; after X12 to X16 and X22 | F17 | easier | M | open branches that touch those files | [#271](https://github.com/SpencerAWill/rust-os-experiment/issues/271) | no | |
| X24 | Rewrite the README as a reference: short rows, per-command detail under headings, and the missing facts (rules, defaults, exit statuses, side effects); fix `log.md` in `spikes/README.md` | A23, B3, B6, B11, B14, C12, D12, D17 | nicer, easier | M | links to table rows; CONTRIBUTING's workflow bullet | [#272](https://github.com/SpencerAWill/rust-os-experiment/issues/272) (part) | no | |
| X25 | One way to start external programs: install hint for a missing tool everywhere, and a deadline on `ci`'s steps | D1, F8 | trust, easier | M | a very slow cold build could hit a deadline | [#291](https://github.com/SpencerAWill/rust-os-experiment/issues/291) (CI timeouts only) | no | |
| X26 | Tag `run`'s QEMU so a later sweep kills a leftover, as CONTRIBUTING rule 7 asks | D10, D13, F11 | trust | S | the sweep could kill a `run` in progress in another terminal | none | no | |
| X27 | `mutants`: check Docker before deleting results, refuse to start while another run is live, and document what `--minutes` bounds | A20, A21, A22, A23, F11 | trust | S | a second concurrent run is refused | none | no | |
| X28 | Add a test that compares `ci_steps` with `ci.yml`, and give local runs CI's `RUSTFLAGS` | A7, A8 | trust | S | local builds are redone when the flags differ; warnings fail locally | none | no | |
| X29 | Test that each pinned version agrees where it is written twice (`zizmor` and book tools in workflows, Limine in the reference manifest) | A24, D14 | trust | S | a one-sided bump fails the tests | [#291](https://github.com/SpencerAWill/rust-os-experiment/issues/291) (drift of unpinned tools) | no | |
| X30 | Build the `deny_tests` command from `deny_invocations`, and add cases for a refused licence and source | A16, E18 | trust | S | nothing | none | no | |
| X31 | Test the wiring: the arguments of `fmt`, `doc` and the real `spike` and `refs` steps, `cmd::run`'s failures, and `ci` stopping at the first failure | D2, F18 | trust, easier | M | some functions need a seam for a fake runner | none | no | |
| X32 | Close the gaps behind the other surviving mutants, worst first (`check_docs/*.rs` 48, `check_workflows.rs` 25, `book.rs` 16, `check_unsafe.rs` 12); after X1, and after X14 to X16 | F21 | trust | M | nothing | none | no | |
| X33 | `book` refuses or reads pages in subdirectories, and asks the `mdbook` it runs for its version | A14, A15, F6 | trust | S | an install cargo does not list is accepted at the right version | none | yes | |
| X34 | `tokens`: match Claude Code's directory naming and `CLAUDE_CONFIG_DIR`, skip a half-written last line with a note, warn that older sessions may be gone, write into `metrics.toml` directly | C8, C9, C10, C11, C12 | trust, nicer | M | the output format stage 7 pipes | none | no | |
| X35 | `log status` checks the whole Status line, and `log metrics ids add` checks that the lesson exists | C17, C18 | trust | S | hand-worded statuses may be refused | [#258](https://github.com/SpencerAWill/rust-os-experiment/issues/258) (same files) | no | |
| X36 | `doctor` checks `cargo-nextest`, `cargo-deny`, `typos`, the three QEMU versions and the Limine files | D20, D21, D22 | nicer, trust | S | `doctor` fails on machines it passes now | none | no | |
| X37 | Add `.github/dependabot.yml` to what `zizmor` audits | A18 | trust | S | a future finding there fails CI | none | yes | |
| X38 | `test --release` runs doctests in release; delete the library-detection skip | A12, A13 | trust, less | S | doctests compile twice in CI; a workspace with no library would fail | [#164](https://github.com/SpencerAWill/rust-os-experiment/issues/164) (same command, filter only) | yes | |
| X39 | Count a chunk's `attachments/*.txt` as docs-only, if no job reads them | B12 | nicer | S | a test that read one would be skipped | [#237](https://github.com/SpencerAWill/rust-os-experiment/issues/237) (related) | yes | |
| X40 | One result shape for the checks and a closing summary for `ci` (step, time, result) | A5, B2, F10 | nicer, easier | M | output that tests or scripts match | [#45](https://github.com/SpencerAWill/rust-os-experiment/issues/45) (logging the result only) | no | |
| X41 | `run --hext` and `--no-h` boot in CI | D5 | trust | S | a longer riscv64 boot job | [#300](https://github.com/SpencerAWill/rust-os-experiment/issues/300) (part) | yes | |
| X42 | `spike`: let a run declare that it should fail, share the architecture type and triples with `build`, cut repeated `deny` warnings | D15, D16, D19 | nicer, easier | M | spike manifests | [#83](https://github.com/SpencerAWill/rust-os-experiment/issues/83) (part) | no | |
| X43 | `metrics`: a one-chunk form, and say that stage times need `--fetch` | C6, C7 | nicer | S | nothing | [#138](https://github.com/SpencerAWill/rust-os-experiment/issues/138) (same command) | no | |
| X44 | `chunk status` keeps a plan step's letter | C19 | trust | S | the step number becomes text | [#164](https://github.com/SpencerAWill/rust-os-experiment/issues/164) (same output) | no | |
| X45 | `refs`: a status that fails on missing entries, report missing text for `unpinned`; `fetch-limine` skips a download it has verified | D23, D24, F6 | trust, nicer | S | a script relying on exit 0 | none | no | |
| X46 | `check-docs` reads tracked files only, or its docs say untracked ones count | B9 | nicer | S | a new document is unchecked until `git add`, if tracked only | none | no | |
| X47 | `pr-body` marks empty sections and prints a repeated trailer once | C23 | nicer | S | the pull request text | none | no | |
| X48 | Rename for one scheme: `log status`, `log metrics`, `--range` and `--base`, the chunk-number argument | B7, C14, F3 | nicer | M | skills, agent files, the settings allow list, workflow documents | none | yes | |
| X49 | One scratch-directory helper for tests | F20 | less, easier | S | nothing | none | no | |
| X50 | Ask which of `build`, `metrics --fetch`, `tokens --branch` and `--logs` are typed by hand; remove the rest | D3, F4 | less | S | a habit the repository search cannot see | none | no | |

Two findings ask for no change of their own: F6 is the pattern behind X5, X8, X11, X33 and X45, and F22 proposes nothing.

## Reasons for the top ten

- **X1.** A very small addition, and until it is made `mutants` cannot test any `xtask` file, so the test quality of the whole crate cannot be measured or improved (A19). The measurements of this audit needed a patched clone (F21).
- **X2.** `typos` from a subdirectory passes on a file it never read, and `check-unsafe` can check the wrong tree (A17, B5). The root lookup already exists.
- **X3.** `pr-body` and `trials` gave wrong answers with exit 0 from a stale `main` (C2), and `pr-body`'s output is pasted into the pull request.
- **X4.** A check should not change a committed file, and this change makes the next run pass (D18). One flag.
- **X5.** A broken link in `hw` passed `doc` in a seeded run (A11), so the CI rule "docs without warnings" does not hold for bare-metal code.
- **X6.** A failed build leaves a log that reads as this run's evidence (D6), and an early QEMU exit is reported as a timeout (D7). Both mislead the debugging that `run` exists for.
- **X7.** The highest share of surviving mutants of any measured module, in a guard, and the status the hook depends on is untested (B13, F21). It ranks below the cheaper fixes because it is M.
- **X8.** `close-out` marked an unfinished chunk done and replaced a recorded pull request number, both with exit 0 (C21). The command writes to committed records.
- **X9.** Removes code for a flag the pinned tool already has, tried on a scratch workflow (E11). Unlike X16, it needs no further cases measured first.
- **X10.** A typo or a broken link is now reported after about 40 s of tests (F12), for a change of order in one list.
