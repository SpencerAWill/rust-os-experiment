# 052: Run xtask's tool commands from the root and match CI (summary)

## What we are building

Five small fixes to `cargo xtask` from the audit, so that a local run checks the same files with the same warning rules as CI.

## Why

`typos` can pass from a subdirectory on a file it never read. A warning can pass locally and fail CI. Nothing keeps `ci` and `ci.yml` in step. `mutants` cannot test `xtask` at all.

## Diagram

```mermaid
flowchart LR
  X[cargo xtask] -->|repository root, -D warnings| T[fmt, clippy, doc, test]
  W[ci.yml] <-->|new test| C[ci step list]
```

## What changes for a reader of the code

- `xtask/src/main.rs`: tool runs get a directory and flags; the library-detection code goes.
- `check_unsafe.rs`, `metrics.rs`, `spike.rs`: one small fix each.
- A new test compares `ci` with the workflow files.
- Tests cover that each tool process gets its directory and environment, and that a failure is an error.
- `xtask/README.md` says what changed.

## What the maintainer needs to decide or understand

- Warnings now fail a local `cargo xtask test`, and a `RUSTFLAGS` from your shell is replaced.
- Each set of warning flags gets its own build.
- Warnings in the code inside doctests are still not denied.
- The `mutants` command needs Docker, so you run it, on the final code.
