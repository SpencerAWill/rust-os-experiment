# 037: One required check that aggregates ci.yml (summary)

## What we are building

A single `ci-pass` job in `ci.yml` that waits for every other job and fails if any failed or was cancelled. The `main` ruleset then requires only `ci-pass` and `commits`. A new `check-workflows` rule fails if a job is left out of `ci-pass`'s `needs`.

## Why

Each job is a separate required check named in `infra/github/index.ts`. Adding or renaming a job means a matching `pulumi up`; if the two drift, a missing check blocks every pull request, or a new job runs without being required. That coupling also makes skipping jobs unsafe.

## Diagram

```mermaid
flowchart LR
  J[fmt, clippy, test, ... boot, macos] --> P[ci-pass]
  P --> R{main ruleset}
  C[commits.yml: commits] --> R
```

## What changes for a reader of the code

`.github/workflows/ci.yml` gets the job; `xtask/src/check_workflows.rs` gets the `needs` rule and its tests; `infra/github/index.ts` shrinks `requiredChecks` to two names; four docs describe the new setup.

## What the maintainer needs to decide or understand

`ci-pass` needs `if: always()`: without it a failed job makes `ci-pass` skipped, and a skipped required check passes. `book` becomes blocking. Rollout is two-stage: merge first, then `pulumi up` from `main`; the other order blocks every pull request.
