# Stage 2: grill

Run `/grill` on the spec (`.claude/skills/grill/SKILL.md`); its cold read gets the lesson IDs stage 1 logged. It ends with the maintainer's approval or a list of changes.

Before asking for approval, re-run the four conditions of [the workflow](../../../../docs/workflow.md#light-chunks) on the final spec's paths (stage 1 step 4 set `Tier` from the draft). If one fails, set `Tier: full`, delete the `Light:` line, write the sections a light spec leaves out (as the workflow's promotion says) and log it. The spec names its own edits by now, so any failing condition, condition 4 included, just sets `Tier: full` (as stage 1 does).

Keep `summary.md` in step with the spec as answers change it. Before asking for approval, explain the change and ask the comprehension questions, and log the answers with the approval ([the rule](../../../../docs/workflow.md#the-loop), "The summary and the comprehension check"; `/grill` step 5 asks). They add no wait.

On approval: set the spec to `Accepted (<date>)`, log it, commit (`docs: accept the <title> spec (#<issue>)`), and go to [stage 3](3-plan.md) without waiting.

If the chunk adds or changes an ADR, the ADR is part of the spec under review and is accepted with it.
