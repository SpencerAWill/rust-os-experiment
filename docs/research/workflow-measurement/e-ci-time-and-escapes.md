# Workflow measurement: E. `ci` time and escapes

Status: Draft (2026-12-15). A part of [the workflow measurement note](README.md).

How long one `cargo xtask ci` takes in total and per step, and how many defects escaped a chunk's review and reached `main`. The sample, the sources and the limits common to the note are in [Part A](a-sample-and-method.md). Log entries are in [the chunk 024 log](../../chunks/024-measure-workflow/log.toml), cited as (log, "<entry's first words>"); all are dated 2026-12-15.

Definitions:

- **`ci` time** is the wall-clock (`real`) time of `/usr/bin/time -p` around a command, in seconds (log, "RESULT step 3 `cargo xtask ci` time").
- An **escape** is a defect that reached `main` in a merged chunk and was fixed later, by a fix issue or a commit after the merge. A fix made on a chunk's branch before its merge (a review finding) is not an escape.
- An escape is **attributed** to a chunk only where the commit or issue body names that chunk or its pull request; otherwise it is **unattributed**.

## E.1 `cargo xtask ci` in total

One run of `/usr/bin/time -p cargo xtask ci` at commit `ac198545703750bb30d34bd1434b23fa0f00db16`, working tree clean, exit status 0 (log, "RESULT step 3 `cargo xtask ci` time"):

| Measure | Seconds |
|---|---|
| real (wall clock) | 10.00 |
| user | 12.07 |
| sys | 14.34 |

What the run did, from its output (same entry): no `Compiling` line (warm cache); the debug test run 566 tests, 566 passed, 5 skipped; the release run with ignored tests 571 run, 571 passed, 0 skipped; `cargo deny` "advisories ok, bans ok, licenses ok, sources ok"; the spike check ends "ok spike testing: deny".

## E.2 Per step

`cargo xtask ci` prints no per-step times: its steps run in order with no timer (`xtask/src/main.rs`, `ci_steps` lines 347 to 373 and `Command::Ci` line 435; log, "RESULT step 3 `cargo xtask ci` time"). Each step's command was therefore timed on its own, as `/usr/bin/time -p cargo xtask <step>`, right after the full run, same commit, tree clean, every exit 0 (same entry).

| Step | Real (s) | Share of the 12.98 s sum |
|---|---|---|
| spike check | 3.86 | 29.7% |
| test --release --include-ignored | 2.48 | 19.1% |
| test (nextest debug + doctests) | 2.21 | 17.0% |
| deny | 1.18 | 9.1% |
| clippy (host and three triples) | 0.56 | 4.3% |
| check-unsafe | 0.54 | 4.2% |
| fmt --check | 0.49 | 3.8% |
| check-docs | 0.44 | 3.4% |
| typos | 0.37 | 2.9% |
| doc | 0.32 | 2.5% |
| check-settings | 0.27 | 2.1% |
| check-workflows | 0.26 | 2.0% |
| **Sum** | **12.98** | |

Source: the seconds from log, "RESULT step 3 `cargo xtask ci` time", at `ac198545703750bb30d34bd1434b23fa0f00db16`; the shares by `awk` over those rows at `ced630b382da5eeef3f45f1c5819141445d543ce` (log, "RESULT step 7 ci step shares").

- **The sum of the separate runs, 12.98 s, is more than the 10.00 s total**: each separate `cargo xtask <step>` pays `cargo xtask`'s own start-up, in which cargo checks the `xtask` build, once per step; inside `ci` it is paid once (log, "RESULT step 3 `cargo xtask ci` time"). The shares are therefore of the 12.98 s sum, not of the 10.00 s total, and each step's time inside `ci` is lower than its row by an unmeasured start-up cost (*reasoning*).
- **The slowest steps** are the spike check, the release tests, the debug tests and `deny`; together 9.73 s, 75.0% of the sum. The other eight steps each take under 1 s (log, "RESULT step 7 ci step shares").
- Three of the step figures (fmt, the release tests, the spike check) are from a re-run: a first try passed the step through one zsh variable, which zsh does not split into words, and they failed with "unknown command" (log, "RESULT step 3 `cargo xtask ci` time").

## E.3 Limits of the timing

- **One run.** No repeat, so no spread is known (log, "RESULT step 3 `cargo xtask ci` time").
- **Warm cache.** The run compiled nothing. A cold build was not timed: it needs a `cargo clean` of the maintainer's `target/` or a fresh target directory, a long job not asked for here (same entry). The time a fresh checkout or a CI runner pays is therefore not measured.
- **One machine**: MacBook Pro, Apple M4 Pro, 12 cores (8 performance, 4 efficiency), 24 GB, macOS 26.6.2 (25G83), `rustc 1.100.0 (0ef1bc386 2026-11-09)`, `cargo 1.100.0 (3acc79c0c 2026-11-05)`, read with `system_profiler SPHardwareDataType`, `sw_vers`, `rustc -V` and `cargo -V` (`sysctl` is refused in the sandbox; same entry).
- **Steps timed separately** pay `cargo xtask`'s start-up each time (E.2).
- **GitHub Actions times** were not read; this is the local run only.

## E.4 Escapes found by the bounded search

Count by the bounded search: **0 escapes**, none by construction of the search; the total, with the retrospective reading, is in E.5.

- **Commits.** Chunk 010's merge is `123e36b8b3ce8cea97c8ea15df68662473ea04e3`. `git log --grep '^fix' --oneline 123e36b8b3ce8cea97c8ea15df68662473ea04e3..main` prints nothing, with `main` at `60bbfb7105f21257e30f43cb8c09791e0233a2a6`: none of the 20 commits on `main` after 010, all squash merges, has a line beginning `fix` (log, "RESULT step 3 escapes, commits"). 14 of the 20 hold `* fix` lines in their bodies; those are fixes made on a chunk's branch before its merge, not escapes (same entry).
- **Fix issues.** `gh issue list --state all --search 'fix' --limit 1000` finds 28 issues, 7 opened after 010's merge: #81, #91, #93, #107, #109, #131, #135. Read by body, none is a fix for a defect that reached `main` in a merged chunk: process changes, research questions, a rename and this chunk (log, "RESULT step 3 escapes, issues"). The narrower form `--search 'fix in:title'` finds 2, #81 and #68, neither an escape; #68 predates 010's merge (same entry).
- **`escaped-from` today.** `gh issue list --state all --search 'escaped-from in:body'` finds 2, #135 and #71; both mention the term and neither is a fix issue (same entry). No issue carries the field yet. The command `docs/workflow.md` gives for the count adds a `--jq` filter for a line `escaped-from: <number>` at the start of a body line, because the search alone matches any mention of the word; run with `HEAD` at `079d342fd0206d165ab5aa8bbc4095afa2fd274b` it prints 0 (log, "RESULT step 8 escaped-from command"). A positive match was not tested, since that needs an issue carrying the line.

Why it is 0 by construction (*reasoning*): no convention yet asks a fix to name the chunk it fixes or to use a `fix` subject, so neither search can find an escape fixed under another commit type. E.5 shows one.

## E.5 The retrospective: one unattributed escape

Reading the 20 subjects after 010 beyond the `fix` prefix finds one escape (log, "RESULT step 3 escapes outside the bounded search"):

| Issue | Fixed by | What reached `main` | Attributed to | Why |
|---|---|---|---|---|
| #104 | `525876c30564e4f0284b14cc5094f37d25c9e1aa` `docs(adr): point ADR 0008's G.3 link at the file that holds G.3 (#104) (#106)` | ADR 0008 linked G.3 to the part that holds G.4 to G.9, a wrong link | unattributed | The issue names no chunk as the origin: it was "Found by the code review of chunk 015 (#91)" and is "already like this on `main`, so it is outside that chunk's scope"; ADR 0008 was merged as `ed9c5a7ba20e2a7e5ba692fbd88f505cc865a8dc` from issue #99, which is not one of chunks 010 to 023 |

Source: `gh issue view 104` and the commit subjects, at `ac198545703750bb30d34bd1434b23fa0f00db16` (log, "RESULT step 3 escapes outside the bounded search").

Not counted:

- **#131**, hardening "found in chunk 022 (#114) security review and left as nits": a known limitation shipped on purpose, recorded by the review, not a defect the review missed. It would count only if the note counted accepted nits as escapes, which it does not (log, "RESULT step 3 escapes, issues").
- **#99**, "Amend ADR 0003's riscv64 minimum to require the A extension": a disagreement between ADR 0007 (chunk 014) and ADR 0003 that the issue calls a consequence of a decision the maintainer accepted on 2026-12-08, not a defect (log, "RESULT step 3 escapes outside the bounded search").

So, over chunks 010 to 023: **0 escapes attributed to a chunk, 1 unattributed (#104)**. The search is bounded to `main`'s commits after 010 and the issues that match `fix`; an escape fixed in a commit without a fix issue and outside those subjects would not be found (*reasoning*).

## E.6 Recording escapes from now on

The one escape found was a `docs(adr):` commit, which a `fix`-prefixed search misses (E.5; log, "surprise the only escape found"), so counting escapes cannot rely on the commit type. This chunk adds a convention to `docs/workflow.md` for that ("Escapes"): a fix issue for a defect that reached `main` in a merged chunk carries a line `escaped-from: <chunk number>` in its body, and the count is the `gh issue list ... --jq` command that paragraph gives, a search filtered to that line (E.4). The command was run and printed 0 (log, "RESULT step 8 escaped-from command"); it is verified for the zero case only, since no issue carries the line yet and a positive match is untested. No issue-form field is added; one becomes a follow-up once escapes are recorded (F.5, follow-up 5).

## E.7 What was not recorded

- **A cold `cargo xtask ci`**, a repeat run, and CI runner times (E.3).
- **Each step's time inside `ci`**: only each step run on its own (E.2).
- **The origin chunk of #104** (E.5).
- **Escapes fixed outside the searched subjects and issues** (E.5).
