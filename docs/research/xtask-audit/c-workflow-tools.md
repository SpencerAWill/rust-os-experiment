# xtask audit: workflow commands

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) on `lessons`, `trials`, `metrics`, `tokens`, `log`, `chunk status`, `close-out` and `pr-body`.

`file:line` citations are at commit `5c714d4` for `xtask/`; the runs were made at `a1c8c98`, where `xtask/` is the same. Source files named without a directory are in `xtask/src/`.

Evidence used throughout:

- **Tree runs:** [319-c-repo-runs.txt](../../chunks/051-xtask-audit/attachments/319-c-repo-runs.txt): bad flags and read-only runs.
- **Clone runs:** [319-c-clone-runs.txt](../../chunks/051-xtask-audit/attachments/319-c-clone-runs.txt): the writers, and probes of paths, base refs and `tokens`, in a scratch clone. [319-c-step9b.txt](../../chunks/051-xtask-audit/attachments/319-c-step9b.txt): one more probe.
- **Timings** (Apple M4 Pro, one run each): [319-c-metrics-tokens.txt](../../chunks/051-xtask-audit/attachments/319-c-metrics-tokens.txt).
- **Test counts and callers:** [319-c-tests-callers.txt](../../chunks/051-xtask-audit/attachments/319-c-tests-callers.txt). **Coverage** (lines, at `4c48d50`): [319-coverage.txt](../../chunks/051-xtask-audit/attachments/319-coverage.txt).

## Common to the eight

All eight reject a flag they do not know with exit 1, and `--help` is one of those (tree runs: `log`, `metrics`). Failures exit 1. All are on the agents' allow list, `metrics` only without arguments (`.claude/settings.json:18-26`).

- **C1.** The commands that need a base ref do not agree on which. In a clone without a local `main`, `trials` and `pr-body` failed; without `origin/main`, `log` and `chunk status` failed unless `log` was given `--chunk` (clone runs).

| Use | Base ref |
|---|---|
| chunk folder (`log`, `chunk status`) | `origin/main` only (`log.rs:446-455`) |
| `chunk status` commit count | `main`, then `origin/main` (`chunk_status.rs:312-325`) |
| `trials`, `pr-body`, `close-out` trial list | local `main` (`select.rs:285-289`, `pr_body.rs:162`, `close_out.rs:230`) |
| `metrics` | `origin/main` only (`metrics.rs:329`) |

- **C2.** A stale local `main` gives a wrong answer with exit 0. With `main` moved 60 commits back from `HEAD` in a clone, `pr-body 051` listed 143 `Lessons` lines from other work, where it lists none otherwise, and `trials` with no path listed eight trials, where it lists none otherwise (end of the clone runs; tree runs). `changed` and `check-commits` try `origin/main` first ([check commands](b-check-commands.md), B7).
- **C3.** There are three ways to find a chunk folder, and two rules for a chunk number. `log::find_chunk_folder` wants three digits and refuses a symlinked folder (`log.rs:390-420`); `tokens` has its own `chunk_folder`, which takes any digits and follows a symlink, since it uses `is_dir` (`tokens.rs:297-317`, `main.rs:248-290`); `metrics` lists folders itself (`metrics.rs:566`). `tokens 51` says `no folder docs/chunks/51-*`; `chunk status --chunk 51` says three digits are needed (tree runs).

## lessons

### Options

Paths or globs only, root-relative. Argument rules refuse flags, absolute paths, `..` and `.` segments and malformed globs before any read (`select.rs:21-41`). No usage beyond the one line printed when no argument is given (tree runs).

- **C4.** A path that names nothing answers `no lessons apply`, exit 0. So do a path typed from a subdirectory (`lessons src/log.rs` in `xtask/`) and a directory (`lessons xtask`, `lessons xtask/`) (clone runs). Matching a file that does not exist yet is intended (`xtask/README.md:42`); the other two cases look the same to the caller.

### Execution

Finds the root, lists tracked and unignored files, checks each lesson file with the `check-docs` rules and prints the matches; summaries are escaped (`select.rs:86-139`, `select.rs:181-199`). 0.04 s. It writes nothing. No other problem seen in the code or the runs.

### Tests

`lessons` and `trials` share 40 tests and 94.25% line coverage of `select.rs` (test counts; coverage). The test names cover argument refusal, glob matching both ways, escaping and malformed files. None runs from a subdirectory with a subdirectory-relative path, so C4 has no test either way (read of the names and `select.rs:327` on).

### Documentation

The README row (`xtask/README.md:42`) was compared with `select.rs:21-163`. No change to the row. It does not say that a directory argument matches nothing (C4). Callers: the `chunk` skill, stages 1 and 3, `docs/workflow.md:154` (test counts and callers).

## trials

### Options

Optional paths, under the argument rules of `lessons`. With none, the paths of `git diff main...HEAD`, taken literally (`select.rs:285-319`). No change beyond C1 and C4 (`trials no/such/file.rs` prints `no trials to replay`; clone runs).

- **C5.** The bad-flag message is `flags are not supported; give a path` for `lessons` and `trials`, and ``unknown flag `--bogus` for `...` `` for the other six (tree runs).

### Execution

As `lessons`, over `.claude/skills/*/trials/`; prints a path, with `fetch <ref>` where recorded (`select.rs:225-280`). 0.05 s; writes nothing. See C1, C2.

### Tests

Shared with `lessons` above. The default diff is tested (`the_default_range_is_the_three_dot_diff_from_the_merge_base`). No test has a `main` behind `origin/main` (read of the names), so C2 is untested.

### Documentation

The README row (`xtask/README.md:43`) matches. It says `main...HEAD`; it does not say that this is the **local** branch and may be stale.

## metrics

### Options

`--fetch` only (`main.rs:333-335`).

- **C6.** There is no way to ask for one chunk. Stage 7 uses `metrics` to check the chunk's own counts (`.claude/skills/chunk/stages/7-close-out.md:5`); the run prints 52 rows of 18 columns, then notes and a footer (timings attachment; `metrics.rs:593`, `metrics.rs:726-769`).

No skill or workflow document calls `metrics --fetch` (test counts and callers).

### Execution

For every chunk folder, reads `log.toml` and `metrics.toml` and asks git for commit times; `--fetch` fetches `origin main` and missing `pull/<n>/head` refs, a failure being a warning (`metrics.rs:628-724`, `metrics.rs:772-793`). 1.18 s offline. `--fetch` was read, not run (needs the network).

- **C7.** Without the pull request refs, the stage-time columns are mostly empty: the run here had a `refs/pull/<n>/head is not local` note for every merged chunk from 024 to 050, which prints `-` for those times (timings attachment).

The `rounds` column name and missing `notes:` cases are filed as [#138](https://github.com/SpencerAWill/rust-os-experiment/issues/138); totals from `log review` lines as [#169](https://github.com/SpencerAWill/rust-os-experiment/issues/169).

### Tests

51 tests; 96.55% lines (test counts; coverage). Parsing, stage times and the report over scratch repositories are covered. Many of the report tests take 1.1 to 1.5 s each in the debug profile ([319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)). `only_metrics_asks_git_for_the_repository_root` checks source text, not behaviour (`metrics.rs:804` on).

### Documentation

The README row (`xtask/README.md:46`) was compared with `report`; it does not name the `lessons` and `simplify` columns, and the footer the command prints explains the time columns (`metrics.rs:614`). No other change.

## tokens

### Options

`<NNN>`, `--branch <name>`, `--logs <dir>` (`main.rs:248-290`). No caller in `.claude/` or the workflow documents passes `--branch` or `--logs`; ([319-c-tokens-extra.txt](../../chunks/051-xtask-audit/attachments/319-c-tokens-extra.txt)).

- **C8.** `--branch ""` and `--logs ""` are accepted, unlike other flag values, because `parse_tokens` does not use `flag_value` (`main.rs:161-166`, `main.rs:260-267`). The errors that follow are `no matching assistant line found` and `: cannot list: No such file or directory` (clone runs).

### Execution

Takes the issue number from the spec, reads every `*.jsonl` of the log directory and its subagents, sums by role and model, prints TOML, and notes on stderr that it is a snapshot (`tokens.rs:267-350`). It writes nothing. It took 14.4 s here, the slowest of the eight; the default directory held 1.3 GiB (timings attachment; tokens extra file above).

It depends on Claude Code's storage, as documented in [Manage sessions](https://code.claude.com/docs/en/sessions), "Where transcripts are stored" (read 2026-12-30):

- **C9.** The default directory replaces only `/` with `-` (`tokens.rs:203-207`). Claude Code documents that it replaces every non-alphanumeric character, and truncates and hashes names over 200 characters. In a clone at a path ending `clone_x.y` under a `c319.*` folder, `tokens` looked for a directory that keeps `.` and `_` (clone runs). The one test uses `/a/b` (`tokens.rs:713-718`), which the two rules treat alike. `CLAUDE_CONFIG_DIR`, which moves the storage, is not read (`tokens.rs:331-345`).
- **C10.** The same page says the entry format "is internal to Claude Code and changes between versions", and that transcripts are removed after 30 days by default. `tokens` parses that format (`tokens.rs:71-150`) and only fails on missing data when **no** line matches (`tokens.rs:152-158`). So a chunk whose older sessions were removed would give smaller totals with no warning (inferred from both; not reproduced).
- **C11.** One half-written line fails the whole run: a valid log gave totals, and the same log with a partial line appended gave `not JSON` and no output (clone runs). The command expects open sessions (its stderr note); whether a live session can be read mid-line was not observed.

### Tests

27 tests; 92.45% lines (test counts; coverage). Parsing, duplicate ids, overflow, symlinks and the directory walk are covered. `run`, which picks the default directory and branch, has no test by name (read of `tokens.rs:352` on).

### Documentation

The README row (`xtask/README.md:47`) says the default is `~/.claude/projects/<main checkout>`; see C9.

- **C12.** `docs/chunks/README.md:49` says the tables are "pasted at close-out"; stage 7 feeds them to `log metrics tokens` (`.claude/skills/chunk/stages/7-close-out.md:5`). The two commands must be run separately, through a file, because a pipe between two `cargo xtask` processes can hang ([lesson tooling-29](../../lessons/tooling.md)).

## log

### Options

Six forms: append (`<tag> "<text>" [--attach] [--chunk]`), `show`, `metrics set|add|ids add|tokens`, `status`, `review` (`log.rs:86-95`).

- **C13.** A text that starts `--` cannot be logged: it is read as an unknown flag, and there is no `--` separator (`log.rs:296-320`; clone runs).
- **C14.** `log` holds three jobs: the chunk log, the Status line, and edits of another file, `metrics.toml`, under `log metrics`, beside an unrelated command named `metrics`. `log status` and `chunk status` are also unrelated (`log.rs:768-797`, `xtask/README.md:46-49`).

Unknown tags, review agents and counts are refused with the accepted values (`log.rs:340-343`, `log.rs:228-260`). No change to report for those.

### Execution

The chunk is `--chunk`, else the one whose `spec.md` the branch added (`log.rs:390-470`). Every write takes an exclusive file lock, refuses symlinks, and for `log.toml` parses the result before writing (`log.rs:520-544`, `logfile.rs:296-330`). `--attach` copies through a temporary file and never overwrites (`log.rs:650-690`). Under 0.2 s (timings attachment). Per form, from the clone runs: append, attach, review, status, `metrics set`, `add` and `ids add` wrote; a second attach of the same name, an unknown metrics key and empty `tokens` input were refused; `show --tail 0` printed nothing.

- **C15.** The locked edit truncates the file and then writes it in place (`set_len(0)`, `write_all`; `log.rs:532-542`). A process killed between the two would leave an empty or partial `log.toml` or `metrics.toml` (read, not reproduced). `install-hooks` writes a temporary file and renames it ([check commands](b-check-commands.md), install-hooks).
- **C16.** `log show` prints control and format characters as stored. A hand-written entry holding an escape sequence and a bidi override reached the terminal unescaped (`od` output in the clone runs; `logfile.rs:433-461`). `log <tag>` refuses control characters on write (`log.rs:349-356`), while `chunk status` and `pr-body` escape on output (`chunk_status.rs:121`, `pr_body.rs:46`). `log show --full` output is handed to `review-spec` (`.claude/agents/review-spec.md:9`).
- **C17.** `log status` checks only the start of the text: `Living (nonsense` and `Historical: PR #not-a-number` were both written (clone runs; `logfile.rs:349-352`). The second names no pull request, which `metrics` would report as such (`metrics.rs:302`, `metrics.rs:689`).
- **C18.** `log metrics ids add` checks the shape of an ID, not that the lesson exists: `nosuch-999` was accepted (clone runs; `log.rs:929-936`).

Two related nits are filed as [#258](https://github.com/SpencerAWill/rust-os-experiment/issues/258); no command sets the log's title, [#284](https://github.com/SpencerAWill/rust-os-experiment/issues/284).

### Tests

72 tests in `log.rs`, 68 in `logfile.rs`, and 2 and 4 integration tests (simultaneous appends; `log metrics` file handling); 94.83% and 98.73% lines (test counts; coverage). The round trip of review lines is tested (`everything_review_entry_accepts_is_counted_by_review_lines`). Gaps: no test of an interrupted write (C15) or of control characters in `show` output (C16) (read of the names).

### Documentation

The README row (`xtask/README.md:48`) holds all six forms in one cell. Its signatures leave out `[--chunk]` for the `metrics` and `status` forms, which accept it (`log.rs:129-160`). The formats it points to are in `docs/chunks/README.md` and `docs/workflow.md:143`. `log` is the most called of the eight: the agent files, every stage file and `AGENTS.md` (test counts and callers).

## chunk status

### Options

`--chunk <NNN>` only (`chunk_status.rs:29-56`). `chunk` has one subcommand. No change: looked at the parser and tree runs. A new `chunk claim` is asked in [#163](https://github.com/SpencerAWill/rust-os-experiment/issues/163).

### Execution

Reads the chunk folder, runs `git`, including `ls-remote`, the one network use, and prints facts and a stage (`chunk_status.rs:368-492`). In the sandbox `origin` read `unknown (... Proxy CONNECT aborted)` and the rest was printed (tree runs). Writes nothing (`--no-optional-locks`, `chunk_status.rs:344-355`). 0.13 s in the tree.

- **C19.** A lettered plan step loses its letter: `### Step 9b` is numbered `9`, so a file only step 9b names was tagged `(step 9)` (`chunk_status.rs:199-204`; step 9b probe).
- **C20.** The Git error for a failed command is its first stderr line with no command or command-line name: `xtask: fatal: ambiguous argument 'main..HEAD': ...` from `pr-body` (clone runs; `chunk_status.rs:262-274`). `log` names the `git` call (`log.rs:432-438`).

[#164](https://github.com/SpencerAWill/rust-os-experiment/issues/164) asks for changes to this output.

### Tests

25 tests; 97.33% lines (test counts; coverage). Each stage rule, escaping, CRLF, symlinks and a whole run are covered. No plan in the tests has a lettered step (read of `chunk_status.rs:502` on). `the_source_never_spawns_gh` searches this one file's text for `"gh"` (`chunk_status.rs:1045-1051`), so a call added through another module would pass it; `close_out.rs` and `pr_body.rs` have the same kind of test.

### Documentation

The README row (`xtask/README.md:49`) was compared with `gather`. No change. Callers: the `chunk` skill's `resume`, `docs/workflow.md:145`.

## close-out

### Options

`<NNN> --pr <n>` in either order, both required (`close_out.rs:29-70`). No change to the flags.

### Execution

Sets three status lines, UTC date, and prints `todo:` lines with exit 0. All three are read and checked before the first write; each is then written with the locked edit of `log` (`close_out.rs:308-375`; C15 applies). A second run changed nothing (clone runs).

- **C21.** It has no precondition on the chunk's state. On this chunk, with 2 of 11 steps ticked and no review, it marked the spec `Implemented` and the plan `Historical`, exit 0; on the already closed chunk 050 with `--pr 1` it replaced the recorded pull request (clone runs). The same run on this chunk printed four `todo:` lines for unticked `spec.md` done-when items (clone runs); no `todo:` line mentioned unticked plan steps or the missing review.
- **C22.** When `git rev-list main..HEAD` fails, the trial check is skipped and reported as a `todo:` with exit 0 (`close_out.rs:295-300`; clone runs, a clone with no local `main`).

It was run only in the clone.

### Tests

21 tests; 95.23% lines (test counts; coverage). Idempotence, CRLF, symlinks, "nothing written on error" and each `todo:` are covered. No test for C21, which is not a behaviour the command has. Three of its tests are among the slowest `xtask` tests, 1.3 to 2.8 s ([319-slowest-tests.txt](../../chunks/051-xtask-audit/attachments/319-slowest-tests.txt)).

### Documentation

The README row (`xtask/README.md:50`) matches the clone runs and the code. It does not say that any chunk in any state is accepted (C21). Callers: stage 7 and `docs/workflow.md:146`.

## pr-body

### Options

One three-digit chunk number (`pr_body.rs:26-40`). No change: parser and tree runs.

### Execution

Prints header lines, review lines from `log.toml`, and `Lesson-outcome:` trailers of `main..HEAD`; everything read is escaped by an allow list (`pr_body.rs:46-200`). Writes nothing. 0.02 s. See C1, C2, C20.

- **C23.** An empty `Reviews` or `Lessons` section is a heading with nothing under it, and a trailer repeated in several commits is printed each time, with no merging of duplicates (tree runs; end of the clone runs; `pr_body.rs:122-145`).

### Tests

17 tests; 96.87% lines (test counts; coverage). Escaping is the most tested part (mentions, closing keywords, `GH-` references, links). The whole-run `render` is called in the CRLF and symlink tests (`pr_body.rs:471-510`). C2 is untested.

### Documentation

The README row (`xtask/README.md:51`) matches the code and the tree run. No change. Caller: stage 7 step 2 (`.claude/skills/chunk/stages/7-close-out.md:4`).
