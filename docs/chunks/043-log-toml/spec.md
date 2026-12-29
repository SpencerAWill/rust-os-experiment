# 043: convert the chunk log from log.md to log.toml

- **Status:** Implemented (PR #259, 2026-12-29)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** #252 (done, chunk 042) · **Decides:** no ADR
- **Issue:** #253
- **Estimated size:** about 600 changed lines, excluding tests, lockfiles and generated files (the conversion of the existing logs is generated and sits in the chunk folders' own files)

## 1. Summary

A chunk's log moves from `log.md`, one long unbroken line per entry, to `log.toml`: one `[[entry]]` table per entry with `time`, `tag` and `text`, and `agent` and `findings` on a review result, with long text wrapped across lines. `cargo xtask log`, `chunk status`, `pr-body` and `close-out` read and write the new file through the same commands, and `log show` prints the same lines it prints today. The 43 existing chunk logs (000 to 042) and this chunk's own are converted by one-off scripts in the same change, and the template by hand, so one format remains.

## 2. Goals and non-goals

Goals:

- A person can read a log: each entry is a table with blank lines around it and text wrapped at 100 columns.
- The fields of an entry (time, tag, review counts) are TOML keys, not parsed out of text.
- An append that would leave the file unparsable is refused, and `check-docs` fails on a log that does not parse.
- One format: no reader of `log.md` remains in `xtask`.

Non-goals:

- New tags, new entry fields beyond `agent` and `findings`, or changes to the 1000-byte text limit.
- The metrics (already `metrics.toml`, chunk 042) and the command line of `cargo xtask log`.
- Keeping the Markdown headings and the long comment of the old log: the explanation of the file format moves to `docs/chunks/README.md`.

## 3. Guide-level explanation

A new chunk's claim copies `spec.md`, `log.toml` and `metrics.toml` from `docs/chunks/_template/`. Commands are unchanged:

```sh
cargo xtask log decision "scope: ..."
cargo xtask log review code 0/1/2 "text"
cargo xtask log show --tag decision --tail 15
```

The first adds this to the end of `log.toml`:

```toml
[[entry]]
time = "2026-12-28T20:04Z"
tag = "decision"
text = "scope: ..."
```

and a text longer than the line is written as a multi-line string whose line ends are backslashes, so a reader sees short lines and the parser joins them again.

## 4. Reference-level design

### 4.1 The file

`docs/chunks/<NNN>-<slug>/log.toml` is a TOML document: leading `#` comment lines, a `title` key, a `status` key (`Living (date)` or `Historical: PR #n (date)`, as the Markdown status line holds today), then the entries:

```toml
# Chunk log. Append-only; write it with `cargo xtask log ...`, never by hand. Format: docs/chunks/README.md#log
title = "043 log: log.toml"
status = "Living (2026-12-28)"

[[entry]]
time = "2026-12-28T20:04Z"
tag = "done"
text = "..."

[[entry]]
time = "2026-12-28T21:10Z"
tag = "done"
agent = "review-code"
findings = { blocker = 0, should_fix = 1, nit = 2 }
text = "optional note"
```

- `time` is a string: `YYYY-MM-DDTHH:MMZ`, or `YYYY-MM-DD` for the older entries that have no time. A string, not a TOML datetime, because a datetime needs seconds.
- `tag` is one of the five tags (`done`, `decision`, `surprise`, `dead-end`, `lesson?`) for a new entry; a converted entry may carry another word (4.5), which `show` prints and `--tag` can select.
- `agent` and `findings` appear together on a review result and nowhere else; `text` may be absent there (an empty note). `agent` is one of the reviewer names `log review` accepts today; `findings` has the three integer keys of `metrics.toml`.
- Any other key is a `check-docs` problem (a typo guard).

### 4.2 Writing

- An append adds one blank line, the `[[entry]]` table and a trailing line break after the last line of the file, in the file's line ending (CRLF stays CRLF). It checks the same rules as today (tag, 1000 bytes, no control characters) and parses the result with `toml`; if that fails or the entry did not come back with the same fields and text, nothing is written and the error says so.
- The rules for new text are those of today: one line, no control character other than a tab, at most 1000 bytes (`--attach` appends the pointer `(see attachments/<name>)` to a one-line text; it puts no newline in an entry). The encoder still handles a newline, because a converted entry holds some and the tests feed it one.
- Text is written as a basic string (`"..."`), escaping `\`, `"` and control characters. Text longer than 100 columns, or with a newline, is a multi-line basic string `"""`: a newline in the text is a newline in the string, and a wrap is a `\` at the end of a line, placed only after a single space that is followed by a non-space, so the parser trims nothing it should keep.
- `log status` replaces the value of the `status` line in place; the other edits are appends. The lock, the refusal of a symlink at the file or its folder, and the `--attach` rules are those of `log.md` today (xtask-18).

### 4.3 Reading

`log show` parses the file and prints each entry as `- <time> <tag> <text>` (a review result as `- <time> done review <agent> <b>/<s>/<n>[: <text>]`, `agent` printed without a changed name), the text unwrapped; a text with newlines prints its first line and, with `--full`, the rest after it, every line as stored (leading spaces kept, a `\r` dropped). `--tag` and `--tail` filter as today. Unlike `show` of `log.md`, which hides an entry whose tag is not one of the five and cuts `--full` at the first blank line, the new one prints every entry and the whole text (*main session's call*: the old cut was an accident of the line format, and the 11 old entries it hid are in the log on purpose). `chunk status`, `pr-body` and `close-out` read the status, the entries and the review results through one parse function; `metrics --fetch` and the status-line reader read `status`. A log that does not parse is an error naming the path and the TOML message, never an empty result.

### 4.4 `check-docs`

`check-docs` reads `docs/chunks/_template/log.toml` and every tracked `docs/chunks/*/log.toml` (not Markdown, so a direct read as for `metrics.toml`), and reports a problem for: a file that does not parse; a missing `title` or `status`; an entry missing `time`, `tag` or `text` (a review result may lack `text`); an unknown key; `agent` without `findings` or the reverse; a malformed time; and a `log.md` left in any chunk folder or in the template. `templates.rs` runs `append_entry`, `show` and `set_status` on the template as it does today. A key deleted from the template is still caught by the parser's `None` fields (xtask-26).

### 4.5 The conversion

One-off scripts, run once in the same commit as the code change and not kept, convert every `docs/chunks/<NNN>-*/log.md`, this chunk's included, to `log.toml` and delete the `log.md` (`git mv` then rewrite, so history follows):

- The first heading becomes `title` (without `# `); the status line becomes `status`; the comment block and blank lines are dropped.
- An entry line `- <date>[T<time>Z] <word> <text>` starts an entry; every following line up to the next entry line, joined with newlines, trailing blank lines removed, is part of its text (sub-bullets, tables and indented blocks are text, which keeps `show --full` equal).
- A review result `review <agent> <b>/<s>/<n>[: <text>]` becomes `agent`, `findings` and `text`.
- A word that is not a known tag (`note`, `lesson-outcome`, `decision:` with a colon) keeps its word as `tag`, with a colon moved from the tag to the text; the script prints each such entry and each line it cannot place (before the first entry, or after a heading), and these are settled by hand, one by one, with the maintainer informed (*main session's call*, "do them manually if they are touchy").
- A continuation line keeps its leading spaces and its text as written.
- Every Markdown link, code path or comment that points at a chunk's `log.md` or at `_template/log.md` is rewritten to `log.toml` by script, in any file, including research notes, ADRs (the two links of ADR 0005 and ADR 0011, nothing else of an ADR changes), `CHANGELOG.md` links and the comment in `crates/kernel-image/src/entry.rs` (*main session's call*: R7 needs every link to resolve, and the spec names these files, so no ADR rule is broken). Prose that names the file without a path ("the log.md entry", a lesson's *Why*), and the `git show <rev>:<path>/log.md` fixtures of skill trials, stay: they describe the past or a pinned revision. The documents that describe how the log works are rewritten by hand (4.6).

### 4.6 Documents and skills

These describe the new file: `docs/workflow.md` (the log bullet), `docs/chunks/README.md` (a "Log" section with the format, as "Metrics" holds the metrics'), `docs/README.md`, `CONTRIBUTING.md`, `AGENTS.md`, `xtask/README.md` (the `log`, `chunk status`, `pr-body` and `close-out` rows), the `chunk` and `grill` skills, the agent files that name `log.md`, `docs/chunks/_template/` (`log.toml`; `plan.md` mentions), and the lessons that name it (a lesson's text is edited only where it names the file or how it is read; tooling-23 stays valid). The skill trials are replayed (tooling-7).

## 5. Requirements

- **043-R1** A new chunk folder MUST hold `log.toml` copied from `docs/chunks/_template/log.toml`, and `docs/chunks/_template/` MUST NOT hold a `log.md` (the template is written by hand, not converted).
- **043-R2** `cargo xtask log <tag> "<text>"`, `--attach` and `review` MUST append an `[[entry]]` in the form of 4.1 and 4.2 to `log.toml`, keeping the file's line endings, and MUST refuse, writing nothing, an append whose result does not parse or does not read back with the same text.
- **043-R3** The encoder MUST write, and `show` MUST read back unchanged, a text with quotes, backslashes, a newline, a run of spaces, three single quotes, a line over 100 columns and a non-ASCII character, in an LF file and in a CRLF copy of it (the `\r` of a CRLF line end is not part of the text; round trip, xtask-20, xtask-2).
- **043-R4** `cargo xtask log show` MUST print each entry in the line form of 4.3, with `--tag`, `--tail` and `--full` as today, and for every converted chunk its output MUST equal the output the old `log.md` gave before the conversion, except the differences 4.3 names (entries with an unknown tag, text after a blank line under `--full`, and the colon of the converted tags `decision:` and `surprise:`), which the log lists entry by entry.
- **043-R5** `cargo xtask log status` MUST set `status`; `chunk status`, `pr-body` and `close-out` MUST read and set what they read and set in `log.md` today, from `log.toml`, and fail with the path when it does not parse.
- **043-R6** `cargo xtask check-docs` MUST report each problem of 4.4 and MUST fail when `_template/log.toml` is missing or a template operation fails.
- **043-R7** After the change no `log.md` MUST exist under `docs/chunks/`, every chunk folder that had one MUST hold a `log.toml` that `check-docs` accepts, and no link in the tree MUST point at a removed `log.md`.
- **043-R8** The documents and skills of 4.6 MUST describe the new file, and none MUST still describe `log.md` as the log, except historical chunk folders and research notes.
- **043-R9** The skill trials of the changed skill files MUST be replayed at the fixing commit.
- **043-R10** *(amendment of 2026-12-28, found by the `light-tier` trial replay; approved by the maintainer)* `cargo xtask changed` MUST count `docs/chunks/<NNN>-<slug>/log.toml` as docs-only, under the same strict path rule as a chunk folder's `metrics.toml` (three or more digits, a hyphen, a slug of lower-case letters, digits and hyphens; not `_template`, no further path segment), so a light chunk's claim, which copies `log.toml`, is not promoted and CI skips the same jobs as before. `docs/workflow.md` (the docs-only condition) MUST say so.

## 6. Cross-cutting concerns

- **`unsafe`:** none; `xtask` is safe Rust.
- **Privilege and trust boundaries:** the writers refuse a symlink at the file and its folder before any write (043-R2); log text from a branch is data parsed by `toml` and never run; `--attach` content is escaped, so a text cannot close its string and add a table.
- **Architecture portability:** n/a, host tooling only.
- **Concurrency and memory ordering:** appends take the same lock as today (xtask-18); `check-docs` reads only.
- **Interfaces and ABI:** the command line is unchanged; the file layout of a chunk folder replaces `log.md` with `log.toml`. No other consumers (maintainer's note: API breaks are fine).
- **Goals and scenarios (ADR 0003):** no effect: workflow tooling.
- **Hardware and specification assumptions:** none. TOML 1.0 multi-line basic strings and line-ending backslash, as the `toml` crate in `xtask/Cargo.toml` parses them.
- **Testing level:** host unit tests (round trips, xtask-20; CRLF copies, xtask-2; unparsable-file and refused-append tests), `check-docs` on the real tree, and the before and after `log show --full` comparison of every chunk.
- **Performance:** n/a.
- **Documentation:** 4.6.
- **Policy changes:** `check-docs` rules change (4.4); `.claude/settings.json` does not (`Bash(cargo xtask log *)` stays).

## 7. Alternatives considered

- **Leave the 43 old logs as Markdown, read read-only:** no conversion risk, but two formats stay in the tools. The maintainer chose to convert.
- **One `[[entry]]` per entry with literal `'''` strings:** no escapes, but a text holding `'''` cannot be written. Rejected for basic strings.
- **Datetime for `time`:** invalid for `HH:MMZ` without seconds and for date-only entries. Rejected for a string.
- **Rewrite with `toml_edit` for appends:** a new dependency (cargo-deny, licences) for what a line append and a parse check do.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 043-R1 | `check-docs` on the template; a test that the template folder has no `log.md` |
| 043-R2 | unit tests of the append with LF and CRLF text, a refused unparsable result, a symlinked file and folder with the target unchanged |
| 043-R3 | a round-trip test over the texts of R3 (xtask-20) in LF and CRLF, each read back through `show --full` |
| 043-R4 | `cargo xtask log show --full --chunk <NNN>` saved from `main` before the conversion for each chunk (scratchpad, the commit it ran on logged, specs-4) and after, compared; the comparison is its own plan step (specs-11) |
| 043-R5 | unit tests of `chunk status`, `pr-body` and `close-out` on a `log.toml`, and a test that a broken file is an error naming the path |
| 043-R6 | `check-docs` unit tests: one per problem of 4.4, a missing template, a failing operation |
| 043-R7 | a listing of `docs/chunks/*/log.md` (none) and of each chunk folder without `log.toml` (none), `grep -rn` of the tree for `log.md` naming the paths covered (specs-1), and `check-docs` links |
| 043-R8 | `grep -rn 'log\.md'` over the files of 4.6, and review-docs |
| 043-R9 | `trial-replay` of each trial `cargo xtask trials` selects for the changed skill files, in the pull request's Reviews section (its own plan step, specs-11) |
| 043-R10 | unit tests in `xtask/src/changed.rs` beside the `metrics.toml` ones (accepted and rejected paths), `cargo xtask changed --base main` on this branch's claim-only diff, and the `light-tier` and `review-replay` trials replayed |

## 9. Done when

- [x] A new chunk has `log.toml`, and every `cargo xtask log` command, `chunk status`, `pr-body` and `close-out` work on it. (evidence: `review-spec` round 1, all ten requirements met)
- [x] `log show` prints each entry unwrapped, with the same tag and tail filters, and prints for every old chunk what it printed before. (evidence: `review-spec` round 1, all ten requirements met)
- [x] A text holding quotes, backslashes, a newline or three single quotes round-trips unchanged. (evidence: `review-spec` round 1, all ten requirements met)
- [x] `check-docs` fails on a `log.toml` that does not parse, and no link to a moved log is broken. (evidence: `review-spec` round 1, all ten requirements met)
- [x] The documents and skills of 4.6 describe the new file. (evidence: `review-spec` round 1, all ten requirements met)
- [ ] A chunk folder's `log.toml` is docs-only for `cargo xtask changed` (R10).
- [ ] `cargo xtask ci` passes. (local full `cargo xtask ci` exit 0 at 565e57b; the pull request checks are pending, so left unticked)

## 10. Open questions

None yet; the grill settles whether the lists in 4.4 and 4.5 are complete.

## 11. Prior art and sources

n/a: an internal format change; the TOML 1.0 specification (<https://toml.io/en/v1.0.0>, "String") defines the multi-line basic string and the line-ending backslash.
