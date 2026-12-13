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
- 2026-12-13 decision step 3 expectations, written before any run, all on commit d00cb15c2c8c7410111384c0fe202ff2ab602b7c. Variants that add files run on scratch copies under `$TMPDIR` (not committed); the committed spike is only read, except where noted.
- 2026-12-13 decision EXPECT item 5 (in `spikes/crate-layout/`): `cargo test --lib` passes (2 + 1 + 2 tests, as step 2); `cargo clippy --lib --profile test` exits 0 with no warnings.
- 2026-12-13 decision EXPECT item 1 (scratch copy `$TMPDIR/cl1`, root bin `no_main` as a member): `cargo test --workspace` fails with E0152 (duplicate lang item `panic_impl`, from the bin's `#[panic_handler]` meeting std's, since the test harness links std); `cargo nextest run --workspace` fails the same way; `cargo test --workspace --exclude crate-layout`, and a bare `cargo test` with `default-members` that omit the bin, avoid it; `cargo clippy --workspace` (no `--tests`) passes on host target only if the bin builds for host (expect a failure there too: `no_main` bin with `#[panic_handler]` on a std target gives E0152 or a link error), `cargo clippy --workspace --exclude crate-layout` passes.
- 2026-12-13 decision EXPECT item 2 (scratch copy `$TMPDIR/cl2`, one `no_main` bin crate per triple `x86_64-unknown-none`, `aarch64-unknown-none-softfloat`, `riscv64imac-unknown-none-elf`, plus a `x86_64-unknown-uefi` bin if the prebuilt target works): each `cargo build -p <bin> --target <triple>` succeeds; `cargo build --workspace --target <triple>` builds every member for that triple, so the other-arch bins (inline asm absent, so they may still compile) are built for the wrong triple or `host`/`loader` (std) fail on a bare-metal target; a crate-local `<bin>/.cargo/config.toml` `[build] target` is NOT read when cargo runs from the workspace root (config discovery is by cwd, not by package), so `cargo build -p <bin>` from the root ignores it and builds for the host, while `cd <bin> && cargo build` reads it.
- 2026-12-13 decision EXPECT item 4 (scratch copy `$TMPDIR/cl4`): with resolver 3, `cargo build -p bin-a --target <t>` where bin-a depends on `logic` with `features = ["interpose"]` and bin-b depends on plain `logic`: `cargo build --workspace` for one triple unifies the feature into bin-b too (one `logic` build per target, features union within the invocation); building `-p bin-b` alone leaves it off; the host build (`cargo build -p host`, or `cargo test -p host`) run alone leaves it off, but `cargo build --workspace` / `cargo test --workspace` with bin-a in the set turns it on for the host build too (resolver 2/3 only separates build-dependencies and proc macros and target-specific deps, not ordinary dependencies of different members). Measured through `cargo tree -e features`, `cargo build -v` (`--cfg 'feature="interpose"'`) and a test that asserts the behaviour.
- 2026-12-13 done RESULT item 5 (commit d00cb15c2c8c7410111384c0fe202ff2ab602b7c, in `spikes/crate-layout/`, as expected): `cargo test --lib` exit 0, `test result: ok. 2 passed` (hw), `1 passed` (iface), `2 passed` (logic); `cargo clippy --lib --profile test` exit 0, no diagnostics. Both pass with the default-members set.
- 2026-12-13 done RESULT item 1 (commit d00cb15c2c8c7410111384c0fe202ff2ab602b7c; scratch copy `$TMPDIR/cl1` of the spike, host aarch64-apple-darwin, Rust 1.100.0, nextest 0.9.151). `cargo test --workspace`: exit 101, `error[E0152]: found duplicate lang item 'panic_impl'`, `could not compile 'crate-layout' (bin "crate-layout" test)`; `cargo nextest run --workspace`: same E0152 (nextest runs `cargo test --no-run ... --workspace`); `cargo clippy --workspace --tests`: same E0152. Avoided by `--exclude crate-layout`: `cargo test --workspace --exclude crate-layout` exit 0 (host's tests run too), `cargo nextest run --workspace --exclude crate-layout` exit 0 `6 tests run: 6 passed`, `cargo clippy --workspace [--tests] --exclude crate-layout` exit 0.
- 2026-12-13 surprise item 1 (same commit): the committed `default-members = [".", ...]` makes a bare `cargo test` and `cargo nextest run`/`clippy --tests` fail with E0152 too (it includes the bin); `cargo test --lib` passes because `--lib` skips the bin. With `default-members = ["iface","logic","hw","host"]` (bin left out) bare `cargo test` exit 0, `cargo nextest run` `6 passed`, `cargo clippy --tests` exit 0, and `cargo test --workspace` still E0152, so a flag is needed whenever `--workspace` is used. Contradicts the plan only in that the committed default-members is not the one that avoids E0152; the bin must be out of `default-members` for bare commands, in it only for `spike check`'s one-bin rule.
- 2026-12-13 surprise item 1 (same commit): plain `cargo clippy --workspace` (no `--tests`) on the host also fails, not with E0152 but `error: unwinding panics are not supported without std` for the bin (no `panic = "abort"` profile on a std target); so the failure is not only a test-harness one.
- 2026-12-13 surprise (same commit): `cargo build -p` on the spike prints `warning: unused dependency 'iface'` (`hw` manifest lists `iface`, its code does not use it); harmless, not a CI failure, but the scaffold carries an unused dependency.
- 2026-12-13 done RESULT item 2 (commit d00cb15c2c8c7410111384c0fe202ff2ab602b7c; scratch copy `$TMPDIR/cl2`: the spike plus four `no_main` bin crates `bin-x86`, `bin-arm`, `bin-rv`, `bin-uefi` (the UEFI one exports `efi_main`), `default-members` without the bins). `--target` on the command line: `cargo build -p bin-x86 --target x86_64-unknown-none`, `-p bin-arm --target aarch64-unknown-none-softfloat`, `-p bin-rv --target riscv64imac-unknown-none-elf`, `-p bin-uefi --target x86_64-unknown-uefi` each exit 0 (`x86_64-unknown-uefi` prebuilt library is installed, so the loader slot builds as a real UEFI binary here). `--workspace --target <t>`: exit 101 for all four triples, `error[E0463]: can't find crate for 'std'` ... `could not compile 'host' (lib)`; with `--exclude host` `x86_64-unknown-none` exit 0 (every bin and lib built for it); with `--exclude host` on `x86_64-unknown-uefi` exit 101, `rust-lld: error: <root>: undefined symbol: efi_main` linking `bin-rv` and `crate-layout` (the UEFI target gives every bin the `/entry:efi_main`); excluding every non-UEFI bin passes.
- 2026-12-13 surprise item 2 (same commit): `--workspace --target <t>` builds every bin for `<t>` whether or not it is meant for it: `cargo build -p bin-x86 --target aarch64-unknown-none-softfloat` and `-p bin-uefi --target x86_64-unknown-none` exit 0, since bare-metal bins with no arch code link (no entry required) and `--target` is per invocation, not per package; only the UEFI triple's entry rule makes a wrong pairing fail. So `--workspace --target` cannot be the way to build "one binary per triple" without an `--exclude` list or per-package commands.
- 2026-12-13 done RESULT item 2, crate-local `<bin>/.cargo/config.toml` with `[build] target = "<triple>"` (same commit, same scratch copy): from the workspace root `cargo build -p bin-x86` ignores it: exit 101 `error: unwinding panics are not supported without std` (built for the host, output in `target/debug`). `cd bin-x86 && cargo build` exit 0 and the artifact is in `target/x86_64-unknown-none/debug/`; the same from `bin-arm`, `bin-rv`, `bin-uefi` exit 0 (each triple dir created). From `bin-x86`, `cargo build -p bin-arm` also builds `bin-arm` for `x86_64-unknown-none` (the config follows the working directory, not the package: `target/x86_64-unknown-none/debug/bin-arm` exists), and `cargo build --workspace` there fails on `host` (E0463), with `--exclude host --exclude bin-uefi --exclude crate-layout` exit 0 for `x86_64-unknown-none`. Matches the expectation: a crate-local config is a working-directory feature, so one cannot build several triples from the root with it, and `cargo xtask` running from the root would not read it.

- 2026-12-13 done RESULT item 4 (commit d00cb15c2c8c7410111384c0fe202ff2ab602b7c; scratch copy `$TMPDIR/cl4`, resolver 3: `bin-x86` depends on `logic` with `features = ["interpose"]`, `bin-arm`, `bin-rv`, `bin-uefi`, the root bin and `host` depend on plain `logic`; whether the feature reached `logic`'s compile is read from `cargo build -v` (the `--cfg 'feature="interpose"'` on the `rustc --crate-name logic` line), `host/tests/interpose.rs` asserts `add_saturating(1, 2) == 3`). One invocation, one target: `-p bin-arm --target aarch64-unknown-none-softfloat` logic compiled once, feature OFF; `-p bin-x86` same, ON; `-p bin-x86 -p bin-arm`, one `logic` compile, ON, so `bin-arm` gets the feature (it unifies across the packages of one invocation); `--workspace --exclude host --exclude bin-uefi --exclude crate-layout --target x86_64-unknown-none`: one `logic` compile, ON. Separate invocations (`-p bin-x86` then `-p bin-arm` in one target dir): the second recompiles `logic` with the feature OFF, so nothing leaks between invocations. Host: `cargo test -p host`, with `bin-x86` (and later `host2`, a std member with `interpose`) in the workspace: exit 0, the test passes (OFF). `cargo build -v --workspace` on the host target: `logic` is compiled with `feature="interpose"` (ON for `host` too) before the bins fail with `unwinding panics are not supported without std`. `cargo test -p host -p host2` (host2 depends on `logic` with `interpose`): `host`'s tests FAIL, `left: 3 right: 2` in `host::tests::sum_without_interposition` and `interpose leaked into host` in the integration test (run with `--no-fail-fast`).
- 2026-12-13 surprise item 4 (same commit): resolver 3 does not stop the leak the spec asks about. Features unify across the packages selected in one invocation and one target, ordinary dependencies included; resolver 3 changes nothing here (it differs from 2 on the default `rust-version`-aware resolution, not on features). The practical rule the spike supports: a feature that changes behaviour (an interposition setting) is selected per build by selecting packages, so each interposition configuration is its own invocation of a bin crate (`-p`), never `--workspace`; a configuration that must hold in a test needs the test selected without the packages that turn it on. Not measured: build-dependencies and proc macros (resolver 2+ separates them) and `[target.'cfg(...)'.dependencies]`.
- 2026-12-13 dead-end item 4 (same commit): `cargo tree -e features -i logic` shows `interpose` only under `bin-x86` even with `--workspace`, but the build's `logic` compile carries it for all, so `cargo tree` does not report the unified set per package; the `-v` cfg is the evidence, not the tree.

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
