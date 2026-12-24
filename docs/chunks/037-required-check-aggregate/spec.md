# 037: One required check that aggregates ci.yml

- **Status:** Implemented (PR #223, 2026-12-24)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #202, the chunk issue (the pull request closes it)
- **Estimated size:** about 170 changed lines, excluding tests, lockfiles and generated files (`ci.yml` 25; `check_workflows.rs` 100; `infra/github/index.ts` 5; docs 40)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

Decided by the maintainer on 2026-12-24: `book` goes into `needs` like any job (no exemption); the live checks are temporary commits on this chunk's own pull request; `pulumi up` runs after the merge, from `main`. "Mine" marks anything else I chose.

## 1. Summary

`ci.yml` gains a job `ci-pass` that needs every other job in the file and fails when any of them failed or was cancelled. The `main` ruleset requires `ci-pass` and `commits` instead of the twelve per-job `ci.yml` names, so adding, renaming or removing a `ci.yml` job no longer needs a Pulumi change. A new `check-workflows` rule keeps `ci-pass`'s `needs` complete.

## 2. Goals and non-goals

Goals:

- One job, `ci-pass`, whose result is the result of all of `ci.yml`.
- `requiredChecks` in `infra/github/index.ts` is exactly `ci-pass` and `commits`.
- A job added to `ci.yml` and left out of `needs` fails `cargo xtask check-workflows`, so the pattern cannot fail silently.

Non-goals:

- Path or change-based filtering of jobs (a separate issue; this chunk only makes it safe).
- Moving `commits` into `ci.yml`: a job cannot `needs` across workflows.
- Changing what any job checks.
- Running `pulumi up` (the maintainer's step after the merge, §4.3).

## 4. Reference-level design

### 4.1 The `ci-pass` job (`.github/workflows/ci.yml`)

```yaml
  ci-pass:
    needs: [fmt, clippy, test, doc, book, check-workflows, check-docs, typos, deny, boot, macos]
    if: always()
    runs-on: ubuntu-latest
    steps:
      - if: contains(needs.*.result, 'failure') || contains(needs.*.result, 'cancelled')
        run: exit 1
```

`if: always()` is what makes the job run when a needed job failed. Without it `ci-pass` would be skipped, and GitHub counts a skipped required check as passing. A `skipped` need passes (a later chunk may skip jobs). The `boot` matrix is one `needs` entry; its result is the worst of its legs. The job has no checkout and no token use, so the top-level read-only `permissions` apply unchanged (mine).

### 4.2 The `needs` rule (`xtask/src/check_workflows.rs`)

For the file `ci.yml` only (the constants `AGGREGATE_FILE = "ci.yml"` and `AGGREGATE_JOB = "ci-pass"`), `check-workflows` reports, each with the file and line:

1. no job `ci-pass`;
2. `ci-pass` has no job-level `if: always()` (the key at the job's own indent, value exactly `always()`; a quoted or `${{ }}` form, or an `if:` on a step, does not count, so it is reported as missing) *(main session's call)*;
3. a job of the file other than `ci-pass` that is not listed in `ci-pass`'s `needs` (a missing `needs` is this case for every job, and is also reported once as its own finding);
4. a name in `needs` that is not a job of the file;
5. `ci-pass` has a `name:` key: the required-check context is the job's displayed name, so renaming it would leave the required check never reporting *(main session's call)*.

`needs` is read as a one-line flow list (`[a, b]`), a block list (`- a` lines) or a single scalar (`needs: a`), as the other rules read the text line by line without a YAML parser. A flow list spread over several lines is not read: it is reported as an unreadable `needs` rather than guessed at *(main session's call)*. Other workflows are untouched.

### 4.3 Required checks and rollout

`requiredChecks` becomes `["ci-pass", "commits"]`, with its comment saying that `ci.yml` jobs are covered by `ci-pass`'s `needs` and `check-workflows`. Two stages, in this order:

1. This pull request merges while the per-job checks are still required in the ruleset. `ci-pass` runs on it and reports.
2. After the merge the maintainer runs `pulumi up` in `infra/github` from `main` (after a `pulumi preview` that shows only the required-check change; the preview may also be run from the branch before the merge). Doing it before the merge, or before `ci-pass` has reported on a merged commit, would make every pull request wait for a check that does not exist.

Until stage 2, `book` is not yet blocking (it is a `needs` entry of `ci-pass`, which is not yet required).

### 4.4 Documentation

- `CONTRIBUTING.md` "What CI enforces": the **Workflows** bullet gains the `needs` rule; the **Boot** bullet no longer says each architecture is its own required check, and a bullet says the required checks are `ci-pass` and `commits`. This edits a rule text of "What CI enforces", so the chunk is full (condition 4 of the [light tier](../../workflow.md#light-chunks)).
- `docs/maintainers.md` (ruleset sentence): the required checks are `ci-pass` and `commits`.
- `infra/github/README.md` "Required checks" note: the two names, and when a name must change.
- `xtask/README.md`: the `check-workflows` row names the rule.

## 5. Requirements

- **037-R1** `ci.yml` MUST contain a job `ci-pass` with `if: always()` whose `needs` lists every other job of the file.
- **037-R2** `ci-pass` MUST fail when any needed job's result is `failure` or `cancelled`, and MUST pass when every needed job is `success` or `skipped`.
- **037-R3** `check-workflows` MUST report each of the five cases of §4.2 and an unreadable `needs`, naming the job.
- **037-R4** `requiredChecks` MUST be exactly `ci-pass` and `commits`.
- **037-R5** `CONTRIBUTING.md`, `docs/maintainers.md`, `infra/github/README.md` and `xtask/README.md` MUST describe the setup of §4 and no longer list the per-job required checks.
- **037-R6** The change MUST NOT alter any other job's steps, nor `commits.yml`.

## 6. Cross-cutting concerns

- **`unsafe`:** none.
- **Privilege and trust boundaries:** the job runs no repository code and reads only `needs` results. The `if:` expressions use no pull request text.
- **Architecture portability:** n/a, because it concerns CI only.
- **Concurrency and memory ordering:** n/a. With `cancel-in-progress`, a superseded run is cancelled as a whole, and its `ci-pass` ends red or cancelled (`log.md` records which); the newer run's is what the pull request shows.
- **Interfaces and ABI:** the ruleset's required-check names are the interface; §4.3 sets the order of change.
- **Goals and scenarios (ADR 0003):** no effect, because it changes how CI results are gathered, not what is built or run.
- **Hardware and specification assumptions:** GitHub Actions semantics: a skipped job counts as passing for a required check, `needs.*.result` is one of `success`, `failure`, `cancelled`, `skipped`, and a job with a failed need is skipped unless its `if` says `always()`. Checked live by §8's temporary commits, not assumed.
- **Testing level:** host unit tests for the rule; live GitHub runs for `ci-pass` itself.
- **Performance:** one extra short job per run.
- **Documentation:** §4.4.
- **Policy changes:** the set of required checks changes (§4.3), and `check-workflows` gains a rule; "What CI enforces" is edited, as §4.4 says.

## 7. Alternatives considered

- **Keep per-job required checks and generate `requiredChecks` from `ci.yml`.** Still needs a `pulumi up` for every job change, and the Pulumi program would parse workflow text.
- **Exempt `book` by allowlist.** Rejected by the maintainer: no exceptions to maintain; a failing book build should block.
- **Extra throwaway pull requests for the live checks.** Rejected: they are outward-facing beyond the chunk's branch and pull request.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 037-R1 | `cargo xtask check-workflows` on the real `ci.yml` passes; `ci-pass` appears in the pull request's checks |
| 037-R2 | Two temporary commits on this pull request, each reverted before the review stage: one makes the `fmt` job fail, one cancels the whole run while jobs are running (`gh run cancel`: GitHub cancels the run, not one job, so this shows `ci-pass`'s end state under cancellation, whatever it is *(main session's call)*). `ci-pass` MUST end not-successful in both, and green on the final head; the end state seen (`failure` or `cancelled`) is logged. The run URLs and the head each ran on go in `log.md` |
| 037-R3 | Unit tests: one fixture per case of §4.2 and for an unreadable `needs`, the passing `ci.yml` shape, each readable form of `needs` (flow, block, scalar), and a quoted `always()` and a step-level `if: always()` that a naive search would accept; a CRLF copy |
| 037-R4 | Before the merge: `requiredChecks` in `index.ts` is exactly the two names, and the maintainer's `pulumi preview` from the branch (read-only) shows only the required-check change. After the merge: `gh api repos/SpencerAWill/rust-os-experiment/rulesets` shows `ci-pass` and `commits` once the maintainer has run `pulumi up`; they note the result in a comment on the merged pull request. The chunk counts as done at the merge; the pull request marks that check as post-merge and the maintainer's |
| 037-R5 | `cargo xtask check-docs`; `grep -rnE 'boot \(riscv64\)|each architecture one required check|every `ci.yml` job|the job names in' CONTRIBUTING.md docs/maintainers.md infra/github/README.md xtask/README.md` prints no stale line (the four files are the whole set it covers) |
| 037-R6 | `git diff main...HEAD -- .github` shows the `ci-pass` addition only |

## 9. Done when

- [x] `ci-pass` exists in `ci.yml` and is red on the temporary failing-job commit (head fca88b3, run 51655894664, `log.md`)
- [ ] `ci-pass` is red on the temporary cancelled-job run, and green on the final head (cancelled run 51656449257 ended `failure`, `log.md`; green on cfbc857, run 51657112646; pending: the `ci-pass` run on the pushed final head, which includes the later `xtask` commits, is read from the pull request's checks and logged before the go-ahead)
- [x] `check-workflows` fails when a job is missing from `needs`, with a test per case (46 `check_workflows` tests pass at aef45d0)
- [x] `requiredChecks` is `ci-pass` and `commits` in `index.ts` (the maintainer's `pulumi preview` from the branch shows the ruleset `rules` change only)
- [ ] Post-merge, the maintainer's: after `pulumi up` the required checks on `main` are exactly `ci-pass` and `commits` (not a gate on the merge; §8) — pending, the maintainer's, after the merge
- [x] `cargo xtask ci` passes and the docs match (full run exit 0 at aef45d0; `check-docs` 0 problems)

## 10. Open questions

None.
