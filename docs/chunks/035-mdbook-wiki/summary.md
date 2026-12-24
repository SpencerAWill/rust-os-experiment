# 035: mdBook project wiki with subsystem overview pages (summary)

## What we are building

An [mdBook](https://rust-lang.github.io/mdBook/) under `book/` with eight short pages: the whole system, boot path, memory, privilege model, the [exokernel](../../glossary.md#contents) interface, the crates, running it and planned work. Each page links to the [ADRs](../../glossary.md#contents) and chunks behind it. `cargo xtask book` builds it and `cargo xtask ci` runs that build.

## Why

Today the design is spread over 35 chunk folders and 94 research files that record history. Learning how the system works now means reading many documents and diffing them in your head.

## Diagram

```mermaid
flowchart LR
  P[book/src pages] --> M[mdbook + mmdr]
  M --> B[target/book]
  C[check-docs: length, headings, links] --> P
  CI[cargo xtask ci] --> M
  CI --> C
  S[Stage 7 close-out] -->|update page| P
```

## What changes for a reader of the code

- `book/`: the book source and its README (tool pins, how to add a page).
- `xtask`: a `book` command, a `book` check in `check-docs`, pins shown by `doctor`.
- `.github/workflows/ci.yml`: a `book` job.
- `//!` summaries on `kernel::mem`, `kernel::cap`, `kernel::trap`, `abi` and `hw`; history notices in three READMEs; one new close-out rule in stage 7.

## What the maintainer needs to decide or understand

Decided: build-time `mdbook-mermaid-mmdr` (it does not fail on a broken diagram, so `xtask book` checks the built HTML), `book/` at the root, tools installed by pinned `cargo install` outside the workspace, no ADR, history marked in READMEs only, the `book` CI job not a required check yet. Plan step 1 found that the renderer does not fail on a broken diagram; the spec was amended for that.
