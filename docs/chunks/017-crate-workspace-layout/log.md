# 017 log: Crate and workspace layout

- **Status:** Living (2026-12-13). Log statuses: `Living (date)` while the chunk is open, `Historical: PR #n (date)` at close-out.

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-13 done claimed chunk 017 for #8 (branch `chunk/8-crate-workspace-layout`, pushed); sole Scheduled item of M1, order 60, size M, `research`, no blockers (M1.1 and M1.2 are ADR 0004 and 0005).
- 2026-12-13 decision maintainer: the chunk decides the layout only; no crate skeleton, no product code (M2's first chunk creates the crates).
- 2026-12-13 decision maintainer: a small scratch spike under `spikes/` measures Cargo's behaviour on a mixed workspace (host-testable `no_std` libraries plus `no_main` binaries for three targets).
- 2026-12-13 decision maintainer: whether kernel crates may use external crates is out of scope; the layout assumes none (ADR 0006), and a follow-up issue is opened at close-out.

- 2026-12-13 done lessons: docs/chunks/**, docs/research/**, docs/adr/**, spikes/**, Cargo.toml, reference/** -> docs-1, docs-3, docs-4, docs-5, specs-1, specs-2, specs-4, specs-6, specs-7, spikes-5, spikes-7
- 2026-12-13 decision main session: the criteria order of spec §4.4 and the candidate layouts of §7 are my call, for the grill to test.

- 2026-12-13 surprise cold read (spec-reader): `cargo xtask spike check` (run by `ci`) accepts only a `[package]` with a run for aarch64 or riscv64, built for `aarch64-unknown-none` and `riscv64gc-unknown-none-elf` (`xtask/src/spike/metadata.rs`), so a spike of ADR 0005's triples cannot pass it as drafted.
- 2026-12-13 decision main session (calls, spec §4.3): the spike's root is a runnable-shaped package with a `[workspace]` of members, so `spike check` passes without changing `xtask`; ADR 0005's triples are built by logged commands; the spike is kept. The UEFI fallback loader gets a slot in the layout, no more. R11 annotates every ADR that defers to #8 (0005, 0006, 0007, 0009), found by `git grep '#8'`.
- 2026-12-13 decision maintainer: fold the rename of "shim" to "interposition" (#107) into this chunk, against ADR 0009 decision 9's separate chore; chunk folders and the transcript stay as written; the M5 milestone description in `infra/github/index.ts` is edited and rolled out by the maintainer with `pulumi up`. Spec §4.5, R12 added.
- 2026-12-13 decision maintainer approved the spec; status Accepted (2026-12-13).
- 2026-12-13 done step 1, the rename (commit 08611b061e047d38fe9bdfe0eca460d0f16ce3cf): `git mv` of `docs/research/shim-layer.md` to `interposition-seed.md` and ADR 0009 to `0009-interposition-placement-and-first-feature.md`; links updated, including link targets (not text) in `docs/chunks/` 014, 016, 017 and in `interposition/f-name.md`. `git grep -n -i -w 'shim' -- . ':!docs/chunks' ':!docs/research/sources' ':!docs/research/interposition/f-name.md'` at that commit prints 11 lines in 5 files, each naming the old word on purpose: ADR 0009 (chunk 016 link names, decision 9 and its consequence on the rename), `docs/research/interposition-seed.md` (the conversation's `exo-shim` crate and the retirement note), `docs/research/interposition/README.md` (chunk 016 log link, "formerly shim", the `f-name.md` row), `docs/research/interposition/g-m5-inherits.md` (chunk 016 link), `docs/research/realities-checklist.md` (a driver-compatibility "shim", a different sense). `cargo xtask check-docs`: 0 problems; `cargo xtask typos`: clean.
- 2026-12-13 decision main session: the replacement was a scripted pass (article and possessive rules) with every remaining and changed line read afterwards; ADR 0009 got a one-line annotation after its Status line and its decision 9 and consequences keep the old word where they describe the rename.
- 2026-12-13 done step 2, spike scaffold (commit 5aa1ca4c9f839a641e2f8a633bef9fab115d8d29): `spikes/crate-layout/` with root `no_main` bin and members `iface`, `logic`, `hw`, `loader`, `host`. Re-run by the main session: `cargo xtask spike check` exit 0 (`ok spike crate-layout: metadata (1 runs)`, `build aarch64`, `deny`); `cargo test --lib` in the spike: 2 + 1 + 2 tests pass; `cargo clippy --lib --profile test` clean; `cargo xtask check-docs` 0 problems. Dispatched as the registered `builder` agent.
- 2026-12-13 decision builder: `default-members = [".", "iface", "logic", "hw"]`, so `cargo test --lib` runs the libraries and a plain `cargo build --target` yields one bin; `host` and `loader` are not default members. `loader` is a `no_std` library, not a UEFI binary: `x86_64-unknown-uefi` is not installed.
- 2026-12-13 surprise builder: `spike check` builds only the architectures of the declared runs, so the one `aarch64` run builds no riscv64; ADR 0005's triples are built by step 3's logged commands (spec §4.3).
- 2026-12-13 surprise builder: with `unsafe_code = "deny"` inherited, a test that uses `unsafe` in a crate whose `allow` is on a submodule fails to compile (first failing run of the test-first step); tests needing `unsafe` go inside the allowed module.
- 2026-12-13 lesson? `xtask` takes exactly one `bin` executable per build, so a spike workspace with several binaries needs `default-members` to hold only the one. (Candidate for spikes lessons; stage 6 decides.)

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 0
security = 0
docs = 0
spec = 0
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 0
nit = 0

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 0
nit = 0

[findings.spec]
blocker = 0
should_fix = 0
nit = 0

[findings.conditional]
blocker = 0
should_fix = 0
nit = 0

[findings.sources]
blocker = 0
should_fix = 0
nit = 0

[findings.trial_replay]
blocker = 0
should_fix = 0
nit = 0

[lesson_covered]
count = 0
ids = []

[simplify]
files = 0
lines = 0
```
