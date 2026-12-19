# 029: Enforce conventional commits

- **Status:** Implemented (PR #172, 2026-12-19)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #162, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 330 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

CONTRIBUTING.md requires conventional commit messages and a conventional pull request title ending with its issue number, but nothing checks either; 2 of the 44 subjects on `main` when #162 was written did not match. This chunk adds `cargo xtask check-commits`, which validates the commit subjects of a range and a pull request title, runs it in `cargo xtask ci`, and adds a `commits` job as a required check on every pull request, including title edits. At the end, a pull request with a non-conforming title fails the `commits` check.

## 2. Goals and non-goals

Goals:

- One grammar for a subject, in one place (`xtask/src/check_commits.rs`), used for commit subjects and the title.
- The check runs locally in `cargo xtask ci` and in a pull request job that re-runs when the title is edited.
- CONTRIBUTING.md "What CI enforces", the xtask README and the infra README name the check.

Non-goals:

- Rewriting history. The range is the branch's own commits; `main`'s history is never checked.
- Changing the type list in CONTRIBUTING.md.
- Changelog, release or breaking-change automation: #170.
- A local `commit-msg` hook (the issue calls it optional; my call: left out, `cargo xtask ci` gives the same answer before the push).
- Checking commit message bodies or trailers.
- A `merge_group` trigger: the repository uses no merge queue. Add it if one is enabled.
- Checking only the title. Squash discards a branch's commits and the title alone decides the subject on `main` (`squashMergeCommitTitle: "PR_TITLE"` in `infra/github/index.ts`), so many projects check only the title. This repository also checks the branch commits (the issue's outcome, and AGENTS.md asks for ` (#N)` on each), at the price that `fixup!`, `squash!` and WIP subjects must be reworded before the push.

## 3. Guide-level explanation

```sh
cargo xtask check-commits                      # origin/main..HEAD, merges skipped
cargo xtask check-commits --range abc..def     # an explicit range
cargo xtask check-commits --title-env PR_TITLE # also the title held in $PR_TITLE
```

A failure names each offending subject and why:

```
commit 1a2b3c4: "Fix the thing": no `type:` prefix
title: "feat: add x": must end with ` (#<issue>)`
```

## 4. Reference-level design

### 4.1 Grammar

A subject (a commit's first line, or the whole title) is accepted if and only if it matches `<type>[(<scope>)][!]: <description> (#<n>)`:

- `<type>` is one of `feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `ci`, `chore` (the list in CONTRIBUTING.md "Commits and pull requests").
- `<scope>` is optional: lowercase letters and digits in groups joined by single `-` (`xtask`, `check-docs`, `deps`).
- `!` is optional, directly before the colon.
- `: ` is a colon and one space.
- `<description>` is non-empty and has no leading or trailing whitespace. My call: no length limit.
- ` (#<n>)` ends the subject: `<n>` is one or more ASCII digits. A description may itself contain `(#<m>)`.

With `--number-optional` the trailing ` (#<n>)` is not required, but is still accepted. Rejected whatever the mode (my call): `fixup!` and `squash!` subjects, any other text before the type, an uppercase type, an empty description.

A **title** (not a commit subject) is also accepted if it is a revert title as GitHub's revert button writes it: `Revert "<text>"`, where `<text>` is non-empty, optionally followed by ` (#<n>)`. A commit subject of that shape is rejected like any other non-conforming one (reword it to a conventional subject).

The grammar is one parser that returns data, so #170 (changelog, breaking-change gate) can reuse it and the tests can assert fields:

- `parse_subject(text: &str, number_optional: bool) -> Result<Subject, Reason>`, with `Subject { commit_type, scope: Option<String>, breaking: bool, description, issue: Option<u64> }` (`issue` is `None` only when `number_optional` and the number is absent) and `Reason` an enum with one variant per rejection and a `Display` message.
- `parse_title(text: &str, number_optional: bool) -> Result<Title, Reason>`, `Title` being `Conventional(Subject)` or `Revert { text, issue: Option<u64> }`.

### 4.2 Command

`check-commits [--range <rev-range>] [--title-env <VAR>] [--number-optional]`:

- The range defaults to `origin/main..HEAD`; if `origin/main` does not exist, `main..HEAD`; if neither, the command fails with a message (it never passes by checking nothing). Merge commits in the range are skipped (`--no-merges`); an empty range passes.
- Git runs from the repository root found with `git rev-parse --show-toplevel`, with git's environment scrubbed, as the other xtask commands do.
- `--title-env <VAR>` reads the title from the environment variable `VAR`. An unset or empty `VAR` is an error. A title is the whole value; a value with a newline is rejected.
- Every offending subject is reported, then the command exits non-zero. Text taken from a commit or title is printed in Rust `Debug` form (quoted, control characters escaped), so it cannot start a workflow command (`::error::`) in the log.
- `ci` runs `check-commits` with its defaults after `check-unsafe`, in the full run only (`ci --quick` stays fmt, clippy and tests).

### 4.3 Workflow `commits`

`.github/workflows/commits.yml`: trigger `pull_request` on `main`, types `opened`, `edited`, `synchronize`, `reopened`; top-level `permissions: contents: read`; `concurrency` group `commits-<pull request number>` with `cancel-in-progress: true`, so a superseded run (an old title) cannot finish after a newer one; one job `commits` on `ubuntu-latest` with `timeout-minutes: 10` (a few times its normal run, so a hung build does not hold the required check open) and `timeout-minutes: 5` on the `rustup show` step, which downloads the toolchain (lesson ci-2; rustup has no retry option, and cargo's own `CARGO_NET_RETRY` default applies to the crate fetch). *(main session's call; no other non-boot job has a timeout, and this one differs because it will be required.)* It checks out with `fetch-depth: 0` and `persist-credentials: false`, builds xtask as the other jobs do (`rustup show`, the rust-cache action at the pin `ci.yml` uses), and runs `cargo xtask check-commits --range "$RANGE" --title-env PR_TITLE`. `RANGE`, `PR_TITLE` and the PR author come from `env:` (`github.event.pull_request.base.sha` and `.head.sha`, `.title`, `.user.login`); no `${{ ... }}` expression is interpolated into a `run:` script. When the PR author is `dependabot[bot]` the step adds `--number-optional`; for anyone else it does not. The job name is the check name `commits`.

### 4.4 Dependabot

`.github/dependabot.yml` gets `commit-message: prefix: "chore(deps)"` for each of its three ecosystems, so Dependabot titles and commit subjects read `chore(deps): Bump ...`. Squash-merging appends the pull request number, which is why they lack `(#<n>)` until then.

## 5. Requirements

- **029-R1** `check-commits` MUST accept exactly the subjects of §4.1 (and, for the title only, the revert shape) and reject every other subject, naming the offender and the reason.
- **029-R1a** The grammar MUST live in `parse_subject` and `parse_title` of §4.1, returning parsed fields, and the command MUST use them for both commits and the title.
- **029-R2** `check-commits` MUST check every non-merge commit of the range and the title when `--title-env` is given, and MUST fail rather than check nothing when the range base cannot be resolved or the named variable is unset.
- **029-R3** `--number-optional` MUST relax only the trailing ` (#<n>)`.
- **029-R4** Text from a commit or title MUST be printed escaped.
- **029-R5** `cargo xtask ci` MUST run `check-commits`; `ci --quick` MUST NOT.
- **029-R6** The `commits` job MUST run on a title edit, MUST have a per-pull-request concurrency group and a `timeout-minutes`, MUST be declared a required check in `infra/github/index.ts`, and MUST pass the title and the base and head shas to xtask through `env:`; `cargo xtask check-workflows` MUST pass on the new workflow.
- **029-R7** CONTRIBUTING.md "What CI enforces", `xtask/README.md` and `infra/github/README.md` MUST name the check, `xtask/README.md`'s Contents the new file, and CHANGELOG.md "Unreleased" gets an entry; the comment above `requiredChecks` in `infra/github/index.ts` MUST say the names come from every workflow in `.github/workflows/`, not only `ci.yml`.

## 6. Cross-cutting concerns

- **`unsafe`:** none.
- **Privilege and trust boundaries:** a pull request title and commit subjects are untrusted text, from forks too. They reach xtask only through an environment variable and a git range, are matched, never executed, and are printed escaped (R4). The workflow's token is read-only and the job has no secrets.
- **Architecture portability:** n/a, because it is host tooling and a Linux CI job; no per-architecture code.
- **Concurrency and memory ordering:** n/a, because it is a single-threaded command.
- **Interfaces and ABI:** a new `cargo xtask` command and a new required check name, `commits`; nothing else depends on either yet.
- **Goals and scenarios (ADR 0003):** no effect, because it changes contributor tooling only.
- **Hardware and specification assumptions:** the Conventional Commits 1.0.0 shape (`type(scope)!: description`), narrowed to the type list above; the narrowing is this repository's rule. No hardware.
- **Testing level:** host unit tests on the grammar (table of accepted and rejected subjects, one row per reason) and on the range reading against a temporary git repository, then one real pull request for the job.
- **Performance:** n/a; the job adds one runner minute or so, dominated by the xtask build.
- **Documentation:** CONTRIBUTING.md, `xtask/README.md`, `infra/github/README.md`, CHANGELOG.md if it lists tooling changes.
- **Policy changes:** a new CI-enforced policy (the `commits` check, a line in "What CI enforces") and a new required status check, which needs `pulumi up` after merge (the maintainer runs it; stage 7's reminder). The pull request's Follow-ups section says that, before `pulumi up`, the maintainer lists the open pull requests (`gh pr list --state open`) and retitles, recreates (`@dependabot recreate`) or pushes to those whose title or commits do not conform or that have not reported `commits`, since a required check that never reports blocks them. *(main session's call.)*

## 7. Alternatives considered

- **A job in `ci.yml` with `edited` added to its pull request types:** every job, including the three QEMU boots and macOS, would re-run on a title edit. Rejected.
- **Regex in the workflow's shell, no xtask command:** a second copy of the grammar that `cargo xtask ci` cannot run locally. Rejected.
- **A third-party action or npm package (commitlint, action-semantic-pull-request):** a new dependency and pinned action for a one-line regex, and the check would not run in `cargo xtask ci`. Rejected.
- **Exempting Dependabot by skipping the job:** simpler, but its titles would go unchecked. The maintainer chose the prefix and `--number-optional`.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | Host tests: a table of accepted subjects (each type, scope, `!`, `(#<m>)` inside the description) and rejected ones, one row per reason in §4.1 (no type, unknown type, uppercase type, bad scope, missing space after the colon, empty description, padded description, no number, non-digit number, number not last, `fixup!`, `squash!`, `Revert "x"` as a commit subject), each asserting the reason; accepted titles include `Revert "feat: x (#1)"` with and without ` (#2)`, and `Revert ""` is rejected |
| R1a | The same tests assert the parsed fields (type, scope, breaking, description, issue); `grep` shows no second grammar in `xtask/src` or the workflow |
| R2 | Host tests on a temporary git repository: bad subject on a branch found, merge commit skipped, empty range passes, unknown base fails, unset title variable fails |
| R3 | Host test: the same subjects with and without the flag |
| R4 | Host test: a subject with `::error::` and a control character is printed quoted and escaped |
| R5 | The `ci_steps` test (updated), and `cargo xtask ci` output naming `check-commits` |
| R6 | `cargo xtask check-workflows` on the new file; `grep` of `infra/github/index.ts` for `"commits"`; on this chunk's pull request, the `commits` run passes with a conforming title, fails after the title is edited to a non-conforming one (run id in `log.md`), and passes again once restored |
| R7 | `cargo xtask check-docs`, and `grep -r check-commits CONTRIBUTING.md xtask/README.md infra/github/README.md` |

R6's live run happens in stage 7, once the chunk's pull request is open (the maintainer's choice; the loop is unchanged): the plan has its own step for it, `review-spec` treats that row as pending, and the close-out commit ticks the done-when item with the run ids. A bug it finds is fixed in a commit after review.

Not verifiable before merge: the Dependabot prefix (§4.4) takes effect at the next Dependabot pull request; the maintainer checks its title then.

## 9. Done when

- [x] `cargo xtask check-commits` implements §4.1 and §4.2, with the tests of §8 R1 to R4. (26 `check_commits` tests pass; `cargo xtask test`.)
- [x] `cargo xtask ci` runs it (R5). (The step is in `ci_steps`, tested by `check_commits_follows_check_unsafe_in_the_full_run_only`; it prints nothing on success.)
- [x] `.github/workflows/commits.yml` and `requiredChecks` in `infra/github/index.ts` are in place, and the failing-then-passing run on the chunk's pull request is recorded (R6). (PR #172, head 144421f: run 50508810693 passed, run 50508910927 failed on the title `update the thing`, run 50509013037 passed after restoring it; `commits` becomes required only after the maintainer's `pulumi up`.)
- [x] `.github/dependabot.yml` has the prefix (§4.4). (Unverified until the next Dependabot pull request.)
- [x] The three documents name the check (R7).
- [x] `cargo xtask ci` passes. (rc=0 locally on 144421f; the pull request's other checks are read at the merge go-ahead.)

## 10. Open questions

None.
