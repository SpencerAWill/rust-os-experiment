# 011 plan: Token usage by role per chunk

- **Status:** Historical: executed in PR #82 (2026-12-06); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

A new module `xtask/src/tokens.rs` holds the reader; `metrics.rs` gets the two columns; `main.rs` the command. The reader is pure functions over strings (testable without real logs) plus one thin `run` that does the file and git I/O. Choices the spec leaves open *(main session's calls)*:

- Dedupe key is `message.id`; the first copy's counts are kept and a later copy with different counts is the error of §4.2.
- The default log directory mangles the main checkout's root with `/` → `-` only, as §4.1 says; any other mapping is `--logs`.
- `HOME` comes from the environment variable; unset is an error naming `--logs`.
- `tokens.rs` is a new file, so `metrics.rs` (1600 lines) grows only by the column code.
- Tests use synthetic JSONL strings with real key names but invented ids and numbers; no line of a real log is copied into the repository.

## 2. Steps

### Step 1: the aggregation core (R1, R2, R3, R4, R6a)

- [x] **Who:** builder
- **Files:** `xtask/src/tokens.rs` (new), `xtask/src/main.rs` (`mod tokens;` only)
- **Test first:** unit tests in `tokens.rs`, one per row of spec §8 for R1 to R4 and R6a, each also on a CRLF copy of its input (xtask-2): duplicate lines of one id counted once; two models and two roles kept apart; a line of another branch ignored; `--branch` exact match vs the `chunk/<issue>-` prefix (`chunk/41-x` matches prefix 41, `chunk/410-x` does not); unknown line types and keys ignored; `<synthetic>` skipped; bad JSON, missing `message.id`, `model` or a count, negative count, non-integer count, name outside `[A-Za-z0-9._:-]+`, a duplicate id with different counts: each an `Err` naming the source and line number; no matching line: `Err`. Run the new tests singly under nextest and confirm each fails when its branch of the code is removed (xtask-6). They fail first because the functions do not exist (compile error counts; then stub with `todo!()` and see them fail on panic).
- **Change:** `pub(crate) struct Counts { input, output, cache_read, cache_create: u64 }`; `pub(crate) enum Branch { Prefix(String), Exact(String) }`; `pub(crate) struct Acc` (the seen-ids map and a `BTreeMap<(String, String), Counts>` keyed role then model); `Acc::add_text(&mut self, role: &str, source: &str, text: &str, branch: &Branch) -> Result<(), String>` (`source` is the file name used in errors; lines are 1-based; empty lines skipped); `Acc::finish(self) -> Result<Totals, String>` (the no-match error); `pub(crate) fn render(totals: &Totals) -> String` giving the §4.3 TOML (`[tokens."role"."model"]`, four `key = n` lines, a blank line between tables, roles then models sorted). Only the fields §4.2 names are read; no `deny_unknown_fields`.
- **Verify:** `cargo nextest run -p xtask tokens::` all pass; `cargo xtask ci --quick` passes.
- **Commit:** `feat(xtask): sum session-log tokens by role and model (#41)`

### Step 2: the command (R5, §4.1, §4.2 files)

- [x] **Who:** builder
- **Files:** `xtask/src/tokens.rs`, `xtask/src/main.rs`
- **Test first:** (a) `parse` tests in `main.rs`: `tokens 011`; `tokens 011 --branch b --logs d`; errors for no number, a non-digit number, an unknown flag, a flag without a value, a repeated flag. (b) `tokens.rs` tests: `parse_issue` (`- **Issue:** #13, the chunk issue ... #2 ...` gives 13; `none` and a line without `#<digits>` are errors; also on CRLF); `logs_dir(common_git_dir: &Path, home: &Path) -> PathBuf` (`/a/b/.git` and `/h` give `/h/.claude/projects/-a-b`); a `$TMPDIR` fixture tree with two main sessions and a subagent dir (`<stem>/subagents/agent-x.jsonl` plus `agent-x.meta.json`), run through `collect(dir, branch) -> Result<Totals, String>`: the subagent's role is its `agentType`, a main line's role is `main`, a subagent without `agentType` or with no `.meta.json` is an error, a stray `.json` file and non-session entries are ignored. Expected failure first: the functions do not exist.
- **Change:** `Command::Tokens { number: String, branch: Option<String>, logs: Option<String> }`, parsed in `parse` (it takes values, so it does not use the `only` helper; update the "missing command" hint and the unknown-flag messages); `tokens::run(number, branch, logs) -> Result<(), String>`: repository root and git common dir via the existing git helpers in `metrics.rs` (make `git_command`, `repository_root` `pub(crate)`; the common dir call is `git rev-parse --path-format=absolute --git-common-dir` and goes through the same env-scrubbing as the others, xtask-11), the chunk folder `docs/chunks/<number>-*` (exactly one, else an error), its `spec.md` Issue line, the log directory, `collect`, then `print!` of `render` and `eprintln!` of the one-line footer ("totals are a snapshot of the logs when this ran; sessions still open can add more"). Read only `*.jsonl` and `*.meta.json`, the spec and git (R5); no write, no network.
- **Verify:** `cargo nextest run -p xtask` passes; `cargo xtask tokens 011 --logs <empty temp dir>` exits non-zero with the no-match error; `cargo xtask ci --quick` passes.
- **Commit:** `feat(xtask): add cargo xtask tokens (#41)`

### Step 3: the `metrics` columns (R6)

- [x] **Who:** builder
- **Files:** `xtask/src/metrics.rs`
- **Test first:** unit tests next to the `parse_log` ones, each also on CRLF: a block with `[tokens.main."m1"]` and `[tokens.builder."m1"]` and `[tokens.builder."m2"]` gives `tok_main` = input+output+cache_create of main and `tok_agents` the sum over the other roles and models (use distinct numbers per key, and a `cache_read` that would change the answer if included); a block with only `main` gives `tok_agents = Some(0)`; no `[tokens]` table gives `None` for both with no note (not recorded); a table whose count is a string or negative gives `None` and a note; a count above `u32::MAX` still sums (`u64`). A report-level test that the header has `tok-main`, `tok-agents` after `simplify` and every row has the same number of cells. Expected failure first: the fields do not exist.
- **Change:** `LogMetrics` gains `tok_main: Option<u64>`, `tok_agents: Option<u64>`; `parse_log` reads `[tokens.<role>.<model>]` (its own `u64` reader; the `u32` `count` stays); `HEADER` goes from 16 to 18 names (`tok-main`, `tok-agents` after `simplify`); `chunk_row` adds the two cells after the review ones, `-` for `None`; the FOOTER gains one line (the token columns are input + output + cache create; cache reads are in the block only).
- **Verify:** `cargo nextest run -p xtask metrics::` passes; `cargo xtask metrics` still prints chunks 000 to 010 with `-` in the new columns and the same other cells as before (diff the old and new output with the two columns removed, in the scratchpad); `cargo xtask ci --quick` passes.
- **Commit:** `feat(xtask): show token totals in cargo xtask metrics (#41)`

### Step 4: documents (R8, R9)

- [x] **Who:** main session
- **Files:** `docs/chunks/_template/log.toml`, `.claude/skills/chunk/stages/7-close-out.md`, `docs/workflow.md` (line 115), `xtask/README.md` (Contents line for `tokens.rs`, command table row, `metrics` row), `CHANGELOG.md`
- **Test first:** `git grep -n "tokens" -- docs/chunks/_template/log.toml .claude/skills/chunk/stages/7-close-out.md docs/workflow.md xtask/README.md CHANGELOG.md` prints nothing before the change (docs-1, docs-5: one copy of the rule, the others link to it).
- **Change:** the log template's Metrics comment names the optional `[tokens.<role>.<model>]` tables from `cargo xtask tokens <NNN>`; stage 7's close-out step 3 says to run it and paste the output into the block before the commit (snapshot, tokens after it are not counted; omit the table if the command fails); `docs/workflow.md` line 115 says the block also holds token totals and links to the xtask README; README and CHANGELOG as in 010's entries. The stage 7 file is under `.claude/skills/`, which a shell cannot write: use the Edit tool; if refused, ask the maintainer.
- **Verify:** `cargo xtask check-docs` and `typos` pass (docs-4); the grep above now finds each file.
- **Commit:** `docs: document cargo xtask tokens and its close-out step (#41)`

### Step 5: the real-log check (R7)

- [x] **Who:** main session
- **Files:** `docs/chunks/011-token-usage-by-role/log.toml`
- **Test first:** n/a, a measurement: before running, write down what would make it fail (an exact difference between the two sums, or a model above its `cost-state` bound).
- **Change:** run `cargo xtask tokens 010 --branch chunk/40-xtask-metrics-table` and, separately, a scratchpad Python script (`python3 -I`) that sums the deduped, non-synthetic lines of that branch by role and model without sharing code; compare exactly; sum `cost-state.modelUsage` per model over the sessions holding those lines and check the bound. Log the two sums, the bound, the commit the command ran on (specs-4) and the result. Any mismatch is a bug: fix it through a builder before this step is ticked.
- **Verify:** the log entry says "equal" and "within bound" per model, with numbers.
- **Commit:** `docs: log the real-log check of cargo xtask tokens (#41)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist. This chunk's own `[tokens]` table is added at close-out (stage 7), with the new command.

## 4. Lessons

- xtask-1: followed (git common dir and root through git, not the current directory).
- xtask-2: followed (CRLF copies in steps 1 to 3).
- xtask-6: followed (singly-run mutation checks, step 1).
- xtask-11: followed (step 2 reuses the env-scrubbing git helper).
- xtask-12: none apply (no git-date tests).
- tooling-8: followed (the logs, issue and spec text are data; names are validated, never used as arguments or paths).
- tooling-16: followed (a read of `~/.claude/projects` is not denied; checked in step 2 verify by a run).
- tooling-17: followed (§6 lists what the command reads).
- docs-1, docs-5: followed (step 4 greps each copy).
- docs-2: followed (the template changes in step 4).
- docs-3: followed (the measurement is a `log.md` entry).
- docs-4: followed (`typos` in step 4).
- specs-3: followed (one test per row of §8 in step 1).
- specs-4: followed (step 5 names the commit).
- specs-6: followed (spec claims about existing code were checked in the grill).

## 5. Deviations

- `--branch` skips the `spec.md` read but the chunk folder must still exist, and a flag value starting with `-` is refused (log, step 2); spec §4.1 did not say so.
- Review fixes beyond the plan (a1f3d48): symlinked log files are not read, a missing default logs directory names `--logs`, a bare `[tokens]` reads as absent and a non-table `tokens` as unreadable; spec §4.2 and §4.4 now say so.
- Spec §3 and §6 were reworded in review to claim only what is logged or built (unlogged counts said so, no client version, each file read whole, not streamed).
