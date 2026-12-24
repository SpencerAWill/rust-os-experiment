# book/

Status: Living (2026-12-24). The project wiki: short pages on how the system works now, built by `cargo xtask book` into `target/book/`.

## When this applies

- You want the current shape of the system rather than the history of how it was decided.
- You change a subsystem, so a page may need to change with it ([workflow](../docs/workflow.md)).
- You add or edit a page, or the tooling that builds the book.

## Contents

- `README.md`: this file.
- `book.toml`: the book's configuration; the output goes to `target/book/` (untracked).
- `theme/`: `book.css`, added to every page through `additional-css`; it changes layout and spacing only, no default theme file is replaced.
- `src/`: the pages and `SUMMARY.md`, the contents list. A page missing from `SUMMARY.md` fails `check-docs`.

## Page format

A page is a level-1 title, a status line `Status: Living (<date>)`, then these `##` headings, each once, in this order (`Terms` and `Where it is in the code` are optional; the other four are required):

1. `## What this is`: two or three sentences on what the subsystem is and why it exists.
2. `## The idea`: the design in plain language, each term defined where it first appears.
3. `## How it works`: follow one concrete thing through the system (a boot, a fault, a request), with one diagram and the real log lines it produces. Use `###` for sub-headings.
4. `## Terms` (optional): a table of the page's jargon, term and meaning.
5. `## Where it is in the code` (optional): module or crate paths and what each holds.
6. `## Governing documents`: a bullet list of links to the ADRs and the chunks that built the subsystem.

The page is at most **1000 words** outside code fences, HTML comments, the status line and the `Governing documents` section (headings, table cells and link text count). A diagram is optional, where it helps; every `mermaid` fence's first line is a diagram keyword (`flowchart`, `graph`, `sequenceDiagram`, `classDiagram`, `C4Context`, `C4Container`, `C4Component`). `cargo xtask check-docs` enforces the shape, the word cap, each fence's keyword, and the listing in `SUMMARY.md`.

### Links

A link from a page to a file outside `book/src/` (an ADR, a chunk, a source file) is an absolute `https://github.com/.../blob/main/...` URL, because mdBook rewrites a relative `.md` link to `.html`, which does not exist outside the book. `check-docs` does not check these links; a page's links to other pages are relative and are checked.

### Diagrams

The renderer draws each diagram at build time and places labels itself, so keep diagrams within what it lays out cleanly (observed by the book's author on this renderer's SVG output with a geometry script that is not kept): `sequenceDiagram` for a request and its answers, and `flowchart` with about six nodes at most (a guess, not measured), short unquoted labels and no subgraphs. Avoid `stateDiagram-v2`: an edge label was drawn outside the canvas. Wide left-to-right flowcharts shrink the text at column width, so prefer `flowchart TD`.

A page says how the system is now and links to the decision records for why. Where a page and an ADR or the code differ, the ADR and the code win.

## Tools

Both are installed outside the workspace and pinned in `xtask/src/book.rs`; `cargo xtask doctor` checks them:

```sh
cargo install --locked --version 0.5.4 mdbook
cargo install --locked --version 0.1.3 mdbook-mermaid-mmdr
```

Their licences: mdBook is MPL-2.0 and `mdbook-mermaid-mmdr` is MIT OR Apache-2.0. Neither is linked into the workspace, so `cargo deny` does not see them; they are build tools only, and nothing of them ships in the kernel.

`mdbook-mermaid-mmdr` draws each diagram to SVG at build time, so the book needs no JavaScript or network. It does not fail on a broken diagram (measured: a blank or unknown diagram still exits 0), so `xtask book` checks the built HTML: no `mermaid-error` block, as many rendered diagrams as fences, each at least 20 by 20 pixels with text. A diagram that draws but is wrong is found in review.

The rejected alternative is `mdbook-mermaid`, which draws in the browser, so a broken diagram would not show until someone opened the page.
