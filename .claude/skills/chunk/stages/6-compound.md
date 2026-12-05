# Stage 6: compound

Turn what this chunk learned into something the next chunk will find. Lessons were captured all along in `log.md`; this stage promotes them.

For each `lesson?` line in `log.md`, and anything the reviewers reported as `lesson?`:

1. **Gate.** Keep it only if it is non-obvious from the code, likely to recur, and costly to miss. If a test, lint or `xtask` check can enforce it, write that instead (through a builder) and skip the lesson.
2. **Overlap.** Search `docs/lessons/` for a lesson on the same point. If there is one, edit that bullet (refresh *Confirmed*, sharpen it) instead of adding.
3. **Write** the new bullet in the right topic file (create the file, with `applies_to`, and add it to `docs/lessons/README.md` if no topic fits), in the format of `docs/lessons/README.md`. Edit single bullets; never rewrite a file.
4. Note the ID and whether it was added, edited or deleted, for the PR's Lessons section.

A lesson may also belong somewhere other than `docs/lessons/`: a fix to a template, a skill, an agent file or `AGENTS.md`. Make that edit directly and list it the same way.

**Trace each finding.** For each finding a reviewer reported as `blocker` or `should-fix` in any review round (the highest severity it was given), from every reviewer (`review-sources` included) and whether fixed or not, name the template, skill step, agent file or check that should have prevented it. Then do one of: edit that file (a check through a builder); send a lesson through steps 1 to 4, or name the lesson they already added or edited for it; or log `none: <reason>` (for example, the instruction exists and was followed). Log the outcome in `log.md`, one line per finding, for the PR's Lessons section. Commit: `docs: record the lessons of chunk <NNN> (#<issue>)`. If that commit edits `AGENTS.md` or anything under `.claude/`, `.github/` or `xtask/`, which no stage 5 reviewer saw, dispatch one fresh `review-security` on it (`HEAD~1..HEAD`), and a fresh `review-code` if it changes a check; triage and fix as in [stage 5](5-review.md). Go to [stage 7](7-close-out.md).
