# xtask audit: open issues

Status: Reference: not a decision (2026-12-30). The part of the xtask audit ([#319](https://github.com/SpencerAWill/rust-os-experiment/issues/319)) that gives each open issue touching `xtask/` a verdict. The Decision column is the maintainer's, decided on 2026-12-30: the 12 "change" verdicts were accepted and applied as comments on the issues (the splits opened #342 to #345), the "keep" issues were left as they are, and no issue was closed.

## Method

The issues are those returned on 2026-12-30 by `gh issue list --state open --limit 1000 --json number,title,body,labels,comments`: 97 ([log](../../chunks/051-xtask-audit/log.toml), "Listed open issues"; the [attachment](../../chunks/051-xtask-audit/attachments/319-open-issues.txt) keeps numbers, labels and titles). All bodies and comments were read. `#n` is issue n of this repository.

A row is an issue whose text names a change under `xtask/` (a file, command, flag, check or verdict), or asks for a boot scenario or run option, which `xtask` implements (`xtask/src/image.rs:24-40`, `image.rs:1395`). #319 is left out. That gives 52 rows, and two more for #325 and #326, filed from this audit after the listing; the other 44 numbers are [listed below](#not-touching-xtask).

Code was read at `10042ae`, whose last change to `xtask/` is `5c714d4`. Finding and recommendation IDs are those of files a to g ([g](g-recommendations.md) holds X1 to X50).

**Verdicts:** `keep` (the issue stands as written) and `change` (its text or scope should be edited). No issue gets `merge` or `close`: none was found already fixed as a whole, and where a recommendation covers an issue, the issue is the place to file it. Counts: 42 keep, 12 change.

**Rank** places the issue among g's rows by benefit against cost, and is judgement. "Feature" means the `xtask` part is built with a kernel or CI feature, so it is ordered by that feature and not ranked against X1 to X50.

## Rows: issues that overlap a recommendation

| Issue | Asks | Findings, recommendations | Verdict and reason | Rank | Decision |
|---|---|---|---|---|---|
| #16 | Redesign push guarding | B13, E16, X7 | keep: E16 keeps the check and names this as its design work | with X7; tests first | accepted: keep [#16](https://github.com/SpencerAWill/rust-os-experiment/issues/16) |
| #45 | Log the full `ci` result before the review pause; resume checks it | X40 (same subject only) | change: its file list should add `xtask/src/chunk_status.rs`, which sends "all ticked, no review line" to stage 5 with no full-run check (`chunk_status.rs:87-88`), as its comment suspects; `log.md` is now `log.toml` | beside X40 | accepted: [#45](https://github.com/SpencerAWill/rust-os-experiment/issues/45) |
| #53 | Enforce five recurring lessons, perhaps by `check-docs` | E1 to E8, X14, X15 | change: `xtask-6` is done (`docs/lessons/xtask.md:14`); the other four still say "not yet; follow-up #53" (`specs.md:12`, `docs.md:14`, `:15`, `:20`). Narrow to four | below X16 | accepted: [#53](https://github.com/SpencerAWill/rust-os-experiment/issues/53) |
| #83 | Spike targets per spike | D15, X42 | keep: the two triples are still fixed (`spike/metadata.rs:13-18`) | with X42 | accepted: keep [#83](https://github.com/SpencerAWill/rust-os-experiment/issues/83) |
| #123 | Build, clippy and doc `kernel-image` per triple | A11, X5 | change: build and clippy are done by its own account; A11 shows the doc gap, also in `hw`. Widen to X5 (every bare-metal triple) | X5 | accepted: [#123](https://github.com/SpencerAWill/rust-os-experiment/issues/123) |
| #132 | One control-character escape; exact-line marker match | F9, X17, X22 | change: give the escape half X17's scope; the marker half stands. `spike/compile.rs:153-161` still has its own copy | X17 | accepted: [#132](https://github.com/SpencerAWill/rust-os-experiment/issues/132) |
| #138 | Metrics: batches, waits, lesson coverage by severity, reasons for missing figures | C6, C7, X43 | change: the block is now `metrics.toml`, not in `log.md`; `metrics.rs` has no batches or waits field. Decide with #169 point 3 | with X43 | accepted: [#138](https://github.com/SpencerAWill/rust-os-experiment/issues/138) |
| #164 | Test filter, plan tick, commit-step, verify | A12, C19, X38, X40, X44 | change: split, as its comment says; the filter is still missing (`main.rs:304-307`); commit-step should name `log.toml` | filter: beside X11; rest: below X32 | accepted: [#164](https://github.com/SpencerAWill/rust-os-experiment/issues/164), [#342](https://github.com/SpencerAWill/rust-os-experiment/issues/342) and [#343](https://github.com/SpencerAWill/rust-os-experiment/issues/343) |
| #169 | Stage 5 to 7 helpers, six points | X8, X40 (related) | change: split. Point 6 is a README sentence (no `TMPDIR` in `.claude/README.md`), not `xtask`; point 3 goes with #138 | below X34 | accepted: [#169](https://github.com/SpencerAWill/rust-os-experiment/issues/169) and [#345](https://github.com/SpencerAWill/rust-os-experiment/issues/345) |
| #200 | QEMU exit status in boot tests | D7, X6 | keep: D7 (early exit reported as timeout) is part of the same verdict path | after X6 | accepted: keep [#200](https://github.com/SpencerAWill/rust-os-experiment/issues/200) |
| #224 | Pin `ci-pass`'s step; reject same-named jobs | E12, X16 | keep: the rule reads `if`, `name` and `needs` of `ci.yml` only (`check_workflows.rs:460-520`); X16 keeps this rule | after X8 | accepted: keep [#224](https://github.com/SpencerAWill/rust-os-experiment/issues/224) |
| #237 | Stop skipped jobs from reading docs-only files | B12, E17, X39 | keep: X39 widens the docs-only set, so decide them together | with X39 | accepted: keep [#237](https://github.com/SpencerAWill/rust-os-experiment/issues/237) |
| #258 | Two `log` nits | X35 (same files) | keep: `log.rs:660` creates the folder before `log.rs:678` opens the source; `set_status` handles only `"""` strings (`logfile.rs:376-400`) | with X35 | accepted: keep [#258](https://github.com/SpencerAWill/rust-os-experiment/issues/258) |
| #270 | Keep or delete each custom check | E1 to E22b, X9, X12, X14 to X16 | keep: this audit gives the verdicts; the removals stay with it | X9 | accepted: keep [#270](https://github.com/SpencerAWill/rust-os-experiment/issues/270) |
| #271 | Split `image.rs` and `log.rs` | F17, X23 | keep: X23 adds the order (after X12 to X16 and X22) | X23 | accepted: keep [#271](https://github.com/SpencerAWill/rust-os-experiment/issues/271) |
| #272 | Trim READMEs | B11, D12, X24 | keep: includes `xtask/README.md`; X24 moves detail under headings where #272 moves item detail to doc comments, so settle that first | X24 | accepted: keep [#272](https://github.com/SpencerAWill/rust-os-experiment/issues/272) |
| #300 | One command for every boot | A6, A10, D3, X21, X41 | keep: it is X21; X41 adds `hext` | X21 | accepted: keep [#300](https://github.com/SpencerAWill/rust-os-experiment/issues/300) |
| #315 | A failed build leaves the old run log | D6, X6 | change: widen to X6 (early exit, log path, success wording) and label `area:xtask`. Still open in code: the log is removed in `boot_once` (`image.rs:1270-1275`), after the build (`image.rs:1329`) | X6 | accepted: [#315](https://github.com/SpencerAWill/rust-os-experiment/issues/315) |
| #317 | `run --scenario <name>` | D4, F3, X19, X20 | keep: it is X20 | X20 | accepted: keep [#317](https://github.com/SpencerAWill/rust-os-experiment/issues/317) |

## Rows: other tooling issues

| Issue | Asks | Findings, recommendations | Verdict and reason | Rank | Decision |
|---|---|---|---|---|---|
| #15 | A narrower GitHub credential; edits `check-settings`'s allowlist | E13 (keeps the check) | keep: the audit changes nothing it needs | outside the ranking: access control | accepted: keep [#15](https://github.com/SpencerAWill/rust-os-experiment/issues/15) |
| #117 | Check dependency rows, allow entries and `Cargo.lock` agree | E18 (related) | keep: no crate is admitted yet (`docs/dependencies.md`, "Rows"), as its deadline expects | below X50 until a first crate | accepted: keep [#117](https://github.com/SpencerAWill/rust-os-experiment/issues/117) |
| #120 | Reject non-workspace path packages named like a core crate | E14 | keep: the check still runs `cargo metadata --no-deps` (`check_unsafe.rs:661`) | after X5 | accepted: keep [#120](https://github.com/SpencerAWill/rust-os-experiment/issues/120) |
| #121 | Report `unsafe` in `macro_rules` bodies | E14 | keep: tokens are searched for `unsafe_code` only (`check_unsafe.rs:436-443`) | with #120 | accepted: keep [#121](https://github.com/SpencerAWill/rust-os-experiment/issues/121) |
| #122 | Check a member's `build.rs` beyond `unsafe` | E14 | change: take its triage comment's form, a ban on `build.rs` under `crates/` (none today; only spikes have one), size S. The maintainer's question there is still open | with X30 | accepted: [#122](https://github.com/SpencerAWill/rust-os-experiment/issues/122) |
| #124 | Require the `cfg` gate on the `hw` arch modules | E14 | keep: `check_unsafe.rs` has no `target_arch` test | with #120 | accepted: keep [#124](https://github.com/SpencerAWill/rust-os-experiment/issues/124) |
| #129 | Bound the boot log and channel | X26 (same runner) | keep: the channel is still unbounded (`qemu.rs:161`) | with X26 | accepted: keep [#129](https://github.com/SpencerAWill/rust-os-experiment/issues/129) |
| #131 | Close the `fetch-limine` race; check the staged binary | X45 (same command) | keep: the digest checked is still the archive's (`image.rs:276-297`) | below X26 | accepted: keep [#131](https://github.com/SpencerAWill/rust-os-experiment/issues/131) |
| #163 | Chunk-start helpers, seven items | C3, X22; C19 (`chunk status`) | change: split, as it says; items 3, 4 and 7 are not `xtask` work by their own text. Item 1's folder lookup should build on X22 | below X32 | accepted: [#163](https://github.com/SpencerAWill/rust-os-experiment/issues/163) and [#344](https://github.com/SpencerAWill/rust-os-experiment/issues/344) |
| #205 | Fail `ci` on exclusive or LSE atomics in the aarch64 image | none | keep: `xtask` has no such check; a new CI policy, the maintainer's call | with X28 | accepted: keep [#205](https://github.com/SpencerAWill/rust-os-experiment/issues/205) |
| #260 | Tracking issue for simplification | E, X23 (through sub-issues) | keep: #267 to #272 are open. The coverage gap it mentions is met (`main.rs:317`), as its comment foresaw | none of its own | accepted: keep [#260](https://github.com/SpencerAWill/rust-os-experiment/issues/260) |
| #274 | Explain the linker scripts; maybe an orphan check in `image.rs` | none | keep: no orphan check exists | below X50 | accepted: keep [#274](https://github.com/SpencerAWill/rust-os-experiment/issues/274) |
| #276 | `check-docs` fails on home-directory paths | B11 text names it; E1 to E3 (`check-docs`) | change: its file list lacks an attachment of chunk 046, committed after the issue was filed. The search below does not match 035's log, which holds a `/private/tmp/claude-501/` path that neither the search nor the issue's proposed rule covers, or 001's spec, where the path found is the system path `/private/var` ([below](#checks-of-stale-claims)) | about X4: small, and each chunk adds more | accepted: [#276](https://github.com/SpencerAWill/rust-os-experiment/issues/276) |
| #277 | Approve nested modules in `check-unsafe` | E14, B6 | change: `entry` now has six files, not the five it lists (`paging_high.rs` added); only `entry` is approved (`check_unsafe.rs:89`) | after #124 | accepted: [#277](https://github.com/SpencerAWill/rust-os-experiment/issues/277) |
| #284 | Reject the template title in `log.toml` | E5 | keep: `check_docs/templates.rs` reports a missing title, not the placeholder | with X35 | accepted: keep [#284](https://github.com/SpencerAWill/rust-os-experiment/issues/284) |
| #287 | Fuzz host-testable code through `cargo xtask` | none | keep: there is no fuzz command (`main.rs:289`) | below X50 | accepted: keep [#287](https://github.com/SpencerAWill/rust-os-experiment/issues/287) |
| #296 | `run --gdb` | X19, X20 | keep: no `--gdb` flag exists; easier on top of X19 | after X20 | accepted: keep [#296](https://github.com/SpencerAWill/rust-os-experiment/issues/296) |
| #318 | Rename `hw` to `hardware` | none | keep: `check_unsafe.rs:82` still names `hw`; its dependency #293 is closed | below X50: mechanical | accepted: keep [#318](https://github.com/SpencerAWill/rust-os-experiment/issues/318) |
| #322 | Remove the unused stop-after-done path | none | keep: `call.rs:75` and `:410` and `image.rs`'s `entry_verdict` remain | with X13 | accepted: keep [#322](https://github.com/SpencerAWill/rust-os-experiment/issues/322) |
| #324 | Weekly and monthly workflows | E12, X16 | keep: needs allowlist entries in `check_workflows.rs`, a rule X16 keeps | below X50 | accepted: keep [#324](https://github.com/SpencerAWill/rust-os-experiment/issues/324) |
| #325 | `guard-push` allows some commands that can push `main` | B (`guard-push`), X7 | keep: filed from this audit, after the listing above | beside X7 | accepted: keep [#325](https://github.com/SpencerAWill/rust-os-experiment/issues/325) |
| #326 | `check-settings` passes broad `permissions.allow` entries | B (`check-settings`) | keep: filed from this audit, after the listing above | beside X7 | accepted: keep [#326](https://github.com/SpencerAWill/rust-os-experiment/issues/326) |

## Rows: feature issues with an xtask part

| Issue | Asks of xtask | Findings, recommendations | Verdict and reason | Rank | Decision |
|---|---|---|---|---|---|
| #267 | A deliberate stack overflow under `run` | D4, X20 | keep: a new scenario, cheaper after #317 | feature | accepted: keep [#267](https://github.com/SpencerAWill/rust-os-experiment/issues/267) |
| #294 | A timer-interrupt scenario per architecture | D4, X20 | keep: same | feature | accepted: keep [#294](https://github.com/SpencerAWill/rust-os-experiment/issues/294) |
| #230 | A live run taking an exception inside the stub window | D4, X20 | keep: same | feature | accepted: keep [#230](https://github.com/SpencerAWill/rust-os-experiment/issues/230) |
| #295 | Boots with two `-m` sizes | X20 (same flags) | keep: memory is fixed at `256M` (`qemu.rs:19-20`) | feature | accepted: keep [#295](https://github.com/SpencerAWill/rust-os-experiment/issues/295) |
| #298 | One generic check of named cases | E21, X20, X21 | keep: do #317 first, as #317 asks | feature; after X21 | accepted: keep [#298](https://github.com/SpencerAWill/rust-os-experiment/issues/298) |
| #299 | A release workflow | E12 (rule 5) | keep: needs a `check_workflows.rs` allowlist entry | feature | accepted: keep [#299](https://github.com/SpencerAWill/rust-os-experiment/issues/299) |
| #302 | Other QEMU CPUs and protection scenarios | D4, X20 | keep: CPU arguments are `xtask` constants | feature | accepted: keep [#302](https://github.com/SpencerAWill/rust-os-experiment/issues/302) |
| #303 | A domain scenario per architecture | D4, X20 | keep: a new scenario | feature | accepted: keep [#303](https://github.com/SpencerAWill/rust-os-experiment/issues/303) |
| #304 | Compare the three architectures' result lines | X21 (related) | keep: waits on #298 | feature; after #298 | accepted: keep [#304](https://github.com/SpencerAWill/rust-os-experiment/issues/304) |
| #305 | A revocation boot scenario | D4, X20 | keep: a new scenario | feature | accepted: keep [#305](https://github.com/SpencerAWill/rust-os-experiment/issues/305) |
| #307 | Boot across CPUs, memory sizes, cores | X20, X21 | keep: `run` has no such option | feature; after #295 and #302 | accepted: keep [#307](https://github.com/SpencerAWill/rust-os-experiment/issues/307) |
| #310 | A map and unmap scenario per architecture | D4, X20 | keep: a new scenario | feature | accepted: keep [#310](https://github.com/SpencerAWill/rust-os-experiment/issues/310) |
| #314 | A refusal checked by `--paging` and its verdict | E21 | keep: the verdict lines are in `xtask/src/image.rs` | feature | accepted: keep [#314](https://github.com/SpencerAWill/rust-os-experiment/issues/314) |

## Checks of stale claims

- #276: `git grep -nE '(/Users|/home)/[a-z]' 6588d72 -- docs .claude 'crates/*.md' | cut -d: -f2 | sort | uniq -c` matched `.claude/skills/lessons-refresh/trials/memory-pass.md` (1 line), `docs/chunks/003-host-safety/log.toml` (5), `032-.../attachments/f0.txt` and `step8.txt` (2 each), `046-.../attachments/base-sizes.txt` (1) and `docs/research/dev-environment.md` (1, which is a `docs.riscv.org` URL ending `/reference/home/index.html` and not a home-directory path, so a check for #276 must not flag it) ([319-h-checks.txt](../../chunks/051-xtask-audit/attachments/319-h-checks.txt)). The pattern does not cover Windows, `/private/tmp` or `~/` paths, and some matches may be placeholders. Of the issue's six files it does not match two: `docs/chunks/035-mdbook-wiki/log.toml` holds a `/private/tmp/claude-501/` path at line 232, and `docs/chunks/001-dev-environment/spec.md` has `/private/var` at line 109, in an amendment (that this is the path the issue means is my reading). The 046 attachment reached `main` at 2026-12-29T03:32Z (`git log --diff-filter=A` on the file), after the issue was filed at 2026-12-29T02:42Z.
- #122: `git ls-files 'crates/*build.rs' 'spikes/*build.rs'` lists five files, all under `spikes/`.

## Not touching xtask

These 44 open issues ask for no change under `xtask/`: #23, #32, #62, #77, #85, #87, #88, #89, #90, #94, #101, #118, #141, #142, #148, #170, #184, #189, #193, #209, #210, #221, #236, #243, #249, #255, #256, #257, #261, #268, #269, #278, #283, #289, #291, #297, #301, #306, #308, #311, #312, #313, #320, #321.

Close calls:

- #170 is research that leaves any `xtask` change to follow-up issues; #101 is a note that only mentions `cargo xtask`.
- #291 (timeouts, nextest config) changes workflows and `.config/`, though g cites it for X25 and X29.
- #306's cases go into #298's harness (its second comment), which is to need no `xtask` change. #311 and #320 ask for checks inside existing scenarios and name no verdict change; either may need one when built. #313 asks for a CI check only if adopted.
- #32's sub-issues (#33 to #41) are all closed ([log](../../chunks/051-xtask-audit/log.toml), "sub-issues of #32"), so it may be closable, outside this audit.
