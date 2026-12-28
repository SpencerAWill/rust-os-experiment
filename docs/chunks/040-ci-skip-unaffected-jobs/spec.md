# 040: ci: skip jobs a change cannot affect

- **Status:** Implemented (PR #238, 2026-12-25)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none (#202, the one required check, has landed) · **Decides:** no ADR
- **Issue:** #203
- **Estimated size:** about 300 changed lines, excluding tests, lockfiles and generated files

## 1. Summary

A pull request that changes only documentation skips the jobs it cannot affect: the three QEMU boots, the macOS job, clippy, `doc`, `book` and `test`. A new command, `cargo xtask changed`, decides this from the changed paths, so the rule is testable locally; a `changes` job in `ci.yml` runs it and gates those jobs on its output. `test` can only be gated safely once three of its tests stop reading real Markdown, so this chunk moves those reads into `check-docs`, which always runs. At the end, `cargo xtask changed` prints `docs-only` or `full` for any diff, and the first docs-only pull request shows the skipped jobs with `ci-pass` green.

## 2. Goals and non-goals

Goals:

- A docs-only pull request skips `clippy`, `test`, `doc`, `book`, `boot` and `macos`; `ci-pass` is green.
- A pull request that changes any other file, and every push to `main`, runs everything.
- One definition of "docs-only", in `xtask`, with unit tests.
- No job that is skipped for a docs-only change reads a file that counts as docs-only.

Non-goals:

- Workflow-level `paths:` filters (a required check that never starts stays pending).
- Filtering by crate or by architecture.
- A change to the required checks (`ci-pass` and `commits`, [CONTRIBUTING.md](../../../CONTRIBUTING.md#what-ci-enforces)), to `commits.yml`, or to `nightly.yml`.
- A change to a skill or an agent file. The main session keeps checking light-chunk condition 2 by hand in stage 5; `cargo xtask changed` is available to it but no skill text changes.
- A new `check-workflows` rule that polices which jobs are gated (main session's call: a YAML scanner takes many review rounds, xtask-22 and xtask-23, and the `needs` rule already forces `changes` into `ci-pass`).

## 3. Guide-level explanation

A contributor opens a pull request that edits `docs/foo.md` and `CONTRIBUTING.md`. The checks list shows `changes`, `fmt`, `check-docs`, `typos`, `deny` and `check-workflows` running, and `clippy`, `test`, `doc`, `book`, `boot` and `macos` as skipped; `ci-pass` is green. Adding one `.rs` file, or renaming one into `docs/`, makes every job run. `cargo xtask changed` prints the same decision locally, against `origin/main` or `--base <rev>`:

```text
$ cargo xtask changed
docs-only
```

## 4. Reference-level design

### 4.1 `cargo xtask changed`

`cargo xtask changed [--base <rev>]` prints one word on standard output, `docs-only` or `full`, and exits 0. The word is `docs-only` only when every path in the change list is in the docs-only set (§4.2) and the list is not empty. The change list is `git diff --no-renames --name-only -z <base>...HEAD`, run from the repository root with git's repository variables cleared (xtask-1, xtask-11, through `metrics::git_command`). `--no-renames` makes a rename appear as a deletion of the old path and an addition of the new one, so moving a `.rs` file under `docs/` is `full`. Paths come from `-z` output and are used as literals (xtask-17): a name with `[`, `{`, spaces or a newline is matched like any other.

`--base` defaults as `check-commits` does: `origin/main`, else `main`, else an error. A value that is empty, starts with `-`, or holds a control character is refused before git runs. Any other failure (git fails, the base is not a commit, the output is not valid UTF-8) is an error with a non-zero exit and nothing on standard output. The command never prints `docs-only` on a path it could not read.

### 4.2 The docs-only set

This is the light-chunk file set of [docs/workflow.md](../../workflow.md#light-chunks), condition 2, defined as one function in `xtask/src/changed.rs`. A path is in it when it is a Markdown file (`check_docs::is_markdown`: extension `md`, any case) and either:

- starts with `docs/`, but not `docs/adr/`;
- starts with `.claude/skills/`, `.claude/agents/` or `.claude/rules/`; or
- is exactly `AGENTS.md`, `CONTRIBUTING.md`, `README.md` or `CHANGELOG.md` (the repository root).

Prefixes match whole directory names. Anything else is not in the set, so a non-Markdown file under `docs/`, a `README.md` below the root, and `docs/adr/*.md` each make the change `full`. (My call: the set is the light-chunk set as the issue says, even though an ADR cannot affect a job; the conservative error is a full run.)

### 4.3 `ci.yml`

- A `changes` job on every event. Its checkout (`fetch-depth: 0`, `persist-credentials: false`), toolchain and cache steps run only on `pull_request`. It has an output `docs_only` (`true` or `false`). On `pull_request` it runs `cargo xtask changed --base "$BASE"` with `BASE` set through `env:` from `github.event.pull_request.base.sha` (ci-3), and sets `docs_only=true` only when the command printed `docs-only` and `git diff --quiet "$BASE"...HEAD -- xtask .github` finds no change. The classifier runs from the pull request's own merge commit, so a diff that touches `xtask/` or `.github/` is never docs-only: a broken classifier cannot skip the tests that cover it. On `push` it sets `false` without running the command.
- `clippy`, `test`, `doc`, `book`, `boot` and `macos` have `needs: changes` and `if: needs.changes.outputs.docs_only != 'true'`.
- `fmt`, `check-workflows`, `check-docs`, `typos` and `deny` have no condition and no `needs: changes`; they start at once. (My call: `fmt` stays ungated. It costs about a minute and the issue does not list it.)
- `ci-pass` adds `changes` to `needs`, as the `check-workflows` aggregate rule requires. A skipped job does not fail `ci-pass` (its `if` tests only `failure` and `cancelled`); a failed `changes` job does.
- The base can be older than the tip of `main`; the three-dot diff from it then lists files `main` changed since, which can only turn a `docs-only` result into `full`. A stale base never hides a job.

### 4.4 Moving Markdown reads out of `test`

Three tests under `cargo xtask test` read real Markdown that is in the docs-only set:

| Today | Becomes |
|---|---|
| `log::tests::show_reads_every_real_log` reads each `docs/chunks/*/log.md` | a `check-docs` rule: each `log.md` that has a dated entry yields a non-empty `log show` (the test's assertion), reported per file |
| `log::tests::template()` reads `docs/chunks/_template/log.toml`; 15 tests use it as the block the commands edit | a fixture, a copy of the template in a file under `xtask/` (not Markdown) for those tests; and a `check-docs` rule on the real template that runs the operations those tests apply to it (§4.4.1) |
| `check_docs::summary::tests::the_template_passes_under_a_chunk_path` reads `_template/summary.md` with `include_str!` | a fixture copy of that file for the test, and a `check-docs` rule that the real template passes the summary shape check (headings, words, a `mermaid` fence), which nothing checks today: the template path is skipped, and `TEMPLATE` in `summary.rs` only names it in messages |

#### 4.4.1 The template rule

The rule runs these on the text of `docs/chunks/_template/log.toml` and reports each that fails, by name: `metrics::parse_log` reads it; for every `key = <integer>` line of the Metrics block's tables, `log::set_metric` and `log::add_metric` accept it (the `ids = []` list is not an integer; it is covered by the next item); `log::add_lesson_id` accepts a valid ID; `log::set_status` accepts the text `Living (2000-01-01)` (so the template has a `- **Status:**` line to edit); `log::replace_tokens` accepts one `[tokens."r"."m"]` table. These are the six operations the 15 tests apply to the template today, and the rule is where they meet the real file. Nothing compares the fixtures with the templates: the tests that use a fixture check the functions, the rule checks the real file against the functions, and a template change that a command cannot edit fails `check-docs` (which always runs), not `test`. (Main session's call.)

After this, no test in `cargo xtask test` (nextest, doctests, ignored tests) reads a file in the docs-only set. The other tests that read the real tree read `.rs`, `Cargo.toml`, `.claude/settings.json` or link scripts, none of them in the set (checked by grep of `include_str!`, `CARGO_MANIFEST_DIR` and `repository_root` over `xtask/` and `crates/`; §8 checks it by running the tests in a tree without them).

### 4.5 Documentation

`docs/workflow.md` condition 2 points at `xtask/src/changed.rs` as the one definition and says how to print the verdict for `main...HEAD` and how to classify a draft's paths. `CONTRIBUTING.md` "CI tiers" says which jobs a docs-only change skips and that `main` always runs all; its `check-docs` line in "What CI enforces" lists the new rules (every log's `show`, the log template's operations, the summary template). `xtask/README.md` gets a `changed` row and updates the `check-docs` row.

## 5. Requirements

- **040-R1** `cargo xtask changed` MUST print `docs-only` only if the change list is non-empty and every path is in the docs-only set, and MUST print `full` otherwise.
- **040-R2** The change list MUST be `git diff --no-renames --name-only -z <base>...HEAD`, so a rename counts as a deletion and an addition, and a deleted file counts.
- **040-R3** A failure of any step MUST give a non-zero exit and no `docs-only` output; `--base` MUST be refused when empty, led by `-`, or holding a control character.
- **040-R4** The docs-only set MUST be defined once, in `xtask/src/changed.rs`, as three `const` lists (the allowed prefixes, the excluded prefix, the root file names), match §4.2, and `docs/workflow.md` MUST NOT list it again.
- **040-R5** `ci.yml` MUST have a `changes` job whose output is `true` only on a `pull_request` event whose command printed `docs-only` and whose `git diff --quiet "$BASE"...HEAD -- xtask .github` found no change; the base MUST reach the script only through `env:`.
- **040-R6** `clippy`, `test`, `doc`, `book`, `boot` and `macos` MUST run unless `docs_only` is `true`; `fmt`, `check-workflows`, `check-docs`, `typos` and `deny` MUST always run.
- **040-R7** `ci-pass` MUST list `changes` in `needs` and MUST fail when `changes` fails.
- **040-R8** No test run by `cargo xtask test` MAY read a file in the docs-only set.
- **040-R9** `check-docs` MUST report each `log.md` with a dated entry whose `log show` is empty; each of the six operations of §4.4.1 that fails on `_template/log.md`, naming it (and each integer key that `set_metric` or `add_metric` rejects); and the template summary if it fails the summary shape check.
- **040-R10** `docs/workflow.md`, `CONTRIBUTING.md` and `xtask/README.md` MUST match §4.5 and `cargo xtask check-docs` MUST pass.

## 6. Cross-cutting concerns

- **`unsafe`:** none.
- **Privilege and trust boundaries:** the `changes` job holds the read-only token and no secrets. Its inputs are the base SHA (through `env:`, ci-3) and git output; paths are data, matched as literals and never put in a shell command. The failure mode that matters is hiding a failing job: errors fail closed (R3, R7), `main` runs everything (R5), a stale base only widens (§4.3), and a change to `xtask/` or `.github/` always runs everything (§4.3).
- **Architecture portability:** n/a, because no kernel code changes. The `boot` matrix is gated as a whole.
- **Concurrency and memory ordering:** n/a, because no kernel code changes. `ci.yml`'s concurrency group is unchanged.
- **Interfaces and ABI:** `cargo xtask changed` is new and unfrozen (no consumer yet). The required checks and job names are unchanged.
- **Goals and scenarios (ADR 0003):** no effect: CI scheduling does not touch any role-2 goal or S1 to S4.
- **Hardware and specification assumptions:** GitHub Actions semantics: a job skipped by `if` has result `skipped`, a job whose `needs` failed is skipped, and `fetch-depth: 0` on a `pull_request` checkout holds both parents of the merge commit. The first docs-only pull request after the merge checks the first two (§8); none of them is checked against GitHub's documentation yet (unverified).
- **Testing level:** host unit tests for the path rules, and for the command against real git repositories in `$TMPDIR` (xtask-11, xtask-12); a live run on GitHub for the workflow.
- **Performance:** on a pull request the `changes` job adds a checkout and an `xtask` build before six jobs start. Measured, not promised: the run time of `changes` and of a docs-only pull request's wall time against a recent full one, recorded in `log.md`.
- **Documentation:** §4.5.
- **Policy changes:** `check-docs` gains the rules of R9; `CONTRIBUTING.md` "CI tiers" changes; the light-chunk definition's one copy moves into code. Required checks and the rulesets do not change.

## 7. Alternatives considered

- **Keep `test` always on.** Safe and small, and the maintainer weighed it. Rejected for this chunk because it leaves tests that depend on mutable Markdown, which the next such test would quietly break; moving the reads is the correct fix and the maintainer chose it.
- **Carve `log.md` and the templates out of "docs-only".** Every chunk edits its own log, so nearly no chunk pull request would skip anything.
- **A third-party paths action** (for example `dorny/paths-filter`). Rejected by the issue: the rules would not run locally.
- **Workflow-level `paths:`.** Rejected by the issue: skipped required checks stay pending.
- **Compute the change list in shell inside the workflow.** Rejected: not testable locally, and a second place to define the set.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | Unit tests over the pure function: each member of the set; each boundary non-member (`docs/adr/x.md`, `docs/x.png`, `crates/README.md`, `.claude/settings.json`, `.claude/hooks/x.sh`, `Cargo.toml`, `xtask/src/x.rs`, `docs.md`); an empty list; one code file among docs; an upper-case `.MD`. A git test builds a repository in `$TMPDIR` and checks: a modified doc, a deleted `.rs`, a deleted doc, `git mv a.rs docs/a.md`, `git mv docs/a.md a.rs`, a mixed change, and a doc named `notes[1] x.md` |
| R3 | Tests: an unknown base, a base starting `-`, an empty base, no `origin/main` and no `main`; each asserts no `docs-only` on stdout |
| R4 | A test iterates the three `const` lists and, for each entry, asserts a member path and a boundary non-member (`<prefix>` with its last letter changed, a sibling directory with the same start), so a new entry is tested by running it (xtask-6); a read of `docs/workflow.md` shows the set is not listed there |
| R5, R6, R7 | A read of `ci.yml` (the only evidence for the `xtask`/`.github` guard: this pull request changes both, so its own run cannot show the guard in either direction), `cargo xtask check-workflows` (its aggregate rule needs `changes`), and a run of this chunk's own pull request, which changes `ci.yml` and so must show every job running and `ci-pass` green. The skipped run cannot exist before the merge (a pull request runs the `ci.yml` of its own merge with `main`); the first docs-only pull request after the merge is its evidence, tracked by a follow-up chore issue opened at close-out. No scratch branch or throwaway pull request is made |
| R8 | Run `cargo xtask test` and `cargo xtask test --release --include-ignored` in a copy of the tree from which every file in the docs-only set is deleted; both pass. Each of the three tests replaced is shown to fail under one mutation (a template without a metrics key, a log whose `show` is empty, a template summary without its diagram) in the `check-docs` rule that took its place |
| R9 | Unit tests of the `check-docs` rules, each of the six operations with a template that breaks it and a log whose `show` is empty; `cargo xtask check-docs` on the real tree passes; each rule is run against a CRLF copy of the tree (xtask-2) |
| R10 | `cargo xtask check-docs`, a read of the three documents |

## 9. Done when

- [x] `cargo xtask changed` prints `docs-only` or `full` as §4.1 says, with the unit and git tests of §8 (one flaky test, `the_base_is_the_merge_base_not_the_tip_of_main`, failed once and was not reproduced; stated in the PR)
- [x] `ci.yml` has the `changes` job, the gates and the new `needs` of `ci-pass` (`check-workflows` ok; amended with the `xtask`/`.github` guard)
- [x] The three Markdown reads are out of `test`, their checks are in `check-docs`, and `test` passes in a tree without the docs-only files (log, step 7: 1171 and 1177 passed in a copy without the 284 docs-only files)
- [ ] This chunk's pull request, which changes `ci.yml`, runs every job with `ci-pass` green (pending: CI on PR #238); follow-up issue #236 exists for recording the first docs-only pull request's skipped run
- [x] Documentation matches §4.5 (review-docs, two rounds)
- [x] `cargo xtask ci` passes (exit 0 on the head commit before the close-out commit)

## 10. Open questions

None. Decided in the grill (maintainer):

- Live evidence of the skipped run comes from the first docs-only pull request after the merge, recorded in a follow-up chore; no scratch branch or throwaway pull request, and no step in this chunk that waits for one.
- No nightly guard for R8: it is verified once here (§8) and a lesson records the rule at stage 6.

- **Calls made in the grill (main session):** `check-workflows` gets no rule for which jobs are gated; `book` is gated and `fmt` is not; the fixtures are not compared with the templates (§4.4.1).

## 11. Prior art and sources

- The issue, #203, and #202 (the one required check).
- [docs/workflow.md](../../workflow.md#light-chunks), condition 2: the set this chunk encodes.
- GitHub Actions: job `if` and `needs`, and a skipped job's result. A web search found, on docs.github.com (the "control jobs with conditions" page and the workflow syntax reference for `needs`, Enterprise Server 3.7 copies), that a job whose `needs` failed or was skipped is skipped unless its `if` lets it continue, and that a skipped job reports success to a required check. Those are older copies; not checked against the current github.com pages, so unverified.
