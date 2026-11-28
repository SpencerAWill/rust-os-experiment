# Changelog

All notable changes are listed here, newest first. The project has no releases yet.

## Unreleased

- #20: lower token use in the chunk loop: an effort level per agent, one re-reviewer per kind per fix round, `blocker` and `should-fix` findings fixed unless the maintainer agrees otherwise, long output sent to files, and a Sonnet main session from the plan pause on.
- M0.4: `cargo xtask spike run <topic>` builds a spike with its own toolchain and boots the runs its `Cargo.toml` declares under QEMU, with an allowlist of QEMU arguments, a deadline, a log and the leftover sweep it now shares with `doctor` (`xtask/src/qemu.rs`); `cargo xtask spike check` builds every spike and runs `cargo deny` on it, in `cargo xtask ci` and the CI `deny` job; `spikes/entry-state/` records the entry state of QEMU's `-kernel` on aarch64 and riscv64 (and that x86_64 needs a boot protocol). Follow-up #18.
- M0.3: host-safety guardrails: the Claude Code sandbox on in the shared settings (with the loop's `gh` subcommands and `git push origin` as the only exclusions), deny rules for system, Homebrew and credential access and for Edits of `.git/hooks`, `.git/config` and `settings.local.json`, `cargo xtask check-settings` in CI, `guard-push` refusing push options that run commands and remotes other than `origin`, and CONTRIBUTING "Host safety" with the rules later QEMU commands follow. Follow-ups #15 and #16.
- M0.2: process sync with rust-engine-experiment: planning state moves to GitHub (chunk issues, milestones M0 to M5 in Pulumi, the Project's Order field, "blocked by" links), and the roadmap keeps milestone goals and history only; `/chunk next` reads GitHub; `/chunk chore #N` runs small scheduled build work; a pause after the plan; newer builder, simplify, re-verify and grill rules; six lessons ported.
- M0.1: development environment: bare-metal targets and tool components in the toolchain, a `Brewfile`, `cargo xtask doctor` (host checks and QEMU smoke boots), the reference library (`reference/`, `cargo xtask refs`), and the development environment research note.
- M0.0: repository foundations: the chunk workflow (build and research chunks), agent roles and skills, the push guard, `cargo xtask` process checks, CI, repository settings in Pulumi, ADRs 0001 and 0002, and research notes seeded from the initial architecture conversation.
