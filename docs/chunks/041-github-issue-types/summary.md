# 041: Use GitHub issue types in place of the type labels (summary)

## What we are building

Issues get GitHub's built-in single-valued type (`Task`, `Bug` or `Feature`) instead of one of four type labels. `research` stays a label. The 51 open issues are retyped and the four labels are removed.

## Why

"Exactly one type label" is a convention `/triage` has to police, and `infrastructure` versus `documentation` is already unclear. A native field enforces one value itself.

## Diagram

```mermaid
flowchart LR
  L[bug, enhancement, infrastructure, documentation labels] --> T[Bug, Feature, Task types]
  R[research label] --> K[stays a label, plus Task]
```

## What changes for a reader of the code

The four issue forms set `type:`; the chunk skill, stage 7 and the nightly workflow set a type on the issues they create; `infra/github/index.ts` declares fewer labels; `CONTRIBUTING.md`, `docs/maintainers.md`, `docs/workflow.md` and the triage skill name the type instead of labels.

## What the maintainer needs to decide or understand

Decided: closed issues lose the four labels when `pulumi up` runs after the merge, and keep no type. Unverified until the first real use: the nightly workflow's type step and the forms' `type:` key.
