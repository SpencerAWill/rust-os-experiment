# 007 plan: A lesson that recurs becomes a check

- **Status:** Historical: executed in PR #57 (2026-12-05); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

The check goes first, so the backfill is validated by it when it lands. The field parsing lives in a new submodule, so that `frontmatter.rs` (449 lines) does not grow further. `check_lesson` calls it once per lesson bullet, after the existing field checks. The follow-up issues are opened before the backfill, so their numbers are real. The process text (stage 6, workflow, `/lessons-refresh`) comes last, and a trial of the changed stage 6 is its own step (lessons tooling-7 and specs-2).

## 2. Steps

### Step 1: Check the recurrence fields (R2)

- [x] **Who:** builder
- **Files:** `xtask/src/check_docs/recurrence.rs` (new), `xtask/src/check_docs.rs` (`mod recurrence;`), `xtask/src/check_docs/frontmatter.rs` (one call in `check_lesson`'s item loop).
- **Signature:** `pub(super) fn check(path: &str, line: usize, name: &str, source: &str, files: &BTreeSet<String>) -> Vec<Problem>`. `name` is the label `check_lesson` already builds (`` `demo-1` `` or `this lesson`); `source` is the bullet's text.
- **Test first:** in `recurrence.rs`'s `mod tests`, a `fixture` whose files include `docs/chunks/003-a/spec.md`, `docs/chunks/004-b/spec.md` and `xtask/src/a.rs`. One accepting test with all valid forms: `*Recurred:* 003, #12 · *Enforced by:* `xtask/src/a.rs``, and separately a `*Not enforced:* not yet; follow-up #5`. Then one rejecting test per §4.2 case 1 to 9, each input broken in that case only, asserting exactly one problem and its fragment (lesson xtask-6). Include `0031`, `03` and `#012` (case 2), `005` with no folder (case 3), `003, 003` (case 4), a bare unquoted path and a missing path (case 5), `not yet, see later` (case 9). Add a marker quoted in *Why:* before `*From:*`, which produces nothing, and a CRLF copy of the accepting input (lesson xtask-2). Run `cargo xtask test` with `check` returning an empty `Vec`; every rejecting test fails on its count assertion.
- **Change:** implement §4.2. Messages follow `check_lesson`'s style: `lesson <name> ...; <fix>`.
- **Verify:** `cargo xtask test` passes; `cargo xtask check-docs` passes on the unchanged lesson files (none carry the fields yet). Check one test against one mutation, such as dropping case 8's count condition (lesson xtask-6), and log the result.
- **Commit:** `feat(xtask): check lessons' recurrence and enforcement fields (#33)`

### Step 2: Format and backfill (R1, R3, R5)

- [x] **Who:** main session
- **Files:** `docs/lessons/README.md` (Format block and the bullet after it), `docs/lessons/specs.md`, `docs/lessons/xtask.md`, `docs/lessons/tooling.md`, `docs/lessons/docs.md`.
- **Before the edit:** open three Inbox issues, "Enforce lesson specs-4", "Enforce lesson xtask-6" and "Enforce lesson tooling-7", with the Definition of Ready headings, each with the `ai-assisted` label, and log their numbers.
- **Test first:** add `*Recurred:* 003, 004` to xtask-6 alone, with no enforcement field. `cargo xtask check-docs` fails with case 8.
- **Change:** the §4.1 format in the README, with the lesson's place in the format line and one bullet defining a recurrence and the three fields. Edit only those lines, not the rest of the file. Then backfill §4.4's table, one bullet at a time, with *Confirmed:* left alone.
- **Verify:** `cargo xtask check-docs` passes; `git grep -n 'Recurred:' docs/lessons/` shows exactly §4.4's eight lessons and entries (plus the README's format line); the output is logged with the commit hash (lesson specs-4).
- **Commit:** `docs: add the recurrence fields and backfill them (#33)`

### Step 3: Stage 6, workflow and lessons-refresh (R4, R6)

- [x] **Who:** main session
- **Files:** `.claude/skills/chunk/stages/6-compound.md` (step 2 and "Trace each finding"), `docs/workflow.md` (the "Traced" bullet under Lessons), `.claude/skills/lessons-refresh/SKILL.md` (one line).
- **Test first:** `git grep -n 'Recurred' .claude/skills/ docs/workflow.md` prints nothing.
- **Change:** §4.3: the overlap case; the trace target `recurred: <ID>`; the second-recurrence rule; the rule for re-recurrence. In the workflow, one clause linking to stage 6 (lesson docs-1). In lessons-refresh: merging two lessons merges their `*Recurred:*`, and *Keep*/*Edit* check that an `*Enforced by:*` path still catches the mistake.
- **Verify:** the grep finds the new text in all three files; `cargo xtask check-docs` passes.
- **Commit:** `docs: record recurrences and enforce at the second in stage 6 (#33)`

### Step 4: Trial the changed stage 6 (R4)

- [x] **Who:** main session dispatches a fresh general-purpose agent (lesson tooling-7)
- **Files:** `log.md` only.
- **Test first:** n/a; the trial is the evidence.
- **Change:** the agent gets the stage 6 file, `docs/lessons/README.md` and nothing narrower. It follows stage 6 read-only against a constructed case: three findings, one of them traced to xtask-6 (now at two recurrences with `*Not enforced:*`), one to a lesson with one recurrence, and one `lesson?` line that adds a new point to an existing lesson. It reports, for each, the edits it would make and anything it had to guess. Gaps are fixed in the stage 6 text (step 3's files) and the trial is re-run with a fresh agent.
- **Verify:** the last trial reports no guess, and `log.md` holds the trial's result and the commit it ran on.
- **Commit:** `docs: log the stage 6 trial (#33)` (plus a `fix:` commit for any gaps)

## 3. Final verification

`cargo xtask ci` on the last commit, logged with its hash; the spec's §9 checklist.

## 4. Lessons

- **docs-1:** followed: the workflow links to stage 6 for the rule and does not copy it; the README holds the only copy of the format.
- **docs-2:** followed: the fields' format is in the lesson format block of `docs/lessons/README.md`, the template lessons are copied from.
- **docs-4:** followed: `typos` over the chunk folder before the full `ci`.
- **docs-5:** followed: step 2's grep is over `git grep`, all tracked files.
- **specs-4:** followed: each logged check names its commit.
- **specs-6:** followed: spec claims about `check_lesson` were checked against the code in the grill.
- **tooling-7:** followed: step 4.
- **xtask-1:** n/a, because no new command reads the repository root; `check-docs` already does.
- **xtask-2:** followed: a CRLF test in step 1.
- **xtask-6:** followed: one input per case, inputs where a naive parse disagrees, and a mutation check.

## 5. Deviations

- **Step 4:** three trials, not "until the last reports no guess". Trials 1 and 2 found gaps, fixed in 2372cb7 and f080501; trial 3 reached the intended outcome on all three items, and its remaining guesses are judgment calls (recurrence or new point where two lessons partly cover a mistake). Its two wording gaps were fixed without a fourth trial ([log.toml](log.toml)).
- **Step 4 commits:** trial 3's one-line fix to `6-compound.md` went into f24fb7c, labelled `docs: log the stage 6 trial`, not a `fix:` commit of its own.
- **Amendment of 2026-12-05 (review round 1):** the recurrence definition, case 9's letter case and a new case 10 ([spec](spec.md) §4.1, §4.2, §4.4); tooling-15's backfilled 004 dropped; §4.4 now holds seven lessons, not step 2's eight.
- **Second amendment of 2026-12-05 (review round 2):** docs-3's 005 counted, with follow-up #56, a fourth issue opened in that triage before docs-3 was edited (8506c6f), not in step 2.
- **Step 4 after review:** trials 4 and 5 re-ran the trial on the stage 6 text changed by review fixes (lesson tooling-7); trial 5's two clause fixes were not trialled again, as with trial 3 ([log.toml](log.toml)).
