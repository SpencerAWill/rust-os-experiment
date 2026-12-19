---
applies_to:
  - ".github/workflows/**"
---
# Lessons: CI workflows

- Status: Living (2026-12-15)

- **ci-1.** A matrix job that uses `Swatinem/rust-cache` sets `key: ${{ matrix.<axis> }}`. *Why:* the default key comes from the job id, so in 023 all three `boot` legs shared one cache and whichever job saved first decided what the others restored (review-code). *From:* 023 · *Confirmed:* 2026-12-15
- **ci-2.** A step that downloads from a package mirror in a job that is a required check has its own `timeout-minutes` (a few times its slowest normal run) and the package manager's retry option, since a stall otherwise uses up the whole job timeout and blocks merging until someone re-runs it. *Why:* in 023 one of 12 `apt-get install` steps hung for the full 15 minutes of the job, in a job that was about to become a required check (review-conditional). *From:* 023 · *Confirmed:* 2026-12-15
- **ci-3.** A workflow takes attacker-writable values (a pull request's title, author login, branch name) only through `env:` and reads them in `run:` as shell variables, never as a `${{ }}` expression inside `run:`. *Why:* the expression is pasted into the script before the shell runs, so a title such as `"; curl ...` becomes code; in 029 `commits.yml` followed this from the spec, but its comment cited the wrong lesson and nothing but the spec text carried the rule (security review). *From:* 029 · *Confirmed:* 2026-12-19
