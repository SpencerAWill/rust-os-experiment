# 027: cargo xtask log

- **Status:** Implemented (PR #160, 2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3 · **Depends on:** none · **Decides:** no ADR
- **Issue:** #147, the chunk issue (the pull request closes it)
- **Estimated size:** about 620 changed lines, excluding tests, lockfiles and generated files (one xtask module of about 470, prompt and doc edits of about 150)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

Add `cargo xtask log`, which appends to, reads and edits the Metrics block of a chunk's `log.md` without the caller reading the file whole. Agents now append with the Edit tool, which needs a full read first, and logs reach 70 to 118 KB, so one `done` line can cost 18 to 30k tokens; resume, `review-spec` and stage 6 also read logs whole. At the end, prompts tell agents to use the command, and `log show` reads existing logs unchanged.

## 2. Goals and non-goals

**Goals:** an append that validates the entry format and keeps "Metrics last"; filtered reads; Metrics edits by key; prompts, template and docs changed to use them; `Bash(cargo xtask log *)` allowed.

**Non-goals:** changing existing logs, the PR's Reviews section or the log format; per-entry files; rotating or summarizing old logs; making reviewers write (they stay read-only and report back; the main session logs their results); a `log` command for `plan.md`; reading `log.md` from `cargo xtask metrics` differently.

## 4. Reference-level design

### 4.1 Finding the chunk

The chunk folder is the one whose `spec.md` the current branch added (`git diff --find-renames --name-only --diff-filter=A origin/main...HEAD -- 'docs/chunks/*/spec.md'`, as `resume` finds it). Zero or several is an error naming the count; `--chunk <NNN>` overrides it for the main session (for example after a squash merge, on `main`). The root is `git rev-parse --show-toplevel` (xtask-1), and git runs with the `GIT_*` environment cleared (xtask-11).

### 4.2 Commands

- `log <tag> "<text>"` appends `- <YYYY-MM-DD>T<HH:MM>Z <tag> <text>` (UTC, to the minute, written by the command) as the last entry, above the `## Metrics` heading, with one blank line kept before that heading. Tags are `done`, `decision`, `surprise`, `dead-end`, `lesson?`. Text is one line, non-empty, at most 1000 bytes, with no control character; otherwise an error that says to use `--attach`. A log with no `## Metrics` heading is an error (nothing is written).
- `log <tag> "<text>" --attach <file>` copies the file into `<chunk folder>/attachments/<file name>` (a regular file, not a symlink; the name is a plain file name of `[A-Za-z0-9._-]`; an existing attachment of that name is an error, except that a file already at `attachments/<name>` in the chunk folder is not copied and only gets the pointer *(main session's call)*), then appends the entry with ` (see attachments/<name>)` added. The combined line obeys the length limit.
- `log show [--tag <t>[,<t>...]] [--tail <n>] [--full]` prints entries in file order: an entry is a line starting `- <date> <tag> ` or `- <date>T<HH:MM>Z <tag> ` with a known tag; by default only that line. `--full` adds the continuation lines (up to the next blank line or entry). `--tail n` keeps the last n entries after the tag filter. Text before the first entry, the Status line, the template comment, the Metrics block and entries with an unknown tag are never printed. Old logs are not rewritten.
- `log metrics set <key> <n>` and `log metrics add <key> <n>` edit one integer in the Metrics TOML block in place (a line edit, so comments and layout stay). `<key>` is `table.key` or `table.sub.key` (`rounds.code`, `findings.code.should_fix`, `simplify.lines`), `n` a non-negative integer, and the key MUST already be in the block (a closed set: no key is created, so a typo is an error). `add` adds to the current value and checks overflow. - `log metrics ids add <lesson-id>` appends the ID (a lesson ID as `docs/lessons/` names them, `[a-z]+-[0-9]+`) to `lesson_covered.ids` in the block, once (an ID already present is an error); the list stays one line in the block's existing form.
- `log metrics tokens` reads `cargo xtask tokens <NNN>` output from standard input and replaces every `[tokens."<role>"."<model>"]` table in the Metrics block with the tables it reads (none present: it adds them at the end of the block). Input that does not parse as those tables is an error and writes nothing.
- `log status "<text>"` replaces the text of the log's `- **Status:**` line (one line, the same length and control-character rules as an entry; the text starts `Living (` or `Historical: PR #`).

### 4.3 Writing safely

Every write holds an exclusive advisory lock (`std::fs::File::lock`, released when the process dies) on `log.md`, reads the current text under the lock, and writes the whole new text in one step, so two simultaneous appends both land. A failed validation writes nothing. The write goes through the locked handle (truncate and write while the lock is held), so the lock covers the whole read-modify-write. *(Main session's call: lock the file itself rather than a sidecar lock file or a temp-and-rename, so no stray file reaches `git status` and the lock is not lost on rename; a crash mid-write could truncate the log, which git history recovers.)*

### 4.4 Prompt, skill and doc changes

The `builder` and `researcher` agent files, the chunk skill (its Always rule; `resume` reads `log show --tag decision,surprise,lesson? --tail 15` and the plan, not the whole log), stages 4 to 7 (stage 6 reads `log show --tag lesson?`; stage 5 step 7 and stage 7 step 3 write Metrics with `log metrics`), the grill skill's `decision` lines and the log template's comment say: log with `cargo xtask log`; never read or edit `log.md` directly; put long output in an attachment. `review-spec` is told it gets `log show` output, not the file. `xtask/README.md` and `docs/workflow.md` describe the command, in one place each (docs-1). Lines of `lesson?` are quoted in prompts so zsh does not expand the `?`.

## 5. Requirements

- **027-R1** `log <tag> "<text>"` MUST append exactly one entry line above `## Metrics`, with the current UTC date and time, and change nothing else in the file.
- **027-R2** It MUST reject an unknown tag, empty text, text over 1000 bytes, text with a control character (newline included) and a log with no `## Metrics` heading, write nothing, and for over-length or multi-line text say to use `--attach`.
- **027-R3** Concurrent appends from separate processes MUST all be present afterwards, each once, in some order.
- **027-R4** `--attach` MUST copy the file into `attachments/` and log a pointer to it, and MUST reject a symlink, a non-regular file, a name outside `[A-Za-z0-9._-]` and an existing destination, without writing the entry.
- **027-R5** `log show` MUST print only entries with a known tag, filtered by `--tag`, limited by `--tail`, and MUST read every existing `docs/chunks/*/log.md` without error.
- **027-R6** `log metrics set` and `add` MUST change only the named integer, MUST reject an absent key, a non-integer value, a negative number and an overflow, and MUST leave comments and other lines byte for byte.
- **027-R10** `log metrics ids add`, `log metrics tokens` and `log status` MUST change only what §4.2 says they change, and reject the invalid inputs §4.2 lists, writing nothing.
- **027-R7** The chunk folder MUST be found from the branch as in §4.1; zero or several candidates, and a `chore/` branch, are errors that write nothing.
- **027-R8** The agent files, skills, stages and the template MUST tell agents to use the command and not to read or edit `log.md` directly (checked by grep, §8).
- **027-R11** `_typos.toml` MUST exclude `docs/chunks/*/attachments/`, and `cargo xtask typos` MUST pass with a file containing a non-word in such a folder.
- **027-R9** `.claude/settings.json` MUST allow `Bash(cargo xtask log *)` and `cargo xtask check-settings` MUST still pass (the maintainer makes the edit).

## 6. Cross-cutting concerns

- **`unsafe`:** none; `xtask` keeps its crate attributes. The time comes from `SystemTime` and a small civil-date conversion, with no new dependency.
- **Privilege and trust boundaries:** text and file names come from agents and are data: validated as above, never passed to a shell or used as a path beyond the checked attachment name; `--attach` reads one named file and writes only under the chunk folder. The allow rule covers the whole subcommand, so no flag may run a program (tooling-3). The rule is `Bash(cargo xtask log *)`, so the read-only reviewers can also run the write subcommands; their agent files keep saying they write nothing, and the security review checks that every write path touches only the chunk folder (a habit-level barrier, tooling-4; a stray line shows in the diff).
- **Architecture portability:** n/a, host tool.
- **Concurrency and memory ordering:** the advisory file lock of §4.3; tested with processes, not threads.
- **Interfaces and ABI:** the entry format gains a time (`- <date>T<HH:MM>Z <tag> <text>`); `log show` reads both it and the old date-only form, and no log is rewritten; `metrics.rs` keeps reading the Metrics block.
- **Goals and scenarios (ADR 0003):** no effect: process tooling, no kernel code.
- **Hardware and specification assumptions:** none; `File::lock` needs the pinned toolchain (1.100.0 has it).
- **Testing level:** host unit and process tests, written first (xtask-6): CRLF logs (xtask-2), a log with a quirk of the real logs, the rejection cases, the concurrent test.
- **Performance:** measured after the next chunk runs with it: tokens on `log.md` against the chunk 024 baseline (`cargo xtask tokens <NNN>`) and the largest `log.md`.
- **Documentation:** `xtask/README.md`, `docs/workflow.md`, the template comment, the changed prompts.
- **Policy changes:** adds `Bash(cargo xtask log *)` to `.claude/settings.json` allow (maintainer edit; `check-settings` unchanged); adds `docs/chunks/*/attachments/` to `extend-exclude` in `_typos.toml`, with a comment, because an attachment is raw command output kept as evidence and never edited (it is committed, so docs-3 and specs-4 evidence survives the scratchpad).

## 7. Alternatives considered

- Telling agents to read only the tail: the Edit tool still needs a full read.
- Per-entry files: changes the layout of 20+ logs and the PR's Reviews section.
- Rotating or summarizing old logs: does not stop new logs growing.
- A structured log format (append-only JSONL rendered by `log show`): needs no read or lock to append, but loses the Metrics-last block and every existing log, and a migration. The command makes the storage an implementation detail, so a later chunk can change it if the measurement shows whole-file reads remain.
- A sidecar lock file or temp-and-rename: leaves a file in the tree or loses the lock on rename.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | unit tests on the append function, one per rejection |
| R3 | a test that spawns N `xtask log` processes at one log and counts N entries |
| R4 | tests with a symlink, a directory, a bad name and an existing destination |
| R5 | unit tests on `show` over a fixture with quirks, and a test that runs it over every real `log.md` |
| R6 | unit tests, one per rejection, and a byte-for-byte check on the template block |
| R10 | unit tests per rejection; `tokens` against the real output of `cargo xtask tokens` for a finished chunk |
| R11 | `cargo xtask typos` over a temporary attachment holding a non-word, removed afterwards |
| R7 | tests of the folder finder on a temporary git repository (xtask-11, xtask-12) |
| R8 | `grep -r` of `log.md` in `.claude/` and the template, listing the remaining mentions (specs-1) |
| R9 | `cargo xtask check-settings` after the maintainer's edit |
| Skills | `cargo xtask trials` for the changed skills, each replayed, gaps recorded |

## 9. Done when

- [x] Every requirement has its test or check and `cargo xtask ci` passes. (679 xtask tests; full `cargo xtask ci` exit 0 at 1a3ebbf; CI on PR #160 pending at this commit. R10's `tokens` check uses a fixture of `tokens::render`'s shape, see the plan's Deviations.)
- [x] The replays `cargo xtask trials` selects are recorded. (Round 2: no reopened gaps; G18, G19, G15 closed; G6 and G3 new, open as #158 and #159.)
- [ ] The maintainer has added the allow rule. (Pending: R9, the maintainer's edit to `.claude/settings.json`, then `cargo xtask check-settings`.)
- [x] Existing logs are unchanged (`git diff main...HEAD -- 'docs/chunks/0*/log.md'` empty apart from this chunk's).

## 10. Open questions

None.
