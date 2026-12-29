# 029 plan: Enforce conventional commits

- **Status:** Historical: executed in PR #172 (2026-12-19); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

One new module, `xtask/src/check_commits.rs`, holds the grammar (`parse_subject`, `parse_title`) and the command that reads a git range. The workflow and the documents only call it. Git runs through `metrics::repository_root` and `metrics::git_command` (root found by git, environment scrubbed; lessons xtask-1, xtask-11). Steps 1 and 2 are code and go to a `builder`; 3 and 4 are configuration and documents, done by the main session; 5 runs after the pull request opens.

Choices the spec leaves open:

- `Reason` is an enum with one variant per rejection; its `Display` text is what the command prints after the quoted offender.
- Output is escaped with Rust's `Debug` form of `str`. Lesson xtask-10 asks for control and format characters to be escaped; `Debug` does that, and the `escape_debug` caveat in the lesson is about text pasted into shell commands, which this output never is. The tests include a bidirectional override (U+202E) and a zero-width space to prove it.
- The command reads commit subjects with `git log --no-merges --format=%s%x00 <range>` (NUL-separated, so a subject cannot hide a second one) and the range with the same helper.

## 2. Steps

### Step 1: the grammar (R1, R1a, R3)

- [x] **Who:** builder
- **Files:** `xtask/src/check_commits.rs` (new, `mod check_commits;` in `xtask/src/main.rs`)
- **Test first:** in the module's `tests`, a table of `(input, number_optional, expected)`. One row per reason in spec §8 R1 (no type, unknown type, uppercase type, bad scope, missing space after the colon, empty description, padded description, no number, non-digit number, number not last, `fixup!`, `squash!`, `Revert "x"` as a subject), and one per accepted shape (each of the eight types, a scope, `!`, `(#<m>)` inside the description, a hyphenated scope). Rows where a naive parse and the specified one disagree: `feat: a (#1) b` (number not last), `feat: fix (#1) (#2)` (description with its own number). Each row asserts the parsed fields or the exact `Reason` variant. Title rows: `Revert "feat: x (#1)"` with and without ` (#2)`, `Revert ""` rejected. Expected failure before the code: the module does not compile (no `parse_subject`); after stubbing with `todo!()`, every row fails.
- **Change:** `Subject`, `Title`, `Reason`, `parse_subject(text, number_optional)`, `parse_title(text, number_optional)` as in spec §4.1. No regex crate: `xtask` has none, and `deny` would need a new dependency to be checked; parse by splitting.
- **Verify:** `cargo xtask test` ends green; `cargo xtask clippy` is clean.
- **Commit:** `feat(xtask): parse conventional commit subjects and titles (#162)`

### Step 2: the command, its wiring and its tests (R2, R4, R5)

- [x] **Who:** builder
- **Files:** `xtask/src/check_commits.rs`, `xtask/src/main.rs`
- **Test first:** tests that build a temporary git repository with `metrics::git_command` and clear git's environment (xtask-11; a test asks `git rev-parse --local-env-vars` for the list): a bad subject on a branch is found and named; a merge commit with a bad subject is skipped; an empty range passes; an unknown range base fails and does not pass by checking nothing; an unset or empty `--title-env` variable fails; a title with a newline fails; with `--number-optional` the same missing-number subject passes and a bad type still fails (R3); a subject containing `::error::`, U+202E and a zero-width space is printed quoted and escaped (R4). In `main.rs`: the parse test for the new flags, and `ci_steps_are_the_ported_set` and `check_unsafe_follows_check_docs_in_the_full_run_only` updated so `CheckCommits` comes directly after `CheckUnsafe` in the full run, and `ci_steps(true)` stays without it (R5). Each fails before the change because `Command::CheckCommits` does not exist.
- **Change:** `run(args)`, the range default (`origin/main..HEAD`, then `main..HEAD`, else an error), `--range`, `--title-env`, `--number-optional`, `Command::CheckCommits`, the usage string, the `ci_steps` entry. Round-trip (lesson xtask-20): a test that takes every accepted subject of step 1's table through `git commit` and back through `git log` and checks it still parses.
- **Verify:** `cargo xtask test` green. Then run the command over real subjects: `cargo xtask check-commits --range "$(git rev-list --max-parents=0 origin/main)..origin/main"`, `main`'s history without its root commit. The merge commit is skipped, so the issue's two non-conforming subjects are both out of scope and it should print nothing and exit 0; any subject it names is a bug in the grammar or a real miss, and goes to `log.md`. Record the output there with the commit it ran on (specs-4).
- **Commit:** `feat(xtask): add check-commits and run it in ci (#162)`

### Step 3: workflow, Dependabot and required check (R6, spec §4.3 and §4.4)

- [x] **Who:** main session
- **Files:** `.github/workflows/commits.yml` (new), `.github/dependabot.yml`, `infra/github/index.ts`
- **Test first:** `cargo xtask check-workflows` on the new workflow before it is complete (no `permissions:`, an unpinned action) must fail for that reason; then it is completed. The `requiredChecks` entry is added only after the workflow exists, so the list never names a check that cannot report.
- **Change:** `commits.yml` as in §4.3, with the checkout and cache actions at the same pins as `ci.yml`, `RANGE`, `PR_TITLE` and `PR_AUTHOR` in `env:`, and two `run:` steps selected by `if: env.PR_AUTHOR != 'dependabot[bot]'` and `==`, the second adding `--number-optional`. `dependabot.yml`: `commit-message: prefix: "chore(deps)"` under each of the three ecosystems. `index.ts`: `"commits"` in `requiredChecks`, and the comment above it updated.
- **Verify:** `cargo xtask check-workflows` and `cargo xtask check-settings` pass; `grep -n '"commits"' infra/github/index.ts` prints one line; `grep -c 'github.event' .github/workflows/commits.yml` shows every `${{ ... }}` is on an `env:` line (`grep -n 'run:' -A3` reads no expression); `cd infra/github && npx tsc --noEmit` is run if the toolchain is installed, otherwise said to be unverified.
- **Commit:** `ci: check conventional commit subjects and titles on pull requests (#162)`

### Step 4: documents (R7)

- [x] **Who:** main session
- **Files:** `CONTRIBUTING.md`, `xtask/README.md`, `infra/github/README.md`, `CHANGELOG.md`
- **Test first:** `grep -r check-commits CONTRIBUTING.md xtask/README.md infra/github/README.md CHANGELOG.md` prints no file before the change (specs-1: it names its paths).
- **Change:** a "What CI enforces" bullet naming `check-commits` and the `commits` required check; the command's row in `xtask/README.md` saying what it reads (the range's subjects and one environment variable) and the new file in Contents (docs-9); the required-checks list and the `pulumi up` note in `infra/github/README.md`; a CHANGELOG entry `029 (#162): ...` in the file's style.
- **Verify:** the grep above lists all four files; `cargo xtask check-docs` and `cargo xtask typos` report no problems.
- **Commit:** `docs: name the commits check in the contributor and tool docs (#162)`

### Step 5: the live run (R6 live, run in stage 7)

- [x] **Who:** main session, after the pull request is open
- **Files:** `log.md` (the run ids); the spec's done-when items, ticked by the close-out commit
- **Test first:** the failing run is the test: edit the pull request's title to one that does not conform (`update the thing`).
- **Change:** none to code. Edit the title back to the conforming title.
- **Verify:** `gh run list --workflow commits.yml --limit 5` shows a failed run after the bad title and a passing one after the restore; log both run ids and the head commit.
- **Commit:** none of its own; the evidence is in the close-out commit and the log.

## 3. Final verification

`cargo xtask ci` passes, and the spec's Done-when list is ticked with evidence (step 5's rows after the pull request is open). The Dependabot prefix is stated as unverified until the next Dependabot pull request.

## 4. Lessons

- xtask-1: followed (root and git from `metrics`).
- xtask-2: deviated: the command reads no tracked text files, only git output, so there is no CRLF tree to test against.
- xtask-6: followed (rows where a naive parse and the specified one disagree; each rejection has its own row).
- xtask-10: followed (escaped output; format characters tested).
- xtask-11: followed (git environment cleared in the command and in the tests).
- xtask-20: followed (round-trip test; the existing wording in AGENTS.md and the skills already says "conventional, ending with ` (#N)`", and step 2 runs the parser over `main`'s history).
- specs-1: followed (steps 3 and 4 name their paths).
- specs-3: followed (one test row per rejection reason).
- specs-11: followed (step 5 is its own step, run in stage 7).
- ci-2: followed (job and step timeouts in `commits.yml`).
- docs-9: followed (the command row in step 4 says what it reads).
- tooling-8: followed (the title is data: `env:` only, matched, escaped).
- infra-1: n/a: the change adds a required check name, not a resource other data points at.

## 5. Deviations

Step 2: the real-history verify printed one subject, not nothing. `d814fe0` (`Merge pull request #1 from SpencerAWill/m0.0-foundations`) has one parent, so `--no-merges` does not skip it; it is one of the issue's two non-conforming subjects. Run on `origin/main` = `151ce32`: `bfb5f5c..origin/main` exits 1 naming `d814fe0`; `d814fe0..origin/main` exits 0 and prints nothing. The grammar is right; the plan's range was wrong. The builder wrote tests and code together and made up for it with a mutation run (dropping `--no-merges` and the escaping failed four tests).

Review round 1: the code also rejects a number that overflows `u64` (`Reason::NumberTooLarge`; §4.1 says "one or more digits" and types `issue` as `u64`) and refuses a `--range` that is empty or starts with `-` (§4.2 is silent); both are hardening and stand. Spec §8 R5 says the `ci` output names `check-commits`; the step prints nothing on success, so the evidence is the `ci_steps` test and the step's presence in the list, not a line of output.
