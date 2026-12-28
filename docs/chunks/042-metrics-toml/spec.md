# 042: move the chunk metrics out of log.md into metrics.toml

- **Status:** Implemented (PR #254, 2026-12-28)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #252
- **Estimated size:** about 350 changed lines, excluding tests, lockfiles and generated files (the conversion of the chunk folders is generated and sits in the chunk folders' own files)

## 1. Summary

Each chunk's metrics move from a fenced TOML block under `## Metrics` at the end of `log.md` to a file `metrics.toml` beside it, with the same keys and tables. `cargo xtask log` appends entries to the end of `log.md` with no heading to find, `log metrics` edits `metrics.toml`, and `cargo xtask metrics` reads it. The existing chunk folders are converted in the same change, so one format is supported; `cargo xtask metrics` prints the same values before and after.

## 2. Goals and non-goals

Goals:

- `log.md` holds the status line, a comment and entries only; `metrics.toml` holds only the metrics.
- No code or document needs "keep this section last", a heading search or a fence search.
- One format: no reader of the old block remains.

Non-goals:

- The format of `log.md` entries, tags and the status line (the issue excludes it).
- New Metrics keys (#138) and totals computed from the review lines (#169).
- Grill gaps G8 and G9 of #249 (they stay open there). G7, the `## Metrics` heading check, is closed here because the check goes away.
- Changing `.claude/settings.json`: `Bash(cargo xtask metrics)` and the `log` rules stay as they are.

## 3. Guide-level explanation

A new chunk's claim copies three files, `spec.md`, `log.md` and `metrics.toml`, from `docs/chunks/_template/`. In stage 5 and stage 7 the main session runs the same commands as before:

```sh
cargo xtask log metrics add rounds.code 1
cargo xtask log metrics ids add xtask-6
cargo xtask tokens 042 | cargo xtask log metrics tokens
```

They now change `docs/chunks/042-metrics-toml/metrics.toml`. `cargo xtask log decision '...'` adds a line at the end of `log.md`.

## 4. Reference-level design

### 4.1 The file

`docs/chunks/<NNN>-<slug>/metrics.toml` is a TOML document, not Markdown: the keys and tables of today's block (`[rounds]`, `[findings.<kind>]`, `[lesson_covered]`, `[simplify]`, optional `backfilled` and `[tokens."<role>"."<model>"]`), with a two-line leading `#` comment (amended at the maintainer's request after approval, to keep the format's definitions in one place, docs-2): `# Chunk metrics. Fill in with `cargo xtask log metrics ...` (stage 5), check in stage 7.` and `# A missing key means not recorded; never guess one. Definitions: docs/chunks/README.md#metrics`. The long explanation of the old comment (what a count is, `lesson_covered`, `[simplify]`, the `[tokens]` tables) moves, once, to a "Metrics" section of `docs/chunks/README.md`. The template is `docs/chunks/_template/metrics.toml`; `xtask/fixtures/metrics-template.txt` is its copy for tests, as `log-template.txt` is for the log. The template's `log.md` keeps its status line and its `<!-- Append-only ... -->` comment, loses the `## Metrics` section, and its comment no longer says the section is last.

### 4.2 `log.md` without the block

- `append_entry` adds the line after the last line of the log, adds a line break first if the text does not end with one, and uses the line ending of the last line (CRLF stays CRLF). It no longer fails for a missing heading.
- `show` no longer stops at a `## Metrics` line; an old line `## Metrics` is an ordinary heading that ends an entry's continuation.
- `check_show` in `check-docs` loses its "entries are above `## Metrics`" hint.

### 4.3 `metrics.toml` readers and writers

- `metrics::parse_log(text)` becomes `parse_metrics(text)` over the whole file; `metrics_block` goes. A TOML parse error keeps the note "the metrics file does not parse: ...". A chunk folder without `metrics.toml` prints `-` for every metrics cell, with the note `no metrics.toml`; it is not read from `log.md` as a fallback.
- `log metrics set|add|ids add|tokens` edit the same file by the same line-based rules as today, over the whole file instead of the block's span (`block_span` becomes the whole text). Errors keep their words with "the Metrics block" replaced by "`metrics.toml`"; a missing key is still an error and none is created; a missing file is an error that names the path and writes nothing.
- The file is opened as `log.md` is: a symlink at the file or the folder is refused before anything is written, under the same lock (xtask-18).
- `cargo xtask metrics --fetch` and the status-line reader still read `log.md`, for the status line only.

### 4.4 `check-docs`

`check-docs` reads `docs/chunks/_template/metrics.toml` itself (it loads only Markdown today, so this is a direct read of that one path; a missing file is a problem) and `templates.rs` runs the operations of its log check on the right texts: `append_entry`, `show` and `set_status` on the log template; `parse_metrics`, `set_metric` and `add_metric` (each integer key of the template), `add_lesson_id` and `replace_tokens` on the metrics template. A key deleted from the template is still caught by the parser's `None` fields (xtask-26). As in chunk 040, the fixtures are copies for unit tests and nothing compares them with the templates.

Unit-test fixtures that embed a `## Metrics` block (`close_out.rs`, `pr_body.rs`, `chunk_status.rs`, `xtask/tests/log_concurrent.rs`, `log.rs`, `metrics.rs`) are updated to the new layout.

### 4.5 The conversion

A one-off script, run once in the same commit as the code change and not kept (*main session's call*), converts every `docs/chunks/<NNN>-*` folder, this chunk's included. For a `log.md` with a `## Metrics` block, the block's toml body (without fences) moves to `metrics.toml` under the new template's two-line comment (*main session's call*: the old comments say "keep this section last" and differ between chunks, so they are not copied), and the heading, the block's comment, the fence and the blank lines before the section are removed from `log.md`, wherever the block sits: entries written after it (this chunk's, claimed from the old template) stay in order, and one trailing line break stays. Chunks 000 and 006 to 009 have no block: each gets an empty (zero-byte) `metrics.toml`, so their cells stay `-` and nothing is invented. Chunk 024 mentions the heading in entry text, not as a heading line; it is not changed. Chunk 013 has a filled toml block without the heading line (its `log.md` records this as a defect), so `cargo xtask metrics` prints `-` for its metrics cells today; the maintainer chose to move its data, so after the change its cells show the recorded values. That is the one named exception to R6. `cargo xtask metrics` run before the change and after prints the same cells for every other chunk; only the notes may differ.

### 4.6 Documents and skills

These name the new file and lose "last section", "heading" and "fence" wording: `docs/workflow.md` (the `log.md` bullet), `docs/maintainers.md` (the deletion-pass line), `docs/chunks/README.md`, `docs/README.md`, `CONTRIBUTING.md` (the lists of a chunk's files), `xtask/README.md` (the `metrics`, `tokens` and `log` rows), the `chunk` skill (claim step 3 copies three files; `resume`'s "only the folder's `spec.md` and `log.md`, byte for byte" checks and the stage 5 and 7 mentions of the block), and the `grill` skill (the step 2 heading check is removed). The skill trials are replayed (tooling-7), and G7 of `.claude/skills/grill/trials/draft-spec.md` is closed.

## 5. Requirements

- **042-R1** A new chunk folder MUST hold `metrics.toml` copied from `docs/chunks/_template/metrics.toml`, and `docs/chunks/_template/log.md` MUST NOT contain a `## Metrics` heading or a toml block.
- **042-R2** `cargo xtask log metrics set`, `add`, `ids add` and `tokens` MUST edit the chunk's `metrics.toml` with the behaviour they have today on the block, and MUST fail without writing when the file is missing, is a symlink, or its folder is.
- **042-R3** `cargo xtask log <tag> "<text>"` (and `--attach`, `review`) MUST append to a `log.md` that has no `## Metrics` heading, keeping the file's line endings, and `log show` MUST NOT treat a `## Metrics` line as the end of the entries.
- **042-R4** `cargo xtask metrics` MUST read the counts and tokens from `metrics.toml`, print `-` for a chunk without it, and MUST NOT read a block from `log.md`.
- **042-R5** After the change, no `log.md` under `docs/chunks/` MUST have a `## Metrics` heading line or a toml fence line (a mention in entry text is not one), and every chunk folder that had a `log.md` MUST have a `metrics.toml`.
- **042-R6** `cargo xtask metrics` MUST print the same cells for every existing chunk before and after the conversion, except chunk 013, whose metrics cells show its recorded values instead of `-` (4.5); notes MAY name the new file.
- **042-R7** `cargo xtask check-docs` MUST check the templates as 4.4 says, and MUST fail when `_template/metrics.toml` is missing or loses a key, or when a template operation fails.
- **042-R8** The documents and skills of 4.6 MUST describe the new file, and no document or skill MUST still describe the `## Metrics` block, except the historical chunk folders and research notes.
- **042-R9** The `chunk` and `grill` skill trials affected MUST be replayed at the fixing commit, and G7 of the grill trial MUST be closed.

## 6. Cross-cutting concerns

- **`unsafe`:** none; `xtask` is safe Rust.
- **Privilege and trust boundaries:** the writers refuse symlinks at the file and its folder before any write (042-R2); `metrics.toml` text from a branch is data parsed by `toml`; no new input path.
- **Architecture portability:** n/a, host tooling only.
- **Concurrency and memory ordering:** the edit commands lock `metrics.toml` itself the way `log.md` edits lock the log (xtask-18); edits of the two files are independent.
- **Interfaces and ABI:** the command line is unchanged; the file layout of a chunk folder gains `metrics.toml`. There are no other consumers (maintainer's note: API breaks are fine).
- **Goals and scenarios (ADR 0003):** no effect: workflow tooling.
- **Hardware and specification assumptions:** none.
- **Testing level:** host unit tests (round trips of each writer through the reader, xtask-20; CRLF copies, xtask-2), `check-docs` on the real tree, and the before/after `cargo xtask metrics` comparison.
- **Performance:** n/a.
- **Documentation:** 4.6.
- **Policy changes:** `check-docs` template checks change (4.4). Added after approval, at the maintainer's request, when the step 5 replays of `light-tier` (G21) and `review-replay` (G29) found two gaps: `xtask/src/changed.rs` counts a chunk folder's `metrics.toml` as docs-only, so a chunk that adds one can stay in the light tier and skip the jobs a docs-only change skips (`docs/workflow.md` condition 2 says so); and `resume` copies the template into a claimed folder that lacks `metrics.toml`. Two wording fixes follow from the same cause (G22, G23): stage 1 leaves the lessons glob out of the tier check, and stage 5 and the workflow record `n/a: docs-only diff` instead of `n/a: Markdown-only diff`. The spec names them, so they are not a stop-and-ask. No ADR, CI-enforced rule text or `.claude/settings.json` change.

## 7. Alternatives considered

- **Create `metrics.toml` on first `log metrics` use:** more forgiving, but it hides a claim that skipped the file and the binary would embed the template. Rejected; the claim copies it.
- **No file for the five chunks without a block:** keeps the same `-` with no file. The maintainer chose an empty file so every folder has one.
- **A `metrics.toml` with the template's zero counts for those five:** would print zeros where nothing was recorded. Rejected (042-R6).
- **Keep reading the old block as a fallback:** a second format to support, which the issue rules out.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 042-R1 | `check-docs` on the template; a test that the template log has no heading or fence |
| 042-R2 | unit tests of each edit op on the metrics template, a missing file, a symlinked file and folder with the target unchanged |
| 042-R3 | unit tests of `append_entry` and `show` with LF and CRLF text, no heading, and a stray `## Metrics` line |
| 042-R4 | unit tests of `parse_metrics`, a folder without the file, and a log carrying a stale block |
| 042-R5 | `grep -r` over `docs/chunks/*/log.md` for the heading and fence lines (naming the paths it covers, specs-1), and a listing of the chunk folders without `metrics.toml` |
| 042-R6 | `cargo xtask metrics` output saved before (`metrics-before.txt`, scratchpad, from `main`) and after the conversion, compared cell by cell; the diff (013's cells and the notes) is listed in `log.md` with the commit it ran on (its own plan step, specs-11) |
| 042-R7 | `check-docs` unit tests of a template with a missing key, a missing file and a failing operation |
| 042-R8 | `grep -rn 'Metrics block\|## Metrics'` over the files of 4.6, and review-docs |
| 042-R9 | `trial-replay` of each trial `cargo xtask trials` selects for the changed skill files (at least the grill `draft-spec` trial and `chore-lane-m02`, which mention the block) at the fixing commit, in the pull request's Reviews section (its own plan step, specs-11) |

## 9. Done when

- [x] A new chunk has `metrics.toml`, and `log metrics` and `log metrics tokens` edit it. Done: `xtask/tests/log_metrics_file.rs`, run in `cargo xtask test`.
- [x] No `log.md` under `docs/chunks/` has a `## Metrics` block, and appending an entry does not need one. Done: `cargo xtask check-docs` finds no `## Metrics` block and the log tests append without one.
- [x] `cargo xtask metrics` prints the same values for existing chunks before and after the conversion. Done: `cargo xtask metrics` printed the same values before and after the conversion, differing only for chunk 013 (the named exception, R6) and chunk 042's own plan-pause cell (step 2 of the plan).
- [x] The documents and skills of 4.6 describe the new file; G7 of the grill trial is closed. Done: documents and skills updated; G7 of the grill trial closed.
- [x] `cargo xtask ci` passes. Done: full `cargo xtask ci` exited 0 at 642293a; CI on the pull request is pending.

## 10. Open questions

None.

## 11. Prior art and sources

n/a: an internal format change.
