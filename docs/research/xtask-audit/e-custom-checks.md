# xtask audit: custom checks

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) that judges each custom check, as [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) asks. The verdicts are recommendations; the maintainer decides.

A custom check is a rule `xtask` itself implements and can fail on. `file:line` citations are at commit `5c714d4` for `xtask/`, unchanged at `c2a9210`, where the searches and runs of this file were made. "B3", "C21" and the like are findings of the earlier files of this folder.

## Inventory

"Code" is lines before the file's test module, "tests" lines from it on, with the number of `#[test]` functions; both count comments and blanks. Counted at `c2a9210`.

| ID | Check | Where | Code | Tests | Verdict |
|---|---|---|---|---|---|
| E1 | `check-docs`: required READMEs, their shape and Contents | `check_docs/readme.rs` | 208 | 306 (24) | keep |
| E2 | `check-docs`: relative links and anchors | `check_docs/links.rs` | 131 | 126 (12) | keep |
| E3 | `check-docs`: lesson and rule files, globs, recurrence | `check_docs/{frontmatter,glob,recurrence}.rs` | 532 | 554 (43) | keep |
| E4 | `check-docs`: skill trials | `check_docs/trials.rs` | 539 | 601 (47) | replace: smaller format |
| E5 | `check-docs`: log and metrics templates and logs | `check_docs/templates.rs` | 240 | 314 (25) | keep |
| E6 | `check-docs`: chunk summaries | `check_docs/summary.rs` | 172 | 181 (14) | keep |
| E7 | `check-docs`: book pages (source) | `check_docs/book.rs` | 354 | 399 (29) | delete the shape rules, keep two |
| E8 | `check-docs`: `AGENTS.md` under 80 lines | `check_docs.rs:55`, `check_docs.rs:113` | about 15 | 1 test | keep |
| E9 | `book`: built-page check | `book.rs:40` | 181 (file) | 195 (22) | keep |
| E10 | `spike check`: run metadata and directory names | `spike/metadata.rs`, `spike.rs:190` | 447 plus part of 378 | 410 (33) | keep |
| E11 | `zizmor`: ban on ignore comments | `zizmor.rs:44` | 29 of 130 | 47 of 105 (5 of 11) | replace with `--no-ignores` |
| E12 | `check-workflows` | `check_workflows.rs` | 712 | 736 (64) | replace rules 1 to 4 in part |
| E13 | `check-settings` | `check_settings.rs` | 529 | 533 (51) | keep |
| E14 | `check-unsafe` | `check_unsafe.rs` | 828 | 1,050 (38) | keep |
| E15 | `check-commits` and the `commit-msg` hook | `check_commits.rs`, `xtask/hooks/commit-msg.sh` | 411 | 687 (29) | keep |
| E16 | `guard-push` and its hook | `guard_push.rs`, `.claude/hooks/guard-push.sh` | 853 plus 25 | 411 (12) | keep |
| E17 | `changed` | `changed.rs` | 154 | 461 (42) | keep |
| E18 | `deny_tests.rs` | `deny_tests.rs` | 0 | 217 (5, ignored) | keep |
| E19 | `lessons` and `trials`: refusing a malformed lesson or trial file | `select.rs:86`, `select.rs:225` | 43 of 326 | 108 of 720 (7 of 40) | keep |
| E20 | `close-out`: refusals before it writes | `close_out.rs:218`, `close_out.rs:308` | 166 of 392 | 110 of 587 (5 of 21) | keep |
| E21 | Drift tests: `xtask` against kernel, manifest and toolchain files | `image.rs`, `mutants.rs`, `spike.rs` tests | 0 | about 430 (26) | keep |
| E22a | Source test: `never_spawns_gh`, three copies | `chunk_status.rs:1045`, `close_out.rs:972`, `pr_body.rs:515` | 0 | about 22 (3) | delete |
| E22b | Source tests: one repository root, `git` variables scrubbed, only `fetch-limine` fetches | `metrics.rs:1258`, `check_commits.rs:1084`, `main.rs:1004` | 0 | about 90 (3) | keep |

Shared `check-docs` code not in a row: `check_docs.rs` (219 code, 159 tests) and `markdown.rs` (184, 103).

Left out, with the reason:

- `doctor`'s host checks and `run`'s pass criteria judge a machine or an image.
- The tool version pins of `book` and `zizmor` (`book.rs:105`, `zizmor.rs:98`), the download hashes of `fetch-limine` and `refs`, and the refusals of `install-hooks` judge the host or a download.
- Argument and input validation (`log`, `pr-body`, `chunk status`, the parser in `main.rs`) judges the command line or the write being made; the stored `log.toml` is E5.
- The rules of `deny`, `typos`, `zizmor`, `clippy`, `rustfmt` and `rustdoc` are the tools' own. `spike check`'s `cargo deny` step is one of them.

## How catches were searched

A catch here is the check failing on work that was not written to make it fail. A test-first step or a forced-failure run is not counted.

Searched:

- **Chunk logs**, including the review findings recorded in them: every `docs/chunks/*/log.toml` except this chunk's, by pattern, then by reading the matches ([log](../../chunks/051-xtask-audit/log.toml), the entry on the catches searched, 2026-12-30T22:18Z).
- **`git log`**: all 97 commit messages.
- **Issues and pull requests**: titles and bodies of 226 issues and bodies of 98 pull requests. Comments were not read.
- **CI**: 29 of 813 runs had failed. The failed steps of 20 were read; 9 were not (6 CodeQL runs and 3 forced failures on `scratch/201`) ([319-e-ci-runs.txt](../../chunks/051-xtask-audit/attachments/319-e-ci-runs.txt)). One of the 20 failed a custom check: `check-commits`, on a deliberate retitle ([029 log](../../chunks/029-enforce-conventional-commits/log.toml)). Cancelled runs and earlier attempts of re-run runs were not read.

Not searched: session transcripts and uncommitted local runs that nobody logged. "No recorded catch" below means none in the places above; a check that fails locally and is fixed at once usually leaves no record.

Surviving mutants are cited from the [log](../../chunks/051-xtask-audit/log.toml)'s "mutants --file" entries (at `9462103` in a clone with one added line). E18 to E22, and the `spike.rs:190` part of E10, were not measured: `select.rs`, `close_out.rs`, `spike.rs`, `deny_tests.rs`, `image.rs`, `mutants.rs`, `metrics.rs`, `main.rs`, `chunk_status.rs` and `pr_body.rs` were not among the files of the mutation commands, although about 80 of the 180 minutes were unused ([log](../../chunks/051-xtask-audit/log.toml), "not measured"). `check_commits.rs`, which holds one E22b test, was mutation-tested as E15's module, which says nothing about that test.

## E1. `check-docs`: required READMEs and Contents

- **Protects:** 16 directories and each spike have a README in one shape whose Contents matches the tracked files (`check_docs.rs:35`, `check_docs/readme.rs:10-150`).
- **Size:** table above. Mutants are logged for `check_docs/*.rs` together: 48 missed of 572.
- **Caught:** a spike README with status `In progress` ([014](../../chunks/014-exokernel-interface/log.toml), line 554); `reference/README.md` listing ignored directories ([001](../../chunks/001-dev-environment/log.toml), line 244); Contents missing `hooks/` and `mutants/` ([048](../../chunks/048-try-dev-tools/log.toml), line 231); new research notes missing from the research index ([016](../../chunks/016-shim-placement/log.toml), line 221, and others).
- **Off the shelf:** none found that compares a README list with a directory. Unverified: no search beyond the tools named in this file.
- **Verdict:** keep. It has the most recorded catches of any group. [#272](https://github.com/SpencerAWill/rust-os-experiment/issues/272) (trim READMEs) may change what Contents needs.

## E2. `check-docs`: links

- **Protects:** every relative link resolves inside the repository and each `#anchor` matches a heading (`check_docs/links.rs:9-106`).
- **Size:** table above.
- **Caught:** an anchor that did not exist yet ([002](../../chunks/002-process-sync/log.toml), line 141); 33 problems after a folder renaming ([006](../../chunks/006-chunk-sequence-numbers/log.toml), line 122); a live link inside a quoted template ([015](../../chunks/015-split-research-notes/log.toml), line 83).
- **Off the shelf:** `lychee` has `--offline` (local files only) and `--include-fragments` for anchors ([lychee CLI guide](https://lychee.cli.rs/guides/cli/), read 2026-12-30). Whether its anchors match this check's and whether it refuses a link that leaves the repository is unverified; it was not installed or run.
- **Verdict:** keep. The replacement saves 131 lines and adds a pinned tool.

## E3. `check-docs`: lesson and rule files

- **Protects:** the lesson and rule format, globs that both Claude Code and `xtask` read the same way and that match a tracked file, and the rule that a lesson recurring twice names an enforcing file or a reason (`check_docs/frontmatter.rs:11-97`, `glob.rs:7`, `recurrence.rs:16`).
- **Size:** table above.
- **Caught:** No recorded catch. The one logged failure is 007's own test-first step ([007 log](../../chunks/007-lesson-recurs-becomes-check/log.toml), 2026-12-05 entry "Step 2 test first").
- **Off the shelf:** none found. Unverified beyond the tools named in this file.
- **Verdict:** keep. A glob that matches nothing drops a lesson silently, which no other step would show. The recurrence part (171 lines) is the weakest: deleting it would drop a process rule ([lessons README](../../lessons/README.md)), a maintainer's call.

## E4. `check-docs`: skill trials

- **Protects:** each skill has a trial; each trial has a title, header fields, `Brief`, `Fixture` and `Gaps`, and a gap-bullet grammar; the recorded `from` ref is safe to pass to `git fetch` (`check_docs/trials.rs:22-80`, `trials.rs:145-150`, `trials.rs:322-379`).
- **Size:** table above, the largest `check-docs` module.
- **Caught:** No recorded catch. The safe-ref rule came from a security review, not from the check ([008 log](../../chunks/008-replayable-skill-trials/log.toml), "Review-security fix").
- **Off the shelf:** markdownlint's [MD043](https://github.com/DavidAnson/markdownlint/blob/main/doc/md043.md) can require a heading list; it covers none of the rest.
- **Verdict:** replace with a smaller rule set: keep "a skill has a trial", the header fields `trials` reads, the safe ref and the three headings; delete the title rule and the gap grammar (`trials.rs:381` on). The reason is judgement: cost against no recorded catch. It is named as enforcing lesson tooling-7, so the rest of that lesson's enforcement must survive.

## E5. `check-docs`: logs and templates

- **Protects:** every `log.toml` parses, no `log.md` remains, and the three templates still work with `log`'s edit operations (`check_docs/templates.rs:1-12`, `templates.rs:106-240`).
- **Size:** table above.
- **Caught:** No recorded catch.
- **Off the shelf:** a TOML validator with a schema could check the shape (no tool was tried; unverified), not the edit operations.
- **Verdict:** keep. It is the only check of a hand-edited log, and moving these rules out of `cargo xtask test` was deliberate (`templates.rs:1-2`).

## E6. `check-docs`: chunk summaries

- **Protects:** from chunk 034, each spec has a `summary.md` with five headings, at most 300 words and a diagram (`check_docs/summary.rs:9-23`; [xtask README](../../../xtask/README.md)).
- **Size:** table above.
- **Caught:** No recorded catch.
- **Off the shelf:** MD043 for the headings. No word-limit tool was confirmed: Vale's [occurrence check](https://docs.vale.sh/checks/occurrence) limits a token's count per scope, and using it to count words is unverified.
- **Verdict:** keep. The presence rule stops the comprehension check ([workflow](../../workflow.md)) from being skipped unnoticed.

## E7. `check-docs`: book pages

- **Protects:** each page has a title, status line, six headings in order (two optional), at most 1,000 words, a known diagram keyword on each `mermaid` fence and an entry in `SUMMARY.md` (`check_docs/book.rs:1-41`).
- **Size:** table above.
- **Caught:** No recorded catch. The logged failures are 035's demonstrations and old pages failing while they were rewritten to the new shape ([035 log](../../chunks/035-mdbook-wiki/log.toml), lines 254, 299, 413). The broken links in the built book were found by `review-code`, not by a check (same log, the "review-code finding 2" entry).
- **Off the shelf:** MD043 for the headings; nothing confirmed for the word cap or the keyword list.
- **Verdict:** delete the title, status, heading and word-count rules; keep the diagram keyword list (the renderer draws an unknown word, `book.rs:14-15` in `check_docs`) and the `SUMMARY.md` entries. The shape was already loosened once after the first pages came out poorly ([035 log](../../chunks/035-mdbook-wiki/log.toml), "step 18"), and page quality is left to review.

## E8. `check-docs`: `AGENTS.md` length

- **Protects:** the entry file every assistant session loads stays under 80 lines (`check_docs.rs:55`, `check_docs.rs:113-123`).
- **Size:** about 15 lines and one test.
- **Caught:** No recorded catch.
- **Off the shelf:** a one-line shell step would do; it would need its own place in `ci`.
- **Verdict:** keep. It costs less than any replacement.

## E9. `book`: built-page check

- **Protects:** every `mermaid` fence became a drawn diagram with text; the preprocessor does not fail on a broken one (`book.rs:1-4`, `book.rs:40-73`).
- **Size:** 181 code, 195 tests (22). Mutants: 16 missed of 60.
- **Caught:** No recorded catch. 035 showed an empty fence failing it (2 problems) as a demonstration ([035 log](../../chunks/035-mdbook-wiki/log.toml), line 413) and measured that several broken inputs exit 0 without it (lines 99 to 117).
- **Off the shelf:** another renderer that fails on a parse error would remove it; none was tried (unverified).
- **Verdict:** keep while `mdbook-mermaid-mmdr` is the renderer.

## E10. `spike check`: run metadata

- **Protects:** each spike declares its runs with closed key sets and an allowlist of QEMU arguments, so a manifest cannot make the runner give QEMU the host (`spike/metadata.rs:1-2`, `metadata.rs:300-427`; [CONTRIBUTING host safety](../../../CONTRIBUTING.md#host-safety)).
- **Size:** table above. Mutants: none missed of 110 (102 caught, 4 unviable, 4 timeouts). These are `spike/metadata.rs`; `spike.rs` (the check at `spike.rs:190`) was not measured.
- **Caught:** a host-only spike with no run was refused, which the design intends ([014 log](../../chunks/014-exokernel-interface/log.toml), line 89). No recorded catch of an unsafe argument. A review added the directory-name rule to the check ([004 log](../../chunks/004-spike-runner/log.toml)).
- **Off the shelf:** none; the rules are about this runner's arguments.
- **Verdict:** keep. It is a host-safety boundary.

## E11. `zizmor`: ban on ignore comments

- **Protects:** a `zizmor: ignore` comment cannot silence a finding (`zizmor.rs:44-55`).
- **Size:** `ignore_findings` (12 lines) and `scan` (17); five tests, 47 lines ([319-e-counts.txt](../../chunks/051-xtask-audit/attachments/319-e-counts.txt), as for E19 and E20). Mutants for all of `zizmor.rs`: 5 missed of 22.
- **Caught:** No recorded catch (added in 048).
- **Off the shelf:** yes. `--no-ignores` ("Don't honor ignore comments or ignore rules in configuration", available from v1.25.0, [zizmor usage](https://docs.zizmor.sh/usage/)). Run here with the pinned 1.31.1: a scratch workflow with an ignore comment passed without the flag and exited 14 with both findings with it ([zz-noignores.txt](../../chunks/051-xtask-audit/attachments/zz-noignores.txt)).
- **Verdict:** replace with `--no-ignores`. What changes: a stale comment that silences nothing would no longer fail. [CONTRIBUTING](../../../CONTRIBUTING.md) "What CI enforces" says such a comment fails, so this changes a documented rule.

## E12. `check-workflows`

- **Protects:** seven rules (`check_workflows.rs:1-36`): (1) pinned `uses:` and image digests, (2) top-level `permissions:`, (3) `persist-credentials: false`, (4) no `pull_request_target`, (5) write scopes only by allowlist, (6) the shape of `ci-pass`, (7) `shell: bash` on a `tee` pipe.
- **Size:** 712 code, 736 tests (64). Mutants: 25 missed of 240 (196 caught, 8 unviable, 11 timeouts).
- **Caught:** No recorded catch outside test-first steps (029, 040 and 048 planned a failing run first). Its own failures: run from a subdirectory it failed wrongly ([#22](https://github.com/SpencerAWill/rust-os-experiment/issues/22)).
- **Off the shelf:** partly. 048 ran zizmor 1.31.1 against one case per rule ([zizmor-rules.md](../../chunks/048-try-dev-tools/attachments/zizmor-rules.md)): the default persona flags a tag pin, a missing permissions block, a missing `persist-credentials` and `pull_request_target`; it does not flag an image without a digest, a top-level or job `write`, `write-all`, `needs: []` or a `tee` pipe.
- **Verdict:** replace in part: delete rules 1 (the `uses:` half), 3 and 4, and rule 2 after a case with a present but writable block is checked against rule 5, which stays; keep the digest half of rule 1 and rules 5 to 7. Before deleting, each removed rule needs more than the one zizmor case measured so far (a branch ref, a short hash, each checkout form). The rules are in `AGENTS.md` and [CONTRIBUTING](../../../CONTRIBUTING.md), and the job is part of a required check: the maintainer's call. [#224](https://github.com/SpencerAWill/rust-os-experiment/issues/224) would add to rule 6.

## E13. `check-settings`

- **Protects:** the sandbox, deny rules and hook in `.claude/settings.json` are not removed or relaxed (`check_settings.rs:417-501`; [.claude README](../../../.claude/README.md#sandbox-and-deny-rules)).
- **Size:** table above. Mutants: 1 missed of 42.
- **Caught:** No recorded catch.
- **Off the shelf:** none found; the rules are about this file's keys. Unverified beyond the tools named here.
- **Verdict:** keep. A silent relaxation would not show anywhere else, and the file is one an agent works next to. A further finding in this module is filed as [#326](https://github.com/SpencerAWill/rust-os-experiment/issues/326).

## E14. `check-unsafe`

- **Protects:** `unsafe_code` only in approved modules, each crate root's attributes, and the ways around them (B6; `check_unsafe.rs:5-23`; [ADR 0006](../../adr/0006-test-strategy-and-unsafe-policy.md)).
- **Size:** table above. Mutants: 12 missed of 128.
- **Caught:** an integration test file under `xtask/tests/` without `#![forbid(unsafe_code)]`, through the test that runs the check on the real tree ([027 log](../../chunks/027-xtask-log/log.toml), line 129).
- **Off the shelf:** rustc's `unsafe_code` lint and the workspace lints enforce the level, not that the attribute is there or which module may lower it. `cargo-geiger` reports `unsafe` use and is not a policy checker ([cargo-geiger](https://github.com/geiger-rs/cargo-geiger)).
- **Verdict:** keep. It enforces an ADR. B5 and [#120](https://github.com/SpencerAWill/rust-os-experiment/issues/120) to [#124](https://github.com/SpencerAWill/rust-os-experiment/issues/124), [#277](https://github.com/SpencerAWill/rust-os-experiment/issues/277) are its open work.

## E15. `check-commits`

- **Protects:** commit subjects and the pull request title follow the conventional grammar ending in `(#N)`; the title becomes the subject on `main` ([infra README](../../../infra/github/README.md)).
- **Size:** 411 code, 687 tests (29). Mutants: 2 missed of 65.
- **Caught:** a plan's `build:` type, in a local full `ci`, before the commits were pushed ([047 log](../../chunks/047-release-image-overflow-checks/log.toml), line 120).
- **Off the shelf:** `committed` has a conventional style and allowed types, and its [reference](https://github.com/crate-ci/committed/blob/master/docs/reference.md) lists no setting that requires a trailing issue number. `commitlint` has configurable [rules](https://commitlint.js.org/reference/rules.html) and needs Node; whether it can require this exact ending is unverified.
- **Verdict:** keep. It is a required check, and neither tool was shown to hold the `(#N)` rule.

## E16. `guard-push`

- **Protects:** an agent's shell command cannot push to `main`, force push or take the other routes of B14 (`guard_push.rs:1-6`).
- **Size:** 853 code plus a 25-line hook, 411 tests (12). Mutants: 141 missed of 421 (247 caught, 3 unviable, 30 timeouts), the highest share of the measured modules. The lines are not listed here.
- **Caught:** a scratch push of `main` during a trial ([006 log](../../chunks/006-chunk-sequence-numbers/log.toml), "scratch push of main was blocked"). No recorded catch of an unintended push.
- **Off the shelf:** partly. The `main` ruleset already refuses deletion and non-fast-forward pushes and requires a pull request (`infra/github/index.ts:107-120`; [GitHub rule list](https://docs.github.com/en/repositories/configuring-branches-and-merges-in-your-repository/managing-rulesets/available-rules-for-rulesets)). The admin bypass works only through a pull request. The hook also covers what the ruleset does not: force pushes of other branches, `gh pr merge --admin`, other remotes and settings that reroute a push.
- **Verdict:** keep; [#16](https://github.com/SpencerAWill/rust-os-experiment/issues/16) is the open design work, and B13 (no test of the exit status) should be closed. A further finding in this module is filed as [#325](https://github.com/SpencerAWill/rust-os-experiment/issues/325).

## E17. `changed`

- **Protects:** CI skips the compile and boot jobs only when every changed path is in the docs-only set (`changed.rs:39-154`).
- **Size:** 154 code, 461 tests (42). Mutants: 1 missed of 35.
- **Caught:** not a defect finder; no recorded case of a wrong `docs-only`. Its errors seen so far were toward running more (B12; [042 log](../../chunks/042-metrics-toml/log.toml), line 173).
- **Off the shelf:** possibly yes. The `dorny/paths-filter` [README](https://github.com/dorny/paths-filter/blob/master/README.md) (read 2026-12-30) documents `predicate-quantifier: 'every'` and `some-with-excludes`, with which a filter of everything minus the docs-only set would be true when some changed file is outside it; docs-only is then that filter being false. Unverified: not tried, including whether its globs express the chunk-folder name rule (`changed.rs:105-129`) and the `docs/adr/` carve-out (`changed.rs:106`; the README says an exclusion under `some-with-excludes` is final), how it treats renames, and an empty change list.
- **Verdict:** keep, by judgement: the set is tested where it is defined (42 tests) and can be run locally, while the filter would move it into workflow YAML that no test runs and add a third-party action to the job that decides which jobs are skipped (`.github/workflows/ci.yml:24-56`). [#237](https://github.com/SpencerAWill/rust-os-experiment/issues/237) covers the gap it leaves.

## E18. `deny_tests.rs`

- **Protects:** `deny.toml` and `deny-core.toml` still refuse the four dependency mistakes of spec 019, on scratch copies (`deny_tests.rs:1-5`).
- **Size:** 217 lines, 5 tests, all ignored; CI runs them in the release `--include-ignored` pass.
- **Caught:** No recorded catch.
- **Off the shelf:** `cargo deny` is the tool; these test this repository's configuration of it, and no tool for that was found.
- **Verdict:** keep. Without them a loosened ban list passes `deny`.

## E19. `lessons` and `trials` refusals

- **Protects:** a malformed lesson or trial file fails the command and is not skipped (`select.rs:256-275`; lesson xtask-16).
- **Size:** the refusals are 19 lines in `lessons` (`select.rs:107-125`) and 24 in `trials` (`select.rs:240-257`, `select.rs:266-271`); seven tests, 108 lines.
- **Caught:** No recorded catch.
- **Off the shelf:** none.
- **Verdict:** keep. It follows E4: a smaller trial format makes it smaller.

## E20. `close-out` refusals

- **Protects:** nothing is written unless all three status lines can be set; symlinks and malformed trial files stop the run (`close_out.rs:218-300`, `close_out.rs:308-345`). What it prints as `todo:` does not fail the run.
- **Size:** `trial_todos` (90 lines) and `close_out_in` (76), which hold the refusals along with the report and the writes; five refusal tests, 110 lines.
- **Caught:** No recorded catch. It does not check the chunk's state before writing (C21).
- **Off the shelf:** none.
- **Verdict:** keep; C21 is a case for adding a refusal, not removing one.

## E21. Drift tests

- **Protects:** strings and constants `xtask` copies from elsewhere still match: kernel markers, report lines and layout constants (19 tests in `image.rs` from `image.rs:1715`), the release `overflow-checks` key (`image.rs:4503`), the mutation image against the toolchain and the excluded modules (`mutants.rs:970`, `mutants.rs:1128`, `mutants.rs:1296`, `mutants.rs:1311`), the image's `cargo-mutants` pin and user (`mutants.rs:1326`), and no network in a spike's runs (`spike.rs:463`).
- **Size:** `image.rs` about 360 lines, the others about 70 plus the toolchain tests.
- **Caught:** once, a failure that was not a drifted string: `image::tests::paging_markers_are_the_literals_the_kernel_prints` failed when 046 moved the paging strings to `boot/paging_checks.rs`, because it reads the source file by path; the test was changed to read the new file ([046 log](../../chunks/046-split-entry-boot/log.toml), lines 207 and 223). No recorded catch of a copy that had drifted. In 050 three wait-marker tests changed along with intended behaviour ([050 log](../../chunks/050-riscv64-page-tables/log.toml), line 177).
- **Off the shelf:** no tool. Constants shared through a crate both sides depend on would replace the constant tests; the marker strings printed by bare-metal code are harder to share. Neither was tried.
- **Verdict:** keep. A drifted marker otherwise shows only as a boot deadline.

## E22a. `never_spawns_gh`

- **Protects:** `chunk status`, `close-out` and `pr-body` sources do not hold the literal `"gh"` outside tests.
- **Size:** three near-identical tests.
- **Caught:** once, a byte literal `b"gh"` that spawned nothing; the code was rewritten to get past it ([028 log](../../chunks/028-workflow-tools/log.toml), "GH- test caught").
- **Off the shelf:** none needed.
- **Verdict:** delete. It reads text, not calls; its one recorded catch was a false positive, and a new `gh` call is visible in review.

## E22b. Root, environment and fetch tests

- **Protects:** only `metrics.rs` asks `git` for the repository root (lesson xtask-11), `git`'s local variables are removed for child processes, and no command but `fetch-limine` reaches the download.
- **Size:** about 90 lines.
- **Caught:** the variable test failed under the mutation container's older `git` on `GIT_INTERNAL_SUPER_PREFIX`, a variable the scrub list lacks ([log](../../chunks/051-xtask-audit/log.toml), 2026-12-30T20:31Z). The fetch test fired on a legitimate use in `image.rs`, and later review rounds found ways around it ([022 log](../../chunks/022-boot-x86-64-limine-qemu/log.toml), lines 305 and 360).
- **Off the shelf:** none.
- **Verdict:** keep all three; the fetch test is the weakest.

## Summary

- **Delete or shrink:** E4 (gap grammar, title), E7 (shape and word rules), E12 (rules duplicated by zizmor, after more cases), E22a.
- **Replace with a tool's flag:** E11.
- **Keep:** the rest.
- **Evidence limit:** most checks have no recorded catch, and the record cannot tell a check that never fired from one whose failures were fixed before anything was written down.
