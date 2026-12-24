//! The book's pages (chunk 035 spec §4.2, §4.4): each `book/src/*.md` except `SUMMARY.md` has at
//! most `MAX_WORDS` words, a title and status line, the `##` headings of `HEADINGS` in order (the
//! `OPTIONAL` ones may be absent), every `mermaid` fence starting with a known diagram keyword (a page
//! needs none), and a line in `SUMMARY.md`; each `SUMMARY.md` entry names a file that exists.

use std::collections::{BTreeMap, BTreeSet};

use super::Problem;

/// The most words a page has outside code fences, HTML comments, the status line and the
/// `Governing documents` section; headings and link text count.
const MAX_WORDS: usize = 1000;

/// The diagram keywords a `mermaid` fence may start with. The renderer draws an unknown word
/// instead of rejecting it, so this list is the only gate (spec §4.4).
const DIAGRAM_KEYWORDS: [&str; 7] = [
    "flowchart",
    "graph",
    "sequenceDiagram",
    "classDiagram",
    "C4Context",
    "C4Container",
    "C4Component",
];

const SRC: &str = "book/src/";
const SUMMARY: &str = "book/src/SUMMARY.md";
const GOVERNING: &str = "## Governing documents";

/// The `##` headings a page has, each once, in this order, after the title and the status
/// line (spec §4.2). The last is `GOVERNING`; those in `OPTIONAL` may be absent.
const HEADINGS: [&str; 6] = [
    "## What this is",
    "## The idea",
    "## How it works",
    "## Terms",
    "## Where it is in the code",
    GOVERNING,
];

const OPTIONAL: [&str; 2] = ["## Terms", "## Where it is in the code"];

/// Every problem with the book's pages in the tree `files`, whose Markdown contents are `texts`.
/// Does nothing when the tree has no `book/src/`.
pub(super) fn check(files: &BTreeSet<String>, texts: &BTreeMap<String, String>) -> Vec<Problem> {
    let pages: Vec<&String> = files.iter().filter(|p| is_page(p)).collect();
    let mut problems = Vec::new();
    let entries = texts.get(SUMMARY).map(|t| summary_entries(t));
    for page in &pages {
        let name = &page[SRC.len()..];
        if entries
            .as_ref()
            .is_none_or(|e| !e.iter().any(|(_, target)| target == name))
        {
            problems.push(Problem::new(
                page,
                None,
                &format!("the page is not listed in `{SUMMARY}`; add a line `- [Title]({name})`"),
            ));
        }
        // An unreadable page is reported where the files are read.
        if let Some(text) = texts.get(*page) {
            problems.extend(check_text(page, text));
        }
    }
    for (line, target) in entries.unwrap_or_default() {
        if !files.contains(&format!("{SRC}{target}")) {
            problems.push(Problem::new(
                SUMMARY,
                Some(line),
                &format!("the entry `{target}` has no file `{SRC}{target}`; create it or remove the entry"),
            ));
        }
    }
    problems
}

/// A page: a Markdown file directly in `book/src/`, other than `SUMMARY.md`.
fn is_page(path: &str) -> bool {
    path.strip_prefix(SRC)
        .is_some_and(|rest| !rest.contains('/') && super::is_markdown(rest) && rest != "SUMMARY.md")
}

/// The `(line, target)` of each link in `SUMMARY.md` that names a local file: anchors and a
/// leading `./` are cut; empty (draft) targets, URLs and bare anchors are skipped.
fn summary_entries(text: &str) -> Vec<(usize, String)> {
    let mut out = Vec::new();
    for (i, line) in text.lines().enumerate() {
        let mut rest = line;
        while let Some(at) = rest.find("](") {
            rest = &rest[at + 2..];
            let Some(end) = rest.find(')') else { break };
            let target = rest[..end].trim();
            rest = &rest[end..];
            let target = target.split('#').next().unwrap_or("");
            let target = target.strip_prefix("./").unwrap_or(target);
            if target.is_empty() || target.contains("://") {
                continue;
            }
            out.push((i + 1, target.to_string()));
        }
    }
    out
}

/// The problems with one page's text, reported on `path`.
fn check_text(path: &str, text: &str) -> Vec<Problem> {
    let scan = scan(text);
    let mut problems = Vec::new();
    if scan.words > MAX_WORDS {
        problems.push(Problem::new(
            path,
            None,
            &format!(
                "{} words outside code fences, comments, the status line and `{GOVERNING}`; the limit is {MAX_WORDS}, so cut {} words",
                scan.words,
                scan.words - MAX_WORDS
            ),
        ));
    }
    problems.extend(shape_problems(path, &scan));
    for (line, first) in scan.bad_diagrams {
        let shown = first.as_deref().unwrap_or("(an empty fence)");
        problems.push(Problem::new(
            path,
            Some(line),
            &format!(
                "the `mermaid` fence starts with `{shown}`, not a diagram keyword ({}); the renderer would draw it as text",
                DIAGRAM_KEYWORDS.join(", ")
            ),
        ));
    }
    problems
}

/// The problems with the title, the status line and the `##` headings of one scanned page.
fn shape_problems(path: &str, scan: &Scan) -> Vec<Problem> {
    let mut out = Vec::new();
    let mut add = |line: Option<usize>, msg: String| out.push(Problem::new(path, line, &msg));
    match scan.first_lines.first() {
        Some((_, t)) if t.starts_with("# ") => match scan.first_lines.get(1) {
            Some((_, t)) if t.starts_with("Status: Living (") => {}
            other => add(
                other.map(|(n, _)| *n),
                "the line after the title must be the status line `Status: Living (<date>)`"
                    .to_string(),
            ),
        },
        other => add(
            other.map(|(n, _)| *n),
            "the page must start with a level-1 title (`# Title`)".to_string(),
        ),
    }
    let mut last_at: Option<usize> = None;
    for want in HEADINGS {
        let found: Vec<usize> = scan
            .headings
            .iter()
            .filter(|(_, h)| h == want)
            .map(|(n, _)| *n)
            .collect();
        match found.as_slice() {
            [] if OPTIONAL.contains(&want) => {}
            [] => add(
                None,
                format!(
                    "missing the heading `{want}`; the page has the headings {} in this order",
                    HEADINGS.map(|h| format!("`{h}`")).join(", ")
                ),
            ),
            [first, rest @ ..] => {
                if !rest.is_empty() {
                    add(
                        Some(rest[0]),
                        format!("`{want}` appears twice; it must appear once"),
                    );
                }
                if let Some(prev) = last_at
                    && *first < prev
                {
                    let msg = if want == GOVERNING {
                        format!("`{GOVERNING}` must be the last `##` heading")
                    } else {
                        format!(
                            "`{want}` is out of order; the order is {}",
                            HEADINGS.map(|h| format!("`{h}`")).join(", ")
                        )
                    };
                    add(Some(*first), msg);
                } else {
                    last_at = Some(*first);
                }
            }
        }
    }
    for (n, h) in &scan.headings {
        if !HEADINGS.contains(&h.as_str()) {
            add(
                Some(*n),
                format!(
                    "`{h}` is not one of the page's headings; use `###` for a sub-heading, or put the text under one of the page's headings"
                ),
            );
        }
    }
    out
}

/// `line` without leading indent and container markers (`- `, `* `, `+ `, `N. `, `N) `, `> `,
/// repeatable), so a fence opened on the same line as a marker is seen.
fn strip_markers(line: &str) -> &str {
    let mut t = line.trim_start();
    loop {
        let digits = t.chars().take_while(char::is_ascii_digit).count();
        let rest = if let Some(r) = t.strip_prefix('>') {
            r
        } else if let Some(r) = ["- ", "* ", "+ "].iter().find_map(|m| t.strip_prefix(m)) {
            r
        } else if (1..=9).contains(&digits)
            && matches!(t[digits..].chars().next(), Some('.' | ')'))
            && t[digits + 1..].starts_with(' ')
        {
            &t[digits + 1..]
        } else {
            return t;
        };
        t = rest.trim_start();
    }
}

/// The opening of a fenced code block on `line`: its character, its length, and whether the info
/// string is exactly `mermaid` (what the preprocessor renders). Any indent counts, so a fence in a
/// list item is seen; a false positive in indented code only fails closed. A backtick line whose
/// info string has a backtick is inline code.
fn fence_open(line: &str) -> Option<(char, usize, bool)> {
    let t = strip_markers(line);
    let ch = t.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let len = t.chars().take_while(|&c| c == ch).count();
    let info = &t[len..];
    (len >= 3 && !(ch == '`' && info.contains('`'))).then(|| (ch, len, info.trim() == "mermaid"))
}

/// Whether `line` closes a fence of `ch` and `len` or more.
fn fence_closes(line: &str, ch: char, len: usize) -> bool {
    let t = strip_markers(line).trim_end();
    t.len() >= len && t.chars().all(|c| c == ch)
}

/// `line` with HTML comments removed (each replaced by a space), tracking `in_comment` across
/// lines. Not called inside a fence, where `<!--` is code.
fn uncomment(line: &str, in_comment: &mut bool) -> String {
    let mut rest = line;
    let mut visible = String::new();
    loop {
        if *in_comment {
            let Some(i) = rest.find("-->") else { break };
            rest = &rest[i + 3..];
            *in_comment = false;
        } else if let Some(i) = rest.find("<!--") {
            visible.push_str(&rest[..i]);
            visible.push(' ');
            rest = &rest[i + 4..];
            *in_comment = true;
        } else {
            visible.push_str(rest);
            break;
        }
    }
    visible
}

/// The number of `mermaid` fences in `text`, as the preprocessor would render them; shared with
/// `cargo xtask book`.
pub(crate) fn mermaid_fences(text: &str) -> usize {
    let (mut open, mut count, mut in_comment) = (None, 0, false);
    for line in text.lines() {
        if let Some((ch, len)) = open {
            if fence_closes(line, ch, len) {
                open = None;
            }
            continue;
        }
        let visible = uncomment(line, &mut in_comment);
        if let Some((ch, len, mermaid)) = fence_open(&visible) {
            open = Some((ch, len));
            count += usize::from(mermaid);
        }
    }
    count
}

struct Scan {
    /// The 1-based line and trimmed text of the first two non-blank lines outside comments.
    first_lines: Vec<(usize, String)>,
    /// The 1-based line and text of each `##` heading outside fences and comments.
    headings: Vec<(usize, String)>,
    words: usize,
    /// The 1-based line and first non-blank line of each `mermaid` fence with no keyword.
    bad_diagrams: Vec<(usize, Option<String>)>,
}

/// Reads `text` line by line, tracking fenced code blocks, HTML comments, the status line and the
/// governing-documents section, none of which is counted.
fn scan(text: &str) -> Scan {
    let mut scan = Scan {
        first_lines: Vec::new(),
        headings: Vec::new(),
        words: 0,
        bad_diagrams: Vec::new(),
    };
    let (mut in_comment, mut in_governing) = (false, false);
    // The open fence: its character, length, and for a `mermaid` one its line and first content.
    let mut fence: Option<(char, usize)> = None;
    let mut diagram: Option<(usize, Option<String>)> = None;
    for (i, line) in text.lines().enumerate() {
        if let Some((ch, len)) = fence {
            let t = line.trim();
            if fence_closes(line, ch, len) {
                fence = None;
                if let Some((at, first)) = diagram.take()
                    && !first
                        .as_deref()
                        .and_then(|f| f.split_whitespace().next())
                        .is_some_and(|w| DIAGRAM_KEYWORDS.contains(&w))
                {
                    scan.bad_diagrams.push((at, first));
                }
            } else if let Some((_, first)) = diagram.as_mut()
                && first.is_none()
                && !t.is_empty()
            {
                *first = Some(t.to_string());
            }
            continue;
        }
        let visible = uncomment(line, &mut in_comment);
        if let Some((ch, len, mermaid)) = fence_open(&visible) {
            if mermaid {
                diagram = Some((i + 1, None));
            }
            fence = Some((ch, len));
            continue;
        }
        let t = visible.trim_start_matches(' ');
        let indented_code = visible.len() - t.len() > 3;
        if scan.first_lines.len() < 2 && !t.trim().is_empty() {
            scan.first_lines.push((i + 1, t.trim_end().to_string()));
        }
        if !indented_code && t.starts_with("## ") {
            scan.headings.push((i + 1, t.trim_end().to_string()));
        }
        if !indented_code && t.starts_with('#') {
            let level = t.chars().take_while(|&c| c == '#').count();
            if level <= 6 && t[level..].starts_with(' ') {
                in_governing = t.trim_end() == GOVERNING;
                if in_governing {
                    continue;
                }
            }
        }
        if in_governing || (!indented_code && t.trim_end().starts_with("Status: Living (")) {
            continue;
        }
        scan.words += visible.split_whitespace().count();
    }
    scan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_docs::{REQUIRED_READMES, fixture};

    const SUMMARY_OK: &str = "# Summary\n\n- [Index](index.md)\n";
    /// A passing page: the six headings of spec §4.2 in order, one diagram.
    const GOOD: &str = "# Page\n\nStatus: Living (2026-12-24)\n\n## What this is\n\nText.\n\n## The idea\n\nIdea.\n\n## How it works\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\n## Terms\n\n| Term | Meaning |\n|---|---|\n| a | b |\n\n## Where it is in the code\n\nCode.\n\n## Governing documents\n\n- [ADR 0003](../../docs/adr/0003.md) lists many words that are not counted here\n";

    fn run(entries: &[(&str, &str)]) -> Vec<Problem> {
        let (files, texts) = fixture(entries);
        check(&files, &texts)
    }

    fn page(text: &str) -> Vec<Problem> {
        run(&[(SUMMARY, SUMMARY_OK), ("book/src/index.md", text)])
    }

    fn messages(problems: &[Problem]) -> String {
        problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// `GOOD` with `body` added before its diagram.
    fn plus(body: &str) -> String {
        GOOD.replace("Text.\n", &format!("Text.\n\n{body}\n"))
    }

    fn words(n: usize) -> String {
        vec!["w"; n].join(" ")
    }

    #[test]
    fn a_good_page_passes() {
        let p = page(GOOD);
        assert_eq!(p.len(), 0, "{}", messages(&p));
    }

    #[test]
    fn no_book_means_no_problems() {
        assert_eq!(run(&[("docs/README.md", "# x\n")]).len(), 0);
    }

    #[test]
    fn exactly_1000_words_pass_and_1001_fail() {
        let base = scan(GOOD).words;
        let ok = plus(&words(1000 - base));
        assert_eq!(scan(&ok).words, 1000);
        let p = page(&ok);
        assert_eq!(p.len(), 0, "{}", messages(&p));
        let over = plus(&words(1000 - base + 1));
        let p = page(&over);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("1001 words"), "{}", messages(&p));
    }

    /// `GOOD` with the line `from` replaced by `to`; asserts the page changed.
    fn edit(from: &str, to: &str) -> String {
        let text = GOOD.replace(from, to);
        assert_ne!(text, GOOD, "{from:?} is not in GOOD");
        text
    }

    #[test]
    fn a_missing_heading_fails_and_names_it() {
        for h in [
            "What this is",
            "The idea",
            "How it works",
            "Governing documents",
        ] {
            let p = page(&edit(&format!("## {h}\n"), ""));
            assert_eq!(p.len(), 1, "{h}: {}", messages(&p));
            assert!(
                messages(&p).contains(&format!("`## {h}`")),
                "{h}: {}",
                messages(&p)
            );
        }
    }

    #[test]
    fn the_optional_headings_may_be_absent() {
        let no_terms = edit(
            "## Terms\n\n| Term | Meaning |\n|---|---|\n| a | b |\n\n",
            "",
        );
        let p = page(&no_terms);
        assert_eq!(p.len(), 0, "{}", messages(&p));
        let no_code = edit("## Where it is in the code\n\nCode.\n\n", "");
        let p = page(&no_code);
        assert_eq!(p.len(), 0, "{}", messages(&p));
        let neither = no_code.replace(
            "## Terms\n\n| Term | Meaning |\n|---|---|\n| a | b |\n\n",
            "",
        );
        let p = page(&neither);
        assert_eq!(p.len(), 0, "{}", messages(&p));
    }

    #[test]
    fn optional_headings_in_the_wrong_order_fail() {
        let swapped = GOOD
            .replace("## Terms", "## TMP")
            .replace("## Where it is in the code", "## Terms")
            .replace("## TMP", "## Where it is in the code");
        let p = page(&swapped);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("out of order"), "{}", messages(&p));
    }

    #[test]
    fn a_heading_in_the_wrong_order_fails_and_names_it() {
        let swapped = GOOD
            .replace("## The idea", "## TMP")
            .replace("## How it works", "## The idea")
            .replace("## TMP", "## How it works");
        let p = page(&swapped);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(
            messages(&p).contains("`## The idea`") && messages(&p).contains("`## How it works`"),
            "{}",
            messages(&p)
        );
    }

    #[test]
    fn governing_documents_not_last_fails() {
        let text = GOOD
            .replace(
                "## Where it is in the code\n\nCode.\n\n## Governing documents",
                "## Governing documents",
            )
            .replace("here\n", "here\n\n## Where it is in the code\n\nCode.\n");
        let p = page(&text);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("last"), "{}", messages(&p));
    }

    #[test]
    fn a_repeated_or_extra_heading_fails() {
        let p = page(&plus("## Terms\n\nagain"));
        assert!(
            messages(&p).contains("twice") && messages(&p).contains("`## Terms`"),
            "{}",
            messages(&p)
        );
        let p = page(&plus("## Extra\n\nmore"));
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("`## Extra`"), "{}", messages(&p));
        // A third-level heading, and a heading inside a fence or a comment, are not checked.
        let p = page(&plus(
            "### Deeper\n\n```text\n## Extra\n```\n\n<!--\n## Extra\n-->",
        ));
        assert_eq!(p.len(), 0, "{}", messages(&p));
    }

    #[test]
    fn the_title_and_status_line_come_first() {
        let p = page(&edit("# Page\n\n", ""));
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("title"), "{}", messages(&p));
        let p = page(&edit("Status: Living (2026-12-24)\n\n", ""));
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("Status"), "{}", messages(&p));
    }

    #[test]
    fn uncounted_text_is_not_counted_and_link_text_is() {
        // Fence, comment, status line and the governing section hold 400 words each and add none.
        let hidden = plus(&format!(
            "```rust\n{}\n```\n\n<!-- {} -->\n\n<!--\n{}\n-->",
            words(400),
            words(400),
            words(400)
        ));
        let hidden = hidden.replace("lists many words that are not counted here", &words(400));
        assert_eq!(scan(&hidden).words, scan(GOOD).words);
        // A link in the description counts: its text and its target are one word each here.
        let linked = plus("[two words](a.md)");
        assert_eq!(scan(&linked).words, scan(GOOD).words + 2);
    }

    #[test]
    fn the_governing_section_ends_at_the_next_heading_of_any_level() {
        // `## What this is` is four words (the marks count); `### Deeper` is two.
        let text = GOOD.replace("## What this is", "### Deeper");
        assert_eq!(scan(&text).words, scan(GOOD).words - 2);
        let text = plus("## Later\n\nthree counted words");
        assert_eq!(scan(&text).words, scan(GOOD).words + 5);
    }

    #[test]
    fn a_page_without_a_mermaid_fence_passes() {
        let text = GOOD.replace("```mermaid", "```text");
        let p = page(&text);
        assert_eq!(p.len(), 0, "{}", messages(&p));
    }

    #[test]
    fn a_mermaid_fence_inside_a_comment_is_not_a_diagram() {
        let text = GOOD.replace(
            "```mermaid\nflowchart LR\n  A --> B\n```",
            "<!--\n```mermaid\nflowchart LR\n```\n-->",
        );
        assert_ne!(text, GOOD);
        // No diagram is needed, and the one in the comment is not checked.
        let p = page(&text);
        assert_eq!(p.len(), 0, "{}", messages(&p));
        let bad = GOOD.replace("flowchart LR", "notadiagram");
        let bad = bad.replace(
            "```mermaid\nnotadiagram\n  A --> B\n```",
            "<!--\n```mermaid\nnotadiagram\n```\n-->",
        );
        assert_eq!(page(&bad).len(), 0);
    }

    const IN_LIST: &str =
        "1.  A step in a list.\n\n    ```mermaid\n    flowchart LR\n      A --> B\n    ```\n";

    #[test]
    fn a_mermaid_fence_in_a_list_item_is_checked() {
        for (kw, bad) in [
            ("notadiagram", true),
            ("stateDiagram-v2", true),
            ("flowchart TD", false),
        ] {
            let text = GOOD.replace(
                "```mermaid\nflowchart LR\n  A --> B\n```\n",
                &IN_LIST.replace("flowchart LR", kw),
            );
            assert_ne!(text, GOOD);
            let p = page(&text);
            assert_eq!(p.len(), usize::from(bad), "{kw}: {}", messages(&p));
        }
    }

    #[test]
    fn a_list_item_fence_closes_correctly() {
        let text = GOOD.replace("```mermaid\nflowchart LR\n  A --> B\n```\n", IN_LIST);
        let s = scan(&text);
        assert_eq!(s.bad_diagrams, Vec::new());
        // The heading after the fence is seen again.
        assert!(s.headings.iter().any(|(_, h)| h == "## Terms"));
    }

    #[test]
    fn the_shared_counter_matches_the_preprocessor() {
        assert_eq!(mermaid_fences("~~~mermaid\nflowchart TD\n~~~\n"), 1);
        assert_eq!(mermaid_fences("```mermaid title\nflowchart TD\n```\n"), 0);
        assert_eq!(
            mermaid_fences("````markdown\n```mermaid\nA\n```\n````\n"),
            0
        );
        assert_eq!(mermaid_fences(IN_LIST), 1);
    }

    #[test]
    fn the_shared_counter_skips_comments() {
        assert_eq!(
            mermaid_fences("<!--\n```mermaid\nflowchart LR\n  A --> B\n```\n-->\n"),
            0
        );
        assert_eq!(
            mermaid_fences("<!-- x -->\n```mermaid\nflowchart LR\n```\n"),
            1
        );
        // A comment marker inside a fence is code, not a comment.
        assert_eq!(
            mermaid_fences("```text\n<!--\n```\n```mermaid\nflowchart LR\n```\n"),
            1
        );
    }

    #[test]
    fn a_fence_after_a_container_marker_is_seen() {
        for marker in ["- ", "* ", "+ ", "1. ", "12) ", "> ", "> - ", "- > "] {
            let text = format!("{marker}```mermaid\nflowchart LR\n```\n");
            assert_eq!(mermaid_fences(&text), 1, "{marker}");
            assert!(
                fence_open(&format!("{marker}```mermaid")).is_some(),
                "{marker}"
            );
        }
        let text = "- ```mermaid\n  flowchart LR\n  ```\n\n## Terms\n";
        assert_eq!(mermaid_fences(text), 1);
        assert_eq!(scan(text).headings.len(), 1);
    }

    #[test]
    fn a_backtick_line_with_a_backtick_in_its_info_is_inline_code() {
        assert_eq!(fence_open("```x``` is inline"), None);
        assert_eq!(mermaid_fences("```mermaid`\nflowchart LR\n```\n"), 0);
        // A tilde fence may contain backticks.
        assert!(fence_open("~~~ a`b").is_some());
    }

    #[test]
    fn state_diagrams_are_not_a_known_keyword() {
        let p = page(&GOOD.replace("flowchart LR", "stateDiagram-v2"));
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("stateDiagram-v2"));
    }

    #[test]
    fn an_unknown_first_word_fails_and_every_keyword_passes() {
        let p = page(&GOOD.replace("flowchart LR", "notadiagram LR"));
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("notadiagram"), "{}", messages(&p));
        assert!(p[0].line.is_some());
        for kw in DIAGRAM_KEYWORDS {
            let p = page(&GOOD.replace("flowchart LR", kw));
            assert_eq!(p.len(), 0, "{kw}: {}", messages(&p));
        }
    }

    #[test]
    fn the_keyword_is_a_whole_word_on_the_first_non_blank_line() {
        // A prefix is not the keyword; a keyword on a later line does not count.
        for first in ["flowcharts LR", "graphite", "C4"] {
            let p = page(&GOOD.replace("flowchart LR", first));
            assert_eq!(p.len(), 1, "{first}: {}", messages(&p));
        }
        let later = GOOD.replace("flowchart LR\n", "notadiagram\nflowchart LR\n");
        assert_eq!(page(&later).len(), 1);
        let blank_first = GOOD.replace("```mermaid\nflowchart LR", "```mermaid\n\n  flowchart LR");
        assert_eq!(page(&blank_first).len(), 0);
        let empty = GOOD.replace("flowchart LR\n  A --> B\n", "");
        let p = page(&empty);
        assert_eq!(p.len(), 1, "{}", messages(&p));
    }

    #[test]
    fn each_fence_is_checked() {
        let text = format!("{GOOD}\n```mermaid\nnotadiagram\n```\n");
        let p = page(&text);
        assert_eq!(p.len(), 1, "{}", messages(&p));
    }

    #[test]
    fn a_page_missing_from_the_summary_fails() {
        let p = run(&[
            (SUMMARY, SUMMARY_OK),
            ("book/src/index.md", GOOD),
            ("book/src/boot.md", GOOD),
        ]);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(
            messages(&p).contains("book/src/boot.md"),
            "{}",
            messages(&p)
        );
        // No SUMMARY.md at all lists nothing.
        let p = run(&[("book/src/index.md", GOOD)]);
        assert_eq!(p.len(), 1, "{}", messages(&p));
    }

    #[test]
    fn a_summary_entry_without_a_file_fails() {
        let summary = format!(
            "{SUMMARY_OK}- [Boot](boot.md#top)\n- [Site](https://x.org/a.md)\n- [Draft]()\n"
        );
        let p = run(&[(SUMMARY, &summary), ("book/src/index.md", GOOD)]);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("SUMMARY.md:4:"), "{}", messages(&p));
        assert!(messages(&p).contains("boot.md"), "{}", messages(&p));
    }

    #[test]
    fn only_direct_markdown_children_are_pages() {
        let p = run(&[
            (SUMMARY, SUMMARY_OK),
            ("book/src/index.md", GOOD),
            ("book/src/sub/x.md", "no diagram at all"),
            ("book/src/fig.svg", "<svg/>"),
            ("book/README.md", "# x\n"),
        ]);
        assert_eq!(p.len(), 0, "{}", messages(&p));
    }

    #[test]
    fn a_crlf_copy_of_a_passing_page_passes() {
        let crlf = GOOD.replace('\n', "\r\n");
        let p = run(&[
            (SUMMARY, &SUMMARY_OK.replace('\n', "\r\n")),
            ("book/src/index.md", &crlf),
        ]);
        assert_eq!(p.len(), 0, "{}", messages(&p));
        assert_eq!(scan(&crlf).words, scan(GOOD).words);
    }

    #[test]
    fn a_missing_book_readme_fails_through_the_readme_check() {
        assert!(REQUIRED_READMES.contains(&"book"));
        let files: BTreeSet<String> = BTreeSet::new();
        let p = crate::check_docs::check(&files, &|_| Err("none".to_string()));
        assert!(messages(&p).contains("book/README.md"), "{}", messages(&p));
    }
}
