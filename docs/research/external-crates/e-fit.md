# Dependencies from outside the workspace: E. Fit

Status: Reference: not a decision (2026-12-14). A part of [the external-crates note](README.md); the decision is [ADR 0011](../../adr/0011-external-crate-dependencies.md).

This part judges part D's proposed rule against ADR 0003's goals and scenarios, lists the sentences of ADRs 0001, 0006 and 0010 and of the crate-layout note that the rule makes stale or incomplete, and says what the chunk that creates the crates, [#111](https://github.com/SpencerAWill/rust-os-experiment/issues/111), must do. "(log ...)" names an entry in [the log of chunk 018 (#109)](../../chunks/018-kernel-external-crates/log.toml) by its first words; all are dated 2026-12-14. Every quoted sentence was found verbatim with `grep -n -F` at the line given (log "RESULT Part E quotes"). The assessment is *reasoning* throughout unless a sentence cites a measurement or a source; points the maintainer had to choose are marked open; [D.11](d-rule.md#d11-points-the-maintainer-settled) and ADR 0011 record how they were settled.

## E.1 The test applied

[ADR 0003](../../adr/0003-goals-and-minimum-hardware.md) sets the test, line 67: "A design that **rules out** a role-2 goal or a reference scenario needs a new ADR saying what is given up and why. A design that **hinders** one states the reason in its spec." The goals it names:

- **Role 1** (line 13): experimenting and learning; "The maintainer can explain how the code works."
- **Role 2** (line 14): "**Not to be ruled out:** production use, hostile guests, performance on real multicore hardware, where hardware is heading."
- **S1 to S4** (lines 19 to 22): the kernel lab, record and replay, the fast server, untrusted tenants.

ADR 0003 has no "audit" in its text (log "RESULT Part E claim grep"). "The audit of role 2" is [ADR 0010](../../adr/0010-crate-and-workspace-layout.md)'s, line 51: "The audit of role 2 starts from the `deny` roots (`hw`, `kernel-image`, `guest-rt`, `loader`) and skips the `forbid` crates." E.2 assesses ADR 0003's goals and that audit as separate rows.

The rule assessed is part D's: no external crate in a core or guest crate by default; a crate is admitted by a row in `docs/dependencies.md` and an allow entry in a second `deny.toml` ([D.4](d-rule.md#d4-where-the-list-lives-and-keeping-it-in-step), [D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it)); host tools, spikes and dev-dependencies stay under today's checks only ([D.10](d-rule.md#d10-what-the-rule-does-not-do)); no crate is admitted for M2 ([D.1](d-rule.md#d1-the-criteria-applied-to-each-candidate)).

## E.2 Effect on the goals and scenarios

| Goal or scenario | What the rule does to it | Effect |
|---|---|---|
| **S1**, kernel lab: two very different guest kernels side by side, one crashing without affecting the other | Guest crates written here share the core's rule, so a guest's library OS takes no crate without a row. Isolation between guests is the hardware's and the core's (ADR 0003, "What M4 must show"); a guest's dependency runs in user mode inside that guest and cannot reach the other guest, so the rule adds nothing to S1's isolation. Each guest is its own Cargo invocation (ADR 0010, "Effect on ADR 0003"), so features of a crate one guest admits do not reach the other. Guests brought in whole from other projects are outside the rule and are M4's ([D.10](d-rule.md#d10-what-the-rule-does-not-do)) | **Hinders, slightly.** A guest pays the core's admission cost although its dependencies run unprivileged. The reason, as ADR 0003 asks: one rule for every crate this project writes, so the list of outside code is in one place ([D.4](d-rule.md#d4-where-the-list-lives-and-keeping-it-in-step)); the cost is one row per crate ([D.2](d-rule.md#d2-admission-criteria)). Nothing is ruled out |
| **S2**, record and replay | The rule changes no code path the recording sees; ADR 0010 decision 6 puts the hook in `kernel`, a `forbid` crate. `Cargo.lock` committed and `--locked` on both `cargo deny` runs ([D.8](d-rule.md#d8-pinning-and-version-bumps)) make every checked build use the locked versions ([C.6](c-mechanism.md#c6-what---locked-gives)), so the core that recorded a run can be rebuilt with the same dependencies | **Neutral**, a small help in rebuilding the core that recorded a run |
| **S3**, fast server: a guest drives a network card with little core involvement, on several cores | A driver or network crate in a guest or in `hw` can be admitted by a row; nothing in the rule bans one. A large tree costs a row per crate: `arm-pl011-uart` would have needed 11 entries ([D.1](d-rule.md#d1-the-criteria-applied-to-each-candidate)). The lock behaviour on several cores is a crate's row (`spin` has no interrupt masking, [B.5](b-candidates.md#b5-spin)), not the rule's | **Neutral**; cost grows with a crate's tree, and none is ruled out |
| **S4**, untrusted tenants, hostile to each other | Code linked into the core runs with the core's privilege, so every admitted crate joins what S4's isolation rests on. ADR 0003's trusted roles A to D are firmware and hardware (lines 58 to 65); a dependency is not one of them but part of the core itself. The rule keeps that set empty by default, names each member with its `unsafe` count ([D.6](d-rule.md)), denies build scripts unless named ([D.7](d-rule.md#d7-build-scripts-proc-macros-and-dev-dependencies)), and keeps a dependency's types out of `abi` ([D.9](d-rule.md)), so no guest-facing layout depends on another project's versions | **Helps**: the code S4 trusts in the core is listed and counted |
| **Role 1**, experimenting and learning; the maintainer can explain the code | Default no means the core's code is written here, as part B prices for the serial drivers ([B.12](b-candidates.md#b12-writing-the-serial-drivers-ourselves)). An admitted crate is code the maintainer reads through its row rather than writes. The friction for M2 is nil, since no crate is admitted for it ([D.1](d-rule.md#d1-the-criteria-applied-to-each-candidate)) | **Helps** while crates are few; each admission trades some of "can explain" for time saved |
| **Role 2**, production use | A committed lockfile with checksums, `--locked`, version-pinned allow entries (settled, [D.11](d-rule.md#d11-points-the-maintainer-settled) point 2) and advisories that fail CI ([D.8](d-rule.md#d8-pinning-and-version-bumps)) are what a production build needs of its dependencies. Not provided: verifying a published crate against its repository, vendoring or `cargo vet` ([D.10](d-rule.md#d10-what-the-rule-does-not-do)) | **Neutral to helps**; nothing ruled out, the gaps are named |
| **Role 2**, hostile guests | As S4 | **Helps** |
| **Role 2**, performance on real multicore hardware | The rule does not ban a performance crate (an allocator, a lock); it asks for a row. Whether a crate is fast is outside what `cargo deny` checks ([D.10](d-rule.md#d10-what-the-rule-does-not-do)) | **Neutral** |
| **Role 2**, where hardware is heading | A crate for one architecture is gated by a target table and checked on each architecture it is used on ([D.2](d-rule.md#d2-admission-criteria) criterion 3, ADR 0010 decision 4). A new architecture adds a check per crate in use there, and a crate that lacks the architecture is replaced in one crate ([D.1](d-rule.md#d1-the-criteria-applied-to-each-candidate), criterion (5)) | **Neutral**, a cost per crate per new architecture |
| **Role 2**, verification (ADR 0003 line 36: "the design tries not to rule verification out") | Default no keeps the core's code ours; each admitted crate is outside anything we would verify, and its row names it | **Neutral**; the rule keeps the unverified set listed |
| **Role 2's audit** (ADR 0010 line 51) | Our lints do not reach a dependency ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)), so the audit gains every row's `unsafe` count ([D.6](d-rule.md) point 3). ADR 0010's "skips the `forbid` crates" stays true only if a `forbid` crate may not depend on a crate with `unsafe` ([D.6](d-rule.md) point 5; open when written, settled as D.11 point 4). Otherwise the audit must also read the rows of crates `abi`, `kernel` or a guest use | **A cost the rule bounds**: one number per row, re-counted at each bump. Tractable while the list is short; the bound depends on D.11 point 4 (settled; ADR 0011 decision 6(e)) |

*Reasoning,* the result: the rule rules out no reference scenario and no role-2 goal, so it needs no ADR beyond ADR 0011 under ADR 0003's test. It hinders S1 slightly, for the reason the S1 row gives, and costs role 2's audit one counted row per admitted crate. A rule that admitted crates without rows ("open, with review at the pull request") would cost the audit more, since nothing would list what the core trusts from outside; Tock gives auditability as the reason it keeps crates out of its core ([A.2](a-practice.md#a2-each-projects-rule)).

## E.3 Sentences that change

ADR 0011 decided what these sentences left open. A row is **changes** when the sentence becomes untrue or stale once ADR 0011 is accepted, **annotate** when it stays true but is incomplete without a pointer to ADR 0011, and **stands** when it holds as written (listed so a reviewer can see it was checked). Each ADR may change only by one annotation line, so one line per ADR has to cover every row of that ADR marked changes or annotate.

**[ADR 0001](../../adr/0001-licence-and-originality.md)**

| Line | Sentence | Status | Why |
|---|---|---|---|
| 15 | "whether kernel code may depend on external crates is decided with the `unsafe` policy (ADR 0002)." | changes | ADR 0011 decides it, not ADR 0002 or ADR 0006 |
| 15 | "superseded ADR 0002 and does not decide this; it is still open." (the 2026-12-06 annotation) | changes | No longer open once ADR 0011 is accepted |
| 15 | "Dependencies are allowed when their licence is one `deny.toml` accepts" | annotate | Still necessary, no longer sufficient for a core or guest crate: such a crate also needs a row and an allow entry ([D.2](d-rule.md#d2-admission-criteria)). True as written for host tools and dev-dependencies |
| 15 | "`cargo xtask deny` enforces it." | stands | The licence, source and advisory checks stay in the root file's run ([D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it)) |

**[ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md)**

| Line | Sentence | Status | Why |
|---|---|---|---|
| 72 | "**Not decided here:** whether kernel code may depend on external crates." | changes | Decided by ADR 0011 |
| 72 | "Until it is decided, kernel crates add no dependency beyond what the workspace already has; the maintainer decides where it is settled (an amendment to this chunk or a follow-up issue)." | changes | Settled through a follow-up issue (#109) in ADR 0011. The interim ban ends; ADR 0011's default replaces it |
| 19 | "`unsafe` code lives only in named modules. Every other module of every kernel crate is free of it." | annotate | True of our crates. A dependency's code is not a module of ours and is built with `--cap-lints allow`, so the rule cannot reach it ([C.5](c-mechanism.md#c5-what-forbid-and-deny-reach-in-a-dependency)); ADR 0011 counts it instead ([D.6](d-rule.md)) |
| 26 | "`review-security` checks each diff that adds or changes `unsafe` against these rules; a new `allow(unsafe_code)` is named in the pull request." | annotate | A new or bumped row adds `unsafe` that is not in any diff ([D.6](d-rule.md) point 6). Whether `review-security` reviews rows was open (settled, D.11 point 5) |
| 33 | "`loom` and Shuttle are the tools for host-runnable concurrent pieces" | stands | Dev-dependencies are outside the allowlist ([D.7](d-rule.md#d7-build-scripts-proc-macros-and-dev-dependencies)) |

**[ADR 0010](../../adr/0010-crate-and-workspace-layout.md)**

| Line | Sentence | Status | Why |
|---|---|---|---|
| 35 | "**The layout assumes no crate from outside the workspace** in any kernel or guest crate." | changes | The default stays no, but a crate with a row and an allow entry may now be used |
| 35 | "Whether one may be used is not decided here; if one is, it lands as a `[workspace.dependencies]` entry used by the one crate that needs it, under `cargo xtask deny`." | annotate | The landing place stands ([D.4](d-rule.md#d4-where-the-list-lives-and-keeping-it-in-step)). "Under `cargo xtask deny`" now means two runs, the second with the allowlist file ([D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it)). "Used by the one crate that needs it" is a habit, not enforced: `duplicates = "deny"` enforces the shared entry only when two members use a crate ([D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it)) |
| 72 | "\| Whether kernel crates may use crates from outside the workspace \| a follow-up issue opened at this chunk's close-out \|" | changes | The row is settled by ADR 0011 (#109) |
| 51 | "The audit of role 2 starts from the `deny` roots (`hw`, `kernel-image`, `guest-rt`, `loader`) and skips the `forbid` crates." | annotate | The audit also counts the rows. Skipping the `forbid` crates holds only if D.11 point 4 (settled) limits `unsafe`-bearing crates to the `deny` crates (E.2, last row) |
| 39 | "the `unsafe_code` inheritance check ADR 0006 decision 2 leaves to that chunk); the `deny.toml` bans." | annotate | M2's first chunk (#111) also adds the second `deny.toml` and `--locked` (E.4) |
| 29 | "so `deny.toml` bans `kernel` and `hw` with their allowed dependents as `wrappers`, added with the crates." | stands | "`deny.toml`" is the root file: `wrappers` take effect only in a file with no allow list ([C.2](c-mechanism.md#c2-the-five-questions)), so the bans stay there and the allowlist goes in the second file ([D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it)). The sentence's own *unverified* mark stands too |
| 30 | "and in every `[target.'cfg(…)'.dependencies]` table" | stands | ADR 0011 applies the same gate to an architecture-specific dependency ([D.2](d-rule.md#d2-admission-criteria) criterion 3) |
| 19 | "Depends on nothing \| none; `forbid` \|" (the `abi` row) | stands | [D.9](d-rule.md) relies on it |

**The crate-layout note**

| File and line | Sentence | Status | Why |
|---|---|---|---|
| [`g-fit-and-m2.md`](../crate-layout/g-fit-and-m2.md#g7-open-questions-for-adr-0010) line 95, G.7 | "\| Dependencies from outside the workspace \| out of this note's scope; B.3 states the assumption \| the follow-up issue the chunk opens at close-out \|" | changes | The issue is #109, and ADR 0011 settles it |
| [`g-fit-and-m2.md`](../crate-layout/g-fit-and-m2.md) line 60, G.5 rule 3 | `On dependencies from outside the workspace the layout takes no position beyond the assumption and landing place [B.3](b-units.md#b3-the-crates-one-row-each) states.` (quoted as source text, so its link is relative to that file) | annotate | True of the layout note; a pointer to ADR 0011 tells a reader where the position is now |
| [`b-units.md`](../crate-layout/b-units.md#b3-the-crates-one-row-each) line 57, B.3 | "The layout assumes no external crate in any kernel or guest crate (ADR 0006, "Not decided here"); if one is ever allowed, it would land as a `[workspace.dependencies]` entry used by the one crate that needs it, under `cargo xtask deny`." | annotate | The assumption was ADR 0006's interim state; ADR 0011 replaces it with default no and an allowlist |

No other tracked file outside the chunk folders states the open question as current: the claim grep found only historical records besides those above (log "RESULT Part E claim grep").

## E.4 What #111 must do

#111 creates the crates and, per [ADR 0010](../../adr/0010-crate-and-workspace-layout.md) line 39, "the `deny.toml` bans". Its issue names neither ADR 0011 nor `--locked` (log "Part E issue 111 read"), so its chunk learns of the following from ADR 0011 and the link of E.5. From part D (*reasoning* unless cited):

1. **Keep the root `deny.toml` without an allow list.** It holds today's licences, sources and advisories, plus ADR 0010's `wrappers` bans on `kernel` and `hw`. An allow list there would disable the `wrappers` bans ([C.2](c-mechanism.md#c2-the-five-questions)) and fail `xtask spike check` on any spike dependency not listed (log "RESULT Part C spikes").
2. **Add a second `deny.toml`**, named by #111, with the shape of [D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it): `[graph] exclude = ["xtask"]`, `exclude-dev = true`, no `targets`; `[bans] allow`, each entry with a `reason` naming its row; `[bans.build] allow-build-scripts = []` with `executables` and `interpreted` denied; `[bans.workspace-dependencies] duplicates = "deny"`.
3. **Make the allow list non-empty, or accept that it checks nothing.** With `allow-workspace = true` and no admitted crate, a member's external dependency passed (log "RESULT Part D empty allow list", t1). With `allow-workspace = false` and the members `abi`, `kernel`, `hw` and `kernel-image` listed by name, an unlisted crate failed and a new member fails until listed (t2, t3). Which shape is used was open (settled, D.11 point 1, E.6).
4. **Run the chosen shape with the other settings.** The empty-list runs had no `xtask`-like member, no `[graph] exclude` and no dev-dependency ([D.5](d-rule.md#d5-the-denytoml-shape-and-who-applies-it)). #111 runs the full second file on the real tree, with one test where an unlisted external crate fails and one where the listed members pass. Also *unverified* and #111's to run:
   - whether `allow-build-scripts = []` applies to a member's own build script, should `kernel-image` use one (for example to pass a linker script); no member had one in part C's runs (log "RESULT Part C build-time code");
   - whether a member that depends on another member passes when `allow-workspace = false`; t2's members had no edge between them (log "RESULT Part D empty allow list");
   - whether a `wrappers` ban on a workspace member in the root file fails a wrong edge on this virtual root, which ADR 0010 line 29 already gives to #111.
5. **Add `--locked` to `cargo xtask deny`**, on both invocations: `cargo deny --locked check` with the root file, then `cargo deny --locked --config <second file> check bans`. Today the command runs `cargo deny check` without the flag (`xtask/src/main.rs` lines 307 to 310, log "RESULT Part D repository state"), and without it a stale lockfile is rewritten and the check passes (log "RESULT Part C locked").
6. **Leave `xtask spike check` as it is**: it passes the root file to each spike, and the root file keeps no allow list (item 1). The CI `deny` job already runs `cargo xtask deny` and then `cargo xtask spike check` (`.github/workflows/ci.yml` lines 113 and 114, log "RESULT Part D repository state"), so no workflow change follows from the rule.
7. **Add no row.** #111 creates empty crates and admits no external crate, so `docs/dependencies.md` stays without rows and the allow list holds only the members (item 3), if that shape is chosen.

What #111 may choose itself: the second file's name; whether `clippy`, `test` and the boot commands also take `--locked` ([D.8](d-rule.md#d8-pinning-and-version-bumps)); and the tests that prove items 3 to 5 fail when the mistake is made, as its issue already asks of each new check.

## E.5 The link to record

#111 is not blocked by #109 in the issue tracker: its "Depends on" names ADR 0010 and #110 only (log "Part E issue 111 read"). Since #111 applies the shape ADR 0011 gives, the link to record is "#111 is blocked by #109", in #109's pull request; ADR 0011 names #111 as the chunk that applies the shape. Setting the relation on #111 itself changes an issue outside this branch and its pull request, so it is the maintainer's to approve.

## E.6 D.11's open points: before ADR 0011, or #111

*As written before the decision:* "open" in this part means open when the part was written; the maintainer settled every point (D.11, ADR 0011), and the tables below are the assessment that led there.

*Reasoning:* a point that changes the rule ADR 0011 states, or the shape #111 applies, is decided before the ADR is accepted, since an accepted ADR is not rewritten. A point that only names who builds a check, or when to revisit, may stay open in the ADR with a named place.

| D.11 point | Before ADR 0011 is accepted | Left to #111 or a named later chunk |
|---|---|---|
| 1. The empty allow list | **Maintainer**: members by name with `allow-workspace = false`, or `allow-workspace = true` with the check inactive until the first admission. It decides whether #111's second file checks anything at all | #111 runs the chosen shape with the other settings (E.4 item 4); if it fails there, #111 stops and asks |
| 2. The version pin in allow entries | **Maintainer**: it is part of pinning and updates, which ADR 0011 must state, and sets what every bump touches | Nothing |
| 3. The row check (allow entries, rows and `Cargo.lock` agree) | **Maintainer**: whether it is built at all, and its named place | The chunk that builds it, at the latest the first that admits a crate; not #111, which admits none |
| 4. `unsafe`-bearing crates limited to the `deny` crates, by a root-file `wrappers` ban | **Maintainer**: whether the limit is part of the rule, since ADR 0010's audit sentence (E.3) depends on it | The `wrappers` enforcement and its effect on `xtask spike check`, unmeasured, to the first chunk that admits a crate with `unsafe`; until then review enforces it |
| 5. `review-security` and rows | **Maintainer**: whether a new or bumped row's `unsafe` is reviewed by `review-security` | The change to that agent's instructions, by a chore or the first chunk that admits a crate; not #109's files |
| 6. Vendoring and `cargo vet` | Nothing; the ADR can name a trigger (for example a number of rows) as open | When the trigger is met |

## E.7 Unverified in this part

- That every sentence affected by the rule is listed: the claim grep covered three phrasings across tracked files (log "RESULT Part E claim grep"); a sentence that implies the old state in other words would be missed.
- The items of E.4 item 4, each with what was run instead.
- The S2 help rests on Cargo's `--locked` behaviour (measured, [C.6](c-mechanism.md#c6-what---locked-gives)); rebuilding a recorded core bit for bit was not tried and is not claimed.
