# 015 plan: Split and index the large research notes

- **Status:** Historical: executed in PR #105 (2026-12-08); the spec and the code are authoritative
- **Spec:** [spec.md](spec.md). This plan argues from the spec; read both. Progress and surprises go in [log.toml](log.toml).

## 1. Approach

One step per note, oldest first. Each step splits the note and repoints every mention of it in the same commit, so `check-docs` passes after every commit. The work is documentation, so the main session does it (stage 3 step 3). It uses two one-off Python scripts in the scratchpad, neither committed:

- **`split.py <note> <partition>`** cuts the note at the heading lines the partition names. It writes the README head (the title, status and provenance lines, moved) and the part files with the title and status lines of spec §4.2. It rebases relative links one level deeper. It maps every heading's anchor to its part, using the slug rule in `xtask/src/check_docs/links.rs`, and rewrites `#anchor` links and links into the note from other files. It then prints every remaining plain-text mention of `<note>.md` in the repository (`git grep`) with the part its `§` number maps to, so each can be edited by hand under spec §4.4.
- **`verify.sh <note>`** does the comparison in spec §4.5. Its text goes in `log.md` the first time it runs, and every run's output is logged with the commit it ran on.

The README's Contents table and "How to read it" are written by hand, from `exokernel-interface/README.md`'s shape.

## 2. Steps

Steps 1 to 4 all follow the same procedure, and each satisfies 015-R1 to R5 and R7 for its note:

- **Who:** main session.
- **Test first:** `verify.sh <note>` before the change fails because the folder is missing.
- **Change:**
  1. Run `split.py`.
  2. Write the README's Contents, Conventions and (optionally) How to read it.
  3. Edit the plain-text mentions `split.py` printed.
  4. Change the note's Contents entry in `docs/research/README.md` to the folder form (spec §4.4).
  5. `git rm` the old file.
- **Verify:**
  - `verify.sh <note>` reports no difference.
  - Every part is at most about 25 KB, except `2-prior-work.md`.
  - `git grep -n -E '(^|[^a-z0-9-])<note>\.md'` over all tracked files prints only lines in `docs/chunks/015-split-research-notes/`.
  - `typos docs` is clean, and `cargo xtask check-docs` reports 0 problems.
  - Log the output with the commit hash.
- **Files:**
  - the note, and its new folder;
  - `docs/research/README.md`;
  - every file the grep names;
  - `log.md`.

### Step 1: split `privilege-model.md` (R1–R5, R7)

- [x] **Partition:** `1-in-plain-words` through `7-fit-against-the-goals`, one file per section §1 to §7.
- **Commit:** `docs(research): split the privilege model note into one file per section (#91)`

### Step 2: split `boot-path.md` (R1–R5, R7)

- [x] **Partition:** `1-in-plain-words` through `8-sources`, one file per section §1 to §8.
- **Commit:** `docs(research): split the boot path note into one file per section (#91)`

### Step 3: split `testing-and-unsafe.md` (R1–R5, R7)

- [x] **Partition:** `1-unsafe-practice` through `5-items-and-fit`, one file per section §1 to §5.
- **Commit:** `docs(research): split the testing and unsafe note into one file per section (#91)`

### Step 4: split `goals-and-hardware.md` (R1–R5, R7)

- [x] **Partition:** as spec §4.1's table. Recorded commands are rewritten to `<note>/*.md` (spec §4.4). §4 subsection names and anchors pick their part, and a bare §4 goes to the README.
- **Commit:** `docs(research): split the goals and hardware note into one file per section (#91)`

### Step 5: the size rule and the changelog (R8)

- [x] **Who:** main session.
- **Files:** `docs/research/README.md`, `CHANGELOG.md`, `log.md`.
- **Test first:** `git grep -n 'follow-up chore' docs/research/README.md` prints the old sentence.
- **Change:**
  - Replace the last sentence of the "Size" paragraph.
  - Add the no-subsection exception (spec §4.4).
  - Add a `CHANGELOG.md` line for 015 in the existing entries' form.
  - Grep the changed phrase across `docs/` and `.claude/` (docs-1).
- **Verify:** the grep above prints nothing; `cargo xtask check-docs` reports 0 problems.
- **Commit:** `docs(research): state that the large notes are split and the no-subsection exception (#91)`

### Step 6: final evidence (R2, R3, R6)

- [x] **Who:** main session.
- **Files:** `log.md`.
- **Test first:** none. This step re-runs earlier checks on the final tree (specs-4).
- **Change:**
  - Run `verify.sh` for all four notes on the last commit.
  - Run the spec §4.5 grep over all tracked files.
  - Run `typos` over the chunk folder and the four new folders.
- **Verify:**
  - No difference is reported.
  - The grep prints only lines in `docs/chunks/015-split-research-notes/`.
  - The size listing shows no part over about 25 KB except `2-prior-work.md`.
  - All of this is logged with the commit hash.
- **Commit:** `docs: record the split verification for chunk 015 (#91)`

## 3. Final verification

Run `cargo xtask ci --quick`, then the full `cargo xtask ci`, and check spec §9's Done-when list.

## 4. Lessons

- docs-1: followed (step 5 greps the changed sentence across `docs/` and `.claude/`).
- docs-3: followed (evidence in `log.md` is cited by entry, and the entry holds the output).
- docs-4: followed (`typos` runs before `check-docs` in each step and in step 6; commits are cited by full hash in `log.md`).
- docs-5: followed (every grep is `git grep` over all tracked files).
- specs-1: followed (the grep's allowed output names its path, `docs/chunks/015-split-research-notes/`).
- specs-2: followed (step 6 is its own step for the logged evidence).
- specs-4: followed (step 6 re-runs every logged check on the final commit).
- specs-6: followed (the spec's sizes and check-docs claims were checked at drafting, as logged on 2026-12-08). A wrong one found while working is amended in this chunk.

## 5. Deviations

- An extra commit before step 1, `b805db5`, puts the spec §4.2 status template in code: its live link to `README.md` failed `check-docs` (log, 2026-12-08 surprise). It also carries step 1's `git rm docs/research/privilege-model.md`, staged earlier and swept in, so `check-docs` fails on `b805db5` alone (links to the deleted note) and passes again from `84b7604`, the step 1 commit, on. §1's "passes after every commit" holds for every other commit. The history is left as it is: rewriting it needs a force push, and the pull request is squash-merged.
- Part title and status lines use a short note title, the title up to its own colon, lowercased in the status line (`# Privilege model: 3. aarch64`, `A part of [the privilege model note](README.md).`), not spec §4.2's full `<note title>`, which has its own colon (log, 2026-12-08 decision). The colon cut affects the privilege-model and testing-and-unsafe parts (the other two titles have no colon); the lowercasing affects the status lines of all four notes. The spec is not amended; the pull request asks the maintainer to agree.
