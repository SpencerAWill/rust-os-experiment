# 051: Audit every xtask command (summary)

## What we are building

A written audit of every `cargo xtask` command: its options, how it runs, its tests and its documentation, plus a keep or delete verdict on each custom check (taking over #270). No code changes.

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
- Recommendations may be large (a parser crate, renames, splitting the crate, deleting checks). Each states its cost and what it breaks.
- Mutation testing may run for up to 3 hours in Docker, and you may have to start it.
- "No recorded catch" for a check means the records show none, not that it never caught anything.
