# 039: Nightly drift check and long-running checks

- **Status:** Accepted (2026-12-24). Amended (2026-12-25): 4.1, 4.3, 5 (R14, R15), 8, 9 (approved by the maintainer). Spec statuses: `Draft (date)`, `Accepted (date)`, `Accepted (date). Amended (date): <sections changed> (approved by the maintainer)`, `Implemented (PR #n, date; set in the chunk's own pull request, in the close-out commit pushed as soon as the PR is open)`, `Superseded by <link> (date)`, `Dropped (reason, date)`.
- **Kind:** build · **Tier:** full · **Milestone:** M3 · **Depends on:** none · **Decides:** no ADR
- **Issue:** #201, the chunk issue (required; the pull request closes it)
- **Estimated size:** about 330 changed lines, excluding tests, lockfiles and generated files (workflow about 170, `xtask` about 80, documents about 80)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

CI runs only on pushes, so a moved runner image, a new advisory, a boot race or a check too slow for every pull request reaches `main` unseen. This chunk adds `.github/workflows/nightly.yml` (scheduled and manual): a drift job, a repeat-boot job on all three architectures, a Kani job, and one reporting job that opens, updates or closes a single tracking issue. It also adds a "CI tiers" section to CONTRIBUTING. At the end, a manual run shows per-architecture boot counts in its summary, and a deliberately broken run opens the issue that a later green run closes.

## 2. Goals and non-goals

Goals: detect environment drift, boot flakiness and Kani failures without blocking any pull request; report failures in one place; write down which check belongs in which tier.

Non-goals (from the issue): publishing releases or a rolling tag; building the release tier (the tiers section only names it); larger, paid or self-hosted runners; mutation testing and fuzzing on hosted runners (they stay out until they have a memory cap, [CONTRIBUTING](../../../CONTRIBUTING.md) "Long jobs"); making the nightly a required check; moving any check between tiers. Also out: repeating the `--panic`, `--fault`, `--paging` and `--entry` boots (a decision, §7).

## 3. Guide-level explanation

A contributor sees nothing new on a pull request. The maintainer sees, each morning, either nothing or one open issue "Nightly run failing" linking the failed run. In the run's summary a table lists, for each architecture, how many of 20 boots passed. Locally, `cargo xtask run --arch riscv64 --repeat 20` does the same repeat.

## 4. Reference-level design

### 4.1 `nightly.yml`

Triggers: `schedule` (one cron line, 03:17 UTC, *(main session's call)*: off the hour, clear of the Monday CodeQL (07:00) and Scorecard (07:30) runs) and `workflow_dispatch` with a boolean input `report` (default false). GitHub dispatches only a workflow file that is already on `main`, so while the chunk is worked, and only then, the file also has a `push` trigger on `chunk/201-nightly-drift-check` and `scratch/201-forced-failure`; the chunk's last commit removes it (039-R13). Top-level `permissions: contents: read`; `concurrency` group `nightly`, `cancel-in-progress: false`. Actions are pinned to the commit hashes `ci.yml` uses. Jobs:

- `gate`: finds the head SHA of the latest successful run of this workflow on `main` (`gh run list --workflow nightly.yml --branch main --status success --limit 1 --json headSha`, read-only `actions: read`) and outputs `changed=true` when it differs from the checked-out SHA, when none exists, or when the event is not `schedule`. A `drift` job that fails for days leaves no green run, so the later jobs then run every night; that costs nothing and is accepted *(main session's call)*. The gate is a few lines of shell in the step, checked by the live runs, not by a host test.
- `drift` (always runs): the tool installs of `ci.yml`'s `test`, `book`, `typos` and `deny` jobs (unpinned `install-action` tools at their latest versions, mdbook at the versions `xtask` pins), then `cargo xtask ci` on the pinned toolchain; its `deny` step already fetches current advisories, so there is no second one. Then `cargo check --workspace --all-targets --locked` under `RUSTUP_TOOLCHAIN=stable` (the latest stable), so a compile break on the next toolchain shows up before the pin moves; new lints are not checked, to keep the issue quiet. `check-commits` inside `ci` reads the default range of an unmoved `main`; if that fails on a checkout of `main`, the plan decides how (a `fetch-depth`).
- `boot-repeat` (matrix over riscv64, aarch64, x86_64; `needs: gate`; runs when `changed`): the setup steps of `ci.yml`'s `boot` job (apt packages, the OVMF link, `fetch-limine` on x86_64), then `cargo xtask run --arch "$ARCH" --repeat 20`, appending the command's summary line to `$GITHUB_STEP_SUMMARY`. That step sets `shell: bash`: the default shell has no `pipefail`, and the step's `| tee` would hide a failed boot (039-R14). `timeout-minutes` is set on the job and on the apt step.
- `kani` (`needs: gate`; runs when `changed`): installs a pinned `kani-verifier` (version chosen in the plan, from what installs on a runner; a version that also runs on the maintainer's machine, 0.68.0, is preferred), `cargo kani setup`, then `cargo kani -p kernel`. Install steps have their own `timeout-minutes` and `CARGO_NET_RETRY` ([ci-2](../../lessons/ci.md)).
- `report` (`needs` all of the above; `if: always()`; runs when the event is not `workflow_dispatch`, or `inputs.report` is true): the only job with `issues: write`. The issue is per ref, titled "Nightly run failing on <ref>", so a run on a branch never touches the one for `main`. If any needed job's result is `failure` or `cancelled`, it opens that issue or, if one is open, adds a comment with the run link; otherwise it closes the open one with a comment. It looks for the open issue only among those the workflow itself opened (`gh issue list --app github-actions`), so an issue anyone else gives the same title is not adopted or closed. It passes the run id, SHA and ref name through `env:` ([ci-3](../../lessons/ci.md)); no value an outside contributor writes reaches a `run:` line.
- Every job that boots uploads `target/run/` (boot logs, and the kernel image where `run` writes one there) with `retention-days: 14`, `if: always()`.

### 4.2 `run --repeat N`

`cargo xtask run --arch <a> --repeat <N>` builds once, then boots and judges the Normal mode `N` times, continuing after a failed boot. `N` is 1 to 100; anything else, or `--repeat` with `--panic`, `--fault`, `--paging` or `--entry`, is a usage error. Each boot starts from a removed log. The log of each failed boot is kept as `target/run/<arch>-fail-<i>.log` (`i` the boot's number, 1 to `N`), and the run starts by removing any `<arch>-fail-*.log` an earlier run left. The last line printed is `repeat <arch>: <passed>/<N> boots passed`; the exit status is nonzero if any boot failed. A boot's pass or fail is the same judgment as without `--repeat` (the architecture table, [xtask-15](../../lessons/xtask.md)).

### 4.3 Policy edits

`WRITE_ALLOWLIST` in `xtask/src/check_workflows.rs` gains `("nightly.yml", "report", "issues")` with a reason comment. `check-workflows` also gains a rule (039-R14): a `run:` step that pipes into `tee` MUST set `shell: bash`, because the default `bash -e` has no `pipefail`; it is described in CONTRIBUTING's "What CI enforces" and the `xtask/README.md`. CONTRIBUTING's "What CI enforces" gains the "CI tiers" section: the pull request tier (`ci.yml` and `commits.yml`; required, deterministic, no external state, each job meant to finish within 15 minutes, `boot`'s `timeout-minutes`, with `book` alone allowed 30; a budget, not a measurement; *(main session's call)*, for the maintainer to check), the nightly tier (`nightly.yml`; never required), the release tier (`release.yml`, planned, not built; full matrix, artifacts, provenance); the placement rule (a check is in the pull request tier only if it is deterministic and under a stated time budget, otherwise nightly); the workflow files of each tier; in the pull request tier every check calls `cargo xtask <name>`, and the nightly's only direct calls (`cargo check`, `cargo kani -p kernel`) are named; and a table giving every current `ci.yml` job its tier (all pull request tier; no check moves). `docs/maintainers.md` gains a nightly section: what it does, that it is not required, the tracking issue, and the 60-day rule.

The 60-day rule: GitHub disables scheduled workflows in a repository with no activity for 60 days. The chunk adds no keep-alive (my call: commits to `main` are activity, and a quiet repository has nothing to drift against); `maintainers.md` says to re-enable the workflow in the Actions tab.

## 5. Requirements

- **039-R1** `nightly.yml` MUST run on `schedule` and `workflow_dispatch` only, with a read-only top-level token, every action pinned to a commit hash, and `check-workflows` passing.
- **039-R2** Only the `report` job MAY hold `issues: write`; the grant MUST be in `WRITE_ALLOWLIST` with a reason, and no other write scope MAY appear.
- **039-R3** The `drift` job MUST run every night, regardless of `gate`.
- **039-R4** On a scheduled run, `boot-repeat` and `kani` MUST be skipped when `main`'s head equals the head SHA of the last successful nightly; on any other event they MUST run.
- **039-R5** `cargo xtask run --arch <a> --repeat <N>` MUST boot the Normal mode `N` times, keep going after a failure, keep the log of each failed boot, print `repeat <arch>: <passed>/<N> boots passed` last, and exit nonzero if any boot failed.
- **039-R6** `--repeat` MUST be rejected for `N` outside 1 to 100 and with any mode flag.
- **039-R7** The run summary of a nightly MUST show passed and total boots for each architecture.
- **039-R8** The `report` job MUST open or update exactly one open issue titled "Nightly run failing on <ref>" when a needed job failed, and MUST close it with a comment when all passed.
- **039-R9** Boot logs MUST be uploaded as workflow artifacts kept 14 days, including when the job fails.
- **039-R10** The nightly MUST NOT be a required check, and MUST NOT add a job to the `needs` of `ci-pass`.
- **039-R11** CONTRIBUTING MUST have the "CI tiers" section of §4.3, with every job of `ci.yml` assigned a tier.
- **039-R13** The `push` trigger of §4.1 MUST NOT be in the merged `nightly.yml`.
- **039-R14** A `run:` step of any workflow that pipes into `tee` MUST set its own `shell:` to `bash` (or a `bash` command line made only of `--noprofile`, `--norc`, `-e`, `-u`, `-x` and `-o pipefail` options, ending in `{0}`; a `defaults:` shell does not count), and `check-workflows` MUST fail when it does not. A failed repeat boot MUST fail the `boot-repeat` job.
- **039-R15** The `report` job MUST consider only issues the workflow itself opened.
- **039-R12** `maintainers.md` MUST describe the nightly, its non-required status, the tracking issue and the 60-day rule; `xtask/README.md` MUST describe `--repeat`.

## 6. Cross-cutting concerns

- **`unsafe`:** none.
- **Privilege and trust boundaries:** the `report` job's `issues: write` token runs on `schedule` and on a manual dispatch by someone with write access; it runs no pull request code. Values reach `run:` lines only through `env:`.
- **Architecture portability:** the repeat boot uses the same per-architecture table as `run`; all three architectures run in a matrix. The Kani job is architecture-independent (host).
- **Concurrency and memory ordering:** n/a, because no kernel code changes. Workflow concurrency: group `nightly`, separate from `ci-<ref>`, so a nightly never cancels or is cancelled by pull request CI.
- **Interfaces and ABI:** a new flag on `cargo xtask run`; no frozen interface.
- **Goals and scenarios (ADR 0003):** no effect, because it changes CI only.
- **Hardware and specification assumptions:** QEMU and OVMF come from the runner's apt packages, as in `ci.yml`; drift in them is what the job is for.
- **Testing level:** host unit tests for the `--repeat` parsing and the summary line; the workflow by `check-workflows` and live runs (§8).
- **Performance:** cost only: standard runners are free on a public repository; the 20-boot job is bounded by its `timeout-minutes`.
- **Documentation:** CONTRIBUTING, `maintainers.md`, `xtask/README.md`; grep the `book/` and `kernel-image` README for the `run` flags ([docs-10](../../lessons/docs.md)).
- **Policy changes:** CONTRIBUTING "What CI enforces" (new tiers section) and `WRITE_ALLOWLIST` in `check_workflows.rs`; both named here.

## 7. Alternatives considered

- Failed-run notification only (no write scope): rejected, because nothing clears on a green run and it depends on notification settings. Chosen by the maintainer.
- A shell loop around `cargo xtask run` in the workflow: rejected, because the counts would live in untested YAML.
- Repeating every boot mode: rejected for cost; the other modes are deterministic checks of one behaviour each, and the plain boot covers the startup race the issue names. A later chunk can add them.
- Beta instead of stable for the next-toolchain build: rejected, as noisier for little gain while the pin is a stable release.
- Mutation testing or fuzzing in the nightly: excluded by the issue.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 039-R1, R2, R10 | `cargo xtask check-workflows`; `git diff main...HEAD -- .github/workflows/ci.yml` shows `ci-pass`'s `needs` unchanged |
| 039-R3 | a push-triggered run on the chunk branch shows `drift` ran (URL in `log.md`) |
| 039-R4 | the `gate` step's shell read in review; the run on the chunk branch shows both jobs ran (not a scheduled event). The skip case cannot occur before merge (no earlier green run on `main`): the first scheduled runs after merge show it, recorded by the maintainer on the chunk issue, not a merge gate |
| 039-R5, R6 | host unit tests in `xtask` for parsing and the summary line; `cargo xtask run --arch riscv64 --repeat 3` run locally, its output in `log.md` |
| 039-R7, R9 | the step that appends the count to `$GITHUB_STEP_SUMMARY` ran green and the run logs show `20/20` per architecture (the rendered summary page is not in the API, so it is not read); the artifact list, recorded in `log.md` with the run URL |
| 039-R8 | a push to `scratch/201-forced-failure` (a deliberately wrong boot banner expectation) opens "Nightly run failing on scratch/201-forced-failure"; a later push there with the expectation fixed runs green and closes it; run URLs in `log.md`; the branch is deleted afterwards. The first run (de1481b) also failed `drift`, which hid that `boot-repeat` stayed green; a second run breaks only the boot (039-R14), so only `boot-repeat` and `report` can be what opens the issue |
| 039-R14 | host unit tests of the `check-workflows` rule; the second forced-failure run above |
| 039-R15 | read of the `report` script (`--app github-actions`); in the second forced-failure run, the failing run opens the issue as the workflow's app, a second failing push adds a comment to that issue and opens no duplicate, and the restore run closes it (so the filtered lookup finds what the workflow made) |
| 039-R13 | `grep -n push .github/workflows/nightly.yml` prints nothing in the final commit |
| 039-R11, R12 | `cargo xtask check-docs`; each `ci.yml` job named in the tier table (checked by grep over `ci.yml` job ids) |

## 9. Done when

- [x] `nightly.yml` runs on its schedule and by `workflow_dispatch`, with pinned actions and read-only tokens except the `report` job
- [x] A forced failure on `scratch/201-forced-failure` opens its tracking issue and a later green run on that branch closes it (issue #232 opened and closed in the first run; later superseded by the boot-only test below)
- [x] A forced failure of the boot alone (`drift` green) fails `boot-repeat` and opens the issue
- [x] The temporary `push` trigger is gone from the final `nightly.yml`
- [x] Repeat-boot results show per architecture in the run summary (evidence: the run logs show `20/20` per architecture; the rendered summary page is not in the API and was not viewed)
- [x] `cargo xtask check-workflows` and `cargo xtask ci` pass
- [x] The nightly's purpose and its non-required status are in CONTRIBUTING and `maintainers.md`
- [x] The "CI tiers" section exists, each `ci.yml` job has a tier, and the nightly tier matches `nightly.yml`
- [ ] After merge, not a gate: the first scheduled runs show the skip case, and the maintainer sees $0 on the Actions billing page after a week of runs (my call: it cannot be checked before merge) (pending: after merge)

## 10. Open questions

None.
