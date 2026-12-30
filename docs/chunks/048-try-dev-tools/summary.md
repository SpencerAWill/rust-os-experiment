# 048: try and adopt zizmor, cargo-llvm-cov, cargo-mutants and a commit-msg hook (summary)

## What we are building

Four developer tools, each behind a `cargo xtask` command. Only zizmor, a scanner for GitHub workflows, blocks a merge.

## Why

A workflow that pastes a pull request title into a script would pass our checks today. Untested code and bad commit subjects are found late or by hand.

## Diagram

```mermaid
flowchart LR
  W[workflows] --> Z[zizmor: required in CI]
  T[host tests] --> C[coverage: run by hand]
  S[chosen file or diff] --> M[mutants: capped container]
  G[git commit] --> H[commit-msg hook: installed by you]
```

## What changes for a reader of the code

New `xtask` commands `zizmor`, `coverage`, `mutants` and `install-hooks`; `check-commits` gains a message-file mode; `ci.yml` gains a required `zizmor` job.

## What the maintainer needs to decide or understand

The hook is copied into `.git/hooks`, which agents cannot write. Pointing git at a folder in the repository instead (husky's way) would let an agent run code outside its sandbox. Coverage and mutation testing say nothing about code built only for bare metal, and mutation testing also skips Kani proofs. Mutation runs need Docker and are started by you.
