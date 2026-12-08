# 015 log: Split and index the large research notes

- **Status:** Historical: PR #105 (2026-12-08)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end:
- <date> <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md). -->

- 2026-12-08 done claimed #91 as chunk 015 on `chunk/91-split-research-notes` (next by Order 30 in M1; #7 and #8 follow; no scheduled chores). Read: #91, docs/research/README.md "Size", exokernel-interface/ (README and a part), chunk 014's log and split commit `bb8c90d`, the four notes' section sizes, and the 50 tracked files that name them.
- 2026-12-08 decision (maintainer) every mention of an old note file is rewritten, historical chunk logs, plans and CHANGELOG entries included, not only links and living documents.
- 2026-12-08 decision (maintainer) part files are `<n>-<slug>.md`, one per top-level section; a section split at subsection boundaries becomes `<n>a-`, `<n>b-`, ...
- 2026-12-08 decision (maintainer) a citation with a section points at the part file (links: part file plus anchor); one without a section points at the folder's README.
- 2026-12-08 done lessons: docs/research/{goals-and-hardware,boot-path,testing-and-unsafe,privilege-model}.md and their new folders, docs/research/*.md, docs/research/exokernel-interface/*.md, docs/adr/*.md, docs/chunks/**, CHANGELOG.md, _typos.toml, spikes/{privilege-model,boot-path}/README.md -> docs-1, docs-3, docs-4, docs-5, specs-1, specs-2, specs-4, specs-6 (interfaces.md and spikes.md matched by path, no lesson applies).
- 2026-12-08 done spec drafted; checked against the repository: sizes and line counts (`wc`), check-docs matches a research README Contents entry `<dir>/README.md` to the folder (`xtask/src/check_docs/readme.rs`), and a research subfolder needs no README of its own (`REQUIRED_READMES`). No reference-style link definitions in the four notes; 255 relative links and 2 self-anchors inside them need rebasing.
- 2026-12-08 done cold read (spec-reader, registered agent): 3 questions, all settled as main session's calls written into the spec: recorded commands naming an old file are rewritten to run against `<note>/*.md` (Q1, follows the maintainer's rewrite-everything decision); a goals-and-hardware §4 subsection name or anchor next to a mention picks the part, bare §4 goes to the README, 4a to 4c Sections cells name the subsection range (Q2); the README Size rule states the no-subsection exception (Q3, docs-5).
- 2026-12-08 decision (maintainer) spec approved as drafted, with the main session's calls listed at the end of the grill.
- 2026-12-08 done plan written and accepted: one step per note (privilege-model, boot-path, testing-and-unsafe, goals-and-hardware), each split and repointed in one commit; step 5 the size rule and changelog; step 6 the final evidence. No new paths beyond the lessons line, so no further lessons-researcher dispatch. Self-check: R1 to R8 each have a step; every verify can fail.

- 2026-12-08 surprise `cargo xtask check-docs` failed on the accepted spec itself: §4.2 quoted the part status template with a live link `[the <note title> note](README.md)`, which resolves to the chunk folder. Put in code in `b805db5`; `ci --quick` does not run check-docs, so stage 3 did not see it.
- 2026-12-08 decision part title lines use a short note title (`# Privilege model: 3. aarch64`), not the full title, which has its own colon; the README Sections column uses `§n` labels as `exokernel-interface/` uses its labels. The README's added sections are Contents and Conventions only.
- 2026-12-08 decision a link whose text was the old file name (`[privilege-model.md](...)`, `` [`privilege-model.md`](...) ``) gets the folder name as text (`privilege-model/`), since link text is a plain-text mention (§4.4).
- 2026-12-08 done verify.sh (spec §4.5), the script every `verify.sh` entry below runs, from the repository root:

  ```sh
  #!/bin/sh
  # One-off check for chunk 015 (spec §4.5). Usage: verify.sh <note>; run from the repository root.
  note=$1
  dir=docs/research/$note
  tmp=${TMPDIR:-/tmp}/verify-$note
  mkdir -p "$tmp"
  norm() { sed -E 's/\]\([^)]*\)/](L)/g' | grep -v '^[[:space:]]*$'; }
  git show "origin/main:docs/research/$note.md" | norm > "$tmp/old"
  if [ ! -f "$dir/README.md" ]; then echo "FAIL: $dir/README.md missing"; exit 1; fi
  parts=$(sed -n -E 's/^\| \[`([^`]+)`\]\(.*/\1/p' "$dir/README.md")
  {
    sed -n -E '/^## (Contents|How to read it|When this applies)$/q;p' "$dir/README.md"
    for p in $parts; do tail -n +4 "$dir/$p"; done
  } | norm > "$tmp/new"
  if diff "$tmp/old" "$tmp/new" > "$tmp/diff"; then
    echo "no difference ($(wc -l < "$tmp/old" | tr -d ' ') non-blank lines)"
  else
    echo "DIFFERENCE:"; cat "$tmp/diff"
  fi
  echo "sizes:"
  wc -c "$dir"/*.md | sed '$d'
  echo "grep:"
  git grep -n -E '(^|[^a-z0-9-])(goals-and-hardware|boot-path|testing-and-unsafe|privilege-model)\.md'
  ```

- 2026-12-08 done step 1: `privilege-model.md` split into `privilege-model/` (README and 7 parts) and every mention repointed (22 other files). Test first: `verify.sh privilege-model` before the split printed `FAIL: docs/research/privilege-model/README.md missing`. After, on the tree of the step 1 commit (parent `b805db5`): `no difference (275 non-blank lines)`; sizes 3212, 19691, 16322, 12744, 8591, 12921, 22689 bytes for parts 1 to 7, README 2402; `git grep -n -E '(^|[^a-z0-9-])privilege-model\.md'` prints lines only in `docs/chunks/015-split-research-notes/`; `typos docs _typos.toml CHANGELOG.md spikes` clean; `cargo xtask check-docs`: 0 problems. Mentions with several sections in different parts (b-resources §2, §3, §4; f1 §2 to §4; i-cores §2, §3, §4) point at the README.

- 2026-12-08 done step 2: `boot-path.md` split into `boot-path/` (README and 8 parts) and every mention repointed. Test first: `verify.sh boot-path` printed `FAIL: docs/research/boot-path/README.md missing`. After, on the tree of the step 2 commit: `no difference (318 non-blank lines)`; sizes 2529, 20192, 22814, 18275, 11239, 5578, 21303, 7747 bytes for parts 1 to 8, README 3247; `git grep -n -E '(^|[^a-z0-9-])boot-path\.md'` prints lines only in `docs/chunks/015-split-research-notes/`; `typos docs _typos.toml CHANGELOG.md spikes` clean; `cargo xtask check-docs`: 0 problems. The spike README's "§3.6, §3.7 and §6" and b-resources' "the Limine responses table" (no §) point at the README.

- 2026-12-08 done step 3: `testing-and-unsafe.md` split into `testing-and-unsafe/` (README and 5 parts) and every mention repointed. Test first: `verify.sh testing-and-unsafe` printed `FAIL: docs/research/testing-and-unsafe/README.md missing`. After, on the tree of the step 3 commit: `no difference (332 non-blank lines)`; sizes 18161, 14195, 22401, 22116, 17602 bytes for parts 1 to 5, README 2621; `git grep -n -E '(^|[^a-z0-9-])testing-and-unsafe\.md'` prints lines only in `docs/chunks/015-split-research-notes/`; `typos docs _typos.toml CHANGELOG.md spikes` clean; `cargo xtask check-docs`: 0 problems.
- 2026-12-08 decision a closed chunk's line that creates a note ("created (status, provenance, §1 ...)") or names a step's whole Files list points at the folder, since it covers the README too; a line that appends one section points at that part.

- 2026-12-08 done step 4: `goals-and-hardware.md` split into `goals-and-hardware/` (README and 11 parts, as spec §4.1's table) and every mention repointed. Test first: `verify.sh goals-and-hardware` printed `FAIL: docs/research/goals-and-hardware/README.md missing`. After, on the tree of the step 4 commit: `no difference (767 non-blank lines)`; sizes 13518, 26877 (`2-prior-work.md`, the allowed exception), 22587, 22629, 21039, 16648, 16922, 20947, 21502, 9930, 18979 bytes for 1, 2, 3a to 3d, 4a to 4c, 5, 6; README 3286; `git grep -n -E '(^|[^a-z0-9-])goals-and-hardware\.md'` prints lines only in `docs/chunks/015-split-research-notes/`; `typos docs _typos.toml CHANGELOG.md spikes` clean; `cargo xtask check-docs`: 0 problems. The README has a short "How to read it" for §4's three files. Mentions spanning parts point at the README: 014 spec §4 (*Physical names*, *Alike cores*, *Leakage*), §3.3 to §3.5 with §4 *DMA*, `boot-path/8-sources.md` (§1, §3.4), shim-layer's §4 *Interposition* with §5 or §6 and §3.2, §3.3, realities-checklist and toolchain-and-boot §3.2 to §3.4, and every bare §4.

- 2026-12-08 done step 5: the README "Size" paragraph states the no-subsection exception (G.3, goals-and-hardware §2) and that the four notes were split in chunk 015 (#91); `CHANGELOG.md` has a 015 line. Test first: `git grep -n 'follow-up chore' docs/research/README.md` printed line 36; after, it prints nothing. docs-1: `git grep -n -E '25 KB|40 KB' -- docs .claude AGENTS.md CONTRIBUTING.md` outside chunks 014 and 015 prints only `docs/research/README.md:36`, and `git grep -i 'split in a follow-up\|older notes above' -- docs .claude` prints only that line and this chunk's spec. `cargo xtask check-docs`: 0 problems; `typos docs CHANGELOG.md` clean.

- 2026-12-08 done step 6, final evidence (specs-4): `verify.sh` for the four notes on `eb784ad3a5f090c05857e01a79e44b3cfa620fad` (the step 5 commit, the last before this log entry; this entry changes only this file). Every part is under 25 KB except `goals-and-hardware/2-prior-work.md` (26877 bytes, the allowed exception). The grep over all tracked files prints 10 lines, all in this chunk's folder (`log.md` 5, `plan.md` 4, `spec.md` 1). `git ls-files docs/research/<note>.md` prints nothing for the four. `typos` over this chunk's folder and the four new folders is clean. The script can fail on content: deleting the line `### 6.1 The five runs` from `boot-path/6-what-the-spike-showed.md` made it print `DIFFERENCE:` and `< ### 6.1 The five runs` (restored with `git checkout`). Output:

  ```text
  == privilege-model
  no difference (275 non-blank lines)
  sizes:
      3243 docs/research/privilege-model/1-in-plain-words.md
     19815 docs/research/privilege-model/2-x86-64.md
     16375 docs/research/privilege-model/3-aarch64.md
     12766 docs/research/privilege-model/4-riscv64.md
      8662 docs/research/privilege-model/5-what-qemu-runs.md
     12934 docs/research/privilege-model/6-prior-work.md
     22839 docs/research/privilege-model/7-fit-against-the-goals.md
      2402 docs/research/privilege-model/README.md
  == boot-path
  no difference (318 non-blank lines)
  sizes:
      2547 docs/research/boot-path/1-in-plain-words.md
     20221 docs/research/boot-path/2-bootloaders.md
     22814 docs/research/boot-path/3-firmware-handover.md
     18275 docs/research/boot-path/4-targets-and-channel.md
     11239 docs/research/boot-path/5-linker-scripts-and-images.md
      5578 docs/research/boot-path/6-what-the-spike-showed.md
     21303 docs/research/boot-path/7-fit-and-open-items.md
      7754 docs/research/boot-path/8-sources.md
      3262 docs/research/boot-path/README.md
  == testing-and-unsafe
  no difference (332 non-blank lines)
  sizes:
     18187 docs/research/testing-and-unsafe/1-unsafe-practice.md
     14242 docs/research/testing-and-unsafe/2-host-tests-and-tools.md
     22401 docs/research/testing-and-unsafe/3-qemu-boot-tests.md
     22242 docs/research/testing-and-unsafe/4-debugging.md
     17672 docs/research/testing-and-unsafe/5-items-and-fit.md
      2621 docs/research/testing-and-unsafe/README.md
  == goals-and-hardware
  no difference (767 non-blank lines)
  sizes:
     13518 docs/research/goals-and-hardware/1-goals-and-trust.md
     26877 docs/research/goals-and-hardware/2-prior-work.md
     22587 docs/research/goals-and-hardware/3a-labels-and-x86-64.md
     22629 docs/research/goals-and-hardware/3b-aarch64.md
     21039 docs/research/goals-and-hardware/3c-riscv64.md
     16648 docs/research/goals-and-hardware/3d-minimum-cpu.md
     16922 docs/research/goals-and-hardware/4a-multicore-to-interrupts.md
     20947 docs/research/goals-and-hardware/4b-leakage-to-authority.md
     21502 docs/research/goals-and-hardware/4c-failure-to-conflicts.md
      9930 docs/research/goals-and-hardware/5-measuring-and-verifying.md
     18979 docs/research/goals-and-hardware/6-room-to-experiment.md
      3286 docs/research/goals-and-hardware/README.md
  ```

- 2026-12-08 done stage 4: full `cargo xtask ci` on `604cf98` exits 0 (`advisories ok, bans ok, licenses ok, sources ok`; only `license-not-encountered` warnings from `cargo deny`).

- 2026-12-08 done stage 5 simplify: one `builder` (registered agent) read the four READMEs, the part headers and every repointed line; it changed nothing, so there is no simplify commit.
- 2026-12-08 done stage 5 review round 1 (registered agents, in parallel): `review-security` found nothing; `review-spec` raised 1 should-fix and 2 nits, `review-docs` 1 should-fix and 2 nits, `review-code` 1 should-fix and 1 nit. No trial replay: the diff touches no skill and no trial's `**Reads:**`. `review-conditional` n/a: Markdown only, no interface, portability, concurrency or performance content.
- 2026-12-08 surprise (review-spec S1) `b805db5`, the spec-template commit, also deleted `docs/research/privilege-model.md`: step 1's `git rm` was already staged and got swept in, so `check-docs` fails on that one commit. The history is kept (a rewrite needs a force push, and the merge is a squash); recorded in plan §5.
- 2026-12-08 decision triage. The short-title deviation (review-code 1, review-docs 1, review-spec N1; covered: specs-6) is fixed by a plan §5 Deviations entry, not a spec amendment, which would be another approval wait; the pull request asks the maintainer to agree. Nits fixed: ADR 0008's link text is `` `goals-and-hardware/` ``; chunk 014's log line 90 names the folder and then the part, where the rewrite had made it circular; `exokernel-interface/b-resources.md`'s "Limine responses table" points at `boot-path/2-bootloaders.md#21-option-a-limine`, overriding step 2's choice of the README. review-spec N2 (spec §9 Done-when boxes) is for close-out.
- 2026-12-08 lesson? (review-spec) staging by explicit path does not stop an earlier staged `git rm` from being committed: check `git diff --cached --stat` before each commit.
- 2026-12-08 lesson? (review-code) a named table, figure or subsection next to a mention counts as its section when choosing the part to point at.
- 2026-12-08 lesson? (review-docs) a deviation from a template string the spec fixes goes in plan §5 Deviations, not only a log decision; probably a specs-6 recurrence.

- 2026-12-08 done stage 5 review round 2 (fresh registered agents): `review-docs` and `review-code` mark the short-title should-fix fixed by the plan §5 entry; `review-spec` marks S1 and N1 fixed. New: one nit from `review-docs` and `review-code` (the entry's scope: the lowercasing covers all four notes' status lines), fixed by rewording; one should-fix from `review-spec` (the b-resources link to `2-bootloaders.md#21-option-a-limine` goes beyond spec §4.4, which sends a mention without a section to the README; covered: specs-7), fixed by reverting that link to `boot-path/README.md`. Full `cargo xtask ci` on `3576274` exits 0.
- 2026-12-08 decision (review-code, outside the diff) `docs/adr/0008-riscv64-atomics.md:7` links `[G.3]` to `g3-faults-and-blocking.md`, which holds G.4 to G.9; G.3 is in `g2-event-queue.md`. Already so on `main`: a follow-up issue at close-out.

- 2026-12-08 done stage 5 review round 3 (fresh registered `review-spec`): the b-resources should-fix is fixed by `87711cb`; no blocker or should-fix. Two nits, both fixed in this entry: the round 2 scope nit from `review-docs` was marked `covered: specs-6` in its report (so `[lesson_covered]` counts 5: three specs-6 in round 1, one specs-6 and one specs-7 in round 2), and the `lesson?` line above about a named table counting as a section codifies the reverted fix, so it is dropped at compound.

- 2026-12-08 decision stage 6, findings traced. Short-title deviation (should-fix, review-code and review-docs): `none`: stage 4 already says a difference from the plan goes in its Deviations as it happens; it was logged as a decision instead. `b805db5` carrying the staged `git rm` (should-fix, review-spec S1): `none`: the chunk skill's Always already says to check `git status` after adding; it was not done for that commit. The b-resources link past spec §4.4 (should-fix, review-spec round 2): recurred: specs-7, `*Recurred:*` gains 015; its `*Enforced by:*` (`review-spec`) caught it in round 2 before merge, so the enforcement held and is not changed.
- 2026-12-08 decision stage 6, `lesson?` lines. All dropped: `git diff --cached --stat` before a commit (review-spec), covered by the skill's `git status` after adding; a named table counting as a section (review-code), contradicted by spec §4.4 and reverted in `87711cb`; a template deviation goes in plan §5 (review-docs), covered by stage 4's Deviations rule (not specs-6, which is about spec sentences that describe existing documents); a deviation entry stating its scope per part (review-code round 2), and checking stale `lesson?` lines after a revert (review-spec round 3), both narrow and caught by review and by this stage's gate.
- 2026-12-08 done full `cargo xtask ci` on `7a47fa7` (after the last review fix) exits 0 (`advisories ok, bans ok, licenses ok, sources ok`).

- 2026-12-08 done stage 7: follow-up #104 (ADR 0008's G.3 link); full `cargo xtask ci` on `d0ab6c6` exits 0; pull request #105 opened. Token tables from `cargo xtask tokens 015` pasted below as a snapshot.

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 2
security = 1
docs = 2
spec = 3
conditional = 0
sources = 0
trial_replay = 0

[findings.code]
blocker = 0
should_fix = 1
nit = 2

[findings.security]
blocker = 0
should_fix = 0
nit = 0

[findings.docs]
blocker = 0
should_fix = 1
nit = 3

[findings.spec]
blocker = 0
should_fix = 2
nit = 4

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
count = 5
ids = ["specs-6", "specs-7"]

[simplify]
files = 0
lines = 0

[tokens."builder"."claude-sonnet-5-5"]
input = 22
output = 5714
cache_read = 638548
cache_create = 133909

[tokens."lessons-researcher"."claude-haiku-5-5"]
input = 12
output = 3124
cache_read = 63261
cache_create = 24084

[tokens."main"."claude-sonnet-5-5"]
input = 366
output = 108504
cache_read = 17162484
cache_create = 326515

[tokens."review-code"."claude-opus-5-5"]
input = 84
output = 23622
cache_read = 2046500
cache_create = 133946

[tokens."review-docs"."claude-sonnet-5-5"]
input = 56
output = 15647
cache_read = 1365385
cache_create = 108867

[tokens."review-security"."claude-opus-5-5"]
input = 14
output = 3260
cache_read = 152521
cache_create = 35416

[tokens."review-spec"."claude-sonnet-5-5"]
input = 60
output = 16895
cache_read = 899130
cache_create = 111680

[tokens."spec-reader"."claude-opus-5-5"]
input = 24
output = 9311
cache_read = 334572
cache_create = 40798
```
