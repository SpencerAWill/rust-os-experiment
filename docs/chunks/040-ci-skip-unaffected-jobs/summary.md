# 040: ci: skip jobs a change cannot affect (summary)

<!-- One page for the maintainer, at most 300 words outside code fences and comments. -->

## What we are building

A pull request that changes only documentation skips the jobs it cannot affect: the three QEMU boots, the macOS job, clippy, `doc`, `book` and `test`. A new command, `cargo xtask changed`, reads the changed paths and prints `docs-only` or `full`. A new `changes` job in `ci.yml` runs it and gates those jobs. Pushes to `main` always run everything.

## Why

A docs-only pull request runs the whole matrix today: QEMU installs, a macOS job and two `cargo install`s for the book. That is minutes of wall time and a long checks list for no information. The rule lives in `xtask`, so it is unit-tested and runs locally, with no third-party action.

## Diagram

```mermaid
flowchart LR
  PR[Pull request] --> C[changes job]
  C -->|cargo xtask changed| D{docs-only?}
  D -->|yes| S[skip clippy, test, doc, book, boot, macos]
  D -->|no| R[run every job]
  A[fmt, check-docs, typos, deny, check-workflows] --> P[ci-pass]
  S --> P
  R --> P
```

## What changes for a reader of the code

- `xtask/src/changed.rs` (new) holds the one definition of the docs-only file set, the light-chunk set of the workflow doc.
- `.github/workflows/ci.yml` gains the `changes` job, an `if:` on six jobs, and `changes` in the `needs` of `ci-pass`.
- Three `test` tests that read real Markdown (every chunk log, the log template, the summary template) become fixtures; their checks move into `check-docs`, which always runs.
- `CONTRIBUTING.md`, `docs/workflow.md` and `xtask/README.md` describe the result.

## What the maintainer needs to decide or understand

- A filter bug hides a failure until `main`. Errors fail closed, `main` runs everything, a stale base only widens the run, and a change to `xtask/` or `.github/` is never docs-only, so a broken classifier cannot skip its own tests.
- `test` is gated only because its Markdown reads move out; that is the larger part of the work.
- A docs-only run cannot be shown on GitHub before this merges, because a pull request uses its own `ci.yml`. The first docs-only pull request afterwards is the evidence.
