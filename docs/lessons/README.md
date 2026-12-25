# docs/lessons/

- **Status:** Living (2026-12-14). The workflow that writes and reads these is in [docs/workflow.md](../workflow.md).

A lesson is guidance an agent or contributor follows by default and may deviate from, saying why. Lessons are written when a chunk learns something non-obvious, and read when a later chunk's spec or plan touches the same paths. Nothing loads all of them.

## When this applies

- You write a chunk's spec or plan: run `cargo xtask lessons <paths>` for the paths the spec or plan touches, and keep the IDs that bear on the work. For a chore, the same for its builder's brief ([chore step 3](../../.claude/skills/chunk/SKILL.md#chore-n)).
- You change files a lesson applies to, or write or edit a lesson (stage 6 of the [workflow](../workflow.md)).

## Contents

- [`ci.md`](ci.md): CI workflow jobs: cache keys in a matrix, bounding a step that downloads from a package mirror, and steps that skip other jobs.
- [`docs.md`](docs.md): keeping rules in one place across the documents agents read, research-note citations and searches, applying a changed rule to every row, architectural arguments, and `typos` in chunk logs.
- [`infra.md`](infra.md): Pulumi resources that other GitHub data points at.
- [`kernel.md`](kernel.md): code in `crates/` that runs in traps or before the MMU is on: no atomic read-modify-write on aarch64, `asm!` options for installing vectors, nested-trap guard and the interrupted `sp`.
- [`interfaces.md`](interfaces.md): writing interface, concurrency and lifetime design in research notes and ADRs: shared-memory protocols, what a destroy leaves behind, added states, layouts and cross-part consistency.
- [`spikes.md`](spikes.md): bounding hand-started QEMU, reading what QEMU supports from the realised machine, what template entry code must state about FP, harts, trap vectors and its stack, running a spike library's tests, and checking a spike against the note it serves.
- [`specs.md`](specs.md): writing specs and plans whose checks can pass, and claims about causes and existing code.
- [`tooling.md`](tooling.md): hooks, permission rules, the Claude Code sandbox and its exclusions, skills for agents, rules that read GitHub data, skill lanes that reuse chunk roles, hand-offs between stages, and zsh word splitting.
- [`xtask.md`](xtask.md): writing `cargo xtask` commands that read the repository, checks that dependencies stay inside `Cargo.lock`, checks of third-party config, builds started for another crate, and untrusted text in `!` hints.

## Format

One file per topic. Its frontmatter lists the paths the lessons apply to; stages 1 and 3 match the paths a spec or plan touches against them.

```markdown
---
applies_to:
  - "docs/**"
---
# Lessons: <topic>

- Status: Living (<date>)

- **<topic>-<n>.** The lesson, in one or two sentences. *Why:* what went wrong without it. *Deviate when:* (optional) the case it does not fit. *Retire when:* (optional) the change that makes it obsolete. *From:* <NNN> (the chunk number) or #<issue> (a chore) · *Recurred:* (optional) <NNN>, #<issue> · *Enforced by:* (optional) `<path>`, `<path>` · *Not enforced:* (optional) <reason> · *Confirmed:* <date>
```

- **Recurrence.** A recurrence is a `lesson?` line or a review finding, in this repository's chunk or chore after the one that wrote the lesson, that the lesson already covered: a mistake of the kind its rule already states, even if that chunk also sharpened the wording or widened `applies_to`. A mistake of a kind it did not yet state is a new point, not a recurrence; the chunk that ported a lesson from another repository is not one either, and a repeat in another repository stays in *Why:*. `*Recurred:*` lists those chunks (`<NNN>`) and chores (`#<issue>`), oldest first; `*From:*` still lists every chunk that wrote or edited the lesson. With two or more entries the lesson needs one of: `*Enforced by:*`, the tracked file (a check, template, skill or agent file) that now catches the mistake; or `*Not enforced:*`, a one-line reason, which names a follow-up issue (`not yet; follow-up #<n>`) when the reason is "not yet". [Stage 6](../../.claude/skills/chunk/stages/6-compound.md) records recurrences and applies this rule.
- IDs are never reused. A retired lesson is deleted; git history is the archive.
- **Capture gate:** write a lesson only if it is true (checked, not assumed), non-obvious from the code, likely to recur, and costly to miss. If a test, lint or `xtask` check can enforce it, write that instead; a lesson that already carries `*Recurred:*` stays when it is enforced, with `*Enforced by:*`.
- **Checked:** `cargo xtask check-docs` enforces this format; its globs use `*`, `?` and `**` only.
- **Edit one bullet at a time.** Search for an existing lesson on the same point and edit it rather than adding a second. Never regenerate a file.
- **Upkeep:** `/lessons-refresh` at each milestone boundary keeps, edits, merges or deletes each lesson against the code.
