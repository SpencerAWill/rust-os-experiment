# Workflow measurement, chunks 010 to 023

Status: Draft (2026-12-15). All six parts written in chunk 024, not yet reviewed ([#135](https://github.com/SpencerAWill/rust-os-experiment/issues/135)); it decides nothing and has no ADR.

> **Provenance.** Written on 2026-12-15 by `researcher` agents for [#135](https://github.com/SpencerAWill/rust-os-experiment/issues/135) from this repository's own records: each chunk's `log.md` and its `## Metrics` block, `cargo xtask metrics`, `cargo xtask tokens`, the merged commits on `main`, the Claude Code session logs of this checkout (read by `jq` over named fields; only counts, sizes and timestamps were kept), one timed `cargo xtask ci`, and `gh` reads of issues and pull requests. Every figure points to the entry of [the chunk 024 log](../../chunks/024-measure-workflow/log.toml) that holds the command, the commit it ran on and its output, named by date and the entry's first words (for example log 2026-12-15, "RESULT step 1 metrics"). A `-` from a tool is reported as *not recorded*, never filled in. Statements that follow from the figures rather than being printed by a command are labelled *reasoning*; claims that could not be confirmed say *unverified* and what was tried. No session-log text, prompt or local path is reproduced.

## Contents

| File | Part | What it covers |
|---|---|---|
| [`a-sample-and-method.md`](a-sample-and-method.md) | A (A.1 to A.5) | The 14 chunks by declared Kind, the sources and commands, what each source failed to record, how the outliers 014 and 016 are handled, and the sample's limits |
| [`b-reviews-and-findings.md`](b-reviews-and-findings.md) | B (B.1 to B.6) | Reviewer runs, estimated review batches and findings by severity per chunk and per reviewer kind, `lesson_covered`, the simplify pass, summaries by Kind, and whether findings unique to one reviewer kind can be derived |
| [`c-tokens-and-size.md`](c-tokens-and-size.md) | C (C.1 to C.6) | Tokens per role and per chunk, the headline metric, changed lines against the issue's Size, the ordering with cache reads included, wall-clock where recorded |
| [`d-context-and-waits.md`](d-context-and-waits.md) | D (D.1 to D.7) | Main-session context growth per chunk, the context at the plan pause and the review pause and what a fresh start saves, what the logs cannot show, the maintainer's four waits, and a proposed `[waits]` field |
| [`e-ci-time-and-escapes.md`](e-ci-time-and-escapes.md) | E (E.1 to E.7) | `cargo xtask ci` wall time in total and per step and the timing's limits; escapes by the bounded search and the retrospective, the unattributed #104, and recording escapes with `escaped-from` |
| [`f-recommendations.md`](f-recommendations.md) | F (F.1 to F.5) | Do, defer or decline on items 3, 5 and 10 of [#71](https://github.com/SpencerAWill/rust-os-experiment/issues/71), the limits and the follow-up issues |

Verdicts (F.1 to F.3): item 3, scale ceremony to Size, **defer**; item 5, remove the two pauses by design, **defer**; item 10, which stages earn their keep, **defer** (a proxy).

## Conventions

- Part labels (A to F) and section labels (A.1, B.2, ...) are stable: a label is never renumbered and always lives in the file the table gives.
- Each part has its own status line and links back here; relative links are written from this folder.
- "Kind" is the chunk's declared kind from its spec's `**Kind:**` line (`build` or `research`); "reviewer kind" is a key of the `## Metrics` block (`code`, `security`, `docs`, `spec`, `conditional`, `sources`, `trial_replay`).
- Commits are cited by full hash.
