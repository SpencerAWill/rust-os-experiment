# Dependencies from outside the workspace: D. The rule

Status: Reference: not a decision (2026-12-14). A part of [the external-crates note](README.md); the decision is [ADR 0011](../../adr/0011-external-crate-dependencies.md).

This part applies the decision criteria to each crate of part B, then proposes the rule: the admission criteria, the columns of `docs/dependencies.md`, the `deny.toml` shape and who applies it, how a dependency's `unsafe` is counted, how build-time code and dev-dependencies are treated, pinning and version bumps, `abi`, and what the rule leaves alone. Parts A to C are the evidence. "(log ...)" names an entry in [the log of chunk 018 (#109)](../../chunks/018-kernel-external-crates/log.toml) by its first words; all are dated 2026-12-14. The design is *reasoning* throughout unless a sentence cites a measurement. The points it left to the maintainer are marked open below; D.11 records how they were settled.

**The shape the maintainer fixed** (2026-12-14), which this part fills in rather than reopens:

- **Default.** No external crate in a core or guest crate.
- **The allowlist.** A standing allowlist: each admitted crate is one row of a living `docs/dependencies.md` (the evidence) plus one `deny.toml` entry, added by the chunk that needs it, with no ADR amendment.
- **Exemptions.** Dev-dependencies are outside the allowlist. Host tools (`xtask`, `spikes/`) are exempt and stay under today's licence, source and advisory checks.

**The criteria, in order.**

1. Fits ADR 0003's goals and S1 to S4, losing none, and keeps role 2's audit tractable.
2. A new dependency is a visible, reviewed diff that CI can fail on.
3. Nothing outside the workspace runs at build time without being named (build scripts, proc-macros).
4. Adds no friction to the first M2 chunks beyond one table row per crate.
5. Keeps the choice reversible: replacing a dependency by our own code touches one crate.

Before them stand two inherited gates: the licence is on `deny.toml`'s list ([ADR 0001](../../adr/0001-licence-and-originality.md)), and the crate builds on the stable toolchain with no nightly feature ([ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decision 6).

## D.1 The criteria applied to each candidate

One row per crate examined in part B, at the version examined there. A cell names its evidence. "Allow entries" counts the crate and every crate in its normal and build tree, since a non-empty allow list denies every crate not on it, transitive ones included ([C.2](c-mechanism.md#c2-the-five-questions)). S1 to S4 are neutral for every candidate (*reasoning*: a boot-protocol, flags, lock or serial crate changes none of the four scenarios; part E assesses the rule as a whole). Column (1) therefore turns on role 2's audit.

| Candidate | Gates: licence, stable | (1) Goals, role 2's audit | (2) Visible diff CI can fail on | (3) Build-time code | (4) Friction | (5) Reversible | Verdict (part B) |
|---|---|---|---|---|---|---|---|
| **`limine` 0.6.5** | Licence passes. **Fails stable**: `#![feature(ptr_metadata)]`, E0554 on all five targets ([B.3](b-candidates.md#b3-limine); log "RESULT Part B builds") | Not reached; would add 52 blocks, 2 functions, 6 impls ([B.3](b-candidates.md#b3-limine)) | 1 entry, no tree ([B.2](b-candidates.md#b2-the-candidates)) | None ([B.2](b-candidates.md#b2-the-candidates)) | Fails: it does not build | One crate, the Limine adapter ([B.3](b-candidates.md#b3-limine)) | Rejected for M2 |
| **`limine` 0.5.0** | Both pass ([B.2](b-candidates.md#b2-the-candidates), [B.3](b-candidates.md#b3-limine)) | 37 blocks, 34 impls, about the `unsafe` our own requests need anyway. But it defaults to base revision 3, which the protocol calls deprecated; whether it works at revision 6 is *unverified* ([B.3](b-candidates.md#b3-limine)) | 2 entries (`limine`, `bitflags`) ([B.2](b-candidates.md#b2-the-candidates)) | None | Fails: proving revision 6 is extra work, on a line with no further releases ([B.3](b-candidates.md#b3-limine)) | One crate | Rejected for M2 |
| **`bitflags` 2.13.2** | Both pass ([B.2](b-candidates.md#b2-the-candidates)) | Passes: no `unsafe` in its own code (`forbid(unsafe_code)` outside tests); the expansion compiles under our lints, `forbid` included ([B.4](b-candidates.md#b4-bitflags); [C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)) | 1 entry ([B.2](b-candidates.md#b2-the-candidates)) | None | 1 row | Passes only while its types stay inside one crate. A flags type in several crates' APIs spreads the replacement (*reasoning*) | Left to the first chunk with a flags type |
| **`spin` 0.12.3**, `default-features = false`, `spin_mutex` and `once` | Both pass ([B.2](b-candidates.md#b2-the-candidates)) | A cost: 27 blocks, 12 functions, 12 impls in the files compiled; three unsoundness fixes in 2026; no interrupt masking, so a wrapper of ours is needed. Its riscv64 code is within ADR 0008's minimum ([B.5](b-candidates.md#b5-spin)) | 1 entry. With default features, 3 (`lock_api`, `scopeguard`) (log "RESULT Part B cargo tree") | None ([B.2](b-candidates.md#b2-the-candidates)) | 1 row | Passes if used only through our wrapper in one crate (*reasoning*, [B.5](b-candidates.md#b5-spin)) | Left to the first chunk with shared state |
| **`uart_16550` 0.10.0** | Both pass ([B.7](b-candidates.md#b7-the-serial-candidates-in-a-table)) | Fails "tractable" for transmit only: 45 non-test blocks and inline assembly, against under a dozen blocks of our own ([B.8](b-candidates.md#b8-uart_16550), [B.12](b-candidates.md#b12-writing-the-serial-drivers-ourselves)) | 2 entries (with `bitflags`) ([B.7](b-candidates.md#b7-the-serial-candidates-in-a-table)) | None | 2 rows, plus a breaking release about every two months ([B.8](b-candidates.md#b8-uart_16550)) | `hw` only ([B.8](b-candidates.md#b8-uart_16550)) | Rejected for M2 |
| **`ns16550a` 1.0.1** | Both pass ([B.7](b-candidates.md#b7-the-serial-candidates-in-a-table)) | Fails: a safe constructor over a raw address, and six `unsafe` blocks with no `SAFETY` comment ([B.9](b-candidates.md#b9-ns16550a)) | 1 entry | None | 1 row, and x86_64 still needs our own port I/O ([B.9](b-candidates.md#b9-ns16550a)) | `hw` only | Rejected |
| **`arm-pl011-uart` 0.6.0** | Both pass ([B.7](b-candidates.md#b7-the-serial-candidates-in-a-table)) | Fails: its tree adds `safe-mmio` (105 blocks) and `zerocopy` (325 blocks) ([B.10](b-candidates.md#b10-arm-pl011-uart)) | 11 entries without default features (10 crates, `syn` in two versions under one name, plus itself), 15 with them ([B.7](b-candidates.md#b7-the-serial-candidates-in-a-table)) | **Fails**: four build scripts and two proc-macros, also without default features ([B.10](b-candidates.md#b10-arm-pl011-uart); log "RESULT Part B serial build-time code") | Fails: 11 rows for a transmit path | `hw` only | Rejected for M2 |
| **`arm_pl011` 0.1.1** | Licence passes through `Apache-2.0`. **Fails stable**: E0554 ([B.11](b-candidates.md#b11-arm_pl011-and-pl011-uart)) | Not reached; a safe constructor over a raw pointer ([B.11](b-candidates.md#b11-arm_pl011-and-pl011-uart)) | 2 entries (with `tock-registers`) | None | Fails: it does not build | `hw` only | Rejected |
| **`pl011-uart` 0.2.0** | Licence passes; the crate has no code ([B.11](b-candidates.md#b11-arm_pl011-and-pl011-uart)) | Not applicable | Not applicable | None | Not applicable | Not applicable | Rejected |

*Reasoning*, what the table shows:

- **Criterion (2) is the mechanism's.** It holds for any candidate once an allowlist exists. What differs between candidates is the number of entries, which is criterion (4)'s cost.
- **What decided each verdict.** Criteria (1), (3) and (4) did, together with the stable-toolchain gate. Criterion (5) held for every serial crate, because all of them would sit in `hw`.
- **The result for M2.** No candidate is admitted for M2. `docs/dependencies.md` therefore starts with no rows, and the allowlist starts empty. D.5 shows why an empty list needs care.

## D.2 Admission criteria

A crate is admitted when its row shows all of the following, measured at the exact version admitted, with the features it is built with. Each criterion is either an admission test this part proposes or a check that part B found necessary.

1. **Licence.** Every crate in its tree is on `deny.toml`'s licence list ([ADR 0001](../../adr/0001-licence-and-originality.md)). Checked by `cargo deny check licenses`, as in log "RESULT Part B cargo deny".
2. **Stable.** It builds on the workspace's toolchain (`rust-toolchain.toml`) for every target it is used on. Its declared MSRV is at or below the workspace's `rust-version`. The build is what counts, because neither `limine` 0.6.5's manifest nor `arm_pl011`'s said they need nightly ([B.3](b-candidates.md#b3-limine), [B.11](b-candidates.md#b11-arm_pl011-and-pl011-uart)).
3. **Architectures.** It builds for each architecture it is used on. A crate meant for several architectures is checked on each, and a crate for one architecture is gated by a target-specific dependency table ([ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decision 4). For a driver, the check is a probe that calls the constructor the kernel would call. A plain build is not enough: `uart_16550` built everywhere, yet had no port I/O off x86 ([B.8](b-candidates.md#b8-uart_16550)).
4. **`unsafe`.** The count is recorded as D.6 says. The crate offers no safe function that dereferences a caller-supplied address. That would be unsound, as with `ns16550a` and `arm_pl011` ([B.9](b-candidates.md#b9-ns16550a), [B.11](b-candidates.md#b11-arm_pl011-and-pl011-uart)).
5. **Tree.** Every crate in its normal and build tree has its own row. The crate is used with `default-features = false` and only the features needed, as `spin` shows: without its defaults it has no dependencies ([B.5](b-candidates.md#b5-spin)).
6. **Build-time code.** None in its tree, unless the row names each build script and proc-macro and says why it is needed (D.7).
7. **Maintenance.** The row records the version is not yanked, the dates of the last releases, the repository's state, the advisories, and the soundness fixes listed in the changelog ([B.5](b-candidates.md#b5-spin), [B.8](b-candidates.md#b8-uart_16550)).
8. **Cost of writing it ourselves.** The row prices it and says why the crate is cheaper overall, audit included. Part B's verdicts rest on this comparison ([B.12](b-candidates.md#b12-writing-the-serial-drivers-ourselves)).
9. **Source.** crates.io only, which today's `[sources]` table already enforces (`unknown-registry = "deny"`, `unknown-git = "deny"`, `deny.toml`). A git dependency is outside the rule (D.10).

## D.3 The columns of `docs/dependencies.md`

One row per crate, transitive crates included. The columns:

1. **Crate.** The name, which the `deny.toml` entry repeats.
2. **Version.** Exact, as in `Cargo.lock`.
3. **Features.** The features enabled, with `default-features = false` stated.
4. **Licence.** As `cargo deny list` reports it.
5. **Used by, and targets.** The workspace crates that depend on it, or "via `<crate>`" for a transitive crate, and the target gate.
6. **Why, and the cost of our own.** What it replaces, and what writing it ourselves would cost.
7. **`unsafe`.** Blocks, functions, impls and traits, with the method (D.6).
8. **Build-time code.** None, or each build script and proc-macro.
9. **Maintenance.** The release date, the repository's state and the advisories, at admission or at the last bump.
10. **Admitted.** The chunk and issue that admitted it, and the date.

*Reasoning:*

- **Linking an entry to its row.** A Markdown table row has no anchor of its own, so the `reason` of a `deny.toml` entry names the file and the crate ("docs/dependencies.md, row `bitflags`"). `reason` is free text that `cargo deny` does not check ([C.2](c-mechanism.md#c2-the-five-questions)).
- **Drift.** A written version or tree that nothing regenerates goes stale, as Tock's README tree did ([A.4](a-practice.md#a4-observations)). Unless a check compares the version column with `Cargo.lock`, the column is a claim. Who builds that check is open when written, settled in D.11.

## D.4 Where the list lives, and keeping it in step

The rule is ADR 0011's. The evidence is `docs/dependencies.md`. The enforced list is the `allow` table of D.5's second `deny.toml`. A chunk that admits a crate changes the following in the same pull request:

- the `[workspace.dependencies]` entry ([ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decision 9);
- the member's `workspace = true` line, inside a target table if the crate is for one architecture;
- the allow entry;
- the row.

`cargo deny` fails the pull request if the allow entry is missing ([C.2](c-mechanism.md#c2-the-five-questions)). Nothing fails it if the row is missing or stale ([C.7](c-mechanism.md#c7-not-settled-here)). Review catches that until a check exists, either fallback (b)'s `cargo metadata` walk or a `check-docs` rule ([C.3](c-mechanism.md#c3-limiting-the-allowlist-to-the-core-and-guest-crates)). Whether to build one is open when written, settled in D.11.

## D.5 The `deny.toml` shape and who applies it

**Chosen: way (a), a second `deny.toml`** ([C.3](c-mechanism.md#c3-limiting-the-allowlist-to-the-core-and-guest-crates)). The reasons, compared with the other two ways:

- **The scope is reviewed.** Both the scope and the list sit in a file that a pull request shows. In the two-run way, the scope sits in `xtask`'s command line ([C.3](c-mechanism.md#c3-limiting-the-allowlist-to-the-core-and-guest-crates)).
- **Spikes and today's checks are untouched.** `xtask spike check` passes the root `deny.toml` to each spike. With an allowlist in that file, the check failed on a spike's dependency (log "RESULT Part C spikes"). With the allowlist in a second file, the root file keeps doing what it does today.
- **It leaves room for ADR 0010's bans.** [ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decision 3 plans `wrappers` bans on `kernel` and `hw`. `wrappers` take effect only where there is no allow list, and a crate in both `allow` and `deny` is a configuration error ([C.2](c-mechanism.md#c2-the-five-questions), runs W1 to W4). So those bans belong in the root file, and the allowlist in another. W4 measured a `wrappers` ban on an external crate on a scratch virtual root. A ban on a workspace member, beside `allow-workspace`, was not run: *unverified* (log "surprise part C's measured shape").
- **No new code.** Way (b), an `xtask` check over `cargo metadata`, is new code with its own tests ([ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md)). It is kept for the row check of D.4, which D.11 point 3 settled to build.

**The second file** (its name is #111's to choose). It holds:

- `[graph] exclude = ["xtask"]` and `exclude-dev = true`. Tested together in log "RESULT Part C fallback (a)".
- No `[graph] targets`. The graph is then the union over every platform, so a target-gated dependency cannot slip past the list ([C.4](c-mechanism.md#c4-targets-workspace-dependencies-and-build-time-code)). Whether a crate suits an architecture is the row's job (D.2 criterion 3).
- `[bans] allow`: one entry per admitted crate, each with a `reason` naming its row. The entry pins the version, `"<crate>@=<version>"` (D.8). A pinned entry passes, and fails when the lockfile holds another version (log "RESULT Part C reason").
- `[bans.build] allow-build-scripts = []`, with `executables` and `interpreted` set to `"deny"`, as in log "RESULT Part C build-time code". An empty list passed on the core-only graph.
- `[bans.workspace-dependencies] duplicates = "deny"`. It failed when two members each declared `spin` without a shared entry (log "RESULT Part C workspace-dependencies"). This enforces ADR 0010 decision 9's landing place only for a crate that two members use (*reasoning*).

**An empty list allows everything.** The documentation says: "If the `allow` list has one or more entries, then any crate not in that list will be denied" (log "Part C WebFetch"). So with `allow-workspace = true` and no admitted crate, which is M2's state per D.1, the check would deny nothing. A run confirms it: with `allow-workspace = true` and `allow = []`, a member's dependency passed (log "RESULT Part D empty allow list", t1). The way to close the gap is `allow-workspace = false`, with the core and guest members listed by name in `allow`, so the list is never empty. Measured: the members pass, and an external crate not listed fails with `not-allowed` (t2); listing it as `"<crate>@=<version>"` makes it pass (t3). A new member would fail until it is listed, which fails closed (*reasoning*, from t2). Without the flag and without the names, the members were reported `not-allowed` (log "RESULT Part C allowlist"). The scratch graph had no `xtask`-like member, no `[graph] exclude` and no dev-dependency; the combination with D.5's other settings is *unverified*, and #111 runs it. Whether to use this shape is open when written, settled in D.11.

**Who applies it.** The chunk that creates the crates (#111), which per ADR 0010 adds the `deny.toml` bans with the crates.

- **`cargo xtask deny`** runs two invocations, each with `--locked`:
  1. `cargo deny --locked check` over the whole workspace with the root file: advisories, ADR 0010's bans, licences and sources, for `xtask` and dev-dependencies too.
  2. `cargo deny --locked --config <second file> check bans`.

  Today the command runs `cargo deny check` without `--locked` (`xtask/src/main.rs` lines 307 to 310; log "RESULT Part D repository state"). Without the flag, a stale lockfile is rewritten and the check passes ([C.6](c-mechanism.md#c6-what---locked-gives)).
- **CI.** The step is the existing `deny` job's `cargo xtask deny` (`.github/workflows/ci.yml` line 113), and `cargo xtask ci` runs the same command (log "RESULT Part D repository state"). No workflow change is needed (*reasoning*).
- **Spikes.** `xtask spike check` stays as it is: the root file, licences, advisories and sources (log "RESULT Part C spikes").
- **The `xtask` change.** It is a change to a CI-enforced check, which ADR 0011 names, so #111 does not need a further decision for it (*reasoning*).

## D.6 How a dependency's `unsafe` is counted

**What the evidence says.**

- **Our lints do not reach a dependency.** Cargo builds each dependency with `--cap-lints allow`, so neither `[workspace.lints]` nor the crate's own `#![forbid(unsafe_code)]` stops an `unsafe` block in it ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)).
- **Named modules cannot cover it.** ADR 0006 rule 1, that `unsafe` lives only in named modules, can therefore not apply to a dependency's code.
- **Expanded code is ours.** Code a macro expands into our crate is compiled as ours: a `bitflags!` type built under `forbid` ([B.4](b-candidates.md#b4-bitflags)).
- **Other projects.** Tock names the same gap as the reason it keeps external crates out of its core. The Asterinas paper counts every crate with `unsafe` in the trusted base ([A.2](a-practice.md#a2-each-projects-rule)).

**Proposed** (*reasoning*):

1. **Call sites are ours.** The `unsafe` needed to use a crate (naming a device address, a raw pointer the crate takes) sits in one of our named modules with a `SAFETY` comment, under ADR 0006 rules 1 and 3, as [B.12](b-candidates.md#b12-writing-the-serial-drivers-ourselves) lays out for the serial crates.
2. **The dependency's own `unsafe` is a number in its row.** Count blocks, functions, impls and traits with B.1's stated `grep` script ([B.1](b-candidates.md#b1-what-was-examined)), at the admitted version. Count both the whole crate and the files the enabled features compile, where those can be told apart, as for `spin` ([B.5](b-candidates.md#b5-spin)). The script's known misses are stated with it. No automated `unsafe` counter was run in this note, so whether one would do better is not known.
3. **Role 2's audit** counts our named modules plus every row's number. The table is the list of `unsafe` the core trusts from outside, and a bump re-counts (D.8).
4. **A crate's own `forbid(unsafe_code)`** is recorded as its author's statement, checked by grep, not as a guarantee ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)).
5. **Option: who may depend on an `unsafe`-bearing crate.** A crate with `unsafe` in its compiled code could be a dependency only of crates already allowed `unsafe` (`hw`, `kernel-image`, `guest-rt`, `loader`; [ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decision 5). The `forbid` crates (`abi`, `kernel`, the guests) would take only crates with none. This mirrors Asterinas's grouping by trust level ([A.2](a-practice.md#a2-each-projects-rule)). It could be enforced by a `wrappers` ban in the root file, which has no allow list. That works for an external crate on a scratch virtual root (log "RESULT Part C wrappers", W4). Its effect on `xtask spike check`, which reads the same file, was not run. Open when written, settled in D.11.
6. **Review.** `review-security` reviews `unsafe` that appears in our diffs (ADR 0006 rule 4). A new or bumped row adds `unsafe` that is not in the diff, so the row's `unsafe` cell needs the same reviewer. Changing the agent's instructions is outside the chunk that writes this note. Open when written; settled, D.11.

## D.7 Build scripts, proc-macros and dev-dependencies

**Build scripts and proc-macros.**

- **What they are.** Both are code from outside the workspace that runs on the host at build time. Cargo says a build script "may perform any number of tasks", and the Reference says proc-macros have "the same security concerns that Cargo's build scripts have" ([C.4](c-mechanism.md#c4-targets-workspace-dependencies-and-build-time-code)). So they run with the privileges of the developer's account and of CI, not the core's (*reasoning*).
- **Proposed.** The default is none (D.2 criterion 6).
- **Build scripts.** The second file's empty `allow-build-scripts` fails any build script in the core's graph. Admitting one means naming the crate there and in its row (measured, log "RESULT Part C build-time code").
- **Proc-macros.** No `cargo deny` setting catches a proc-macro as such. Inside the allowlisted graph it is still a crate, so it needs an allow entry and a row ([C.4](c-mechanism.md#c4-targets-workspace-dependencies-and-build-time-code)). Its row's build-time cell says "proc-macro".
- **Build-dependencies.** The core crates' own build-dependencies are covered by the rule like normal ones. `exclude-dev` removes only dev-dependencies (*reasoning*). No build-dependency was in the scratch core graph, so that this one stays in the graph is *unverified* by run.

**Dev-dependencies.** They are outside the allowlist: `exclude-dev = true` drops them from the second file's graph ([C.2](c-mechanism.md#c2-the-five-questions)). They stay under the root file's licence, source and advisory checks, whose graph included a dev-dependency (log "RESULT Part C baseline"). Two facts keep them out of a bare-metal image:

- Cargo: "Dev-dependencies are not used when compiling a package for building, but are used for compiling tests, examples, and benchmarks", and they "are *not* propagated to other packages which depend on this package" (Cargo book, "Specifying Dependencies", as served 2026-12-14; log "Part D curl").
- The `no_main` image is kept out of host test runs ([ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md) rule 6).

*Reasoning:* a dev-dependency's build script or proc-macro still runs on the host when tests build. That risk is left to the root file's checks; it is the same risk the host tools carry.

## D.8 Pinning and version bumps

**Lockfile.**

- **Committed.** `Cargo.lock` is committed. Each registry package in it carries a checksum, and the one package without one is `xtask`. There is no git source today (log "RESULT Part D repository state").
- **Practice.** All six projects of part A commit their lockfile ([A.3](a-practice.md#a3-what-the-practice-shows)).

**`--locked`.** Both `cargo deny` runs of D.5 take `--locked`. The check then fails, rather than passing, when the manifest and the lockfile disagree or the lockfile is missing ([C.6](c-mechanism.md#c6-what---locked-gives)). This one check makes the committed lockfile the record of every version that is checked (*reasoning*). `cargo xtask` passes `--locked` today only to spike builds (log "RESULT Part D repository state"). Whether the clippy, test and boot commands should also take it is #111's call, not needed for the rule.

**Version pin in the allow entry** (proposed). The entry names the exact version (`"<crate>@=<version>"`, measured in log "RESULT Part C reason").

- **Why.** A `cargo update` inside the manifest's semver range, which changes only `Cargo.lock`, then fails CI until the entry and the row are updated too. Tock records exactly this: a version requirement admits later compatible releases unseen ([A.2](a-practice.md#a2-each-projects-rule)).
- **The cost.** Every bump touches the second `deny.toml` as well. Open when written, settled in D.11.

**Manifest.** The requirement sits in `[workspace.dependencies]` with `default-features = false` and the features listed ([ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decision 9; D.2 criterion 5).

**A bump is reviewed** as one change containing the lockfile diff, the allow entry's new version, and the updated row:

- the version and the maintenance cell;
- the `unsafe` count, re-run;
- the tree and build-time code, re-run with `cargo tree -e normal,build`;
- the licence and advisories, from `cargo deny`;
- the changelog entries between the two versions, read for soundness fixes and breaking changes. `spin` and `uart_16550` both had such entries in 2026 ([B.5](b-candidates.md#b5-spin), [B.8](b-candidates.md#b8-uart_16550)).

**Advisories.** A new advisory keeps failing the root run, as it does today. Hermit chose the opposite: its advisory job may fail without failing CI ([A.2](a-practice.md#a2-each-projects-rule)). *Reasoning:* for crates in the core, a failing build is the signal the rule wants.

**Vendoring and `cargo vet`.** Neither is needed for the rule as proposed. No crate is admitted for M2. The lockfile's checksums tie each download to what was locked, and the row records the review. Tock vendors external code for its core instead ([A.2](a-practice.md#a2-each-projects-rule)). Revisiting this when the list grows is open when written, settled in D.11.

## D.9 No dependency's types in `abi`

`abi` depends on nothing ([ADR 0010](../../adr/0010-crate-and-workspace-layout.md) decision 1), so the rule admits no crate whose dependents include `abi`. No type from a dependency appears in a layout `abi` shares between the core and the guests.

*Reasoning:* a shared layout must be ours, `#[repr(C)]` with its own size and offset assertions (ADR 0010 decision 2). A dependency's type would put the interface's layout under another project's versioning. A `bitflags`-style flags field in `abi` is an integer with our constants, decoded by a checked conversion as decision 2 already requires.

`cargo deny` does not check this: `abi` is a workspace member and passes `allow-workspace`. A `wrappers` ban in the root file could enforce it, under the same caveat as D.6 point 5. Until then, it is enforced by `abi`'s empty dependency table and by review.

## D.10 What the rule does not do

- **It does not judge a crate's code.** `cargo deny` reads metadata. Whether a crate is correct, sound or fit for an architecture is the row's evidence and the reviewer's judgement, not a check ([C.4](c-mechanism.md#c4-targets-workspace-dependencies-and-build-time-code)).
- **It does not count `unsafe` automatically, or keep the row and entry in step** ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency), [C.7](c-mechanism.md#c7-not-settled-here)), unless the check of D.4 is built.
- **It does not cover host tools, spikes or dev-dependencies.** They stay under today's licence, source and advisory checks only (D.5, D.7).
- **It does not decide which crates later chunks may admit.** M3 and later crates, per-architecture register crates and a devicetree parser are checked against the rule when a chunk asks for one.
- **It does not cover third-party guests brought in whole.** Those are M4's to decide, with their own ADR.
- **It does not admit git dependencies or `[patch]` forks.** `[sources]` denies unknown git sources today. Allowing one would mean a change to the root file and the rule, at least with a `rev` (as Hubris and Asterinas pin theirs, [A.3](a-practice.md#a3-what-the-practice-shows)).
- **It does not vendor code or adopt `cargo vet`** (D.8).
- **It does not verify a published `.crate` against its repository.** Part B compared each download with the index checksum only ([B.1](b-candidates.md#b1-what-was-examined)).

## D.11 Points the maintainer settled

The proposal left six points to the maintainer. All six were settled on 2026-12-14 (log "D.11 settled by the maintainer"), and [ADR 0011](../../adr/0011-external-crate-dependencies.md) records the answers. The sentences above that say "open (D.11)" are what was asked; this section and the ADR are what was decided.

1. **The empty allow list** (D.5): the core and guest members are listed by name in `allow`, with `allow-workspace = false`, so the list is never empty and a new member fails until it is listed (ADR 0011 decision 4). #111 runs this shape with D.5's other settings first, and stops and asks if it fails (decision 5).
2. **The version pin** (D.8): allow entries pin the exact version, `"<crate>@=<version>"` (decision 8).
3. **The row check** (D.3, D.4): a check that the allow entries, the rows and `Cargo.lock` agree is to be built; ADR 0011's Consequences make it a follow-up issue, built at the latest by the first chunk that admits a crate. Until then review catches a missing or stale row.
4. **`unsafe`-bearing crates and `wrappers`** (D.6, D.9): a crate whose compiled code has `unsafe` may be a dependency only of crates already allowed `unsafe` (decision 6(e)). Review enforces it until the first chunk that admits such a crate adds a `wrappers` ban in the root file and measures its effect on `xtask spike check`.
5. **`review-security` and rows** (D.6): new and bumped rows are to be reviewed by `review-security`; the change to that agent is a follow-up issue, like point 3 (Consequences).
6. **Vendoring and `cargo vet`** (D.8): left open, to be revisited when the list grows to a size the maintainer names (Alternatives rejected; Consequences).
