# 007: A lesson that recurs becomes a check

- **Status:** Implemented (PR #57, 2026-12-05). Accepted (2026-12-05). Amended (2026-12-05): §4.1 recurrence definition, §4.2 case 9 in any letter case and new case 10, §4.4 tooling-15's 004 dropped and docs-3's 005 counted, with a fourth follow-up (review rounds 1 and 2, approved by the maintainer).
- **Kind:** build · **Milestone:** M1 (research and architecture decisions; this chunk is process work scheduled in it) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #33
- **Estimated size:** about 180 changed lines, excluding tests

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

A lesson whose mistake happens again only gets longer wording: specs-4 now cites five chunks. This chunk adds an optional `*Recurred:*` field to lessons, has stage 6 fill it in when a finding traces to an existing lesson, and makes `cargo xtask check-docs` fail when a lesson has recurred twice and is neither enforced nor given a reason. At the end, the existing lessons are backfilled, and `check-docs` rejects a lesson with two recurrences and no `*Enforced by:*` or `*Not enforced:*` field.

## 2. Goals and non-goals

Goals:

- The lesson format has `*Recurred:*`, `*Enforced by:*` and `*Not enforced:*`, and `check-docs` checks them (§4.1, §4.2).
- Stage 6's "Trace each finding" step, and its `lesson?` overlap step, record recurrences and apply the second-recurrence rule (§4.3).
- The existing lessons are backfilled (§4.4).

Non-goals:

- Enforcing the backfilled lessons. Each gets a follow-up issue (§4.4).
- Recording recurrences in chores. Chores have no stage 6 today (#37 covers that); the `#<issue>` entry form is accepted so that #37 needs no format change.
- Checking that a `#<issue>` entry exists on GitHub. `check-docs` runs offline.

## 4. Reference-level design

### 4.1 Format

The lesson format in [`docs/lessons/README.md`](../../lessons/README.md#format) gains three optional fields. They sit between `*From:*` and `*Confirmed:*`, each separated by ` · `, in this order:

```markdown
*From:* <NNN> · *Recurred:* <NNN>, <NNN> · *Enforced by:* `<path>` · *Confirmed:* <date>
*From:* <NNN> · *Recurred:* <NNN>, #<issue> · *Not enforced:* <reason> · *Confirmed:* <date>
```

- **`*Recurred:*`** lists the later chunks (`<NNN>`) or chores (`#<issue>`) in which the mistake the lesson covers happened again, oldest first. A recurrence is a `lesson?` line or a review finding in a chunk after the one that wrote the lesson, where the existing lesson already covered it: the mistake is of the kind the lesson's rule already stated, even when that chunk then sharpened the wording for its own case or widened `applies_to` to reach the path. A chunk whose mistake is of a kind the lesson did not yet state adds a new point, and is not a recurrence (amendment of 2026-12-05, maintainer's decision: a test that counted every widening as a new point would keep a lesson that keeps growing from ever reaching enforcement). Entries name this repository's chunks and chores only: a recurrence in another repository (such as `rust-engine-experiment`) stays in *Why:* and is not counted. For a lesson ported from another repository, the chunk that ported it is not a recurrence; a later local repeat is *(main session's call)*.
- **`*From:*` is unchanged:** it lists the chunks that wrote or edited the lesson, so a recurrence that also sharpened the wording appears in both fields *(main session's call: trimming `*From:*` would churn bullets for no check)*.
- **`*Enforced by:*`** names, as one or more backticked repository paths separated by `, `, the check, template, skill or agent file that now catches the mistake.
- **`*Not enforced:*`** gives a one-line reason why it is not enforced. Where the reason is "not yet", it names a follow-up issue (`not yet; follow-up #<n>`), and the check enforces that (§4.2 case 9).

The lesson stays in place when it is enforced: it keeps the explanation that the check does not give (my call).

### 4.2 The check

`check_lesson` in `xtask/src/check_docs/frontmatter.rs` reads each field's value as the text after its marker (`*Recurred:*`, `*Enforced by:*`, `*Not enforced:*`), trimmed, up to the next ` · ` or the end of the bullet. Markers are looked for only after the bullet's `*From:*` marker, so a *Why:* that quotes a marker is not read as a field *(main session's call)*. It reports one problem, with the lesson's ID and line and a fix in the message (the existing message style), for each of these:

1. A marker appears more than once in a bullet.
2. `*Recurred:*` has an empty value, or an entry (split on `,`, trimmed) that is neither exactly three ASCII digits nor `#` followed by a positive decimal integer with no leading zero.
3. A `<NNN>` entry with no folder `docs/chunks/<NNN>-*` among the tracked files (the `files` set `check_lesson` already receives).
4. The same entry listed twice.
5. `*Enforced by:*` has an empty value, or an entry that is not one backticked path, or a path that is not among the tracked files.
6. `*Not enforced:*` has an empty value.
7. Both `*Enforced by:*` and `*Not enforced:*` are present.
8. `*Recurred:*` has two or more entries and neither `*Enforced by:*` nor `*Not enforced:*` is present.
9. A `*Not enforced:*` value that starts with `not yet`, in any letter case, contains no `#` followed by a positive decimal integer *(main session's call: the maintainer rejected a prose-only rule; any letter case: amendment of 2026-12-05, maintainer's decision)*.
10. After `*From:*`, a marker written with its colon outside the emphasis (`*Recurred*:`, `*Enforced by*:`, `*Not enforced*:`), which the check would otherwise skip *(amendment of 2026-12-05, maintainer's decision)*.

The order of the fields within the bullet is not checked (my call: it adds a rule without catching a mistake that matters).

### 4.3 Stage 6

In `.claude/skills/chunk/stages/6-compound.md`:

- Step 2 (**Overlap**): when an existing lesson already covered the `lesson?` line, so the mistake happened again rather than a new point being found, the chunk's number is added to that lesson's `*Recurred:*`.
- **Trace each finding**: an existing lesson becomes a valid trace target, with the outcome `recurred: <ID>` in `log.md`. A finding the lesson already covered traces there (the lesson existed and was not followed), not to `none: <reason>`. Lessons added or edited for this chunk's own `lesson?` lines are not existing lessons. The chunk's number is added to the lesson's `*Recurred:*` once per chunk, however many findings trace to it. This extends the existing step; it is not a parallel one *(main session's call on the outcome's wording)*.
- When that addition gives the lesson two or more entries, and it has neither enforcement field, stage 6 does one of these: adds the enforcement (an `xtask` check through a builder, a template field, a skill step, an agent or reviewer checklist item) and writes `*Enforced by:*`; or writes `*Not enforced:*` with a reason, opening a follow-up issue first if the reason is "not yet". The outcome goes in `log.md` with the finding's trace line.
- When the lesson already has an enforcement field, any recurrence reopens it: for `*Enforced by:*`, the enforcement missed the mistake, so stage 6 fixes it (through a builder for a check) or replaces the field with `*Not enforced:*` and a reason; for `*Not enforced:*`, stage 6 makes the decision again, enforcing it now or keeping the field and commenting the new chunk on its follow-up issue. `check-docs` cannot tell when a field was written, so this rule is stage 6's alone, and the `recurred: <ID>` line in `log.md` records what was done (maintainer's decision).

[`docs/workflow.md`](../../workflow.md#lessons)'s "Traced" bullet gets one clause that links to stage 6, and does not copy the rule (lesson docs-1). The `/lessons-refresh` skill gets one line: merging two lessons merges their `*Recurred:*` lists, and its *Keep* and *Edit* outcomes also check that an `*Enforced by:*` path still catches the mistake.

### 4.4 Backfill

Counted from each lesson's *Why:*, with old IDs mapped through [`docs/chunks/README.md`](../README.md#old-chunk-ids) (my call: see `log.md`):

| Lesson | `*Recurred:*` | Enforcement field |
|---|---|---|
| specs-4 | 001, 003, 006 | `*Not enforced:* not yet; follow-up #<n>` |
| xtask-6 | 003, 004 | `*Not enforced:* not yet; follow-up #<n>` |
| tooling-7 | 002, 006 | `*Not enforced:* not yet; follow-up #<n>` |
| docs-3 | 003, 005 | `*Not enforced:* not yet; follow-up #<n>` |
| docs-5 | 006 | none |
| tooling-3 | 003 | none |
| tooling-4 | 003 | none |

Every lesson whose `*From:*` names two or more chunks, in either repository, was read; the others have no local recurrence. Each row was checked again against the first amendment of 2026-12-05 ([log.toml](log.toml)); tooling-15's 004 was dropped, because its mistake (zsh's `echo` expanding `\n`) is of a kind the lesson did not yet state. tooling-12 has none: chunk 002 ported it, and its *Why:* names no local repeat. docs-3's 005 counts (second amendment of 2026-12-05, maintainer's decision): before 005 the lesson already said to grep the log before citing it for any claim, and 005 cited "(log)" for searches the log did not hold; the web-search sentence only sharpened the wording. docs-5's 006 counts, because 006 repeated the incomplete grep the lesson already covered and only sharpened its wording.

The follow-up issues ("Enforce lesson <ID>"; three, and docs-3's fourth from the second amendment) are opened in the Inbox before the lesson is edited, using the Definition of Ready headings, so their numbers are real. Each bullet's *Confirmed:* date is left alone: backfilling a field does not re-check the lesson against the code.

## 5. Requirements

- **007-R1** The lesson format in `docs/lessons/README.md` MUST describe `*Recurred:*`, `*Enforced by:*` and `*Not enforced:*` as in §4.1.
- **007-R2** `check-docs` MUST report each of the ten cases in §4.2's list, and MUST accept a lesson that uses the fields correctly.
- **007-R3** `check-docs` MUST still accept every lesson file on the branch after the backfill.
- **007-R4** Stage 6 MUST record recurrences from both the overlap step and the trace step, and MUST apply the second-recurrence rule, as in §4.3.
- **007-R5** The lessons in §4.4's table MUST carry exactly those `*Recurred:*` entries, and the four with two or more entries MUST each carry `*Not enforced:*` naming an open follow-up issue.
- **007-R6** `docs/workflow.md` and `/lessons-refresh` MUST be updated as in §4.3, linking to the rule and not copying it.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, because the change is `xtask` text checks and documents.
- **Privilege and trust boundaries:** n/a, because `check-docs` reads tracked files only and opens no new input.
- **Architecture portability:** n/a, because no kernel code changes.
- **Concurrency and memory ordering:** n/a, because the code is single-threaded host code.
- **Interfaces and ABI:** the lesson format is read by agents and `check-docs` only. It is not frozen.
- **Goals and scenarios (ADR 0003):** no effect, because this is process tooling.
- **Hardware and specification assumptions:** n/a.
- **Testing level:** host unit tests in `xtask` (lessons xtask-2 and xtask-6 apply).
- **Performance:** n/a; one more pass over each lesson bullet.
- **Documentation:** `docs/lessons/README.md`, `docs/workflow.md`, stage 6, `/lessons-refresh`. The `xtask/README.md` line on `check-docs` is updated if it lists the lesson checks.
- **Policy changes:** a new CI-enforced rule on lesson files, which this spec names.

## 7. Alternatives considered

- **The second-recurrence rule in stage 6 prose only.** Rejected by the maintainer: a prose rule is what failed in the first place.
- **One umbrella follow-up issue for the backfill.** Rejected by the maintainer in favour of one issue per lesson, so that each gap shows on the board.
- **Recurrences counted from `*From:*` alone.** Rejected (my call): `*From:*` also lists chunks that added a new point (tooling-15's 004), which would count as false recurrences.

## 8. Verification

| Requirement | Verified by |
|---|---|
| 007-R1 | Review of `docs/lessons/README.md` against §4.1 |
| 007-R2 | `check-docs` unit tests: one rejecting input per case 1 to 10 of §4.2; one marker quoted before `*From:*` that is ignored, each reaching only that case (lesson xtask-6), including an entry such as `0031` or `#012` that a naive digit parse accepts; one accepting input that uses all three fields; the same inputs with CRLF line endings (lesson xtask-2) |
| 007-R3 | `cargo xtask ci` on the final commit, logged with its hash (lesson specs-4) |
| 007-R4 | Review of the stage 6 diff; a fresh agent trial of the changed stage 6, read-only, against this chunk's log (lesson tooling-7), with its findings logged |
| 007-R5 | `git grep -n 'Recurred:' docs/lessons/` matches §4.4's table; `gh issue view` on each follow-up shows it open |
| 007-R6 | Review of the `docs/workflow.md` and `lessons-refresh` diff |

## 9. Done when

- [ ] The format, the check and its tests, the stage 6 rule, the workflow and refresh lines, and the backfill are merged (pending: PR #57 open).
- [x] The four follow-up issues are open in the Inbox (#53 to #56, checked by review-spec round 3).
- [x] `cargo xtask ci` passes (283cb95, [log.toml](log.toml); CI on PR #57 pending).

## 10. Open questions

None.
