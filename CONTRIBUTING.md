# Contributing

Thanks for your interest. This is an experiment in operating-system design: nothing is stable, and most decisions are still open (see the [roadmap](docs/roadmap.md)). For anything beyond a small fix, **open an issue first** so we can agree on the direction before you spend time on it.

## How work is organized

- Work is planned as milestones (goals and exit criteria in [docs/roadmap.md](docs/roadmap.md)) broken into **chunks** of exactly one pull request each. Each chunk is a GitHub issue, scheduled with its milestone and an order in the "OS backlog" Project ([docs/workflow.md](docs/workflow.md#from-issue-to-chunk)); small scheduled build work is a chore.
- Each chunk goes through the loop in [docs/workflow.md](docs/workflow.md): its `spec.md`, `plan.md`, `log.toml` and `metrics.toml` (and, from chunk 034, `summary.md`) live in `docs/chunks/<NNN>-<slug>/`, copied from [docs/chunks/_template/](docs/chunks/_template/). A chunk is of kind `build` (code) or `research` (a document, and an ADR when it decides something). The maintainer approves the spec before the work starts, and gives the go-ahead to merge.
- Pull request titles end with the issue number, for a chunk or a chore alike, for example `docs: research the privilege model (#3)` or `chore(xtask): drop an unused dependency (#42)`.
- Ideas and bugs go into issues; questions go to [Discussions](https://github.com/SpencerAWill/rust-os-experiment/discussions). When an issue is scheduled, a chunk spec links it.

## Issues

Blank issues are off. Pick the template that fits:

| You want to | Template | Issue type |
| --- | --- | --- |
| Report behaviour that differs from the documentation | Bug report | `Bug` |
| Propose a feature, a design change, or an unmeasured performance idea | Feature request | `Feature` |
| Ask a question that needs research before anything can be decided | Research question | `Task`, label `research` |
| Propose work on CI, tooling, the repository layout or settings, or this process | Infrastructure or chore | `Task` |
| Ask a question about the project | none: use Discussions | |
| Report a vulnerability | none: report it privately ([SECURITY.md](SECURITY.md)) | |

The templates are issue forms in `.github/ISSUE_TEMPLATE/`; each sets the issue's native type (`type:` in the form), and the research form also assigns the `research` label, which is declared in `infra/github/index.ts` (a new label goes there too). How an issue becomes a chunk is in [docs/workflow.md](docs/workflow.md#from-issue-to-chunk). An issue filed with `gh issue create` (by a person or an assistant) uses the headings of the matching form and sets the type with `--type Bug`, `--type Feature` or `--type Task`. An assistant-drafted issue also says "An assistant drafted this issue." and is created with `--label ai-assisted`. To work on an open issue, assign yourself or comment first, so the work is not done twice.

## Licence and originality

The project is dual-licensed `MIT OR Apache-2.0`. Unless you state otherwise, a contribution you submit is licensed under both, with no additional terms (see the README). The rules that make that safe are in [ADR 0001](docs/adr/0001-licence-and-originality.md):

- **Do not copy code from other projects**, including other kernels and OS crates. Study designs, papers, manuals and talks, and cite them. Reading another project's source to understand its behaviour is fine; transcribing it is not.
- **AI conversations are sources of ideas, never of code.** Code an AI model produced in a research conversation is not pasted in.
- A new dependency must pass `cargo xtask deny` (allowed licences, no unknown registries or git sources); in a core or guest crate it also needs a row in [docs/dependencies.md](docs/dependencies.md) ([ADR 0011](docs/adr/0011-external-crate-dependencies.md)).
- If you used an AI assistant, say so in the pull request.

## Setting up

Prerequisites: [Homebrew](https://brew.sh), [rustup](https://rustup.rs), and the Xcode Command Line Tools (`xcode-select --install`, for the linker).

```sh
brew bundle                 # host tools from Brewfile (QEMU, dtc, socat, poppler, acpica, gdb)
rustup show                 # installs the pinned toolchain from rust-toolchain.toml
cargo xtask doctor          # checks tools, firmware and accelerators; smoke-boots each architecture
cargo xtask refs --fetch    # downloads the reference library into reference/ (gitignored)
cargo xtask ci              # every check CI gates on, in order
cargo xtask ci --quick      # fmt check, clippy, and tests only
cargo xtask coverage        # per-file coverage of the host tests, then the files it cannot measure
cargo xtask install-hooks   # once per clone, by hand: check commit subjects as you commit
```

`cargo xtask` prints an install hint when a tool is missing. The extra tools are `cargo-nextest`, `cargo-deny`, `typos-cli` and `zizmor` (`cargo xtask ci` accepts only the version pinned in [zizmor.rs](xtask/src/zizmor.rs)). `coverage` also needs `cargo-llvm-cov`, and `mutants` needs Docker.

The `commit-msg` hook runs `xtask` from the working tree, so a commit runs the branch's code, as any `cargo xtask` does; `git commit --no-verify` skips it. Agents cannot install it, and CI's `check-commits` remains the gate.

## Host safety

This repository is developed on one machine that also holds other work, so commands run here are kept from damaging it.

- **Agents** run under Claude Code's sandbox and deny rules, set in `.claude/settings.json` and kept in place by `check-settings` (below). Both are guardrails for the usual form of a command, not a security boundary; what each covers and does not is in [.claude/README.md](.claude/README.md#sandbox-and-deny-rules).
- **Homebrew** is shared with other projects. Run `brew bundle --no-upgrade` if you do not want `brew bundle` to upgrade formulae they use. Agents cannot change Homebrew's state.
- **Long jobs** (fuzzing, mutation testing) run in a memory-capped container with a watchdog, not directly on the host. `cargo xtask mutants --file <glob>` or `--diff <base>` does this for mutation testing.
- **Backups:** have a recent Time Machine backup before running agents unattended.
- **Leftover QEMU:** `cargo xtask doctor` and `cargo xtask spike run` kill QEMU processes an earlier run left behind, but only outside the sandbox. In an agent session their sweep warns and kills nothing; run `! cargo xtask doctor` yourself to sweep.

Rules for QEMU commands. `cargo xtask spike run` enforces 1 to 6 through its allowlist of QEMU arguments ([spikes/README.md](spikes/README.md#runs)); `cargo xtask run` follows them from M2:

1. The gdb stub listens on loopback only: `-gdb tcp:127.0.0.1:<port>`, never `-s`, which listens on every interface (checked with `lsof`, [M0.3 log](docs/chunks/003-host-safety/log.toml)).
2. QMP and the monitor are Unix sockets under `target/`, or `-monitor none`; no TCP monitor.
3. No VNC or SPICE server (`-vnc`, `-spice`); a display, when needed, is a local window (`-display cocoa` on macOS).
4. Disk images live only under `target/`, attached with `readonly=on` or `snapshot=on` unless the guest must write.
5. `-nic none` unless a chunk needs a network; then user-mode networking, with every `hostfwd` bound to `127.0.0.1`.
6. No `xtask` command writes to a disk device, block or raw (`/dev/disk*` and `/dev/rdisk*` on macOS; `/dev/sd*`, `/dev/nvme*` and `/dev/mmcblk*` on Linux); flashing real hardware stays a manual step.
7. Every QEMU child has a deadline and a tag that a later run finds and kills, as `doctor`'s smoke boots and `spike run`'s runs do.

## What CI enforces

These are policy, not preferences. A pull request that breaks one will not be merged:

- Formatting (`cargo fmt`), clippy with warnings denied, docs without warnings, tests, `cargo deny`, typos. Compiler warnings are denied in test builds too, debug and release, but not in the code inside doctests.
- **CI and `cargo xtask ci`:** a `cargo xtask` step of `ci.yml` is also a step of `cargo xtask ci`, and the reverse ([ci_sync.rs](xtask/src/ci_sync.rs) lists the exceptions).
- **Workflows** (`check-workflows`): actions pinned to commit hashes, a read-only token (a job-level `write` scope only if it is in `WRITE_ALLOWLIST` in `xtask/src/check_workflows.rs`, with a reason), no persisted checkout credentials, no `pull_request_target`, a `run:` step that pipes into `tee` sets its own `shell:` to `bash` (a `bash -eo pipefail {0}` command line of the options listed in rule 7 of `check_workflows.rs` also counts; a `defaults:` shell does not), and `ci.yml`'s `ci-pass` job with a job-level `if: always()` and a `needs` that lists every other job of the file (rule cases in `aggregate_findings` in [check_workflows.rs](xtask/src/check_workflows.rs)).
- **Workflow audit** (`zizmor`): zizmor, at the version pinned in [zizmor.rs](xtask/src/zizmor.rs), run offline with no configuration file and its default persona, reports no finding; a `zizmor: ignore` comment in a workflow fails.
- **Agent settings** (`check-settings`): `.claude/settings.json` keeps the required deny rules, the sandbox switches, read denies and credential denies, and relaxes the sandbox (exclusions, write paths, domains, Mach services) only by entries in the allowlists of `xtask/src/check_settings.rs`, each with a reason; the push-guard hook stays as committed, and a settings key the file does not already use needs an entry there too.
- **Documentation layout** (`check-docs`): the conventions in [docs/README.md](docs/README.md#conventions), that every chunk `log.toml` parses and has a `title`, a `status` and well-formed entries, that the log and metrics templates (`docs/chunks/_template/log.toml`, `metrics.toml`) accept the operations of `cargo xtask log`, and that the summary template passes the summary shape check.
- **Commits** (`check-commits`, the `commits` required check): every commit subject in the pull request's range and its title are `<type>[(<scope>)][!]: <description> (#<n>)` with a type from the list in "Commits and pull requests"; a title may also be the `Revert "..."` that GitHub's revert button writes. Dependabot's titles may lack the number until the squash merge adds it (the `--number-optional` flag in [commits.yml](.github/workflows/commits.yml)).
- **Core crates** (`check-unsafe`, clippy per triple, `cargo deny`): the lint shape of `abi`, `kernel`, `hw` and `kernel-image`, `unsafe_code` only in the approved modules, the crates clippy-clean on each bare-metal triple, and the dependency edges and allowlist in `deny.toml` and `deny-core.toml` ([crates/README.md](crates/README.md)).
- **Boot** (the `boot` matrix: riscv64, aarch64, x86_64): `cargo xtask run --arch <a>`, `--panic`, `--fault`, `--entry`, and `--paging` under QEMU on a hosted Linux runner, each with the dev image and again with `--release`, one matrix leg per architecture.
- **Required checks**: `ci-pass` (it needs all the other jobs of `ci.yml`) and `commits`; nothing else is in the ruleset ([infra/github/README.md](infra/github/README.md)).
- **`unsafe`:** the rules are in [ADR 0006](docs/adr/0006-test-strategy-and-unsafe-policy.md) (confined to named modules, `SAFETY` comments, the lint shape, review by `review-security`); spikes are exempt.

## CI tiers

Checks run in tiers, by how much a result can be trusted and what it costs. Each tier is made of workflow files. In the pull request tier, every check calls `cargo xtask <name>` (or a tool the xtask wraps), so it runs the same locally; the nightly's only direct calls are `cargo check` and `cargo kani -p kernel`.

- **Pull request tier** ([ci.yml](.github/workflows/ci.yml) and [commits.yml](.github/workflows/commits.yml)): required, deterministic, and no external state beyond the pinned toolchain and the lockfile. Each job is meant to finish within 15 minutes, the `timeout-minutes` of `boot`; `book` alone is allowed 30. These are budgets, not measurements.
- **Nightly tier** ([nightly.yml](.github/workflows/nightly.yml)): never required, and not in the `needs` of `ci-pass`. It runs on a schedule and by hand, and looks for what a pull request cannot: drift (the tools at their latest versions, except those `ci` holds to a pin (zizmor, mdbook, mdbook-mermaid-mmdr); fresh advisories; the latest stable toolchain), boot races (20 boots per architecture, `cargo xtask run --arch <a> --repeat 20`) and Kani (`cargo kani -p kernel`). A failure opens one issue per ref, "Nightly run failing on <ref>", which the next green run closes ([maintainers.md](docs/maintainers.md#the-nightly)).
- **Release tier** (`release.yml`, planned, not built): the full matrix, artifacts and provenance.

**Placement rule:** a check is in the pull request tier only if it is deterministic and fits the time budget above; otherwise it belongs in the nightly tier. Fuzzing stays out of hosted runners until it has a memory cap ("Host safety"); mutation testing is run by hand only.

On a pull request whose every changed file is in the docs-only set (`cargo xtask changed`, defined in [xtask/src/changed.rs](xtask/src/changed.rs)), the `changes` job of `ci.yml` marks it, and `clippy`, `test`, `doc`, `book`, `boot` and `macos` are skipped. `fmt`, `check-workflows`, `zizmor`, `check-docs`, `typos` and `deny` always run, and a push to `main` always runs every job. A skipped job counts as passing for `ci-pass`; a failed `changes` job fails it.

Every job of `ci.yml` today is in the pull request tier; no check moved:

| Job | Tier |
|---|---|
| `changes`, `fmt`, `clippy`, `test`, `doc`, `book` | pull request |
| `check-workflows`, `zizmor`, `check-docs`, `typos`, `deny` | pull request |
| `boot` (one leg per architecture), `macos` | pull request |
| `ci-pass` (the aggregate the ruleset requires) | pull request |

## Tests

Changes come with tests. For a bug fix, write the test first and confirm it fails for the reason you expect, then fix the code. Prefer testing behaviour over implementation. Do not weaken or delete a failing test without saying so in the pull request. How kernel code is tested (on the host, under QEMU, on hardware) is decided in M1.

## Tools

How to run each tool, what its output means and its rules live next to it: every `cargo xtask` command in [xtask/README.md](xtask/README.md), spike code in [spikes/README.md](spikes/README.md), repository settings in [infra/github/README.md](infra/github/README.md).

## Commits and pull requests

- Use conventional commit messages (`feat:`, `fix:`, `perf:`, `refactor:`, `test:`, `docs:`, `ci:`, `chore:`), and split work into small logical commits that each pass `cargo xtask ci`.
- Explain why, not just what. Mention any change to an interface another component depends on, or to a policy, explicitly.
- Add or update an ADR in `docs/adr/` for a decision that is hard to reverse.
- Pull requests are squash-merged, the only merge method `main` allows. The pull request title becomes the commit subject on `main`, so it MUST be a conventional commit message (ending with its issue number).

## Reviews before a pull request

Before opening a pull request, review the change from each perspective below, whoever or whatever wrote it. In the chunk loop each review is done by an agent that did not write the change, using the reviewer files in `.claude/agents/` (named below); a person can run the same checklist by hand.

**Always (build chunks)**

A light chunk's panel is the one in [the workflow](docs/workflow.md#light-chunks); the list below is a full chunk's.

- **Code review** (`review-code`): correctness bugs, checks that cannot fail (a test that passes whatever the code does), missed edge cases, and rule breaks from "What CI enforces".
- **Security review** (`review-security`): `unsafe`, input handling and trust boundaries, dependency and licence changes (new crates, their licences against [ADR 0001](docs/adr/0001-licence-and-originality.md), their provenance), and workflows (token permissions, pinned actions, secrets, untrusted input in `run:` steps).
- **Documentation review** (`review-docs`): every new public item is documented; new documents have a status line; relative links resolve; `CHANGELOG.md` is current; the chunk is closed out in this pull request (spec `Implemented (PR #n, date)`, plan and log `Historical`, "Closes #<chunk issue>" (plain text) in the description, the spec's done-when list ticked with evidence); a spec's section numbers stay stable; anything that differs from the plan is in its Deviations section; and a claim in the docs is one you ran, not one you inferred.
- **Spec conformance review** (`review-spec`): for each requirement in the chunk's spec (§5), point to the evidence in its §8 that it holds, and check that what the pull request claims is what was actually run. If the spec's §6 has the **Goals and scenarios (ADR 0003)** line, check its answer against the design, and for a research chunk against its ADR too: a design that rules out a role-2 goal or a scenario of [ADR 0003](docs/adr/0003-goals-and-minimum-hardware.md) needs an ADR saying what is given up, and one that hinders one states why.

**When a skill, or a file in a trial's `**Reads:**`, changes:** each affected saved trial is replayed by a fresh `trial-replay` agent, as [stage 5](.claude/skills/chunk/stages/5-review.md) step 2 says.

**Always (research chunks):** `review-spec`, `review-docs`, and **source review** (`review-sources`): every factual claim has a source that says it, and the ADR's decision follows from the evidence. Code and security review apply only to spike code the chunk wrote.

**When the change touches it** (`review-conditional`, told which apply). These are mandatory too, but you may answer "n/a" with the reason.

| Review | Applies when | Asks |
| --- | --- | --- |
| **Interfaces and ABI** | a layout, call or message format another component (or another layer) depends on is added or changed | Is the change deliberate and recorded? Is the layout explicit (`#[repr(C)]`, sizes, alignment, endianness)? Is it versioned or marked as unstable? |
| **Architecture portability** | code or decisions that differ per architecture, or CI and build changes | Does it hold on x86_64, aarch64 and riscv64? Is per-architecture code confined, and the shared part really shared? |
| **Concurrency and memory ordering** | atomics, interrupts, multi-core data, DMA, shared rings | Are the orderings justified? What happens under interrupt, on another core, or with a device writing memory? |
| **Performance** | a hot path changes, or the pull request makes a performance claim | What was measured, on what machine and in what conditions, against what baseline, and what is the noise? |

Triage every finding. A `blocker` or `should-fix` is fixed by default; leaving one unfixed needs the maintainer's agreement, asked no later than the merge go-ahead. For any finding you do not fix, write in the pull request why. The pull request description has a Reviews section that lists each review with a one-line result, or `n/a: <reason>`.

## Security

Report vulnerabilities privately, as described in [SECURITY.md](SECURITY.md), not in public issues.
