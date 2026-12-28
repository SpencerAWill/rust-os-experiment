# 027 plan: cargo xtask log

- **Status:** Historical: executed in PR #160 (2026-12-18); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

One module, `xtask/src/log.rs`, built as pure string functions (text in, text out) with a thin IO layer that finds the chunk folder, takes the lock and writes. The pure functions are what the unit tests target, so most tests need no files. `main.rs` gets `mod log;`, a `Command::Log(log::Args)` variant and a `parse` arm; the argument parser lives in `log.rs` (`log::parse(&[&str]) -> Result<Args, String>`) so `main.rs` grows by four lines. Later steps' builders and the main session use the command themselves from step 4 on; steps 1 to 3 append to `log.md` by the Edit tool, once, for their `done` line (the command does not exist yet).

Choices the spec leaves open: the lock is `File::lock` on the opened `log.md` handle, then read to string, validate, `set_len(0)`, seek to 0, one `write_all`. The time is `SystemTime` to civil date and `HH:MM` (days-from-civil, the standard integer algorithm; it follows Hinnant's published `civil_from_days` closely, so the code cites it as ADR 0001 requires). Metrics edits are line edits found by scanning the first `toml` fence after the first exact `## Metrics` line, tracking `[table]` headers (quoted segments such as `[tokens."main"."opus"]` kept as one name).

## 2. Steps

### Step 1: append, parse and the chunk folder (R1, R2, R3, R7)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs` (new), `xtask/src/main.rs` (`mod log;`, `Command::Log`, parse arm, dispatch), `xtask/tests/log_concurrent.rs` (new)
- **Test first:** unit tests on `append_entry(log: &str, line: &str) -> Result<String, String>` and `validate_entry(tag, text) -> Result<(), String>` (one test per rejection of R2: unknown tag, empty, 1001 bytes, newline, other control character, no `## Metrics` heading, and a `## Metrics` look-alike line such as chunk 024's line 65 that is not the heading; a tab and a trailing CR accepted); `format_stamp(secs: i64) -> String` for 1970-01-01T00:00Z, a leap day (2024-02-29) and 2026-12-18T21:32Z; `find_chunk_folder` on a temporary git repository built as xtask-11 and xtask-12 say (zero, one, several added specs, `chore/` branch, `--chunk <NNN>`); `parse` accepts the §4.2 forms and rejects unknown flags. The integration test spawns 8 `xtask log done` processes (`env!("CARGO_BIN_EXE_xtask")`, cwd a temporary repository, `--chunk 001`) and counts 8 entries. Each fails first because the module does not exist; watch the compile error, then the assertions.
- **Change:** `log <tag> "<text>"` and `--chunk`; no `--attach` yet. The entry format, limits and error messages (over-length and multi-line say to use `--attach`) are spec §4.2. The root and folder are found as spec §4.1; git runs with the `GIT_*` names `git rev-parse --local-env-vars` prints cleared.
- **Verify:** `cargo xtask test log` passes; `cargo xtask clippy` and `cargo xtask fmt --check` clean.
- **Commit:** `feat(xtask): add log, appending validated entries above Metrics (#147)`

### Step 2: log show (R5)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs`
- **Test first:** unit tests on `show(log: &str, tags: &[String], tail: Option<usize>, full: bool) -> Vec<String>`: both date forms; an unknown tag skipped; Status line, template comment and Metrics block never printed; `--full` adds continuation lines up to a blank line or the next entry; `--tail` counts entries after the filter; CRLF input (xtask-2). A test that runs `show` over every `docs/chunks/0*/log.md` of the repository (found from `CARGO_MANIFEST_DIR/..`) and asserts it prints at least one entry for each log that has a dated line.
- **Change:** `log show [--tag a,b] [--tail n] [--full] [--chunk NNN]`.
- **Verify:** `cargo xtask test log` passes.
- **Commit:** `feat(xtask): add log show to read entries by tag and tail (#147)`

### Step 3: --attach (R4)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs`
- **Test first:** tests in a temporary chunk folder: copies a regular file to `attachments/<name>` and logs ` (see attachments/<name>)`; rejects a symlink, a directory, a name outside `[A-Za-z0-9._-]`, an existing destination; a file already at `attachments/<name>` is referenced, not copied; nothing is written (no entry, no copy) on any rejection; the line limit applies to the entry with its pointer.
- **Change:** `--attach <file>`, resolved against the working directory; copy first to a temporary name in `attachments/`, then rename, then append, so a failed append leaves no half entry (a copied file without an entry is acceptable).
- **Verify:** `cargo xtask test log` passes.
- **Commit:** `feat(xtask): add log --attach for output too long for an entry (#147)`

### Step 4: metrics set, add, ids add, tokens, and status (R6, R10)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs`
- **Test first:** unit tests on `set_metric`, `add_metric`, `add_lesson_id`, `replace_tokens`, `set_status`, each against the template's block (`docs/chunks/_template/log.toml`, read by the test): byte-for-byte unchanged outside the edited line; one test per rejection (absent key, non-integer, negative, overflow on `add`, duplicate lesson ID, malformed lesson ID, tokens input that is not `[tokens."r"."m"]` tables, status not starting `Living (` or `Historical: PR #`); `replace_tokens` replaces existing token tables and adds them at the end of the block when none exist, with the real output shape from `tokens::render`; the block's last fence line and trailing text survive. Keys with two and three segments (`rounds.code`, `findings.code.should_fix`).
- **Change:** the five operations, reading standard input for `log metrics tokens`. Use `crate::metrics` helpers where they fit (`metrics_block`), without changing its behaviour; `parse_log` over the edited text must still parse (assert it in the tests).
- **Verify:** `cargo xtask test log` and `cargo xtask test metrics` pass; `cargo xtask ci --quick` clean.
- **Commit:** `feat(xtask): add log metrics and log status for the log's Metrics block and Status line (#147)`

### Step 5: typos exclusion (R11)

- [x] **Who:** main session
- **Files:** `_typos.toml`
- **Test first:** create `docs/chunks/027-xtask-log/attachments/probe.txt` containing three misspelled words (not written here: the spell-check reads this plan); `cargo xtask typos` fails on it.
- **Change:** add `docs/chunks/*/attachments/` to `extend-exclude` with a comment (raw command output kept as evidence, never edited); delete the probe afterwards.
- **Verify:** with the probe present, `cargo xtask typos` passes; the probe is then removed and not committed; the run is noted in `log.md` with the commit.
- **Commit:** `chore: exclude chunk attachments from the spell-check (#147)`

### Step 6: docs (R8, in part)

- [x] **Who:** main session
- **Files:** `xtask/README.md` (one row in the commands table), `docs/workflow.md` (one description of the command, in the log paragraph; other places link), `docs/chunks/_template/log.toml` (the comment: entry format with time, use `cargo xtask log`, never edit directly)
- **Test first:** `grep -rn "xtask log" xtask/README.md docs/workflow.md docs/chunks/_template/log.toml` prints nothing.
- **Change:** as the files above; lesson docs-1 (one copy) and docs-9 (the README row lists every flag).
- **Verify:** the grep prints the three files; `cargo xtask check-docs` and `cargo xtask typos` pass.
- **Commit:** `docs: describe cargo xtask log in the README, workflow and log template (#147)`

### Step 7: prompts (R8)

- [x] **Who:** main session
- **Files:** `.claude/agents/builder.md`, `.claude/agents/researcher.md`, `.claude/agents/review-spec.md`, `.claude/skills/chunk/SKILL.md` (Always rule; `resume` step 3 reads `cargo xtask log show --tag 'decision,surprise,lesson?' --tail 15`, plus `--full` only for entries it needs), `.claude/skills/chunk/stages/4-work.md` to `7-close-out.md` (stage 6 reads `log show --tag 'lesson?'`; stage 5 step 7 and stage 7 step 3 use `log metrics`, `log metrics ids add`, `log metrics tokens` and `log status`), `.claude/skills/grill/SKILL.md` (`decision` lines)
- **Test first:** `grep -rn "log.md" .claude/agents .claude/skills/*/SKILL.md .claude/skills/chunk/stages` lists every mention (spec R8, specs-1); the ones that tell an agent to read or edit the file directly are the ones to change. Record the list in `log.md`.
- **Change:** each mention that reads or edits the file becomes the command; `lesson?` quoted in every shell example (zsh); the reviewers' files keep "write nothing" and `review-spec` is told the main session passes it `log show --full` output; attachments for output over the limit.
- **Verify:** the grep, re-run, lists only mentions that are not instructions to read or edit (each named in `log.md`); `cargo xtask check-docs` passes.
- **Commit:** `docs(claude): use cargo xtask log in agents, skills and stages (#147)`

### Step 8: use it and measure the command on this chunk (R1 to R6 end to end)

- [x] **Who:** main session
- **Files:** `docs/chunks/027-xtask-log/log.toml`, `docs/chunks/027-xtask-log/attachments/` (one real attachment)
- **Test first:** `cargo xtask log show --tag decision --tail 3 --chunk 027` is run on this chunk's own log (which mixes date-only entries and, after the first append, timed ones); its output is the expected-before record, and an append with a 1001-byte text is run once and must be rejected with the `--attach` hint.
- **Change:** log the step's lines with the command, attach one real output (`cargo xtask test log` summary), run `cargo xtask log show --tag decision --tail 3`, and `cargo xtask log metrics add rounds.code 0`; note any surprise.
- **Verify:** the entries appear above `## Metrics`; `git diff` shows only added lines; `cargo xtask check-docs` and `cargo xtask typos` pass with the attachment present.
- **Commit:** `docs: log chunk 027's use of cargo xtask log (#147)`

## 3. Final verification

`cargo xtask ci`; the spec's Done-when list; the replays `cargo xtask trials` selects for the changed skills (stage 5 runs them: this plan adds no lane or entry point to a skill, so no new trial). R9 is the maintainer's edit to `.claude/settings.json` (`Bash(cargo xtask log *)`), made before the merge; then `cargo xtask check-settings` is run by the main session.

## 4. Lessons

- xtask-1: followed (root from `git rev-parse --show-toplevel`).
- xtask-2: followed (CRLF input in the `append`, `show` and metrics tests).
- xtask-6: followed (each rejection has its own test; the 024 look-alike heading is the input where a naive match and the specified one differ).
- xtask-11: followed (git env cleared in the code and in the tests' repositories).
- xtask-12: followed (a date is not read from git here; the stamp function takes seconds, so the tests need no clock).
- tooling-3: followed (no flag runs a program; the security review checks the write paths).
- tooling-7: followed in stage 5 (replays), no new lane here.
- docs-1: followed (the command is described once, in `docs/workflow.md`; others link).
- docs-9: followed (the README row lists every flag).
- specs-1: followed (the R8 grep names its paths).

## 5. Deviations

- Steps 1 to 4 verify with `cargo xtask test log`, which is not valid (`test` takes only `--release` and `--include-ignored`). Use `cargo nextest run -p xtask --no-fail-fast log` (and `metrics` in step 4) plus `cargo xtask test`.
- Step 3: the attachment name is the last component of the `--attach` path (so `out/x.txt` works); a name like `a/b` is not a rejection case. "Already at `attachments/<name>`" means the source canonicalizes to the destination.
- Step 5: the plan's own text held the probe's misspelled words, which the spell-check flagged in `plan.md`; the words are no longer written there.
- Step 6: `xtask/README.md` also gained a `tests/` Contents entry and a `log.rs` mention in the `src/` line (`check-docs` requires the entry for step 1's `xtask/tests/`).
- Step 4: the `tokens` replacement is tested against the output shape of `tokens::render` (a fixture), not captured output of `cargo xtask tokens` for a finished chunk; spec §8 says real output. Recorded by the main session after the spec review; the fixture's shape is the function's own.
