# 034: Chunk summary, glossary and comprehension check (summary)

<!-- Link a term to the glossary on first use. -->

## What we are building

A one-page `summary.md` in every [chunk](../../glossary.md) folder from 034 on, a project glossary, and a short comprehension check at the spec-approval and merge [waits](../../glossary.md). `check-docs` enforces the summary's headings, 300-word cap and a diagram.

## Why

Chunk documents are written for agents. Approvals are given on skimmed text, and nothing checks that the maintainer can say what is being built.

## Diagram

```mermaid
flowchart LR
  A[Stage 1: draft spec + summary] --> B[Stage 2: explain + 2-3 questions]
  B --> C[Spec approval]
  C --> D[Stages 3-6]
  D --> E[Close-out: summary updated]
  E --> F[Explain + questions]
  F --> G[Merge go-ahead]
```

## What changes for a reader of the code

`xtask/src/check_docs/summary.rs` is new and called from `check`. Stage files 1, 2 and 7 gain steps. No product code changes.

## What the maintainer needs to decide or understand

No new wait. Chunks 000 to 033 are exempt; 033 has a retroactive summary as the trial. Left open: from chunk 035 a branch fails `check-docs` until stage 1 commits `summary.md`, and two skill follow-ups (#213, #214).
