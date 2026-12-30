# xtask audit

Status: Reference: not a decision (2026-12-30). The audit of every `cargo xtask` command ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)): findings per command, a keep, delete or replace verdict on each custom check, ranked recommendations and a verdict on each open `xtask` issue.

> **Provenance.** Written 2026-12-30 for #319: the note files, coverage and timings by researcher agents, the mutation runs by the maintainer and this index by the main session, from this repository's code and records, its GitHub issues, pull requests and CI runs, and the cited tool documentation. Reviewed by `review-sources` (round 1: no blockers, 5 should-fix findings, fixed).

## Method

- **Commit read:** `5c714d4` for `xtask/`; it did not change on this branch.
- **Commands:** the parser and module code, the tests and the README rows. Runs were made in the repository when a command only reads, in a scratch clone when it writes, and are marked "read, not run" where it could not run.
- **Measurements:** `cargo xtask coverage`, one timed run of each `ci` step and the slowest tests, on an Apple M4 Pro, all at `4c48d50` (attachments under [the chunk folder](../../chunks/051-xtask-audit/)).
- **Mutation testing:** `cargo xtask mutants --file` on modules that implement custom checks, in Docker, at `9462103`. The baseline fails for `xtask/` files (A19), so the runs used a throwaway clone with one added line in `xtask/src/metrics.rs`. Every mutant of the eleven files or globs was tested; the counts are in the chunk's [log](../../chunks/051-xtask-audit/log.toml).

## Limits

- Timings are one warm run on one machine. Cold builds and CI times were not measured.
- Only check modules were mutation-tested, and not all of them: `select.rs`, `close_out.rs`, `spike.rs`, `deny_tests.rs`, `image.rs`, `mutants.rs`, `metrics.rs`, `main.rs`, `chunk_status.rs` and `pr_body.rs` were not measured, so E18 to E22 and the `spike.rs:190` part of E10 have no mutant results. They were not among the files of the mutation commands, although about 80 of the 180 minutes were unused ([log](../../chunks/051-xtask-audit/log.toml), "not measured"). `check_commits.rs`, which holds one E22b test, was mutation-tested as E15's module, which says nothing about that test.
- "No recorded catch" means the places searched show none.
- Gaps found in `guard-push` and `check-settings` are filed as [#325](https://github.com/SpencerAWill/rust-os-experiment/issues/325) and [#326](https://github.com/SpencerAWill/rust-os-experiment/issues/326) and not repeated here; `guard-push` surviving mutants are given as counts per function only.
- Rank, cost and "Breaks" in the recommendations are judgement.

## Contents

- [`a-ci-and-tools.md`](a-ci-and-tools.md): `ci` and the tool wrappers (findings A).
- [`b-check-commands.md`](b-check-commands.md): the repository checks (B).
- [`c-workflow-tools.md`](c-workflow-tools.md): the workflow tools (C).
- [`d-boot-and-host.md`](d-boot-and-host.md): boot and host commands (D).
- [`e-custom-checks.md`](e-custom-checks.md): every custom check, with its verdict (E).
- [`f-cross-cutting.md`](f-cross-cutting.md): command line, execution, module layout and tests (F).
- [`g-recommendations.md`](g-recommendations.md): the ranked recommendations (X).
- [`h-open-issues.md`](h-open-issues.md): a verdict on each open issue that touches `xtask/`.

## Commands

| Command | File |
|---|---|
| `build` | [d](d-boot-and-host.md) |
| `run` | [d](d-boot-and-host.md) |
| `fetch-limine` | [d](d-boot-and-host.md) |
| `spike run` | [d](d-boot-and-host.md) |
| `spike check` | [d](d-boot-and-host.md) |
| `doctor` | [d](d-boot-and-host.md) |
| `refs` | [d](d-boot-and-host.md) |
| `ci` | [a](a-ci-and-tools.md) |
| `fmt` | [a](a-ci-and-tools.md) |
| `clippy` | [a](a-ci-and-tools.md) |
| `doc` | [a](a-ci-and-tools.md) |
| `test` | [a](a-ci-and-tools.md) |
| `book` | [a](a-ci-and-tools.md) |
| `deny` | [a](a-ci-and-tools.md) |
| `typos` | [a](a-ci-and-tools.md) |
| `zizmor` | [a](a-ci-and-tools.md) |
| `coverage` | [a](a-ci-and-tools.md) |
| `mutants` | [a](a-ci-and-tools.md) |
| `check-workflows` | [b](b-check-commands.md) |
| `check-settings` | [b](b-check-commands.md) |
| `check-unsafe` | [b](b-check-commands.md) |
| `check-commits` | [b](b-check-commands.md) |
| `check-docs` | [b](b-check-commands.md) |
| `changed` | [b](b-check-commands.md) |
| `guard-push` | [b](b-check-commands.md) |
| `install-hooks` | [b](b-check-commands.md) |
| `lessons` | [c](c-workflow-tools.md) |
| `trials` | [c](c-workflow-tools.md) |
| `metrics` | [c](c-workflow-tools.md) |
| `tokens` | [c](c-workflow-tools.md) |
| `log` | [c](c-workflow-tools.md) |
| `chunk status` | [c](c-workflow-tools.md) |
| `close-out` | [c](c-workflow-tools.md) |
| `pr-body` | [c](c-workflow-tools.md) |
