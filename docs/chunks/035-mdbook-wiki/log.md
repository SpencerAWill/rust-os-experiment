# 035 log: mdBook project wiki

- **Status:** Historical: PR #220 (2026-12-24)

<!-- Append-only. One or two lines per entry, written when it happens, not at the end, with `cargo xtask log <tag> "<text>"`; never read or edit this file directly (docs/workflow.md):
- <date>T<HH:MM>Z <tag> <text>
Tags: done, decision, surprise, dead-end, lesson? (a candidate lesson for stage 6; see docs/lessons/README.md).
A review result is a done line written with `cargo xtask log review <agent> <b>/<s>/<n> ["<text>"]`: `review <agent> <b>/<s>/<n>[: <text>]`, counts of blockers, should-fix and nits. -->
- 2026-12-24T15:35Z decision renderer: mdbook-mermaid-mmdr (build-time SVG), so a broken diagram fails the build; client-side mdbook-mermaid rejected (maintainer chose the recommendation)
- 2026-12-24T15:38Z decision location: book/ at the root (book.toml, src/), output target/book untracked (maintainer chose the recommendation)
- 2026-12-24T15:38Z decision tools: mdbook and mdbook-mermaid-mmdr installed by pinned cargo install, outside the workspace (not under cargo deny); xtask book uses require_tool; doctor checks versions; CI installs with cargo install --locked --version behind a cache (maintainer chose the recommendation)
- 2026-12-24T15:39Z decision no ADR for the tooling choice; choice and rejected alternative go in spec section 7 and book/README.md (maintainer chose the recommendation)
- 2026-12-24T15:40Z decision history: banner in docs/chunks/README.md, docs/research/README.md and docs/README.md only; no per-file edits (maintainer chose the recommendation)
- 2026-12-24T15:41Z done lessons: xtask/** .github/workflows/** docs/** book/** crates/*/src/** .claude/skills/chunk/** -> ci-2, docs-2, docs-9, specs-6, specs-10, specs-11, tooling-18, tooling-20, xtask-1, xtask-2, xtask-6
- 2026-12-24T15:41Z decision tier: full, the diff touches xtask/ and .github/workflows/ (workflow light-chunk condition 1 fails)
- 2026-12-24T15:42Z decision grill: required check = no, #202 aggregate covers it (maintainer chose the recommendation); main-session calls: C4 as flowcharts unless C4 syntax renders; page format and word-count rules; version check fails xtask book and doctor; page-update rule is guidance in workflow.md, stage 7 step 2 and the PR template; no-network claim checked in plan step 1; maintainer runs the install with !
- 2026-12-24T16:03Z decision spec approved by the maintainer (2026-12-24); the comprehension questions were not answered in the reply
- 2026-12-24T16:04Z done plan written: 11 steps; lessons ci-2 docs-2 docs-9 specs-6 specs-10 specs-11 tooling-18 tooling-20 xtask-1 xtask-2 xtask-6 followed
- 2026-12-24T16:06Z surprise mdbook 0.5.4 and mdbook-mermaid-mmdr 0.1.3 installed by the maintainer; mmdr has no --version (clap with only 'supports' and 'help'), so spec 4.3 / R10's per-tool --version check cannot hold for it; 'cargo install --list' printed no mdbook line inside the sandbox (not yet checked outside)
- 2026-12-24T16:06Z decision spec amended (maintainer chose the recommendation): versions of both tools read from 'cargo install --list'; pins mdbook 0.5.4, mdbook-mermaid-mmdr 0.1.3; plan steps 1 to 3 updated
- 2026-12-24T16:07Z surprise step 1 (a043d14, mdbook 0.5.4, mmdr 0.1.3): valid flowchart, flowchart with subgraph, C4Context and C4Container all build and render SVG with text (exit 0); but broken fences ('flowchart TD / A[Core --> B', 'sequenceDiagram / A->>', 'notadiagram', empty) also exit 0 and emit a blank or placeholder SVG, so R1 (a broken diagram fails the build) does not hold; spec 10 says stop and ask. Network-blocked run (e) and fontconfig not yet done.
- 2026-12-24T16:12Z decision spec amended (maintainer chose option 1): xtask book checks the built HTML (mermaid-error, block count, SVG size and text) and check-docs requires a known diagram keyword; plan steps 1, 2, 4, 11 updated
- 2026-12-24T16:12Z done step 1 (0e0ab5d, mdbook 0.5.4, mmdr 0.1.3): (a) flowchart, (b) flowchart with subgraph, (c) C4Context and C4Container build and draw (exit 0); (d) blank fence (8x8 SVG) and unknown keyword 'notadiagram' (165x160 SVG) exit 0, so check_built_page and the keyword rule are needed (spec 4.3 amended); (e) build with proxy env unset exit 0, no sandbox violation reported (the sandbox filters egress, so no request left to a blocked host; not a packet capture, the no-network claim stays 'observed, not proven'); mmdr has no --version, versions read from 'cargo install --list'; fontconfig: install errors were seen by the maintainer at install, not reproduced here, so CI decides whether libfontconfig1-dev is needed; fixtures saved in the scratchpad (drawn, blank, unknown)
- 2026-12-24T16:15Z done step 2: xtask/src/book.rs (installed_version, version_matches, check_built_page, run), Command::Book after Doc in ci_steps, README rows, fixtures in xtask/src/book/fixtures/; tests, clippy, fmt green
- 2026-12-24T16:15Z surprise check_built_page tests: one fixture per page holds one diagram, so the two-fence case is made by changing the source, not the HTML; error.html is hand-made
- 2026-12-24T16:15Z lesson? clippy -D warnings on test code rejects assert!(!x.is_empty()) and contains("8"); write assert on the content instead
- 2026-12-24T16:17Z done 035 step 3: doctor check book-tools (check_book_tools, last in checks) reads cargo install --list via Runner; 4 tests; README row updated
- 2026-12-24T16:17Z surprise doctor tests: book-tools placed last (after reference-library); spec 4.3 gives no order for it
- 2026-12-24T16:19Z decision spec 4.3 and R10 amended (maintainer chose the recommendation): versions read from .crates.toml, because 'cargo install --list' exits 101 in the sandbox (opens the file for writing); steps 2 and 3 fixed by a builder
- 2026-12-24T16:21Z decision 035 step 3 rework: versions read from CARGO_HOME/.crates.toml (book::read_crates_toml), since cargo install --list exits 101 in the sandbox; installed_version parses the toml entry lines; check_book_tools takes the file read as a Result
- 2026-12-24T16:25Z done step 4: check_docs/book.rs (word cap 350, mermaid fence, keyword list, SUMMARY.md both ways), REQUIRED_READMES gains book (16); tests green, check-docs shows only missing book/README.md
- 2026-12-24T16:25Z surprise word count per spec counts heading marks (## is a word, as in summary.rs); the Governing documents heading line itself is excluded with its section
- 2026-12-24T16:28Z done book check: size() reads width/height else viewbox/viewBox last two numbers; c4.html fixture + 4 tests (c4 passes, 100%/8x8 fails, no size fails, viewBox camel)
- 2026-12-24T16:29Z done step 5: book/ skeleton and index.md (C4 context and container) build; cargo xtask book exit 0 and target/book/index.html exists; check-docs 0 problems
- 2026-12-24T16:29Z done step 6: boot.md and memory.md written; claims checked against crates/kernel-image entry.rs and boot.rs, crates/kernel/src/mem, chunk 033 summary; cargo xtask book exit 0, check-docs 0 problems
- 2026-12-24T16:30Z done step 7: privilege.md and exokernel-interface.md written; claims checked against ADR 0004, abi error words, kernel::cap MAX_DEPTH 8, hw trap-vector installs; cargo xtask book exit 0, check-docs 0 problems
- 2026-12-24T16:30Z done step 8: book job added to ci.yml (pinned actions, cargo install --locked per tool with CARGO_NET_RETRY and step timeouts; no libfontconfig1-dev, not reproduced locally; CI decides); check-workflows ok
- 2026-12-24T16:30Z decision step 9: the sandbox denied writing .claude/skills/chunk/stages/7-close-out.md (Operation not permitted); not worked around. Maintainer applies it: ! python3 /private/tmp/claude-501/s/010953887040/scratchpad/apply-close-out.py (from the repo root), then commit it. All other step 9 files done.
- 2026-12-24T16:32Z done step 10: //! summaries in mem, cap, trap, abi, hw name their book page; grep -c book 0 before, >=1 after; cargo xtask doc and check-unsafe exit clean
- 2026-12-24T16:32Z done step 11 (R1) at 1f9f007: blank fence (flowchart TD / A[unclosed --> B) added to memory.md: cargo xtask book exit 1, 'memory.md: block 2 is Some(8.0) by Some(8.0) pixels (a drawn diagram is at least 20 each way)', 'memory.md: block 2 has no <text', 'xtask: 2 problem(s) in the built book'
- 2026-12-24T16:32Z done step 11 (R1) at 1f9f007: fence 'notadiagram' added to memory.md: cargo xtask check-docs exit 1, 'book/src/memory.md:30: the mermaid fence starts with notadiagram, not a diagram keyword (...)', 'xtask: check-docs: 1 problem'
- 2026-12-24T16:32Z done step 11 (R1) at 1f9f007: both edits reverted with git checkout; cargo xtask book exit 0; git status clean of book/
- 2026-12-24T16:55Z done step 9 completed: maintainer applied the 7-close-out.md edit; check-docs 0 problems
- 2026-12-24T17:02Z done simplify: collapsed the four-arm Line construction in doctor::check_book_tools into one (status, detail) match
- 2026-12-24T17:02Z decision review paused before reviewers: maintainer found the book pages poor (hard to understand, look bad); chose audience 'learn the design' and to amend spec 4.2 and rewrite pages before review. Simplify pass committed (one change, doctor.rs)
- 2026-12-24T17:05Z decision spec amended for the page rewrite (maintainer approved: new page shape, 800-word cap, theme CSS, R11); plan steps 12 to 17 added. Read other Rust books (rustc-dev-guide, embedded book, Tock) for structure lessons: define terms at first use with the reason, walk stage by stage, map stages to code, no TODO links, additional-css over replacing theme files
- 2026-12-24T17:07Z done step 12: check_docs/book.rs checks title, status line and the six ## headings in order (MAX_WORDS 800); tests failed first (6 of 20), READMEs updated; quick ci green; check-docs fails only on old book pages as expected
- 2026-12-24T17:08Z decision steps 12 to 16 done; commit grouping is off: 55c1ca2 holds the check-docs change and the index, boot, privilege, memory and interface rewrites together (a git add of staged pages preceded the commit); f1893d5 and the next commit hold only follow-ups. Not rewritten, local history
- 2026-12-24T17:08Z done step 17: no renderer to view images in the sandbox; built HTML checked (all diagrams drawn, widths 354 to 861 px, css linked). Maintainer to open target/book/index.html
- 2026-12-24T17:25Z decision book rewritten by an independent author agent: 8 pages (crates, running, planned added), plain mmdr diagrams checked by a geometry script, css rewritten; draft spec amendment in the scratchpad book-amendment.md awaits the maintainer; unverified claims listed by the author (triple fault on x86_64, CI marker behaviour, mm: lines)
- 2026-12-24T17:36Z done step 18: check-docs book rules relaxed (1000 words, optional Terms/Where headings, no diagram required, stateDiagram-v2 dropped); book/README.md and xtask/README.md aligned; 5 tests failed first, then pass; check-docs 0 problems
- 2026-12-24T17:40Z decision review round 1 docs fixes: review-docs (0/5/7) and review-spec findings fixed by the main session: stale five-pages text, R5 ADR lists, unsafe overclaim, unmeasured diagram claims reworded, spec 4.1 aligned to 4.2; not fixed: crates.md/running.md/index.md diagram duplication nit
- 2026-12-24T17:42Z decision review-code finding 2 (links from pages to ADRs/sources were broken in the built book: mdbook rewrites .md to .html) fixed by absolute GitHub blob/main URLs in all 40 such links; tradeoff: check-docs does not check them, stated in book/README Links; finding 3 fixed in workflow.md (stage 7 step 2); findings 1,4,5,6 (xtask) sent to a builder
- 2026-12-24T17:44Z done review fix round: shared fence scanner (fence_open/fence_closes/mermaid_fences in check_docs/book.rs) used by scan and check_built_page; list-item fences checked; error.html wrapped in mermaid-mmdr-svg div; book added to missing-command help
- 2026-12-24T17:52Z done review review-security 0/0/1: round 1: mdBook MPL-2.0 licence unnamed; fixed in db7d655. round 2 (4a5f3c7^..f582022): clean on security/licence/provenance; its should-fix (mermaid_fences ignores HTML comments) was a code finding, fixed in 075326a.
- 2026-12-24T17:52Z done review review-docs 0/5/7: round 1: overclaims, stale five-pages text, summary drift, unmeasured diagram claims, spec 4.1 vs 4.2; fixed in 4a5f3c7 except a duplicated-diagram nit (running.md vs index.md, not fixed). round 2: all fixed; 3 nits (spec acceptance box, summary list, workflow step ref) fixed in 45f95ee.
- 2026-12-24T17:52Z done review review-spec 0/0/3: round 1: R5 ADR gaps, stale counts, incomplete Deviations, step 17 unticked, R1 evidence on pre-rewrite tree; fixed except R1 re-run. round 2: no blocker; absolute-URL link policy and fence rules not in spec, Deviations cover them (maintainer to be told at merge go-ahead).
- 2026-12-24T17:52Z done review review-code 0/3/5: round 1: list-item fence bypass, broken built-book links, workflow step ref, three fence parsers, hand-made error.html fixture, help text; fixed in f9c21bf, f582022. round 2: 0/1/1 comment-stripping and container markers; fixed in 075326a; round 3 pending.
- 2026-12-24T17:52Z done review trial-replay 0/0/0: round 2 at f582022: chore-lane, light-tier (17 closed), next (G1 closed, G2 G3 open), review-replay and grill draft-spec (G1-G4 open), triage inbox (G8 closed, G1-G7 open); no new gaps in light-tier, next, draft-spec, inbox.
- 2026-12-24T17:52Z decision R1 re-run on the final tree (075326a): a mermaid fence starting 'notadiagram' fails check-docs (1 problem, crates.md:58); an empty mermaid fence fails cargo xtask book (2 problems: 8x8 pixels, no <text). Page restored.
- 2026-12-24T17:56Z decision Fence scanner: after two fix rounds on a hand-written CommonMark imitation (075326a added container-marker stripping, which two reviewers found regressive: a marker line inside a fence closed it, and blockquoted diagrams failed the keyword check), removed strip_markers; fence_open/fence_closes are back to f582022 behaviour. Kept uncomment (HTML comments) and the backtick-in-info rule. Remaining divergences from pulldown-cmark (fence on a marker line, mid-line <!--, tab after marker) all fail closed and are documented on mermaid_fences.
- 2026-12-24T17:56Z decision Deleted a_fence_after_a_container_marker_is_seen (tested only marker openers); added a_marker_line_inside_a_fence_is_code_not_a_close, seen failing first (left 0, right 1).
- 2026-12-24T17:56Z done review review-code 0/2/2: round 3 on 075326a: fence_closes strips markers so a marker line inside a fence closes it; blockquoted diagram content lines fail the keyword check; marker-close untested; mid-line <!-- and tab-after-marker differ from pulldown-cmark. Fixed by removing strip_markers (next commit); the nits are documented fail-closed divergences.
- 2026-12-24T17:56Z done review review-security 0/2/1: round 3 on 075326a: same fence_closes regression and blockquote keyword finding as review-code, plus an untested marker close; no security, licence or provenance issue. Fixed with review-code's.
- 2026-12-24T17:56Z lesson? A hand-written scanner imitating a CommonMark parser must be tested against that parser (pulldown-cmark as a dev-dependency, same Options, a table of cases); hand-picked expectations missed a divergence in each of three rounds. Follow-up issue: needs a new dev-dependency, so the maintainer decides.
- 2026-12-24T17:58Z done review review-code 0/0/1: final on 08ab4e5: removal complete, regression test not vacuous (fails against 075326a), documented divergences true; nit: the tab bullet is redundant; fixed.
- 2026-12-24T17:58Z done review review-security 0/0/1: final on 08ab4e5: no security, licence or provenance issue; nit: the doc comment said every divergence fails closed, but two can cancel out; reworded.
- 2026-12-24T17:59Z done review review-spec 0/4/2: round 1, corrected count (the 0/0/3 line above was entered before the report was recounted and is superseded): R5 ADR gaps, stale five-pages text, incomplete Deviations, step 17 and R1 evidence on the pre-rewrite tree (should-fix); workflow step reference, layering diagram (nit).
- 2026-12-24T17:59Z done review review-spec 0/1/3: round 2: no blocker; should-fix: the absolute-URL link policy is in the plan Deviations but not the spec (left for the maintainer's agreement at the merge go-ahead); nits: Status line hard to follow, fence rules not in the spec, Governing-documents wording.
- 2026-12-24T17:59Z done review review-code 0/1/1: round 2: mermaid_fences ignores HTML comments (should-fix, fixed in 075326a); fence opened after a list or quote marker not seen (nit, ended as a documented fail-closed divergence).
- 2026-12-24T17:59Z done review review-security 0/1/1: round 2: same comment finding as review-code (should-fix, fixed in 075326a); a backtick line with a backtick in its info string is not a fence (nit, fixed).
- 2026-12-24T17:59Z done review review-docs 0/0/3: round 2: all round 1 findings fixed; 3 nits (spec acceptance box, summary list, workflow step reference) fixed in 45f95ee.
- 2026-12-24T17:59Z done review trial-replay 0/3/0: round 1 at 4b934e8: new gaps review-replay G16 and G17 and grill draft-spec G5, each should-fix, not yet appended to the trial files (the sandbox denies edits under .claude/skills; for the maintainer).
- 2026-12-24T17:59Z decision Review triage: all blocker and should-fix findings of review-code, review-security and review-docs fixed. Not fixed: review-spec round 2 should-fix (link policy and fence rules not in the spec; the plan Deviations and book/README.md state them; the maintainer to agree or amend at the merge go-ahead); trial gaps review-replay G16, G17 and grill G5 not yet appended to the trial files (the sandbox denies edits under .claude/skills; for the maintainer); nit: running.md repeats a diagram of index.md.
- 2026-12-24T18:00Z decision recurred: xtask-6: the fence scanner imitating pulldown-cmark (code list-item bypass; round 2 and 3 should-fix; security round 2 and 3); added 035 to *Recurred:*, sharpened the wording with the imitate-a-parser point, refreshed *Confirmed:*, commented on follow-up #54.
- 2026-12-24T18:00Z decision recurred: docs-9: stale 'five pages' wording after the book grew to eight pages (review-docs, review-spec should-fix; review-docs round 2 nits); added 035.
- 2026-12-24T18:00Z decision recurred: specs-6: spec and page claims about existing code or docs that were wrong (the 'one unsafe' overclaim, unmeasured diagram claims, spec 4.1 against 4.2, the page-claim fixes); added 035.
- 2026-12-24T18:00Z decision recurred: specs-10: the hand-made error.html fixture was passed off as real preprocessor output (review-code should-fix, round 1 nit 5); added 035.
- 2026-12-24T18:00Z decision recurred: specs-11: R1's failure evidence was taken on a pre-rewrite tree and plan step 17 was left unticked (review-spec); added 035.
- 2026-12-24T18:00Z decision recurred: tooling-20: docs/workflow.md pointed at the wrong stage 7 step (review-code should-fix 3, review-docs round 2 nit); added 035 and a *Not enforced:* reason because it now has two entries.
- 2026-12-24T18:00Z decision none: review-code should-fix 2 (relative links out of book/src break in the built book): the rule is now in book/README.md 'Links'; a check for it is a new xtask check and a stop-and-ask, left to the maintainer.
- 2026-12-24T18:00Z decision none: review-spec should-fix R5 ADR lists missed on two pages: a check reading the spec table against Governing documents would be a new xtask check (stop-and-ask); the reviewer says it is only worth it if it recurs.
- 2026-12-24T18:00Z decision none: review-spec round 1 should-fix incomplete plan Deviations, round 2 should-fix link policy not in the spec: specs-7 covers these and its Enforced by review-spec caught them (the enforcement worked).
- 2026-12-24T18:00Z decision none: review-security round 1 nit MPL-2.0 licence unnamed: cargo-install build tools get no cargo deny check; the licences are now named in book/README.md. No lesson: it applies to the next added build tool only.
- 2026-12-24T18:00Z decision dropped: lesson? 'clippy -D warnings rejects assert!(!x.is_empty()) and contains("8") in test code': clippy prints the lint and its fix when CI fails, so it costs one run, not a miss.
- 2026-12-24T18:00Z decision lesson? line 'a hand-written scanner imitating a CommonMark parser must be tested against that parser' went to xtask-6 (edited, recurred), not a new lesson.
- 2026-12-24T18:01Z decision none: the three trial gaps (review-replay G16 and G17, grill G5) are the trial-replay findings; they are traced by recording them as gaps, which the sandbox blocks for me; for the maintainer.
- 2026-12-24T18:02Z decision Trial gaps recorded: grill draft-spec G5 (#217), review-replay G16 (#218) and G17 (#219), all open with Inbox follow-up issues; the maintainer agrees at the merge go-ahead to leave them unfixed (stage 5 step 3). Other still-open gaps were already recorded.
- 2026-12-24T18:19Z decision comprehension (merge): three questions asked (why the fence count is needed, which way a list-marker fence fails, why links out of book/src are absolute); the maintainer replied "approve" without answers, which gives the go-ahead and agrees to leave the listed unfixed items (spec link-policy amendment, trial gaps #217 #218 #219, duplicated diagram nit, scanner divergences).

## Metrics

<!-- Filled in stage 5 (rounds and counts, as each review reports) and checked in stage 7. Keep this section last: new log entries go above this heading. A key that is absent means not recorded; never guess one. Counts are distinct findings raised, summed over all rounds of that reviewer kind. `lesson_covered` counts findings an existing lesson already covered (the Recurrence definition in docs/lessons/README.md), with the lesson IDs the reviewers named as `covered: <lesson-id>`. `[simplify]` is the size of the simplify commit (0 when it changed nothing). The optional `[tokens."<role>"."<model>"]` tables come from `cargo xtask tokens <NNN>` (xtask/README.md), pasted at close-out. -->

```toml
[rounds]
code = 4
security = 4
docs = 2
spec = 2
conditional = 0
sources = 0
trial_replay = 2

[findings.code]
blocker = 0
should_fix = 6
nit = 9

[findings.security]
blocker = 0
should_fix = 3
nit = 4

[findings.docs]
blocker = 0
should_fix = 5
nit = 10

[findings.spec]
blocker = 0
should_fix = 5
nit = 5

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
should_fix = 3
nit = 0

[lesson_covered]
count = 0
ids = ["docs-9", "specs-6", "specs-10", "specs-11", "tooling-20", "xtask-6"]

[simplify]
files = 2
lines = 32

[tokens."builder"."claude-sonnet-5-5"]
input = 246
output = 78131
cache_read = 5104022
cache_create = 521885

[tokens."general-purpose"."claude-sonnet-5-5"]
input = 94
output = 40623
cache_read = 4623471
cache_create = 241749

[tokens."main"."claude-sonnet-5-5"]
input = 734
output = 185982
cache_read = 37503469
cache_create = 815541

[tokens."review-code"."claude-opus-5-5"]
input = 178
output = 59982
cache_read = 4218441
cache_create = 242730

[tokens."review-docs"."claude-sonnet-5-5"]
input = 70
output = 17847
cache_read = 1642490
cache_create = 123893

[tokens."review-security"."claude-opus-5-5"]
input = 78
output = 25161
cache_read = 969688
cache_create = 149979

[tokens."review-spec"."claude-sonnet-5-5"]
input = 22
output = 8677
cache_read = 286362
cache_create = 83624

[tokens."spec-reader"."claude-opus-5-5"]
input = 14
output = 5452
cache_read = 136369
cache_create = 35623

[tokens."trial-replay"."claude-opus-5-5"]
input = 106
output = 50790
cache_read = 1066588
cache_create = 366434

[tokens."web-fetch"."claude-haiku-5-5"]
input = 6
output = 5236
cache_read = 31433
cache_create = 28335
```
