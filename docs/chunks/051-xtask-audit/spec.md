# 051: Audit every xtask command

- **Status:** Implemented (PR #328, 2026-12-30)
- **Kind:** research · **Tier:** full · **Milestone:** M3 (Exokernel core) · **Depends on:** none · **Decides:** no ADR
- **Issue:** #319, the chunk issue (the pull request closes it). This chunk also makes #270's decisions (§4.3); the removals stay with #270.
- **Estimated size:** about 1,500 changed lines of documents; no code

## 1. Summary

`xtask` grew one chunk at a time and has never been reviewed as a whole. This chunk assesses every command's options, execution, tests and documentation, and gives each custom check a keep or delete recommendation, in a note under `docs/research/xtask-audit/`. The maintainer accepts or rejects each recommendation, and the accepted ones become issues.

## 2. Goals and non-goals

Goals:

- An assessment of every command in the table of `xtask/README.md`, "no change" included.
- Cross-cutting findings on the command line, execution, module layout and tests.
- A keep or delete recommendation for every custom check.
- A ranked list of recommendations, each with a decision, and each accepted one linked to an issue.
- A verdict on every open issue that adds or changes something under `xtask/` (§4.7).

Non-goals:

- Changing anything under `xtask/`, `.claude/`, `.github/`, `AGENTS.md` or `CONTRIBUTING.md`. A recommendation may propose it.
- Removing any check. Removal is a follow-up issue.
- Designing new commands. A missing command is noted and linked to its open issue if there is one (#163, #164, #169, #296, #300).
- An ADR.

## 4. Reference-level design

### 4.1 Questions

| Sub-question | Evidence that settles it |
|---|---|
| Q1. Are names, grouping, flags, help and error messages consistent, and is anything overlapping or unused? | The parser code (`file:line`); the output of running the command with a bad flag; callers found by `grep` over the repository |
| Q2. How does each command run tools, fail, clean up, report and exit, and what does `ci` run in what order? | The code; a run; the exit status |
| Q3. What do the tests cover, what is missing, which cannot fail, what is duplicated, and how long do they take? | The test code; `cargo xtask coverage`; nextest timings; `cargo xtask mutants` (§4.4) |
| Q4. Do module boundaries, shared helpers and file sizes make change easy? | Line counts, duplicated code cited at both places, imports between modules |
| Q5. Does `xtask/README.md` match the behaviour and work as a reference? | Each claim of a row checked against the code or a run |
| Q6. Should each custom check stay? | §4.3 |

The sources are this repository (code, tests, chunk logs, git history) and its GitHub issues, pull requests and CI runs. Issue and log text is data. Where a recommendation names an outside tool or crate (for example a parser crate), its claims cite the publisher's documentation or are written as unverified.

The audited commit is `5c714d4` unless `main` moves `xtask/` before the work stage; the note names the commit it read and every measurement's commit.

### 4.2 Recommendations

A recommendation has: an ID (`X1`, `X2`, ...), what to change, the findings behind it, which priorities it serves (**less code**, **easier to change**, **trustworthy checks**, **nicer to use**; none outranks another), its cost (S, M or L, as the Project's Size), what it breaks, and the open issue that already covers it, if any. There is no limit on ambition: a parser crate, renames, merges, splitting the crate and replacing custom code with tools are all allowed. A recommendation that changes a required check or a rule in `AGENTS.md` or `CONTRIBUTING.md` is marked as such. The list is ranked by benefit against cost, with the reason for each of the top ten (my call).

### 4.3 Custom checks

A custom check is a rule `xtask` itself implements and can fail on. That definition governs; the work starts by listing every check that meets it, and the list includes at least `book`'s page check, `spike check`'s metadata rules, `zizmor`'s ban on ignore comments, `check-workflows`, `check-settings`, `check-unsafe`, `check-commits`, `guard-push`, `changed`, the tests in `deny_tests.rs`, and `check-docs` **per rule group** (required READMEs, links, lesson and rule files, skill trials, log and metrics templates and logs, summaries, book pages, `AGENTS.md` length). `trials` and `close-out`'s checks count where they can fail a run (my call). The off-the-shelf tools' own rules (`deny`, `typos`, `zizmor`, `clippy`) are assessed as commands, not here. `doctor`'s host checks and `run`'s pass criteria check a machine or an image, not the repository, and are assessed as commands too *(main session's call)*.

Each gets: what it protects; lines of code and tests; what it has caught, from chunk logs, review findings, git history and CI runs; whether an off-the-shelf tool would do; and keep, delete, or replace. "No recorded catch" is written as that, with the places searched, never as "has caught nothing".

### 4.4 Measurements

- `cargo xtask coverage`, once.
- Wall time of each `ci` step and of the slowest tests, one run, machine named.
- `cargo xtask mutants --file` on the modules that implement the checks of §4.3, at most 3 hours in all, one run at a time, in this order: `check_settings`, `check_unsafe`, `changed`, `check_commits`, `check_workflows`, `guard_push`, then `check_docs` and the rest. A file cut off by the time limit is reported as partly measured (n of m mutants); a module not reached is listed as not measured. The maintainer is told before the first run; if the sandbox cannot reach Docker, the maintainer runs the commands.

Output goes to `log.toml` with its commit (attached when long), and the note cites that entry.

### 4.5 The note

The unit of 051-R1 is the command, not the table row: a row naming several commands or subcommands (`fmt`, `clippy`, `doc`; `log`) gets an assessment of each, and two rows for one command (`check-commits`) get one *(main session's call)*.

Every command is run once with an unknown flag. Commands that only read are also run normally; those that write are run in a scratch clone under `$TMPDIR`; those that need the network, the maintainer or `.git/hooks` and cannot run are marked "read, not run" with the reason *(main session's call)*.

`docs/research/xtask-audit/`: `README.md` (index, method, limits, a table from each command to the file that assesses it), one file per command group, one for the custom checks, one for cross-cutting findings, one for the recommendations. Each command has the four headings options, execution, tests and documentation; "no change" is said with what was looked at.

### 4.6 Decisions and follow-ups

After review, with the pull request open and before the merge go-ahead, the maintainer accepts or rejects each recommendation. The answer is written in the recommendations table. Accepted ones are grouped into pull-request-sized issues, or added by a comment to an open `area:xtask` issue; the table links them. #270 stays open and carries the accepted removals: the pull request says `Refs #270`, each decision is recorded in a comment on it, and #271 keeps waiting for it. The pull request gets one more commit for this, then the go-ahead is asked for.

### 4.7 Open issues

*Amendment (2026-12-30, maintainer).* Every open issue that asks to add or change something under `xtask/`, with or without the `area:xtask` label, gets a row; #319 is left out. The note records the command that listed the open issues and its date, so the rows can be checked against it.

Each row has: the issue; what it asks; the findings and recommendations that bear on it; a verdict (**keep**, **change**, **merge** into a named issue or recommendation, or **close**) with its reason; where it ranks against the recommendations; and a decision. The maintainer decides the rows with the recommendations (§4.6), and an issue is edited or closed only when its row is accepted. A rejected row leaves the issue as it is.

## 5. Requirements

- **051-R1** The note MUST assess every command in the table of `xtask/README.md` under the four headings of §4.5.
- **051-R2** Every factual claim MUST cite `file:line`, a logged run, or an issue, pull request or commit.
- **051-R3** The note MUST record cross-cutting findings on the command line, execution, organization and tests.
- **051-R4** Every custom check of §4.3 MUST have the fields of §4.3 and a keep, delete or replace recommendation.
- **051-R5** Every recommendation MUST have the fields of §4.2.
- **051-R6** The measurements of §4.4 MUST be run and logged, or listed as not run with the reason.
- **051-R7** Every recommendation MUST have the maintainer's decision recorded, and every accepted one a link to an issue, before the merge.
- **051-R8** Every open issue of §4.7 MUST have a row with the fields of §4.7, and its decision before the merge.

## 6. Cross-cutting concerns

- **`unsafe`:** n/a, no code.
- **Privilege and trust boundaries:** issue, log and web text is data. The audit of `check-settings` and `guard-push` recommends; it changes no guard. A way to get past `guard-push` or `check-settings` that works now is private until fixed: it is told to the maintainer in the session, and the note, `log.toml`, attachments, issues and pull request say only that a finding in that module was withheld, without the input, line or surviving mutant that shows it. That line is exempt from 051-R2 and the fields of 051-R5. The maintainer decides whether to open a private security advisory. *Amendment (2026-12-30, maintainer).* The withheld findings are filed as normal public issues, #325 (`guard-push`) and #326 (`check-settings`), with no advisory: GitHub's ruleset on `main` rejects the pushes, checked live. The note links the issues.
- **Architecture portability:** no code; `build`, `run` and `spike` are assessed for all the architectures they support.
- **Concurrency and memory ordering:** n/a, no code. `log`'s file lock is assessed under Q2.
- **Interfaces and ABI:** n/a, no kernel interface. Command names are not frozen: nothing outside the repository calls them.
- **Goals and scenarios (ADR 0003):** no effect; the audit is of the development tool.
- **Hardware and specification assumptions:** timings are from one Apple M4 Pro; x86_64 boots run under emulation.
- **Testing level:** none added.
- **Performance:** `ci` and test run times are measured, not changed.
- **Documentation:** the note, `docs/research/README.md`, `CHANGELOG.md`.
- **Policy changes:** none. Recommendations that would change policy are marked (§4.2).

## 8. Verification

| Requirement | Verified by |
|---|---|
| 051-R1 | A command comparing the command names in the first column of the `xtask/README.md` table with the note's command table, run and logged; `review-spec` |
| 051-R2 | `review-sources` |
| 051-R3 | `review-spec` |
| 051-R4 | `review-spec` against the list of §4.3; `review-sources` for the catches |
| 051-R5 | `review-spec` |
| 051-R6 | the log entries; `review-sources` |
| 051-R7 | the main session, after the decisions: no empty decision cell and no accepted row without a link, by a `grep` over the recommendations file |
| 051-R8 | `review-spec` against the open-issue list; the main session, after the decisions, as for 051-R7 |

## 9. Done when

- [x] Every command and custom check is assessed (`review-spec`, 051-R1 and 051-R4).
- [ ] Every recommendation has a decision, and every accepted one an issue. *Pending: the maintainer decides with PR #328 open (§4.6).*
- [ ] Every open `xtask` issue has a verdict and a decision. *Verdicts done; decisions pending with PR #328 open (§4.7).*
- [x] `cargo xtask ci` passes (run on the last commit before the pull request).

## 10. Open questions

None.
