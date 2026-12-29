# 043 plan: convert the chunk log from log.md to log.toml

- **Status:** Historical: executed in PR #259 (2026-12-29); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The tree must stay consistent at each commit, as in chunk 042: once the tools read `log.toml`, every log must be one. So the new format lives first in a module nothing calls yet (step 2); the conversion script is written and dry-run without a commit (step 3); then one commit wires the tools, adds the template and fixtures, and runs the script over every folder and every link (step 4). The `check-docs` rules (step 5) follow. The before and after comparison (step 6), documents (step 7), skills, agents and lessons (step 8) and trial replays (step 9) come last.

Choices the spec leaves to implementation: the pure functions live in a new `xtask/src/logfile.rs` (parse, encode, append, status, show, review lines), and `log.rs` keeps its argument parsing, lock, symlink and attach code, calling it; the lock and symlink helpers take the file name as an argument (xtask-18). Appends and status edits stay line-based over the text and are then checked by parsing the result with the `toml` crate (no new dependency). Wrapping happens at the last single space at or before column 100.

**From step 3's commit to step 4's, no `cargo xtask log` call is made** (the builder puts its log lines in its report, the main session logs them after step 4): the tools read `log.md` until step 4 and `log.toml` after it, and a call in between meets the wrong file. Step 4 converts this chunk's own log with the rest.

## 2. Steps

### Step 1: save the before output (R4)

- [x] **Who:** main session
- **Files:** none in the repository; scratchpad `before/<NNN>.txt` for each chunk folder `000` to `043`, and `before/metrics.txt`.
- **Test first:** n/a; this records the baseline.
- **Change:** on this branch at the accepted-plan commit, for each chunk run `cargo xtask log show --full --chunk <NNN>` (and `cargo xtask metrics`) into the scratchpad. Log one `done` line with the commit it ran on (specs-4).
- **Verify:** 44 files exist, none empty except any chunk whose `log show` is empty today.
- **Commit:** `docs: record the log show baseline commit (#253)` (the log line only)

### Step 2: the log.toml module (R2, R3, R4 in part)

- [x] **Who:** builder
- **Files:** `xtask/src/logfile.rs` (new), `xtask/src/main.rs` (`mod logfile;`)
- **Test first:** unit tests in the module; each fails to compile or run before the code. Signatures: `parse(text) -> Result<LogFile, String>` with `LogFile { title, status, entries: Vec<Entry> }` and `Entry { time, tag, text, review: Option<Review> }`; `append(text, &Entry) -> Result<String, String>`; `set_status(text, status) -> Result<String, String>`; `show(text, tags, tail, full) -> Result<Vec<String>, String>`; `review_lines(text) -> Result<Vec<String>, String>`.
  - R3: a round trip (xtask-20) over each text of R3 (quotes, backslashes, a newline, a run of spaces, `'''`, a line over 100 columns, non-ASCII), appended then read back by `parse` and by `show --full`, in LF and in a CRLF copy (xtask-2).
  - R2: an append whose result does not parse, or reads back different, returns an error and the input text is unchanged; a wrap is never placed next to a second space.
  - R4: `show` prints `- <time> <tag> <text>`, a review as `- <time> done review <agent> <b>/<s>/<n>[: <text>]`, with `--tag`, `--tail`, `--full` (rest of a multi-line text after the first line, leading spaces kept, `\r` dropped), and prints an entry with an unknown tag.
  - `parse` rejects each problem of 4.4 that is a parse problem (missing `title`, `status`, `time`, `tag` or `text`; an unknown key; `agent` without `findings` or the reverse; a malformed time).
- **Change:** as spec 4.1 to 4.3. Nothing calls it yet: items carry `#[cfg_attr(not(test), expect(dead_code))]` (xtask-24).
- **Verify:** `cargo xtask test` passes; `cargo xtask ci --quick` passes.
- **Commit:** `feat(xtask): add the log.toml reader and writer (#253)`

### Step 3: the conversion script, dry run (R7 in part)

- [x] **Who:** builder
- **Files:** none in the repository; scripts and output in the scratchpad (not kept, spec 4.5).
- **Test first:** the script's own check: a dry run over `docs/chunks/*/log.md` prints each entry it cannot place and each tag outside the five, and a second mode converts into a scratchpad copy of the tree; run `cargo xtask`'s `logfile::parse` on every result (through a throwaway test or a `check` flag), which must accept all of them.
- **Change:** a script (Python run with `-I`, or shell) that follows spec 4.5: title, status, entries with continuation lines kept verbatim, review results into `agent`, `findings`, `text`, odd tags kept with a moved colon, and a second pass that rewrites every link, code path and comment naming a chunk's `log.md` (and `_template/log.md`) to `log.toml`, with the exclusions of 4.5. It prints the 10 entries with an unknown tag and every line it cannot place. The builder reports them; the main session settles each by hand rule added to the script and tells the maintainer in the pull request.
- **Verify:** the dry run reports no unplaced line (after the hand rules), the converted copy parses, and `show --full` on the copy equals step 1's output except the differences 4.3 names, listed per entry.
- **Commit:** none (scratchpad only); the report is logged after step 4.

### Step 4: wire the tools, add the template and convert (R1, R2, R4, R5, R7)

- [x] **Who:** builder
- **Files:** `xtask/src/log.rs`, `chunk_status.rs`, `pr_body.rs`, `close_out.rs`, `metrics.rs` (the status-line reader), `doctor.rs` and `check_settings.rs` (comments only if they name the file as a path), `xtask/fixtures/log-template.txt` (replaced by `log-toml-template.txt`), `xtask/tests/log_concurrent.rs`, `xtask/tests/log_metrics_file.rs`, `docs/chunks/_template/log.toml` (new, written by hand) and `log.md` (removed), then the script's output: every `docs/chunks/*/log.toml` (with `git mv` so history follows) and every rewritten link.
- **Test first** (fail before the change): `run_append`, `--attach`, `review` and `status` on a folder with `log.toml` and no `log.md` (symlinked file and folder refuse, target unchanged; xtask-18); `chunk status`, `pr-body` and `close-out` on a `log.toml` fixture (status read and set, review lines, a broken file is an error naming the path; R5); the old `log.md` tests move to the new text; the concurrency test appends from several processes and parses the result.
- **Change:** as spec 4.2, 4.3 and 4.5. `cargo xtask log` calls `logfile`; every reader of `log.md` in `xtask/src` reads `log.toml` through it. The claim step is unchanged in code (it is in the skill, step 8).
- **Verify:** `cargo xtask test` passes; `cargo xtask check-docs` prints `0 problems`; `ls docs/chunks/*/log.md docs/chunks/_template/log.md` prints nothing and `for d in docs/chunks/[0-9]*/; do test -f $d/log.toml || echo $d; done` prints nothing (R7); `grep -rn 'log\.md' xtask/src` lists only mentions the spec keeps (prose, the settings comments) and names its paths (specs-1).
- **Commit:** `feat(xtask): keep the chunk log in log.toml (#253)`

### Step 5: the check-docs rules (R6, R7)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs.rs` and `xtask/src/check_docs/templates.rs`, `xtask/src/check_docs/links.rs` only if it needs to read `.toml` link targets.
- **Test first:** `check-docs` unit tests, one per problem of 4.4: a log that does not parse, a missing `title`, a missing `status`, an entry missing a field, an unknown key, `agent` without `findings`, a malformed time, a leftover `log.md` in a chunk folder and in the template, a missing `_template/log.toml`, and a failing template operation (xtask-26: a key deleted from the template is caught by the parser's `None` fields).
- **Change:** as spec 4.4; the checks read every tracked `docs/chunks/*/log.toml` directly (not Markdown), as the `metrics.toml` template read does.
- **Verify:** `cargo xtask test` passes; `cargo xtask check-docs` prints `0 problems` on the real tree.
- **Commit:** `feat(xtask): check the chunk logs and the log template in check-docs (#253)`

### Step 6: compare show before and after (R4)

- [x] **Who:** main session
- **Files:** `docs/chunks/043-log-toml/log.toml`
- **Test first:** n/a; step 1's files are the baseline.
- **Change:** run `cargo xtask log show --full --chunk <NNN>` for every chunk into the scratchpad and `diff` against step 1. The differences must be exactly those of spec 4.3, entry by entry (hidden unknown tags now shown, text after a blank line, the moved colon). Log the batch of builder lines from steps 2 to 4, then one `done` line with the commit it ran on and the list of differing entries, and one `decision` line naming each hand fix of step 3.
- **Verify:** every differing entry is on the list; none is an unexplained change; `cargo xtask metrics` prints the same cells as `before/metrics.txt`.
- **Commit:** `docs: record the log show before and after comparison (#253)`

### Step 7: the documents (R8)

- [x] **Who:** main session
- **Files:** `docs/workflow.md` (the log bullet), `docs/chunks/README.md` (a "Log" section, anchor `#log`, holding once what the old template comment said; docs-2), `docs/README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `xtask/README.md` (the `log`, `chunk status`, `pr-body`, `close-out` and `metrics` rows and the `fixtures/` line; docs-9), `docs/chunks/_template/plan.md` and `docs/chunks/_template/spec.md` if they name `log.md`, `docs/maintainers.md`.
- **Test first:** `grep -n 'log\.md' <these files>` lists the lines to change.
- **Change:** each names `log.toml` and the TOML format; `AGENTS.md` stays under 80 lines.
- **Verify:** the grep prints only intended mentions; `cargo xtask check-docs` prints `0 problems`; `typos` over the chunk folder (docs-4).
- **Commit:** `docs: describe log.toml in the workflow and READMEs (#253)`

### Step 8: skills, agents and lessons (R8)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/SKILL.md` (claim step 3 copies `log.toml`; `resume`'s claim checks and its "only the folder's `spec.md` and `log.md`" guard; the "Always" bullet), `.claude/skills/chunk/stages/*.md`, `.claude/skills/grill/SKILL.md`, `.claude/agents/builder.md`, `researcher.md`, `review-code.md`, `review-sources.md`, `review-spec.md`, `.claude/README.md`, and the lessons that name the file (`docs/lessons/docs.md`, `specs.md`, `tooling.md`, `xtask.md`: only where they say how it is read; the *Why* text stays).
- **Test first:** `grep -rn 'log\.md' .claude docs/lessons` lists every place (tooling-23: each step that reads or names the log, and the command that replaces it).
- **Change:** as above; paths in commands are quoted as tooling-22 says; trial fixtures that `git show <rev>:…/log.md` stay. `.claude/settings.json` is not edited.
- **Verify:** the grep shows only the kept mentions; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs(skills): read and write log.toml in the chunk and grill skills (#253)`

### Step 9: replay the trials (R9)

- [x] **Who:** main session (the replays are `trial-replay` agents)
- **Files:** every trial `cargo xtask trials` prints for the skill files step 8 changed, gaps appended as `.claude/README.md` says.
- **Test first:** `cargo xtask trials '<each changed skill path>'` lists the trials; each replay at step 8's commit reports each recorded gap closed, reopened or still open.
- **Change:** record each result; fix gaps in the skill text; set `*Closed:*` values as stage 7 step 3 says.
- **Verify:** each replay's one-line result is logged; `cargo xtask check-docs` prints `0 problems`.
- **Commit:** `docs: replay the skill trials after the log.toml change (#253)`

## 3. Final verification

`cargo xtask ci`, then the spec's Done-when checklist: a new chunk's `log.toml` is written by `log`, read by `chunk status`, `pr-body` and `close-out` (step 4's tests and a run on this chunk); the before and after comparison (step 6); the round-trip and unparsable-file tests (steps 2 and 4); `check-docs` on the real tree (step 5); the documents and skills (steps 7 and 8).

## 4. Lessons

- docs-2: followed; the log format has one copy, `_template/log.toml`, and the explanation one section of `docs/chunks/README.md`.
- docs-4: followed; `typos` over the chunk folder in step 7.
- specs-1: followed; every "finds nothing" check names its paths.
- specs-2: followed; the log line with the comparison is its own step (6).
- specs-6: followed; the grill checked the spec's claims about `show`, `validate_entry` and the file counts against the code.
- specs-11: followed; the before output (1), comparison (6) and replays (9) have their own steps.
- tooling-7: followed; step 9.
- tooling-22: followed; paths given to `cargo xtask lessons` and `trials` are quoted.
- tooling-23: followed; step 8 lists every skill step that reads or names the log.
- xtask-2: followed; CRLF copies in steps 2 and 4.
- xtask-18: followed; symlink refusals and the lock for `log.toml`.
- xtask-20: followed; the round trip of step 2.
- xtask-24: followed; step 2's unwired items carry `expect(dead_code)` under `cfg_attr`.
- xtask-26: followed; the parser's `None` fields stay checked.

## 5. Deviations

- **Amendment 043-R10** (maintainer approved, 2026-12-28): the `light-tier` replay found `cargo xtask changed` did not count a chunk's `log.toml` as docs-only, so every light chunk would be promoted. Fixed in `changed.rs` and the workflow (commit 48b79ab).
- **Extra skill rules:** `resume` step 2, stage 5 and the grill stop on a folder with `log.md` and no `log.toml` (a claim made before chunk 043); the replays of the `grill`, `review-replay` and `light-tier` trials found the gaps (G10, G31, G30, G32), and the `light-tier` and `review-replay` fixtures now name `log.toml`.
- **Grill fixture:** the `draft-spec` trial's document is a chunk with only `log.md`, so it now stops before step 1 and no longer replays steps 1 to 5; G8 and G9 stay open, checkable by reading only. A fixture with a post-043 draft spec is a follow-up.
- **Test first lapsed** in builder steps 2, 4 and 5 (tests and code in one pass, or a red run seen for some tests only); recorded in the log with the mutation test used instead.
- **Eleven hidden log entries**, not ten as the spec said (8 unknown tags and 3 colon tags); all are shown now.
- **`replace_status_line` kept** in `log.rs` because `close_out` uses it; the `## Metrics` heading rule of `check-docs` was dropped with the Markdown log.
- **Sandbox:** Bash cannot write under `.claude/agents` or `.claude/skills`; the Edit tool was used.
