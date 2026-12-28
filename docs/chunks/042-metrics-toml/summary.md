# 042: move the chunk metrics out of log.md into metrics.toml (summary)

## What we are building

Each chunk's review counts and token totals move out of a fenced block at the end of `log.md` into their own file, `metrics.toml`, in the chunk folder. The keys stay the same. All existing chunk folders are converted in the same change.

## Why

`log.md` is an append-only prose log, yet it also holds data that only tools read. `xtask` has to find a heading and a fence inside Markdown, keep new entries above them, and fail when the heading is missing. Separate files remove that.

## Diagram

```mermaid
flowchart LR
  A[log.md: entries + Metrics block] --> B[log.md: entries only]
  A --> C[metrics.toml: the same keys]
  D[cargo xtask log metrics] --> C
  E[cargo xtask metrics] --> C
```

## What changes for a reader of the code

- `xtask/src/log.rs`: appending no longer looks for a heading; the metrics edits work on the whole of `metrics.toml`.
- `xtask/src/metrics.rs`: reads `metrics.toml` instead of the block.
- `xtask/src/check_docs/templates.rs` and a new fixture: check the new template.
- `docs/chunks/_template/metrics.toml`: new; the claim step copies it.
- The workflow, maintainer and README documents, and the `chunk` and `grill` skills, describe the new file.

## What the maintainer needs to decide or understand

Five old chunks (000, 006 to 009) had no block; they get an empty `metrics.toml` so their table cells stay `-`. Chunk 013 has data but no heading, so its cells change from `-` to real values: the one exception. For every other chunk, `cargo xtask metrics` prints the same cells before and after. Two rules were added after approval, at the maintainer's request: a chunk folder's `metrics.toml` counts as docs-only for the light tier and the CI skip, and `resume` copies the template into an older chunk's folder. One thing to be able to explain: metrics are data in a TOML file, the log is prose, and neither needs to know where the other ends.
