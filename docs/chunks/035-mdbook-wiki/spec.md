# 035: mdBook project wiki with subsystem overview pages

- **Status:** Accepted (2026-12-24). Amended (2026-12-24): §4.3, R10 and its §8 row, §6 testing (approved by the maintainer). Amended (2026-12-24, approved by the maintainer): §4.3, §4.4, R1, R3, §6 testing, §7, §8 R1 row, §10 (the preprocessor does not fail on a broken diagram). Amended (2026-12-24, approved by the maintainer): §4.3, R10 (versions read from `.crates.toml`, not `cargo install --list`). Amended (2026-12-24, approved by the maintainer): §4.2, §4.4, R3, R5, R6, R11 (the author's rewrite of the book: eight pages, a 1000-word cap, optional headings, a diagram where it helps, the diagram policy). Amended (2026-12-24, approved by the maintainer): §4.1, §4.2, §4.4, R3, R11 (the first pages were hard to follow and plain; the pages are rewritten for a reader learning the design: new page shape, 800-word cap, redrawn diagrams, a theme stylesheet)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (the milestone goal in [roadmap](../../roadmap.md)) · **Depends on:** #207 (merged, chunk 034) · **Decides:** no ADR
- **Issue:** #208, the chunk issue
- **Estimated size:** about 750 changed lines, excluding tests, lockfiles and generated files (about 450 of them book pages and documentation edits, 300 `xtask` code)

## 1. Summary

Nothing in the repository says how the system works now: 35 chunk folders and 94 research files record history and decisions. This chunk adds an mdBook under `book/` with overview pages (1000 words at most), each with a Mermaid diagram where one helps, built by `cargo xtask book` and gated by `cargo xtask ci`. At the end `cargo xtask book` writes `target/book/`, and a broken diagram, a broken link, an over-long page or a missing diagram fails CI.

## 2. Goals and non-goals

Goals:
- A reader finds the current design in the pages of the book, each linking to the ADRs and chunks that govern it.
- The pages stay current: stage 7 requires updating the page of any subsystem a chunk changed.
- Old chunk and research folders say they are history.

Non-goals:
- Publishing the book (GitHub Pages or other). Outward-facing; its own issue when the content is worth hosting.
- Pages for subsystems not built yet (domains, revocation, scheduling). A page is added by the chunk that builds the subsystem.
- Rewriting rustdoc: it stays the API reference. The book links to source and to `cargo doc`, not the other way round.
- Editing the roughly 200 old chunk and research files.
- An explainer or interactive content ([#209](https://github.com/SpencerAWill/rust-os-experiment/issues/209)).

## 3. Guide-level explanation

`cargo xtask book` builds the book and prints the path of `target/book/index.html`; `cargo xtask book --open` is not provided (the sandbox cannot open files). `cargo xtask doctor` reports whether `mdbook` and `mdbook-mermaid-mmdr` are installed at the pinned versions and prints the `cargo install --locked --version` line when not.

A contributor closing out a chunk that changed a subsystem edits that subsystem's page in the same pull request. The page is a description of what is true now, not of what the chunk did: the chunk's spec says what it did.

## 4. Reference-level design

### 4.1 Layout

```
book/book.toml       title, preprocessor mermaid-mmdr, output html
book/README.md       what the book is, the tool pins, how to add a page (the check-docs README for book/)
book/src/SUMMARY.md  the page list
book/src/*.md        the pages listed in `SUMMARY.md` (§4.2)
```

`book/theme/` holds a small stylesheet (`additional-css` in `book.toml`): readable line length and spacing, tables, code, and diagrams scaled to the column. CSS only, no new tool. *(main session's call)* `index.md` is the system overview with the C4 context and container diagrams, drawn as Mermaid `flowchart`s in the C4 style (system boundary, people and external systems, containers with their technology) unless plan step 1 shows the renderer draws `C4Context` and `C4Container` correctly, in which case those. *(main session's call)* Each other page has one diagram of its subsystem. Output is `target/book/`, already untracked.

### 4.2 Pages

Each page is written for a reader who knows Rust but not this system, and teaches the design. A page has this shape, and `book/README.md` states it once (docs-2): a level-1 title; a status line `Status: Living (<date>)`; then, in this order, `## What this is` (two or three sentences: what the subsystem is and why it exists), `## The idea` (the design in plain language, terms defined where they first appear), `## How it works` (a worked example that follows one real thing through the system, with the diagram and, where it exists, real output), `## Terms` (a table of the page's jargon; optional), `## Where it is in the code` (module or crate paths and what each holds; optional), and last `## Governing documents` (a bullet list of links to the ADRs and the chunks that built the subsystem). The first three and the last are required; the two optional headings, when present, keep their place. A page is at most **1000 words** outside code fences, HTML comments, the status line and the `Governing documents` section (a word is a run of non-whitespace characters; headings, table cells and link text count), and has a `mermaid` fence where a diagram helps; every `mermaid` fence starts with a known diagram keyword. Diagram policy (`book/README.md` states it once): plain flowcharts without subgraphs or edge labels, and sequence diagrams; no `stateDiagram-v2` (measured: the renderer drew a label outside the canvas); classes and C4 diagrams are untested on this renderer. A diagram shows a flow, a layering or a sequence, with labels short enough to read at the column width, and the text says what to look at in it. *(main session's call)* The pages and what each covers:

The pages are those listed in `book/src/SUMMARY.md`, at least these five; the author may add more, and a page for a subsystem is added by the chunk that builds it:

| Page | Covers | Governing ADRs |
|---|---|---|
| `index.md` | the system as a whole | 0003, 0004, 0007, 0010 |
| `boot.md` | firmware to core entry on each architecture | 0005 |
| `memory.md` | frame allocator, page tables | 0006, 0007 |
| `privilege.md` | where the core and guests run, and a fault | 0004 |
| `exokernel-interface.md` | capability table, error words, the designed system-call entry | 0007, 0009, 0012 |

Pages added by the rewrite: `crates.md` (layering and `unsafe`), `running.md` (the `cargo xtask` commands and how a boot is checked) and `planned.md` (unbuilt work, each item linked to its GitHub issue and marked as not existing).

### 4.3 Build and tools

`cargo xtask book` runs `mdbook build book`; the `mdbook-mermaid-mmdr` preprocessor replaces each `mermaid` fence with SVG at build time. It does not fail the build: measured in plan step 1 (mdbook 0.5.4, mmdr 0.1.3), a broken fence exits 0, and its source writes `<pre class="mermaid-error">` on a renderer error and exits 0 too. So `xtask book` checks the built HTML itself after `mdbook build`, in a pure function `check_built_page(source, html) -> Vec<String>` of one page: no `class="mermaid-error"`; as many `mermaid-mmdr-svg` blocks as the source has `mermaid` fences; each block holds an `<svg` whose `width` and `height` are both at least 20 and at least one `<text`. Any problem fails `xtask book`, so `xtask ci`. The check cannot tell a wrong diagram from a right one: a fence the renderer draws (`sequenceDiagram` with a dangling arrow) passes, and review-docs reads the diagrams. *(main session's call)* The thresholds come from the measured blank SVG (8 by 8). `mdbook` and the preprocessor are not workspace dependencies, so `cargo deny` does not see them; they are installed by `cargo install --locked --version <pin>` and the pins live in one constant in `xtask`. The command uses `require_tool` like `deny` and `nextest` do, then checks each tool's installed version against its pin (`require_tool` accepts any version). `mdbook` is `mdbook --version`; `mdbook-mermaid-mmdr` has no `--version` (found in plan step 1), so both are read from cargo's install record, `$CARGO_HOME/.crates.toml` (default `~/.cargo/.crates.toml`), whose lines read `"<crate> <version> (<source>)" = [...]`, because `cargo install --list` opens that file for writing and fails with exit 101 in the agent sandbox (measured at step 3); a mismatch fails `xtask book` and so `xtask ci`, with the `cargo install --locked --version` line as its message, and `doctor` shows it as a failure. The version check is a pure function of that line's text, tested with outputs where the pin appears as a prefix of another version (`0.5.1` against `0.5.10`) (xtask-6). *(main session's call)* `Command::Book` is added to the non-quick steps of `ci_steps` after `Doc`.

### 4.4 `check-docs`

A new module `check_docs/book.rs`: for every `book/src/*.md` except `SUMMARY.md`, the word cap (1000) of §4.2; the first non-blank line of each `mermaid` fence starts with a diagram keyword of one list in `check_docs/book.rs` (`flowchart`, `graph`, `sequenceDiagram`, `classDiagram`, `C4Context`, `C4Container`, `C4Component`), because the renderer draws an unknown word (`notadiagram`) instead of rejecting it; each page has the required `##` headings of §4.2 (`What this is`, `The idea`, `How it works`, `Governing documents`) and any optional ones (`Terms`, `Where it is in the code`) in the order of §4.2, with the title and status line first and `Governing documents` last, and no other `##` heading; every such page is listed in `SUMMARY.md` and every entry of `SUMMARY.md` exists. `book/` is added to `REQUIRED_READMES`. The relative-link check already covers every tracked Markdown file, so it covers the pages.

### 4.5 CI

A `book` job in `ci.yml`: checkout, `rustup show`, `rust-cache`, then the two tools with `cargo install --locked --version` (cached by `rust-cache`), then `cargo xtask book`. No new action, so `check-workflows` is unchanged; the job needs `libfontconfig1-dev` if the renderer's build requires it (decided in step 1 of the plan from the actual build error). The job has read-only permissions like its siblings, and the install step has its own `timeout-minutes` and `CARGO_NET_RETRY` (lesson ci-2). The `book` job is **not** added to `requiredChecks` in `infra/github/index.ts` (the maintainer's decision: it needs a rollout, and #202's aggregate check will cover ci.yml), so a red `book` job does not block a merge; `cargo xtask ci` is still the gate the loop runs before review.

### 4.6 Documentation changes

- Close-out includes updating the book page of any subsystem the chunk changed. This is written guidance, not checked by code (there is no path-to-page map): one rule in `docs/workflow.md` (the one copy), a matching step in `.claude/skills/chunk/stages/7-close-out.md` step 2, and a line in the Walkthrough section of `.github/PULL_REQUEST_TEMPLATE.md` ("book page updated, or why not"). *(main session's call)*
- `docs/chunks/README.md`, `docs/research/README.md` and `docs/README.md`: a notice that chunk and research folders are history, not required reading, and that the book is where to start. The root `README.md` links to the book.
- Module `//!` summaries in `kernel::mem`, `kernel::cap`, `kernel::trap`, and the `abi` and `hw` crate roots: each states in at most five lines the module's role and its invariant, and names the book page. A doc link is not used (the book is not rustdoc); the page is named in text.

## 5. Requirements

- **035-R1** `cargo xtask book` MUST build the book to `target/book/` and MUST exit non-zero when the built HTML shows a `mermaid` fence rendered as an error, as a blank or under-sized SVG, or not at all (§4.3).
- **035-R2** `cargo xtask ci` (without `--quick`) MUST run the book build, and the `book` CI job MUST run it.
- **035-R3** `check-docs` MUST fail on a page over 1000 words, a `mermaid` fence that does not start with a known diagram keyword, a page missing from `SUMMARY.md`, a `SUMMARY.md` entry without a file, and a missing `book/README.md`.
- **035-R4** `check-docs` MUST fail on a broken relative link in a page.
- **035-R11** Each page MUST have the sections of §4.2 (the required ones, the optional ones in place), the diagrams MUST be readable in the built HTML (text legible at the column width), and `book/theme/` MUST exist and be referenced from `book.toml`. Checked by review-docs reading the built pages, not by code, except that `check-docs` MUST fail on a page missing a required §4.2 heading or with the headings out of order.
- **035-R5** The pages of §4.2 MUST exist and be listed in `SUMMARY.md`, each with a governing-documents list; the five named pages list the ADRs of the table.
- **035-R6** `index.md` MUST show the system's crate layering as a diagram.
- **035-R7** `docs/workflow.md`, stage 7 step 2 and the pull request template MUST carry the page-update rule of §4.6.
- **035-R8** The two READMEs and `docs/README.md` MUST carry the history notice; the root README MUST link to the book.
- **035-R9** The module and crate `//!` summaries of §4.6 MUST exist and name their page.
- **035-R10** `mdbook` and `mdbook-mermaid-mmdr` MUST be pinned in one place in `xtask` (installed: 0.5.4 and 0.1.3); `xtask book` and `doctor` MUST fail on a missing tool or a version other than the pin, reading both versions from `.crates.toml` (§4.3).

## 6. Cross-cutting concerns

- **`unsafe`:** none; `//!` comments only in the crates.
- **Privilege and trust boundaries:** the preprocessor runs build-time code from crates.io on the contributor's machine and in CI. Pinned versions, `--locked`, read-only CI token. That the build makes no network request is a claim checked in plan step 1 (run once with the network blocked); it is not asserted until then. The pages are `main`-reviewed text; a diagram is data to the renderer.
- **Architecture portability:** n/a, host tooling. The pages describe all three architectures.
- **Concurrency and memory ordering:** n/a.
- **Interfaces and ABI:** none. `xtask book` and the new `check-docs` rules are the interfaces.
- **Goals and scenarios (ADR 0003):** no effect: documentation only.
- **Hardware and specification assumptions:** none. Page claims are checked against the ADRs and the code at write time; a claim not backed by either is not written.
- **Testing level:** host unit tests for `book.rs` (each failure in R3 and a passing set); host unit tests of `check_built_page` (an error block, a missing block, an 8 by 8 SVG, a drawn SVG; each from real preprocessor output saved as a fixture); `cargo xtask book` run on this machine with a blank fence and an unknown-keyword fence to show the failure of R1 and R3.
- **Performance:** n/a. The book build adds seconds, not measured.
- **Documentation:** this chunk is documentation; the book README states the renderer choice.
- **Policy changes:** `ci_steps` gains `Book`; `check-docs` gains the book rules and `book` in `REQUIRED_READMES`; `check-workflows` unchanged (no new action). Both are named here so the stop-and-ask rule is met.

## 7. Alternatives considered

- **`mdbook-mermaid` (client side):** mature and simple, but diagrams draw in the browser, so a broken diagram would not fail the build, which the issue's verification requires. Rejected by the maintainer.
- **Trust the preprocessor to fail:** measured not to (§4.3). Rejected.
- **Mermaid's own parser (`mmdc` or the npm `mermaid` package) as a lint:** the only true syntax check, but it adds Node and, for `mmdc`, a headless browser to the tools. Kept as the fallback if the checks of §4.3 prove too weak.
- **`book/` as `docs/wiki/`:** reuses the existing checks but mixes the current-state view with the decision record. Rejected.
- **An ADR for the tooling:** cheap to reverse (`book/` and one command), so none.
- **A banner in every old file:** 200+ files for the same effect as a banner in the two READMEs. Rejected.
- **taiki-e/install-action for the tools:** unverified that either tool is in its list; `cargo install --locked` needs no new action pin.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | `cargo xtask book` output on this machine; the same run with a blank fence fails (shown in the log); unit tests of `check_built_page` on saved preprocessor output |
| R2 | `ci_steps` unit test; the `book` job green in the pull request |
| R11 | `check-docs` unit tests for the heading order; review-docs reads the built pages and diagrams |
| R3, R4 | unit tests in `check_docs/book.rs` (including the keyword rule) and `links.rs` |
| R5, R6 | `cargo xtask check-docs`; review-spec reads the pages against the ADRs |
| R7, R8 | `cargo xtask check-docs` links; review-docs reads the three places of R7 and the notices of R8 |
| R9 | `cargo doc` without warnings (`cargo xtask doc`); review-docs |
| R10 | unit tests of the version check (prefix case); `cargo xtask doctor` output |

## 9. Done when

- [ ] Every requirement has the evidence in §8.
- [ ] `cargo xtask ci` is green, with the book build included.
- [ ] The five pages read correctly against the ADRs and code (review-spec).
- [ ] The maintainer has answered the comprehension check ([workflow](../../workflow.md#the-loop)).

## 10. Open questions

None. Risk, not a question: plan step 1 installs the two tools and runs the book once. The install writes `~/.cargo`, which the sandbox keeps unwritable (lesson tooling-18), so the maintainer runs `! cargo install --locked --version <pin> mdbook mdbook-mermaid-mmdr` first; a failed install is then reported, not worked around. If the preprocessor rejects the C4 diagrams of §4.2 and cannot draw the flowchart form either, the chunk stops and asks. The other risk came true in plan step 1: the preprocessor renders a broken diagram without failing; §4.3 is amended to check the built HTML (maintainer's choice, option 1).

## 11. Prior art and sources

- [mdBook](https://rust-lang.github.io/mdBook/), [mdbook-mermaid-mmdr](https://adamcavendish.github.io/mdbook-mermaid-mmdr/); tool pins are read from crates.io when the plan is written.
