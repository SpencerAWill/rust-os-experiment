# Chunks

Status: Living (2026-12-05). One folder per chunk, numbered in the order the chunks started: its spec, plan and log. Each chunk is a GitHub issue, which holds its status and order; how a chunk is named before and after it starts is in [workflow.md](../workflow.md#from-issue-to-chunk). The [roadmap](../roadmap.md)'s history table indexes the chunks up to M0.2.

Chunk folders are history: read them to learn why something was built a certain way, not to learn how the system works now. For that, start at the [book](../../book/README.md).

## When this applies

- You start, resume or review a chunk ([workflow](../workflow.md)).
- You want to know how something was designed, or why a spec says what it says.

How far to trust a spec, a plan and a log: the `chunks/` row of [docs/README.md](../README.md#contents); how chunk folders are named and when a plan becomes historical: its [conventions](../README.md#conventions).

## Contents

- `_template/`: `spec.md`, `plan.md`, `log.toml`, `metrics.toml` and `summary.md`, copied into a new chunk's folder.
- `0*/`: one folder per chunk, `<NNN>-<slug>/`, holding `spec.md`, `plan.md`, `log.toml` (before chunk 043 the log was `log.md`; the conversion kept every entry and its text), `metrics.toml` (before chunk 042 the metrics were a `## Metrics` block in the log; the conversion moved them, and gave chunks that recorded none an empty file) and, from chunk 034, `summary.md` (the one-page summary; [034](034-chunk-loop-summary-diagram/spec.md)), and `attachments/` when a log entry points to a file (`cargo xtask log --attach`).

## Log

A chunk's `log.toml` is its append-only record; write it with `cargo xtask log`, never by hand ([workflow.md](../workflow.md)). It holds `title` and `status` (`Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out), then one `[[entry]]` table per entry:

```toml
[[entry]]
time = "2026-12-28T20:04Z"
tag = "done"
text = "one line, at most 1000 bytes"

[[entry]]
time = "2026-12-28T21:10Z"
tag = "done"
agent = "review-code"
findings = { blocker = 0, should_fix = 1, nit = 2 }
text = "optional note"
```

- `time` is a string, `YYYY-MM-DDTHH:MMZ`, or `YYYY-MM-DD` in older entries.
- `tag` is `done`, `decision`, `surprise`, `dead-end` or `lesson?` (a candidate lesson for stage 6, [docs/lessons/README.md](../lessons/README.md)). A few converted entries keep an older word such as `note`; `log show` prints them and `--tag` selects them.
- `agent` and `findings` appear together on a review result (`cargo xtask log review`), which `chunk status` counts and `pr-body` copies.
- Any other key is a `check-docs` problem. A text over 100 columns is written as a wrapped multi-line string; `log show` prints it unwrapped.

## Metrics

A chunk's `metrics.toml` holds the review rounds and counts of its chunk; fill it in with `cargo xtask log metrics ...` in stage 5 and check it in stage 7 ([workflow.md](../workflow.md)). A key that is absent means not recorded; never guess one.

- **Counts** (`[findings.<kind>]`) are distinct findings raised, summed over all rounds of that reviewer kind.
- **`lesson_covered`** counts findings an existing lesson already covered (the Recurrence definition in [docs/lessons/README.md](../lessons/README.md)), with the lesson IDs the reviewers named as `covered: <lesson-id>`.
- **`[simplify]`** is the size of the simplify commit (0 when it changed nothing).
- **`[tokens."<role>"."<model>"]`** tables are optional; they come from `cargo xtask tokens <NNN>` ([xtask/README.md](../../xtask/README.md)), pasted at close-out.

## Old chunk IDs

History: chunks that ran before [chunk 006](006-chunk-sequence-numbers/spec.md) were named `M<N>.<n>` and their folders `m<N>.<n>-<slug>/`. Their documents, commits and issues still use those IDs; this table maps them.

| Old ID | Number | Pull request |
|---|---|---|
| M0.0 | [000](000-foundations/spec.md) | #1 |
| M0.1 | [001](001-dev-environment/spec.md) | #11 |
| M0.2 | [002](002-process-sync/spec.md) | #14 |
| M0.3 | [003](003-host-safety/spec.md) | #17 |
| M0.4 | [004](004-spike-runner/spec.md) | #19 |
| M1.7 | [005](005-goals-hardware-baseline/spec.md) | #42 |
