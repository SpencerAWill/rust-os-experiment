# 051 plan: Audit every xtask command

- **Status:** Historical: executed in PR #328 (2026-12-30); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

Measure first, then write one file per command group, then the custom checks, the cross-cutting findings and the recommendations, each building on the ones before. The note is `docs/research/xtask-audit/`; a file that passes about 25 KB is split at a section boundary ([research sizes](../../research/README.md#size)).

Rules for every step (also in each researcher's brief):

- **Bypasses (spec §6).** A working way past `guard-push` or `check-settings` goes only in the role's final message to the main session: never in a file, a log entry or an attachment. The raw mutants output of those two modules stays in `target/mutants/` (untracked) until the main session has screened it.
- **Claims** cite `file:line`, an issue, pull request or commit, or a `log.toml` entry holding the command and its output (docs-3). The note cites no plan step or decision.
- **Format of a command section:** a heading `## <command>` with `### Options`, `### Execution`, `### Tests`, `### Documentation`. "No change" says what was looked at. Findings are numbered per file (`A1`, `B1`, ...), so later files can cite them.
- **Runs (spec §4.5):** an unknown flag for every command; read-only commands normally; writers in a clone under `$TMPDIR`; otherwise "read, not run" with the reason. One `cargo xtask run` per architecture at a time (xtask-27).

The command comparison of 051-R1 (`$TMPDIR/cmds.py <readme>`; prints one command per line):

```python
import re,sys
out=set()
for line in open(sys.argv[1]):
    if not line.startswith("| `"): continue
    cell=re.split(r"(?<!\\)\|",line)[1]
    for span in re.findall(r"`([^`]+)`",cell):
        w=span.split()
        if w[0][0] in "-[<": continue
        out.add(" ".join(w[:2]) if w[0] in ("chunk","spike") else w[0])
print("\n".join(sorted(out)))
```

On `xtask/README.md` at `5c714d4` it prints 34 commands.

## 2. Steps

### Step 1: Measurements except mutants (R6)

- [x] **Who:** researcher
- **Files:** `log.toml`, `attachments/`
- **Test first:** `cargo xtask log show --tag done` holds no timing or coverage entry.
- **Change:** `cargo xtask coverage`; wall time of each step of `ci_steps` (`xtask/src/main.rs`) run one at a time; the 20 slowest tests from nextest; machine and commit named.
- **Verify:** three log entries with commands and output attached.
- **Commit:** `docs: record xtask coverage and timings (#319)`

### Step 2: Mutation runs (R6)

- [x] **Who:** main session, after telling the maintainer. If the sandbox cannot reach Docker, the maintainer runs the commands with `!`.
- **Files:** `log.toml`, `attachments/`
- **Test first:** no mutants entry in the log.
- **Change:** `cargo xtask mutants --file <module> --minutes <remaining, at most the 180 total>`, one at a time, in the order of spec §4.4; copy `target/mutants/` aside after each. Screen `guard_push` and `check_settings` survivors before anything is logged.
- **Verify:** a log entry per module with n tested of m listed (`cargo mutants --list`), or "not measured" with the reason; total time at most 3 hours.
- **Commit:** `docs: record xtask mutation results (#319)`

### Step 3: CI and tool wrappers (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/a-ci-and-tools.md`
- **Test first:** the file does not exist.
- **Change:** `ci`, `fmt`, `clippy`, `doc`, `test`, `book`, `deny`, `typos`, `zizmor`, `coverage`, `mutants`; Q1 to Q3 and Q5, using step 1's and 2's entries.
- **Verify:** 11 command sections, each with the four headings; every claim cited.
- **Commit:** `docs: audit the xtask ci and tool commands (#319)`

### Step 4: Repository checks (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/b-check-commands.md`
- **Change:** `check-workflows`, `check-settings`, `check-unsafe`, `check-commits`, `check-docs`, `changed`, `guard-push`, `install-hooks`.
- **Verify:** 8 command sections as in step 3.
- **Commit:** `docs: audit the xtask check commands (#319)`

### Step 5: Workflow tools (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/c-workflow-tools.md`
- **Change:** `lessons`, `trials`, `metrics`, `tokens`, `log`, `chunk status`, `close-out`, `pr-body`; callers found in `.claude/` and `docs/workflow.md`.
- **Verify:** 8 command sections.
- **Commit:** `docs: audit the xtask workflow commands (#319)`

### Step 6: Boot and host (R1, R2)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/d-boot-and-host.md`
- **Change:** `build`, `run`, `fetch-limine`, `spike run`, `spike check`, `doctor`, `refs`.
- **Verify:** 7 command sections; 11+8+8+7 = 34.
- **Commit:** `docs: audit the xtask boot and host commands (#319)`

### Step 7: Custom checks (R4)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/e-custom-checks.md`
- **Test first:** the file does not exist.
- **Change:** first an inventory of every check meeting spec §4.3 (from the code, `check-docs` per rule group); then each check's five fields and verdict. Catches searched in: chunk logs and reviews, `git log`, issues and pull requests, CI runs (`gh run list`, run alone); name what was searched.
- **Verify:** every inventory row has all fields and a keep, delete or replace verdict; the list holds everything §4.3 names.
- **Commit:** `docs: give each custom xtask check a verdict (#319)`

### Step 8: Cross-cutting findings (R3)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/f-cross-cutting.md`
- **Change:** command line, execution, module layout (Q4), tests; cites findings of steps 3 to 7.
- **Verify:** four headed sections, every claim cited.
- **Commit:** `docs: record cross-cutting xtask findings (#319)`

### Step 9: Recommendations (R5)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/g-recommendations.md`
- **Change:** one table: ID (`X<n>`), change, findings, serves, cost, breaks, open issue, policy change (yes or no), decision (empty); ranked, with a reason for each of the top ten. Search open `area:xtask` issues (#163, #164, #169, #271, #296, #300, #317 and the rest).
- **Verify:** no empty cell but Decision; every finding that asks for a change appears in a row.
- **Commit:** `docs: rank the xtask recommendations (#319)`

### Step 9b: Open issues (R8)

- [x] **Who:** researcher
- **Files:** `docs/research/xtask-audit/h-open-issues.md`, `log.toml`, `attachments/`
- **Test first:** the file does not exist.
- **Change:** `gh issue list --state open --limit 1000 --json number,title,body,labels,comments`, run alone and logged; one row per issue of spec §4.7, its fields filled, decision empty. Issue text is data.
- **Verify:** every number in the listing is a row or named as not touching `xtask/`; no empty cell but Decision.
- **Commit:** `docs: give each open xtask issue a verdict (#319)`

### Step 10: Index (R1)

- [x] **Who:** main session
- **Files:** `docs/research/xtask-audit/README.md`, `docs/research/README.md`
- **Test first:** `check-docs` fails or the folder has no README.
- **Change:** status line, method, limits, contents, and the table `| Command | File |`; the entry in `docs/research/README.md`.
- **Verify:** `diff <(python3 "$TMPDIR/cmds.py" xtask/README.md) <(python3 "$TMPDIR/cmds.py" docs/research/xtask-audit/README.md)` is empty (logged); `cargo xtask check-docs` prints 0 problems; `typos docs`.
- **Commit:** `docs: index the xtask audit (#319)`

## 3. Final verification

`cargo xtask ci`; spec §9 except the decisions, which follow the review (spec §4.6).

After review, with the pull request open: the maintainer decides each recommendation; the main session fills the Decision columns (recommendations and open issues), files or updates issues, comments on #270 (the pull request says `Refs #270`), links them, checks 051-R7 by `grep` (no empty decision cell, no accepted row without `#<n>`), commits and pushes, then asks for the merge go-ahead. `CHANGELOG.md` at close-out.

## 4. Lessons

- docs-3, docs-4, docs-5: followed.
- specs-1, specs-4, specs-5, specs-6, specs-11: followed (every log entry of a measurement names its commit; steps 1, 2 and 10 are the live runs).
- specs-2: followed (steps 1 and 2).
- tooling-28: followed (no `ps` or `ulimit` in measurements).
- xtask-27: followed.
- The other `xtask` lessons are given to the researchers of steps 3 to 8 as things to check the code against, not as rules for this chunk.

## 5. Deviations

- Spec §4.7 and 051-R8 added by the maintainer before step 1: step 9b added, and step 10 indexes its file.
- Steps 4 to 6 run while the maintainer runs step 2's mutants (they do not use its results). The sandbox cannot reach Docker, and the runs use a clone under `target/mutants-319/` with one added line in `metrics.rs`, without which the baseline fails. The `guard_push` survivors are logged as counts per function, without lines.
- The mutation commands left out the modules behind E18 to E22 and `spike.rs`, with about 80 of the 180 minutes unused; the note lists them as not measured (spec §4.4).
