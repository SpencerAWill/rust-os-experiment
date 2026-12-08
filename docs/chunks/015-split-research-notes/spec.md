# 015: Split and index the large research notes

- **Status:** Implemented (PR #105, 2026-12-08)
- **Kind:** build · **Milestone:** M1 (research and architecture decisions) · **Depends on:** none (follow-up of chunk 014, #6) · **Decides:** no ADR
- **Issue:** #91, the chunk issue (the pull request closes it)
- **Estimated size:** about 2,450 moved lines and about 200 edited lines of citations across about 50 files; no code

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

Four research notes break the size rule in [docs/research/README.md](../../research/README.md#size): `goals-and-hardware.md` (210 KB, 1,069 lines), `boot-path.md` (109 KB), `privilege-model.md` (96 KB) and `testing-and-unsafe.md` (94 KB). Every agent or reviewer that reads one pays for the whole file, and the next M1 chunks (#7, #8) cite them. This chunk turns each note into a folder with an index and one file per part, as [`exokernel-interface/`](../../research/exokernel-interface/README.md) already is, and repoints every mention of the old files; afterwards `cargo xtask check-docs` passes, a recorded script shows no line was lost, and a grep finds no old file name outside this chunk's own documents.

## 2. Goals and non-goals

Goals:

- Each of the four notes is a folder of the same name with a `README.md` index and one file per part, none over about 25 KB except a section with no subsections to split at.
- Every Markdown link, anchor and plain-text mention of an old note file, in any tracked file, names the new folder or part.
- The README "Size" sentence about a follow-up chore is corrected.

Non-goals:

- Rewriting, correcting or re-verifying any content. Errors noticed in passing go in `log.md` as `surprise`, not into the notes.
- Splitting `exokernel-interface/` again, or splitting the smaller notes (`architecture-landscape.md` and the rest are under the size rule).
- GitHub issue bodies, comments and commit messages that name the old files: they cannot be changed by a commit. The folder names keep those mentions findable (§4.1).
- A new `xtask` check enforcing the size rule (that would be a CI-policy change this spec does not name).

## 4. Reference-level design

### 4.1 Folders and files

Each note `docs/research/<note>.md` MUST become `docs/research/<note>/`, the folder named exactly as the old file without `.md`, so a bare mention such as "goals-and-hardware §5" still names it. The old file MUST be deleted, not left as a stub.

The folder holds:

- `README.md`: the note's title line, status line and provenance block, moved verbatim from the top of the old note (relative links rebased, §4.3); then a `## Contents` table with columns File, Sections, What it covers, one row per part, in section order (for `4a` to `4c` the Sections cell names the subsection range, such as "§4: Multicore structure to Calls, events and interrupt delivery"); then a `## Conventions` list saying section labels are stable and never renumbered, each part has its own status line and links back here, and relative links are written from this folder. It MAY have a short `## How to read it` as `exokernel-interface/README.md` does; nothing else is added.
- One file per top-level section (`## <n>. <title>`), named `<n>-<slug>.md` with `<slug>` from the section title in kebab case (my call where the title is long: a few words of it). A section split at subsection boundaries becomes `<n>a-<slug>.md`, `<n>b-<slug>.md`, ..., the first one holding the `## <n>.` heading and any text before the first subsection.

A part over about 25 KB MUST be split at a subsection (`###`) boundary; a section with no subsections stays one file whatever its size (as G.3 did in chunk 014). The partition below meets that and is normative for the file set; slugs MAY differ.

| Folder | Parts (sections) |
|---|---|
| `goals-and-hardware/` | `1-goals-and-trust` (§1); `2-prior-work` (§2, 26.7 KB, no subsections: kept whole, my call); `3a-labels-and-x86-64` (§3 heading, §3.1, §3.2); `3b-aarch64` (§3.3); `3c-riscv64` (§3.4); `3d-minimum-cpu` (§3.5); `4a-` (§4 heading, Multicore structure to Calls, events and interrupt delivery); `4b-` (Leakage and interference to Authority at boot); `4c-` (Failure and restart to Where the scenarios conflict); `5-measuring-and-verifying`; `6-room-to-experiment` |
| `boot-path/` | `1-in-plain-words` to `8-sources`, one per section §1 to §8 |
| `privilege-model/` | `1-in-plain-words` to `7-fit-against-the-goals`, one per section §1 to §7 |
| `testing-and-unsafe/` | `1-unsafe-practice` to `5-items-and-fit`, one per section §1 to §5 |

### 4.2 Content of a part

A part file MUST start with a new title line `# <note title>: <section label and title>` (for `4a`, the subsection range), then a blank line, then a status line: the old note's status, followed by `A part of [the <note title> note](README.md).` Below that, the section's lines MUST follow verbatim and in order, with heading levels unchanged (a part may therefore go from `#` to `###`; my call: it keeps every line identical except links, and anchors do not depend on level). The only allowed changes to moved lines are link targets (§4.3).

Together the README and the parts MUST hold every line of the old note exactly once, apart from blank lines between moved blocks.

### 4.3 Links inside moved content

- A relative link (`../x`, `sibling.md`, `sibling/`) MUST be rebased one directory deeper (`../../x`, `../sibling.md`).
- A link to the note itself (`#anchor`) MUST point at the part that holds the anchor's heading (`3b-aarch64.md#33-aarch64`), or stay `#anchor` when that is the same part.
- A link into another of the four notes MUST be rewritten as in §4.4.

### 4.4 Mentions of the old files elsewhere

Every tracked file is in scope, closed chunks' logs, plans and specs and `CHANGELOG.md` included (maintainer's decision, 2026-12-08). A mention is any occurrence of `<note>.md` for the four notes, as a Markdown link target or as plain text, with or without a path prefix.

- A mention with a section (a `#anchor`, or a `§n` or `§n.m` next to it in the same sentence) MUST point at the part file holding that section: links become `<path>/<note>/<part>.md#<anchor>`, plain text becomes `<path>/<note>/<part>.md §n`. A mention of several sections in different parts names the folder README instead.
- A mention without a section MUST point at the folder's README: a link becomes `<path>/<note>/README.md`, plain text becomes `<path>/<note>/`.
- `goals-and-hardware` §4's subsections have no numbers. A subsection name next to the mention ("§4 Revocation", "*Interposition*") or an anchor (`#revocation`) counts as the section, so the mention points at the part holding that subsection; a bare "§4" spans three parts and points at the README *(main session's call)*.
- A recorded command that names an old file (`grep -n '^##' docs/research/<note>.md` in a closed chunk's plan or log) is rewritten so it still runs against the parts: `docs/research/<note>/*.md` *(main session's call)*.
- Bare mentions without `.md` ("goals-and-hardware §5", "the note §2.5") already name the folder and are left as they are (my call).
- `docs/research/README.md`'s Contents entries for the four notes MUST take the form of the `exokernel-interface/` entry there: `` [`<note>/`](<note>/README.md) ``, which `check-docs` matches against the folder.
- The README "Size" paragraph's last sentence MUST be replaced: the older notes above the size rule were split in chunk 015 (#91). The paragraph MUST also state the exception this chunk and chunk 014 apply: a section with no subsections stays one file whatever its size (G.3, goals-and-hardware §2) *(main session's call, docs-5)*.

A mention inside this chunk's own spec, plan and log of the old files, as files that existed before the chunk, is intended and stays.

### 4.5 Verification script

The main session writes a one-off script (shell with `git`, `diff` and `sed`; not committed as a tool) whose text and output go in `log.md`. For each note it MUST:

1. take the old note from `git show origin/main:docs/research/<note>.md`;
2. concatenate the folder's README and parts in table order, drop each part's new title and status lines and the README's added sections, and normalise every link target (the text between `](` and `)`) to a placeholder on both sides;
3. compare the two line by line, ignoring blank lines, and print any line missing, added or reordered.

It also prints the byte size of every part file and the output of `git grep -n -E '(^|[^a-z0-9-])(goals-and-hardware|boot-path|testing-and-unsafe|privilege-model)\.md'` over all tracked files (the leading class keeps `0004-privilege-model.md` out). The script is re-run on the chunk's last commit before review, and that run, with its commit hash, is the evidence (specs-4).

## 5. Requirements

- **015-R1** Each of the four notes MUST be a folder as in §4.1, the old file deleted, with the parts of the table in §4.1.
- **015-R2** No part file MUST exceed about 25 KB, except `goals-and-hardware/2-prior-work.md`.
- **015-R3** The README and parts of each folder MUST hold every line of the old note once and in order, changed only in link targets (§4.2), shown by the §4.5 script reporting no difference.
- **015-R4** Each folder README MUST hold the moved title, status and provenance and a Contents table with one row per part (§4.1); each part MUST have the title and status lines of §4.2.
- **015-R5** `cargo xtask check-docs` MUST pass (every relative link and anchor resolves).
- **015-R6** The grep in §4.5 MUST print only lines in `docs/chunks/015-split-research-notes/`.
- **015-R7** A mention with a section MUST point at the part holding it, and one without at the folder (§4.4); checked by review of the diff.
- **015-R8** The README "Size" sentence MUST be replaced and the no-subsection exception stated, as §4.4 says.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, because no code changes.
- **Privilege and trust boundaries:** n/a, because only documents move.
- **Architecture portability:** n/a, because no code changes.
- **Concurrency and memory ordering:** n/a, because no code changes.
- **Interfaces and ABI:** n/a; the section labels other documents cite are kept stable (§4.2).
- **Goals and scenarios (ADR 0003):** no effect; content is unchanged.
- **Hardware and specification assumptions:** n/a, because no claim is added or changed.
- **Testing level:** `cargo xtask check-docs` and the §4.5 script.
- **Performance:** n/a. The point is reading cost: a reader opens one part (at most about 25 KB) instead of a whole note (up to 210 KB).
- **Documentation:** the four folders, `docs/research/README.md`, every file that mentions the old notes, a `CHANGELOG.md` line.
- **Policy changes:** none. `check-docs` needs no change (a README is not required in a research subfolder).

## 7. Alternatives considered

- **Keep historical records unchanged** (rewrite only links and living documents): rejected by the maintainer; every mention is rewritten.
- **Point citations at the folder** rather than the part: shorter, but every reader opens the index first. Rejected.
- **Stub files at the old paths** pointing at the folders: would keep old commit-message mentions one click away, but leaves four files the size rule's index replaces and two ways to cite the same section. Rejected.
- **Raise heading levels by one** as chunk 014 did: a part that starts at a `###` subsection would need a different shift, and every heading line would change. Kept unchanged instead.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 015-R1 | `ls docs/research/<note>/` against §4.1's table; `git ls-files docs/research/<note>.md` prints nothing |
| 015-R2 | §4.5 script's size listing |
| 015-R3 | §4.5 script reports no difference for all four notes (output in `log.md`) |
| 015-R4 | review of the four READMEs and the first three lines of each part |
| 015-R5 | `cargo xtask check-docs`, inside the full `cargo xtask ci`; `typos` over the chunk folder and the four new folders first (docs-4) |
| 015-R6 | §4.5 script's grep output (in `log.md`) |
| 015-R7 | review-docs on the diff |
| 015-R8 | review of `docs/research/README.md` |

## 9. Done when

- [x] The four folders exist with the parts of §4.1 and the old files are gone (`log.md`, step 6: sizes listed per part; `git ls-files docs/research/<note>.md` prints nothing).
- [x] The §4.5 script reports no difference and its grep prints only this chunk's documents; output in `log.md` (step 6, on `eb784ad`).
- [x] `cargo xtask ci` passes (locally on `d0ab6c6`; the pull request checks are pending at close-out).
- [x] The README "Size" sentence is replaced and the exception stated (`log.md`, step 5).

## 10. Open questions

None.
