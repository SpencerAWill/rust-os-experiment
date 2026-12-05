# Chunks

Status: Living (2026-11-27). One folder per chunk: its spec, plan and log. Each chunk is a GitHub issue titled with its ID, which holds its status and order; the [roadmap](../roadmap.md)'s history table indexes the chunks up to M0.2.

## When this applies

- You start, resume or review a chunk ([workflow](../workflow.md)).
- You want to know how something was designed, or why a spec says what it says.

How far to trust a spec, a plan and a log: the `chunks/` row of [docs/README.md](../README.md#contents); how chunk folders are named and when a plan becomes historical: its [conventions](../README.md#conventions).

## Contents

- `_template/`: `spec.md`, `plan.md` and `log.md`, copied into a new chunk's folder.
- `m*/`: one folder per chunk, `m<N>.<n>-<slug>/`, holding `spec.md`, `plan.md` and `log.md` .
- `0*/`: chunks numbered in the order they run ([chunk 006](006-chunk-sequence-numbers/spec.md), in progress).
