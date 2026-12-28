# 043: convert the chunk log from log.md to log.toml (summary)

## What we are building

A chunk's log becomes a [TOML](../../glossary.md) file, `log.toml`, with one table per entry (`time`, `tag`, `text`, and review counts for review results) and long text wrapped over several lines. The `cargo xtask log` commands keep their form. The 43 existing logs, and this chunk's own, are converted by one-off scripts.

## Why

`log.md` is a list of long unbroken lines with no space between them, hard to read, and its fields are recovered by parsing text. A TOML file holds the fields as keys, wraps text for the eye and can refuse a write that would break it.

## Diagram

```mermaid
flowchart LR
  A[cargo xtask log] --> B[log.toml]
  B --> C[log show]
  B --> D[chunk status, pr-body, close-out]
  B --> E[check-docs]
```

## What changes for a reader of the code

`xtask/src/log.rs` writes and shows entries through a parse of the file; `chunk_status.rs`, `pr_body.rs`, `close_out.rs` and `metrics.rs` read through the same function. `check-docs` parses every log. `docs/chunks/_template/` holds `log.toml`; the documents and skills that name `log.md` name the new file.

## What the maintainer needs to decide or understand

The conversion is the risk: old entries have sub-bullets, tables and a few unusual tags, so the script reports what it cannot place and those are fixed by hand. The check is that `log show --full` prints the same for every chunk before and after.
