# 023 log: headless boot tests for all three architectures in CI

- **Status:** Historical: PR #134 (2026-12-15)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-15 done claimed chunk 023 for #115 (branch `chunk/115-headless-boot-tests-ci`); no chores were scheduled; dispatched `lessons-researcher` through the registered agent.
- 2026-12-15 decision (maintainer) CI reuses `cargo xtask run --arch X` and `run --arch X --panic`; no new xtask command.
- 2026-12-15 decision (maintainer) the failure proof is a temporary breaking commit on the chunk's pull request, run URLs recorded here, then reverted; no permanent failure-path test.
- 2026-12-15 surprise `infra/github/index.ts` `requiredChecks` lists CI job names and says to keep it in sync; the spec adds the three boot jobs (R8), rollout by `pulumi up` is the maintainer's. Not asked yet: raised in the grill.
- 2026-12-15 surprise `find_firmware`'s hint says `brew reinstall qemu`, and firmware names on an Ubuntu runner are unverified (note 3-qemu-boot-tests §3.8: apt QEMU 10.2.1 there); the first CI run decides, and a failure is a stop-and-ask (spec §4.2).
- 2026-12-15 done lessons: .github/workflows/**, xtask/src/**, xtask/README.md, CONTRIBUTING.md, docs/adr/**, docs/chunks/**, infra/github/** -> xtask-14, xtask-15, xtask-3, xtask-8, xtask-10, xtask-6, xtask-9, specs-9, specs-4, docs-1, docs-9

- 2026-12-15 decision (main session's calls, grill cold read): firmware links by a CI step, no Rust change to `run` or `doctor`; the runner stays `ubuntu-latest` and the log records the QEMU version; the §4.4 threshold is slowest boot job > 1.5x the slowest other job, and tripping it is an amendment; `DEADLINE` may be raised to a measured value if x86_64 boots healthily but slowly; two failure proofs (banner, then panic text) so the `--panic` step is shown red too; R4 and R5 verified by grep and review, no new xtask test.

- 2026-12-15 decision (maintainer) spec approved 2026-12-15.

- 2026-12-15 done plan written; no lessons beyond stage 1's. CI runs on pull requests only, so step 2 opens a draft PR early.
- 2026-12-15 done step 1: `boot` job (matrix riscv64/aarch64/x86_64, matrix value via `env: ARCH`) and three `boot (...)` entries in `requiredChecks`; `check-workflows` ok, `ci --quick` ok before the change.
- 2026-12-15 surprise run 49585154197 on e421d3a (PR #134, runner ubuntu-26.04, apt QEMU 10.2.1 `1:10.2.1+ds-1ubuntu3.4`): `boot (aarch64)` green (1m0s); `boot (riscv64)` red, `qemu-system-riscv64: command not found` (package `qemu-system-misc` no longer ships it; `qemu-system-riscv` does); `boot (x86_64)` red, `edk2-x86_64-code.fd not found in 2 QEMU search directories`. Fix: install `qemu-system-riscv`, link ovmf's `OVMF_CODE_4M.fd` as the edk2 name (path a guess, the step lists the directories first).
- 2026-12-15 done step 2: run 49586334383 on b1f3067 (https://github.com/SpencerAWill/rust-os-experiment/actions/runs/49586334383), all three `boot` jobs green: aarch64 46s, x86_64 1m1s, riscv64 1m24s. Each printed `QEMU emulator version 10.2.1 (Debian 1:10.2.1+ds-1ubuntu3.4)`. x86_64's `-L help` lists `/usr/share/qemu` and `/usr/share/seabios`; ovmf installs `/usr/share/OVMF/OVMF_CODE_4M.fd`, linked as `/usr/share/qemu/edk2-x86_64-code.fd`. `DEADLINE` unchanged (no slow boot). Step 2's last commit is b1f3067 (step 3 and 4 compare `crates/` against it).
- 2026-12-15 done step 3 (banner break, 2ebf12a, pushed): run 49587301048 (https://github.com/SpencerAWill/rust-os-experiment/actions/runs/49587301048): `boot (aarch64)` 1m6s, `boot (riscv64)` 1m15s and `boot (x86_64)` 1m8s all red, each failing at the step `Run cargo xtask run --arch "$ARCH"` (read from the jobs API). `test` and `macos` also went red, from the banner unit tests, as expected. Reverted in 6ca091a; `git diff b1f3067 -- crates/` prints nothing.
- 2026-12-15 done step 4 (panic text break, b7a5050, pushed): run 49588171095 (https://github.com/SpencerAWill/rust-os-experiment/actions/runs/49588171095). The banner step passed and `cargo xtask run --arch "$ARCH" --panic` was the only failing step in `boot (aarch64)` (1m6s), `boot (x86_64)` (1m8s) and `boot (riscv64)` (attempt 2, 1m30s); aarch64 and x86_64 failed the same way again in attempt 2. All `test` and `macos` jobs stayed green (the break is outside the unit tests).
- 2026-12-15 surprise `boot (riscv64)` attempt 1 of that run hung in the `apt-get install` step from 16:21:43 until the 15-minute `timeout-minutes` cancelled it at 16:36:58 (the same step took seconds in the other two jobs and in both earlier runs). Re-run through the API (job 152697792887, attempt 2 passed through install in normal time). One hang in four runs of the install step per arch; the 15-minute timeout did its job. Count it as an input to step 5 and the final re-run.
- 2026-12-15 done step 5 (R6, §4.4), run 49592093168 on 713454d (all 12 jobs green; https://github.com/SpencerAWill/rust-os-experiment/actions/runs/49592093168). Wall times: boot x86_64 83s (apt install 38s), boot riscv64 49s (install 23s), boot aarch64 47s (install 18s); others test 62s, macos 53s, typos 44s, deny 32s, clippy 31s, check-docs 30s, doc 29s, check-workflows 28s, fmt 24s. Slowest boot 83s over slowest other 62s = 1.34, under the 1.5 threshold, so no amendment. The earlier green run 49586334383 on b1f3067 gave riscv64 1m24s against macos 1m15s (1.12). Decision: keep the job as is; the install is the largest single share (46% on x86_64), so trimming packages per arch is the first lever if the threshold is ever tripped. `DEADLINE` unchanged. The one apt hang (step 4's attempt 1) was cut off by `timeout-minutes: 15`.
- 2026-12-15 done step 6: `xtask/README.md` `run` row, `CONTRIBUTING.md` "What CI enforces" (Boot bullet), ADR 0006 annotations under decisions 14 and 15, `CHANGELOG.md`. `infra/github/README.md` lists no checks, so unchanged. The grep for `Nothing in CI starts QEMU` still finds the ADR's original sentence by design (the ADR keeps the text and annotates it, as its other annotations do). `check-docs`: 0 problems.
- 2026-12-15 done review round 1 (HEAD 5311abf): `review-code` 0 blocker, 1 should-fix (R4 and R5 grep output absent from this log), 5 nits; `review-security` clean; `review-docs` 2 nits; `review-spec` clean (R1 to R8 met, `gh` blocked in its sandbox so CI evidence rests on this log); `review-conditional` (architecture portability, performance) 1 should-fix (apt hang held a required job 15 minutes), 4 nits. No simplify pass: the diff has no source code. No trial replays: no trial's `Reads:` matches the diff. Dispatched through the registered agents.
- 2026-12-15 decision triage: fixed all but one: apt `Acquire::Retries=3` and a 5-minute step timeout, a per-architecture `rust-cache` key, `test -f` before the OVMF link, the stale probe commands and comments, `rm -f` of the run log before each run step, the ADR 0006 2026-12-14 annotation restored, the `requiredChecks` clause dropped from CONTRIBUTING (docs-1), the plan's Deviations written. Not fixed: per-architecture package lists (nit; ratio 1.17 against `test` (0.43 against macos) is under the §4.4 threshold, trimming stays the lever). Fix commits 3a971f8 and b74fa2f.
- 2026-12-15 done R4 and R5 evidence at b74fa2f: `grep -n fetch-limine .github/workflows/ci.yml` prints only line 147 (`run: cargo xtask fetch-limine`, under `if: matrix.arch == 'x86_64'` on line 146); `grep -n timeout-minutes .github/workflows/ci.yml` prints line 122 (`boot` job, 15) and line 138 (its apt step, 5), no other job has one.
- 2026-12-15 done final-run timings (R6, §4.4, specs-4), run 49654815554 on b74fa2f, all 15 checks green (the 12 `ci.yml` jobs and the 3 CodeQL checks), wall times from `gh pr checks`, step times from the jobs API (`gh api .../actions/runs/49654815554/jobs`, `completed_at - started_at`): boot aarch64 1m0s (apt step 21s), riscv64 1m3s (30s), x86_64 1m10s (24s); others macos 2m44s, test 1m0s, clippy 34s, fmt 36s, check-workflows 32s, typos 32s, deny 31s, check-docs 30s, doc 30s. The ratio of the slowest boot job (70s) is under the 1.5 threshold in every comparison: 0.43 of macos (164s) and 1.17 of `test` (60s, the slowest job other than macos), under the 1.5 threshold, so §4.4 is not tripped; run 49592093168 (713454d) gave 1.34 against `test`. The rust-cache restore step took 1s to 2s in each boot job (9s in macos); whether the caches were warm was not checked.
- 2026-12-15 lesson? a matrix job using `Swatinem/rust-cache` sets `key: ${{ matrix.<axis> }}`, because the default key comes from the job id and every leg would share one cache (found by `review-code`, round 1).
- 2026-12-15 lesson? a CI step that downloads from a package mirror and gates a required check gets its own step `timeout-minutes` and retries (found by `review-conditional`; one hang in 12 installs in this chunk).

- 2026-12-15 decision stage 6: `lesson?` rust-cache matrix key -> added ci-1; `lesson?` step timeout and retries for mirror downloads -> added ci-2 (new topic file `docs/lessons/ci.md`, `applies_to` `.github/workflows/**`, listed in the README). Dropped: the package-name guess (`review-spec`; the plan already said the first CI run decides it, so followed) and the ratio-wording line (`review-conditional` round 3; a nit of this log's own wording, unlikely to recur). No `xtask` check written: a lint of workflow YAML for these is a new check the spec does not name.
- 2026-12-15 decision stage 6 trace of `should-fix` findings: `review-code` R4 and R5 grep output missing from this log -> recurred: specs-2 (the plan had no step for evidence §8 says goes in `log.md`; `*Recurred:*` now 023, one entry, so no enforcement field yet); `review-conditional` apt hang -> ci-2; `review-conditional` final-run timing lacked the install share -> none: spec §4.4 states the fields and the entry left one out, a slip in this log's own entry, caught by review.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 1
docs = 1
spec = 1
conditional = 3
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 1
nit = 5

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 2

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 2
nit = 8

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 1
ids = ["docs-1"]

[simplify]
files = 0
lines = 0

[tokens."builder"."claude-sonnet-5-5"]
input = 36
output = 5862
cache_read = 440229
cache_create = 142645

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 8
output = 4676
cache_read = 43419
cache_create = 28973

[tokens."main"."claude-sonnet-5-5"]
input = 402
output = 76543
cache_read = 17927682
cache_create = 455145

[tokens."review-code"."claude-opus-5-5"]
input = 48
output = 16576
cache_read = 723623
cache_create = 89601

[tokens."review-conditional"."claude-opus-5-5"]
input = 36
output = 15083
cache_read = 347785
cache_create = 90168

[tokens."review-docs"."claude-sonnet-5-5"]
input = 10
output = 3243
cache_read = 94076
cache_create = 40386

[tokens."review-security"."claude-opus-5-5"]
input = 10
output = 3765
cache_read = 86753
cache_create = 33388

[tokens."review-spec"."claude-sonnet-5-5"]
input = 12
output = 4302
cache_read = 122912
cache_create = 35568

[tokens."spec-reader"."claude-opus-5-5"]
input = 12
output = 5382
cache_read = 124968
cache_create = 42493
```
