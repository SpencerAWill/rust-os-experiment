# book/

Status: Living (2026-12-24). The project wiki: five short pages on how the system works now, built by `cargo xtask book` into `target/book/`.

## When this applies

- You want the current shape of the system rather than the history of how it was decided.
- You change a subsystem, so a page may need to change with it ([workflow](../docs/workflow.md)).
- You add or edit a page, or the tooling that builds the book.

## Contents

- `README.md`: this file.
- `book.toml`: the book's configuration; the output goes to `target/book/` (untracked).
- `src/`: the pages and `SUMMARY.md`, the contents list. A page missing from `SUMMARY.md` fails `check-docs`.

## Page format

A page is a level-1 title, a status line `Status: Living (<date>)`, a `## Governing documents` section (a bullet list of links to the ADRs and the chunks that built the subsystem), then the description. The description is at most **350 words** outside code fences, HTML comments, the status line and the `Governing documents` section (headings and link text count). Each page has at least one `mermaid` fence whose first line is a diagram keyword (`flowchart`, `graph`, `sequenceDiagram`, `stateDiagram-v2`, `classDiagram`, `C4Context`, `C4Container`, `C4Component`). `cargo xtask check-docs` enforces the word cap, the fence and its keyword, and the listing in `SUMMARY.md`.

A page says how the system is now and links to the decision records for why. Where a page and an ADR or the code differ, the ADR and the code win.

## Tools

Both are installed outside the workspace and pinned in `xtask/src/book.rs`; `cargo xtask doctor` checks them:

```sh
cargo install --locked --version 0.5.4 mdbook
cargo install --locked --version 0.1.3 mdbook-mermaid-mmdr
```

`mdbook-mermaid-mmdr` draws each diagram to SVG at build time, so the book needs no JavaScript or network. It does not fail on a broken diagram (measured: a blank or unknown diagram still exits 0), so `xtask book` checks the built HTML: no `mermaid-error` block, as many rendered diagrams as fences, each at least 20 by 20 pixels with text. A diagram that draws but is wrong is found in review.

The rejected alternative is `mdbook-mermaid`, which draws in the browser, so a broken diagram would not show until someone opened the page.
