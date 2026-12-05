# Stage 6: compound

Turn what this chunk learned into something the next chunk will find. Lessons were captured all along in `log.md`; this stage promotes them.

For each `lesson?` line in `log.md`, and anything the reviewers reported as `lesson?`:

1. **Gate.** Keep it only if it is true (checked, not assumed; a false line is logged as dropped with the evidence), non-obvious from the code, likely to recur, and costly to miss. If a test, lint or `xtask` check can enforce it, write that instead (through a builder) and skip the lesson.
2. **Overlap.** Search `docs/lessons/` for a lesson on the same point. If there is one, edit that bullet (refresh *Confirmed*, sharpen it) instead of adding. If that lesson already covered the line, so the mistake happened again rather than a new point being found, it is a recurrence: add this chunk's number to its `*Recurred:*` and apply **Recurrences** below.
3. **Write** the new bullet in the right topic file (create the file, with `applies_to`, and add it to `docs/lessons/README.md` if no topic fits), in the format of `docs/lessons/README.md`. Edit single bullets; never rewrite a file.
4. Note the ID and whether it was added, edited or deleted, for the PR's Lessons section.

A lesson may also belong somewhere other than `docs/lessons/`: a fix to a template, a skill, an agent file or `AGENTS.md`. Make that edit directly and list it the same way.

**Trace each finding.** For each finding a reviewer reported as `blocker` or `should-fix` in any review round (the highest severity it was given), from every reviewer (`review-sources` included) and whether fixed or not, name the template, skill step, agent file or check that should have prevented it. Then do one of: edit that file (a check through a builder); send a lesson through steps 1 to 4, or name the lesson they already added or edited for it; or, when an existing lesson already covered the finding (it existed and was not followed), log `recurred: <ID>` and apply **Recurrences** below; or log `none: <reason>` (for example, the instruction exists and was followed). A lesson added or edited for this chunk's own `lesson?` lines is not an existing lesson. Log the outcome in `log.md`, one line per finding, for the PR's Lessons section.

**Recurrences.** The format is in [docs/lessons/README.md](../../../../docs/lessons/README.md#format). A lesson **covered** the mistake when its text already states the rule the mistake broke, for that kind of file, and its `applies_to` matches a path the mistake was in (so stage 1 or 3 retrieved it). If the lesson had to be widened to cover it, it is a new point: edit the lesson (its wording, or its `applies_to`), and it is not a recurrence. Add this chunk's number to the lesson's `*Recurred:*` once per chunk, however many findings or `lesson?` lines trace to it. That addition alone changes neither `*From:*` nor *Confirmed*; they change only if the wording is also edited. Then:

- **No enforcement field, and two or more entries now:** add the enforcement (an `xtask` check through a builder, a template field, a skill step, an agent or reviewer checklist item) and write `*Enforced by:*` with its path; or write `*Not enforced:*` with a reason, opening a follow-up issue first if the reason is "not yet" (`not yet; follow-up #<n>`).
- **`*Enforced by:*` already present:** the enforcement missed this mistake. Fix it (a check through a builder), or replace the field with `*Not enforced:*` and a reason.
- **`*Not enforced:*` already present:** decide again: enforce it now and write `*Enforced by:*`, or keep the field and comment this chunk's number and the mistake on its follow-up issue; log why. A reviewer catching the mistake is not enforcement unless a reviewer's agent file names the check, and then that file is the `*Enforced by:*` path.

`check-docs` checks only the fields' form and the two-entry rule; it cannot tell when a field was written, so the last two cases are this stage's alone. Write what was done on the `recurred: <ID>` line in `log.md` (for a `lesson?` line, on a line of its own with the same outcome).

Commit: `docs: record the lessons of chunk <NNN> (#<issue>)`. If that commit edits `AGENTS.md` or anything under `.claude/`, `.github/` or `xtask/`, which no stage 5 reviewer saw, dispatch one fresh `review-security` on it (`HEAD~1..HEAD`), and a fresh `review-code` if it changes a check; triage and fix as in [stage 5](5-review.md). Go to [stage 7](7-close-out.md).
