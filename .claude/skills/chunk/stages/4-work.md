# Stage 4: work

For each unticked plan step, in order:

1. **Dispatch.** A `builder` step: brief the builder with the step, the spec, the chunk folder and the step's lesson IDs. A `researcher` step: the same brief; the researcher writes only the section the step names and logs its sources and lines with `cargo xtask log`. A main-session step: do it yourself.
2. **Check.** `git status --short` and `git diff --stat`: only the step's files changed (plus `log.toml` and any `attachments/` file the step's `log --attach` added). Read the diff. Re-run the step's verify command yourself; do not take the report's word for it. If something is off, send it back to a builder with what is wrong.
3. **Record.** Tick the step's checkbox in `plan.md`; make sure the log has the step's `done` line and any surprises or `lesson?` lines from the report (`cargo xtask log show --tail 5`; log a missing one with `cargo xtask log`).
4. **Commit** by explicit path with the step's message (conventional, ending with ` (#<issue>)`).

Anything that differs from the plan goes in its Deviations section as it happens. When every step is ticked, run `cargo xtask ci` (the full one); if it fails, fix the failure (through a builder, or a researcher for the note) before the pause.

**Pause.** Once the full `cargo xtask ci` passes, and before any reviewer is dispatched, say, filling in the chunk number: "Work committed. For a clean context for review: `/rename <NNN> work`, then `/clear`, then `/chunk resume`. Or say continue to go on in this session." Then stop. On "continue", go to [stage 5](5-review.md); `/chunk resume` in a new context also lands there (every plan step ticked, no reviews in `log.toml`).
