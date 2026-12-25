# 039: Nightly drift check and long-running checks (summary)

## What we are building

A scheduled workflow, `nightly.yml`, that checks `main` every night for drift, repeats the boot on all three architectures 20 times, and runs Kani. A failure opens one tracking issue per branch; a green run closes it. CONTRIBUTING gets a "CI tiers" section.

## Why

CI runs only on pushes. A moved runner image, a new advisory or a boot race reaches `main` unseen and surfaces as an unrelated pull request failing.

## Diagram

```mermaid
flowchart LR
  S[schedule or dispatch] --> G[gate: main changed?]
  S --> D[drift: ci, deny, stable cargo check]
  G -->|changed| B[boot-repeat x3 arches]
  G -->|changed| K[kani]
  D --> R[report]
  B --> R
  K --> R
  R -->|failed| I[open or update issue]
  R -->|green| C[close issue]
```

## What changes for a reader of the code

- `.github/workflows/nightly.yml` (new).
- `cargo xtask run --repeat N` in `xtask/src/`, with its README row.
- One `WRITE_ALLOWLIST` entry in `check_workflows.rs` for the `report` job, and a new rule there: a `run:` step that pipes into `tee` needs `shell: bash` (the default shell has no `pipefail`, which hid every failed boot in the first version).
- CONTRIBUTING (tiers) and `docs/maintainers.md` (the nightly).

## What the maintainer needs to decide or understand

The nightly never blocks a pull request. Each job is meant to finish in 15 minutes (`book` alone 30): a budget, not a measurement. The `report` job is the only one holding `issues: write`. Boot-repeat and Kani skip when `main` has not moved since the last green nightly; drift always runs. Scheduled workflows stop after 60 days without repository activity, and no keep-alive is added. While the chunk was worked the file also triggered on `push`, because GitHub cannot dispatch a workflow that is not yet on `main`; the final file has no `push` trigger. The skip case and the $0 billing check can only be seen after merge.
