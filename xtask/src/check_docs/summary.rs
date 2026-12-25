//! Chunk summaries (chunk 034 spec §4.3): from chunk `FIRST_CHUNK` on, each `spec.md` under
//! `docs/chunks/<NNN>-<slug>/` has a tracked `summary.md` in the template's shape.

use std::collections::{BTreeMap, BTreeSet};

use super::Problem;

/// The first chunk number that needs a summary; earlier chunks are not checked.
pub(crate) const FIRST_CHUNK: u32 = 34;

/// The most words a summary has outside code fences and HTML comments, headings included.
const MAX_WORDS: usize = 300;

/// The level-2 headings of a summary, in order (spec §4.1).
const HEADINGS: [&str; 5] = [
    "What we are building",
    "Why",
    "Diagram",
    "What changes for a reader of the code",
    "What the maintainer needs to decide or understand",
];

const TEMPLATE: &str = "docs/chunks/_template/summary.md";

/// Every problem with chunk summaries in the tree `files`, whose Markdown contents are `texts`.
pub(super) fn check(files: &BTreeSet<String>, texts: &BTreeMap<String, String>) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (path, spec) in texts {
        let Some(dir) = path
            .strip_prefix("docs/chunks/")
            .and_then(|rest| rest.strip_suffix("/spec.md"))
        else {
            continue;
        };
        if dir.contains('/') || chunk_number(dir).is_none_or(|n| n < FIRST_CHUNK) {
            continue;
        }
        if status_value(spec)
            .is_some_and(|s| s.starts_with("Dropped") || s.starts_with("Superseded"))
        {
            continue;
        }
        let summary_path = format!("docs/chunks/{dir}/summary.md");
        if !files.contains(&summary_path) {
            problems.push(Problem::new(
                path,
                None,
                &format!(
                    "chunk {dir} has no `summary.md`; copy {TEMPLATE} to `{summary_path}` and fill it in (chunks from {FIRST_CHUNK:03} on need one)"
                ),
            ));
            continue;
        }
        // An unreadable summary is reported where the files are read.
        if let Some(text) = texts.get(&summary_path) {
            problems.extend(check_text(&summary_path, text));
        }
    }
    problems
}

/// The number in a chunk folder name `<NNN>-<slug>`: three or more decimal digits, then `-`.
fn chunk_number(dir: &str) -> Option<u32> {
    let (digits, _) = dir.split_once('-')?;
    if digits.len() < 3 || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    digits.parse().ok()
}

/// The text after `- **Status:** ` on the spec's status line.
fn status_value(spec: &str) -> Option<&str> {
    spec.lines()
        .find_map(|l| l.strip_prefix("- **Status:** "))
        .map(str::trim)
}

/// The problems with one summary's text, reported on `path`.
pub(super) fn check_text(path: &str, text: &str) -> Vec<Problem> {
    let scan = scan(text);
    let mut problems = Vec::new();
    if scan.headings != HEADINGS {
        problems.push(Problem::new(
            path,
            None,
            &format!(
                "level-2 headings are [{}]; they must be exactly [{}], in this order (see {TEMPLATE})",
                scan.headings.join(" | "),
                HEADINGS.join(" | ")
            ),
        ));
    }
    if scan.words > MAX_WORDS {
        problems.push(Problem::new(
            path,
            None,
            &format!(
                "{} words outside code fences and comments; the limit is {MAX_WORDS}, so cut {} words",
                scan.words,
                scan.words - MAX_WORDS
            ),
        ));
    }
    if !scan.mermaid {
        problems.push(Problem::new(
            path,
            None,
            "no fenced code block with the info string `mermaid`; add the diagram under \"Diagram\"",
        ));
    }
    problems
}

struct Scan {
    headings: Vec<String>,
    words: usize,
    mermaid: bool,
}

/// Reads `text` line by line, tracking fenced code blocks and HTML comments, which are not
/// counted and hold no headings.
fn scan(text: &str) -> Scan {
    let mut scan = Scan {
        headings: Vec::new(),
        words: 0,
        mermaid: false,
    };
    let (mut in_comment, mut fence): (bool, Option<(char, usize)>) = (false, None);
    for line in text.lines() {
        if let Some((ch, len)) = fence {
            let t = line.trim();
            if t.len() >= len && t.chars().all(|c| c == ch) {
                fence = None;
            }
            continue;
        }
        let mut rest = line;
        let mut visible = String::new();
        loop {
            if in_comment {
                let Some(i) = rest.find("-->") else { break };
                rest = &rest[i + 3..];
                in_comment = false;
            } else if let Some(i) = rest.find("<!--") {
                visible.push_str(&rest[..i]);
                visible.push(' ');
                rest = &rest[i + 4..];
                in_comment = true;
            } else {
                visible.push_str(rest);
                break;
            }
        }
        let t = visible.trim_start_matches(' ');
        let indented_code = visible.len() - t.len() > 3;
        if !indented_code && let Some(ch) = t.chars().next().filter(|c| matches!(c, '`' | '~')) {
            let len = t.chars().take_while(|&c| c == ch).count();
            if len >= 3 {
                let info = t[len..].split_whitespace().next();
                scan.mermaid |= info == Some("mermaid");
                fence = Some((ch, len));
                continue;
            }
        }
        if !indented_code && let Some(h) = t.strip_prefix("## ") {
            scan.headings.push(h.trim().to_string());
        }
        scan.words += visible.split_whitespace().count();
    }
    scan
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_docs::fixture;

    const SPEC: &str = "# x\n\n- **Status:** Accepted (2026-12-24)\n";
    const GOOD: &str = "## What we are building\n\nText.\n\n## Why\n\nText.\n\n## Diagram\n\n```mermaid\nflowchart LR\n  A --> B\n```\n\n## What changes for a reader of the code\n\nText.\n\n## What the maintainer needs to decide or understand\n\nText.\n";

    fn run(entries: &[(&str, &str)]) -> Vec<Problem> {
        let (files, texts) = fixture(entries);
        check(&files, &texts)
    }

    fn with_summary(spec: &str, summary: &str) -> Vec<Problem> {
        run(&[
            ("docs/chunks/034-x/spec.md", spec),
            ("docs/chunks/034-x/summary.md", summary),
        ])
    }

    fn messages(problems: &[Problem]) -> String {
        problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// A `GOOD` summary with `body` added to the end of its last section.
    fn plus(body: &str) -> String {
        format!("{GOOD}\n{body}\n")
    }

    fn words(n: usize) -> String {
        vec!["w"; n].join(" ")
    }

    #[test]
    fn a_good_summary_passes() {
        assert_eq!(with_summary(SPEC, GOOD).len(), 0);
    }

    #[test]
    fn a_missing_summary_is_a_problem_on_the_spec() {
        let p = run(&[("docs/chunks/034-x/spec.md", SPEC)]);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        let m = messages(&p);
        assert!(
            m.contains("docs/chunks/034-x/spec.md") && m.contains("summary.md"),
            "{m}"
        );
    }

    #[test]
    fn headings_missing_extra_or_out_of_order_fail() {
        let missing = GOOD.replace("## Why\n", "");
        let extra = plus("## Extra");
        let swapped = GOOD
            .replace("## Why", "## TMP")
            .replace("## Diagram", "## Why")
            .replace("## TMP", "## Diagram");
        for (name, text) in [("missing", missing), ("extra", extra), ("swapped", swapped)] {
            let p = with_summary(SPEC, &text);
            assert_eq!(p.len(), 1, "{name}: {}", messages(&p));
            assert!(messages(&p).contains("headings"), "{name}");
        }
    }

    #[test]
    fn a_heading_in_a_fence_or_comment_is_not_a_heading() {
        let text = plus("<!-- ## Extra -->\n\n```text\n## Extra\n```");
        assert_eq!(with_summary(SPEC, &text).len(), 0);
    }

    #[test]
    fn three_hundred_words_pass_and_one_more_fails() {
        // GOOD has these words outside fences: count them, then pad to the limit.
        let base = scan(GOOD).words;
        let ok = plus(&words(MAX_WORDS - base));
        assert_eq!(scan(&ok).words, MAX_WORDS);
        assert_eq!(with_summary(SPEC, &ok).len(), 0);
        let over = plus(&words(MAX_WORDS - base + 1));
        let p = with_summary(SPEC, &over);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("301 words"), "{}", messages(&p));
    }

    #[test]
    fn words_in_a_fence_or_comment_are_not_counted() {
        let text = plus(&format!(
            "```rust\n{}\n```\n\n<!-- {} -->\n\n<!--\n{}\n-->",
            words(400),
            words(400),
            words(400)
        ));
        assert_eq!(with_summary(SPEC, &text).len(), 0);
        assert_eq!(scan(&text).words, scan(GOOD).words);
    }

    #[test]
    fn a_rust_fence_is_not_a_diagram() {
        let text = GOOD.replace("```mermaid", "```rust");
        let p = with_summary(SPEC, &text);
        assert_eq!(p.len(), 1, "{}", messages(&p));
        assert!(messages(&p).contains("mermaid"));
    }

    #[test]
    fn a_mermaid_fence_inside_a_comment_is_not_a_diagram() {
        let text = GOOD.replace(
            "```mermaid\nflowchart LR\n  A --> B\n```",
            "<!--\n```mermaid\nflowchart LR\n```\n-->",
        );
        assert_ne!(text, GOOD);
        let p = with_summary(SPEC, &text);
        assert_eq!(p.len(), 1, "{}", messages(&p));
    }

    #[test]
    fn earlier_chunks_and_the_template_are_not_checked() {
        for dir in ["033-x", "000-x", "_template"] {
            let path = format!("docs/chunks/{dir}/spec.md");
            assert_eq!(run(&[(&path, SPEC)]).len(), 0, "{dir}");
        }
    }

    #[test]
    fn the_number_is_read_as_decimal() {
        // Octal would read 0100 as 64 and `034` as 28; 100 and 1000 are plain decimal.
        for dir in ["034-x", "100-x", "1000-x"] {
            let path = format!("docs/chunks/{dir}/spec.md");
            assert_eq!(run(&[(&path, SPEC)]).len(), 1, "{dir}");
        }
        assert_eq!(chunk_number("0100-x"), Some(100));
        assert_eq!(chunk_number("34-x"), None);
        assert_eq!(chunk_number("03a-x"), None);
    }

    #[test]
    fn dropped_and_superseded_chunks_are_not_checked() {
        for status in ["Dropped (2026-12-24)", "Superseded by 040"] {
            let spec = format!("# x\n\n- **Status:** {status}\n");
            assert_eq!(
                run(&[("docs/chunks/034-x/spec.md", &spec)]).len(),
                0,
                "{status}"
            );
        }
    }

    #[test]
    fn a_status_that_only_mentions_dropped_is_still_checked() {
        // A `contains` would skip the first two and a case-insensitive match the third; a whole-line
        // `starts_with` fails the test above (xtask-6).
        for status in [
            "Draft (Dropped the old design)",
            "Accepted, not Superseded",
            "dropped",
        ] {
            let spec = format!("# x\n\n- **Status:** {status}\n");
            assert_eq!(
                run(&[("docs/chunks/034-x/spec.md", &spec)]).len(),
                1,
                "{status}"
            );
        }
    }

    #[test]
    fn a_nested_folder_is_not_a_chunk() {
        assert_eq!(run(&[("docs/chunks/034-x/old/spec.md", SPEC)]).len(), 0);
    }

    #[test]
    fn the_template_passes_under_a_chunk_path() {
        // 034-R1. The template's own comments hold words and headings that must not count.
        let template = include_str!("../../fixtures/summary-template.txt");
        let p = with_summary(SPEC, template);
        assert_eq!(p.len(), 0, "{}", messages(&p));
    }
}
