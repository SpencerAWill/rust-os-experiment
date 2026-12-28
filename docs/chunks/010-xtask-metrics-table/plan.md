# 010 plan: cargo xtask metrics

- **Status:** Historical: executed in PR #79 (2026-12-06); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

One new module, `xtask/src/metrics.rs`, built from pure functions that tests feed strings and commit lists, and a thin git layer on top. No new dependency: `toml` and `serde` are already in `xtask/Cargo.toml`. The pieces are a log parser (§4.2), a stage calculator over `Vec<Commit>` where `Commit { time: i64, subject: String }` (§4.3), a git layer that finds the repository root with `git rev-parse --show-toplevel` and reads `git log --format='%ct%x09%s'`, and a table printer. The git layer uses `std::process::Command` directly, as `check_docs.rs` does; arguments from logs go after `--` and only as parsed digits (R6). Which commits belong to a chunk, and how `--fetch` gets them, is spec §4.3 and R6.

## 2. Steps

### Step 1: log parser (R2, R2a, R3)

- [x] **Who:** builder
- **Files:** `xtask/src/metrics.rs` (new), `xtask/src/main.rs` (`mod metrics;` only)
- **Test first:** unit tests, each on an LF and a CRLF copy of the string (xtask-2): full block gives the sums; no `## Metrics` heading gives all `-` with a note; a block with a syntax error gives `-` with a note; `[findings.code]` missing with `rounds.code = 0` counts 0; the same missing with `rounds.code = 2` makes the findings columns `-` and the note names `code`; `backfilled = true` sets the mark. Use exact values in assertions (xtask-6). Fails because `parse_log` does not exist.
- **Change:** `parse_log(text: &str) -> LogMetrics` with `rounds: Option<u32>`, `blocker`, `should_fix`, `nit`, `lesson_covered`, `simplify_lines` all `Option<u32>`, `backfilled: bool`, `notes: Vec<String>`. Finds the fenced ```toml block after the `## Metrics` heading, parses with `toml`.
- **Verify:** `cargo nextest run -p xtask metrics` passes; each new test fails when its branch is mutated.
- **Commit:** `feat(xtask): read a chunk's metrics block (#40)`

### Step 2: stage times (R4, R4a, R5)

- [x] **Who:** builder
- **Files:** `xtask/src/metrics.rs`
- **Test first:** one test per row of the §4.3 table (specs-3), then: a commit list with every subject gives exact durations in seconds, including the plan pause (plan commit to the next commit) and work+review; a trailing ` (#40) (#76)` pair is stripped; two matches take the last; a list with no simplify commit (research shape) gives work and review `None` and work+review `Some`; a list missing the plan commit gives plan, work, work+review and the plan pause `None`; `format_duration` gives `1h05m`, `12m`, `3d02h`, `-`. Fails because `stage_times` does not exist.
- **Change:** `stage_times(commits: &[Commit]) -> StageTimes` over commits oldest first, the stage patterns as named consts, and `format_duration(Option<i64>) -> String`.
- **Verify:** `cargo nextest run -p xtask metrics` passes; mutate each pattern and see its test fail.
- **Commit:** `feat(xtask): compute stage times from commit subjects (#40)`

### Step 3: git layer, table and command (R1, R6, R7, R8)

- [x] **Who:** builder
- **Files:** `xtask/src/metrics.rs`, `xtask/src/main.rs` (`Command::Metrics { fetch: bool }`, `parse`, the usage string, dispatch)
- **Test first:** `parse(&["metrics"])`, `parse(&["metrics", "--fetch"])` and a rejected `--other`; a fixture git repository built in `$TMPDIR` with `git init`, a fake `origin/main`-like ref and commits with fixed `GIT_COMMITTER_DATE`s, holding a `docs/chunks` tree of three folders (build shape with a simplify commit, research shape without, one with no block); `run`-level function over that repository returns rows in number order with the exact expected cells, a go-ahead found from a squash-style subject and from `Merge pull request #1`, and an unreadable log giving a note and success. A test that the fetch ref names are built only from digits (`pull/<n>/head`), and that no command the module builds is a write (list the argument vectors).
- **Change:** `metrics::run(fetch: bool) -> Result<(), String>`: repository root, chunk folders sorted by number, per chunk `parse_log` plus commits plus `stage_times`, the go-ahead from `git log --first-parent origin/main`, the table (two spaces between columns, `-` for none, `*` for backfilled), the notes and the footer of §4.3. `--fetch` runs `git fetch origin main` and `git fetch origin pull/<n>/head:refs/pull/<n>/head` for each parsed `n` not already local, alone and read-only otherwise.
- **Verify:** `cargo nextest run -p xtask metrics`; then `cargo xtask metrics` prints a row for each of 000 to 010 and exits 0; read the output.
- **Commit:** `feat(xtask): cargo xtask metrics (#40)`

### Step 4: documentation (R9)

- [x] **Who:** main session
- **Files:** `xtask/README.md` (command table row for `metrics [--fetch]`, and `src/` line for `metrics.rs`), `CHANGELOG.md`
- **Test first:** `cargo xtask check-docs` and `typos` before the change show nothing to fix; after, they pass (docs-4).
- **Change:** one table row, the `src/` mention, one Unreleased changelog entry.
- **Verify:** `cargo xtask check-docs` and `cargo xtask typos` exit 0.
- **Commit:** `docs: document cargo xtask metrics (#40)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist. Run `cargo xtask metrics --fetch` once to see a merged chunk's stage times filled in (needs the network; the sandbox may refuse it, in which case say so).

## 4. Lessons

- xtask-1: followed (repository root from `git rev-parse --show-toplevel`).
- xtask-2: followed (CRLF copies in step 1 tests).
- xtask-6: followed (exact-value assertions, mutation check per step).
- specs-7: followed from round 2 on (Deviations and spec amended with each fix).
- docs-2, docs-3: followed (no new template field; no unverified evidence cited).
- docs-4: followed (`typos` in step 4).
- specs-3: followed (one test per table row, step 2).
- specs-6: not followed for the §4.3 subject patterns, which were prefixes of real subjects; caught in step 2 and the spec's wording corrected in stage 5.

## 5. Deviations

- Step 3's fixture repository has four folders, not three (one has no `log.md`).
- Step 3 first walked a chunk's commits back to `docs: start chunk <NNN>` instead of to the merge base (spec §4.3); review found it blanked every stage column of chunks without that commit, and stage 5 restored the spec's walk.
- The stage patterns are named consts with one-`*` globs, not a table; spec §4.3 now says so.
- A PR merged with a merge commit (chunk 000 today) has an empty merge-base range, so the walk falls back to the first-parent commits reachable from its head and not from `origin/main`; spec §4.3 (a) now says so.
- An open chunk is any chunk whose log status is `Living`, not the chunk whose `spec.md` the branch added; spec §4.3 (b) now says so.
- A negative stage span prints `-`.
- The fetches also pass `--no-tags` and `--no-auto-maintenance`; every git child has the `GIT_*` repository variables scrubbed; a failed fallback call (git before 2.38) becomes a note on the row.
- The merge-commit fallback is exercised on a fixture only: of the real chunks only 000 is a merge-commit PR, and its stage subjects carry no ` (#n)`, so its real row is `-`.
- `backfilled = true` is read as a top-level key of the metrics block.
- R2a sums findings over the template's fixed kinds, not only the keys of `[rounds]`.
- `--fetch` also writes `refs/remotes/origin/main`; spec R7 now names it, and the fetches pass `--no-write-fetch-head`.
