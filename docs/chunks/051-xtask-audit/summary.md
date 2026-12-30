# 051: Audit every xtask command (summary)

## What we are building

A written audit of every `cargo xtask` command: its options, how it runs, its tests and its documentation, plus a keep, delete or replace verdict on each custom check (taking over #270). No code changes.

## Why

`xtask` is about 38,000 lines, grown chunk by chunk and never reviewed as a whole. Some of it may be inconsistent, hard to change, or not worth keeping.

## Diagram

```mermaid
flowchart LR
  A[Read and measure] --> B[Findings per command]
  B --> C[Ranked recommendations]
  C --> D[Review]
  D --> E[You accept or reject]
  E --> F[Follow-up issues]
```

## What changes for a reader of the code

A new research note, `docs/research/xtask-audit/`: one file per command group, one for custom checks, one for cross-cutting findings and one for recommendations.

## What the maintainer needs to decide or understand

- You accept or reject every recommendation with the pull request open, before the merge go-ahead.
- Every open `xtask` issue gets a keep, change, merge or close verdict, which you accept or reject the same way.
- Recommendations may be large (a parser crate, renames, splitting the crate, deleting checks). Each states its cost and what it breaks.
- Mutation testing covered most check modules, not all: `select.rs`, `close_out.rs`, `spike.rs` and the test-only files were not measured.
- Gaps found in `guard-push` and `check-settings` are filed as public issues #325 and #326; the note links them.
- "No recorded catch" for a check means the records show none, not that it never caught anything.
