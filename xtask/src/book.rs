//! `cargo xtask book` (chunk 035): builds the mdBook under `book/` and checks the built pages.
//!
//! The `mdbook-mermaid-mmdr` preprocessor does not fail on a broken diagram, so
//! [`check_built_page`] reads the built HTML (spec §4.3).

use std::path::Path;

use crate::check_docs::book::mermaid_fences;
use crate::cmd::{require_tool, run as run_cmd};
use crate::metrics;

/// The pinned `mdbook` version.
pub(crate) const MDBOOK_PIN: &str = "0.5.4";
/// The pinned `mdbook-mermaid-mmdr` version.
pub(crate) const MMDR_PIN: &str = "0.1.3";

/// The smallest width and height, in pixels, of a drawn diagram; the blank SVG is 8 by 8.
const MIN_SIDE: f64 = 20.0;

/// The marker the preprocessor puts on each rendered diagram's `div`.
const BLOCK: &str = "class=\"mermaid-mmdr-svg\"";

/// The version of `crate_name` in the text of `$CARGO_HOME/.crates.toml`, whose entries start
/// `"<name> <version> (<source>)" = [`; an entry may continue on the following lines.
pub(crate) fn installed_version(list: &str, crate_name: &str) -> Option<String> {
    list.lines().find_map(|line| {
        let rest = line.trim_start().strip_prefix('"')?;
        let rest = rest.strip_prefix(crate_name)?.strip_prefix(' ')?;
        let version = rest.split([' ', '"']).next()?;
        (!version.is_empty()).then(|| version.to_string())
    })
}

/// Whether `crate_name` is installed at exactly version `pin`.
pub(crate) fn version_matches(list: &str, crate_name: &str, pin: &str) -> bool {
    installed_version(list, crate_name).is_some_and(|v| v == pin)
}

/// Every problem with one built page `html` of the Markdown page `source` (spec §4.3).
pub(crate) fn check_built_page(source: &str, html: &str) -> Vec<String> {
    let mut problems = Vec::new();
    if html.contains("class=\"mermaid-error\"") {
        problems.push("a diagram was rendered as a mermaid-error".to_string());
    }
    let fences = mermaid_fences(source);
    let blocks: Vec<&str> = html.split(BLOCK).skip(1).collect();
    if blocks.len() != fences {
        problems.push(format!(
            "the source has {fences} mermaid fences but the built page has {} rendered blocks",
            blocks.len()
        ));
    }
    for (i, block) in blocks.iter().enumerate() {
        let n = i + 1;
        let Some(start) = block.find("<svg") else {
            problems.push(format!("block {n} has no <svg"));
            continue;
        };
        let tag = &block[start..];
        let tag = &tag[..tag.find('>').unwrap_or(tag.len())];
        match size(tag) {
            (Some(w), Some(h)) if w >= MIN_SIDE && h >= MIN_SIDE => {}
            (w, h) => problems.push(format!(
                "block {n} is {w:?} by {h:?} pixels (a drawn diagram is at least {MIN_SIDE} each way)"
            )),
        }
        if !block[start..].contains("<text") {
            problems.push(format!("block {n} has no <text"));
        }
    }
    problems
}

/// The width and height of the `<svg` tag text `tag`: the numeric `width` and `height`
/// attributes, else the last two numbers of its `viewbox` (or `viewBox`).
fn size(tag: &str) -> (Option<f64>, Option<f64>) {
    let (mut w, mut h) = (attr(tag, "width"), attr(tag, "height"));
    let view = text_attr(tag, "viewbox").or_else(|| text_attr(tag, "viewBox"));
    if let (true, Some(view)) = (w.is_none() || h.is_none(), view) {
        let nums: Vec<f64> = view
            .split([' ', ','])
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse().ok())
            .collect();
        if let [.., vw, vh] = nums[..] {
            w = w.or(Some(vw));
            h = h.or(Some(vh));
        }
    }
    (w, h)
}

/// The text of attribute `name` in the tag text `tag`.
fn text_attr<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let rest = &tag[tag.find(&format!(" {name}=\""))? + name.len() + 3..];
    Some(&rest[..rest.find('"')?])
}

/// The numeric value of attribute `name` in the tag text `tag`.
fn attr(tag: &str, name: &str) -> Option<f64> {
    text_attr(tag, name)?.parse().ok()
}

/// Builds the book and checks every built page; prints the path of the index.
pub(crate) fn run() -> Result<(), String> {
    let root = metrics::repository_root()?;
    require_tool("mdbook", &install_line())?;
    let list = read_crates_toml()?;
    for (name, pin) in [("mdbook", MDBOOK_PIN), ("mdbook-mermaid-mmdr", MMDR_PIN)] {
        if !version_matches(&list, name, pin) {
            return Err(format!(
                "{name} is not installed at {pin}: run '{}'",
                install_line()
            ));
        }
    }
    let book = root.join("book");
    let book = book.to_str().ok_or("the book path is not UTF-8")?;
    run_cmd("mdbook", &["build", book], &[])?;
    let problems = check_pages(&root)?;
    if problems.is_empty() {
        println!("{}", root.join("target/book/index.html").display());
        Ok(())
    } else {
        for p in &problems {
            println!("{p}");
        }
        Err(format!("{} problem(s) in the built book", problems.len()))
    }
}

fn install_line() -> String {
    format!(
        "cargo install --locked --version {MDBOOK_PIN} mdbook && cargo install --locked --version {MMDR_PIN} mdbook-mermaid-mmdr"
    )
}

/// The text of `$CARGO_HOME/.crates.toml` (default `$HOME/.cargo/.crates.toml`), read-only:
/// `cargo install --list` opens it for writing, which the agent sandbox refuses.
pub(crate) fn read_crates_toml() -> Result<String, String> {
    let home = std::env::var_os("CARGO_HOME")
        .map(std::path::PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| Path::new(&h).join(".cargo")))
        .ok_or("neither CARGO_HOME nor HOME is set")?;
    let file = home.join(".crates.toml");
    std::fs::read_to_string(&file).map_err(|e| format!("cannot read {}: {e}", file.display()))
}

/// The problems of every `book/src/*.md` page except `SUMMARY.md`, read with its built HTML.
fn check_pages(root: &Path) -> Result<Vec<String>, String> {
    let src = root.join("book/src");
    let mut names = Vec::new();
    for entry in
        std::fs::read_dir(&src).map_err(|e| format!("cannot read {}: {e}", src.display()))?
    {
        let path = entry.map_err(|e| e.to_string())?.path();
        if path.extension().is_some_and(|e| e == "md")
            && path.file_name() != Some("SUMMARY.md".as_ref())
        {
            names.push(path);
        }
    }
    names.sort();
    let mut problems = Vec::new();
    for path in names {
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        let built = root.join("target/book").join(format!("{stem}.html"));
        let source = std::fs::read_to_string(&path)
            .map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        let html = std::fs::read_to_string(&built)
            .map_err(|e| format!("cannot read {}: {e}", built.display()))?;
        for p in check_built_page(&source, &html) {
            problems.push(format!("{stem}.md: {p}"));
        }
    }
    Ok(problems)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fmt::Write as _;

    const DRAWN: &str = include_str!("book/fixtures/drawn.html");
    const BLANK: &str = include_str!("book/fixtures/blank.html");
    const UNKNOWN: &str = include_str!("book/fixtures/unknown.html");
    const ERROR: &str = include_str!("book/fixtures/error.html");
    const ONE_FENCE: &str = "# A\n\n```mermaid\nflowchart TD\n  A --> B\n```\n";

    const REG: &str = "(registry+https://github.com/rust-lang/crates.io-index)";

    fn toml(entries: &[(&str, &str)]) -> String {
        let mut t = "[v1]\n".to_string();
        for (n, v) in entries {
            writeln!(t, "\"{n} {v} {REG}\" = [\"{n}\"]").unwrap();
        }
        t
    }

    #[test]
    fn version_matches_the_exact_version() {
        let list = toml(&[("mdbook", "0.5.1"), ("mdbook-mermaid-mmdr", "0.1.3")]);
        assert!(version_matches(&list, "mdbook", "0.5.1"));
        assert!(version_matches(&list, "mdbook-mermaid-mmdr", "0.1.3"));
        assert_eq!(installed_version(&list, "mdbook").as_deref(), Some("0.5.1"));
    }

    #[test]
    fn a_version_with_the_pin_as_prefix_does_not_match() {
        assert!(!version_matches(
            &toml(&[("mdbook", "0.5.10")]),
            "mdbook",
            "0.5.1"
        ));
        assert!(!version_matches(
            &toml(&[("mdbook", "0.5.1")]),
            "mdbook",
            "0.5.10"
        ));
    }

    #[test]
    fn another_crate_with_the_name_as_prefix_is_not_read() {
        let list = toml(&[("mdbook-mermaid-mmdr", "0.1.3")]);
        assert_eq!(installed_version(&list, "mdbook"), None);
        assert!(!version_matches(&list, "mdbook", "0.1.3"));
    }

    #[test]
    fn empty_text_does_not_match() {
        assert!(!version_matches("", "mdbook", MDBOOK_PIN));
    }

    #[test]
    fn a_multi_line_entry_before_the_target_does_not_break_the_parse() {
        let list = format!(
            "[v1]\n\"kani-verifier 0.68.0 {REG}\" = [\n    \"cargo-kani\",\n    \"kani\",\n]\n\"mdbook 0.5.4 {REG}\" = [\"mdbook\"]\n"
        );
        assert_eq!(installed_version(&list, "mdbook").as_deref(), Some("0.5.4"));
        assert_eq!(
            installed_version(&list, "kani-verifier").as_deref(),
            Some("0.68.0")
        );
    }

    #[test]
    fn a_crlf_file_is_read() {
        let list = toml(&[("mdbook", "0.5.4")]).replace('\n', "\r\n");
        assert!(version_matches(&list, "mdbook", "0.5.4"));
    }

    #[test]
    fn the_drawn_fixture_passes() {
        assert_eq!(check_built_page(ONE_FENCE, DRAWN), Vec::<String>::new());
    }

    #[test]
    fn an_unknown_keyword_is_drawn_so_it_passes_here() {
        // check-docs rejects the keyword; this check cannot tell (spec §4.3, §4.4).
        assert_eq!(check_built_page(ONE_FENCE, UNKNOWN), Vec::<String>::new());
    }

    #[test]
    fn a_mermaid_error_block_is_a_problem() {
        let problems = check_built_page(ONE_FENCE, ERROR);
        assert!(
            problems.iter().any(|p| p.contains("mermaid-error")),
            "{problems:?}"
        );
    }

    #[test]
    fn fewer_blocks_than_fences_is_a_problem() {
        let source = format!("{ONE_FENCE}\n```mermaid\nflowchart TD\n  C --> D\n```\n");
        let problems = check_built_page(&source, DRAWN);
        assert!(
            problems
                .iter()
                .any(|p| p.contains("2 ") && p.contains("1 ")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_commented_out_fence_needs_no_block() {
        let source = "# A\n\n<!--\n```mermaid\nflowchart LR\n  A --> B\n```\n-->\n";
        assert_eq!(
            check_built_page(source, "<p>none</p>"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn an_eight_by_eight_svg_is_a_problem() {
        let problems = check_built_page(ONE_FENCE, BLANK);
        assert!(problems.iter().any(|p| p.contains('8')), "{problems:?}");
    }

    #[test]
    fn the_c4_fixture_with_a_viewbox_and_no_numeric_size_passes() {
        let c4 = include_str!("book/fixtures/c4.html");
        assert_eq!(check_built_page(ONE_FENCE, c4), Vec::<String>::new());
    }

    fn svg_block(tag_attrs: &str) -> String {
        format!("<div class=\"mermaid-mmdr-svg\"><svg {tag_attrs}><text>a</text></svg></div>")
    }

    #[test]
    fn a_percent_width_with_a_tiny_viewbox_is_a_problem() {
        let html = svg_block("width=\"100%\" viewbox=\"0 0 8 8\"");
        let problems = check_built_page(ONE_FENCE, &html);
        assert!(problems.iter().any(|p| p.contains('8')), "{problems:?}");
    }

    #[test]
    fn an_svg_with_no_numeric_size_and_no_viewbox_is_a_problem() {
        let html = svg_block("width=\"100%\"");
        let problems = check_built_page(ONE_FENCE, &html);
        assert!(problems.iter().any(|p| p.contains("None")), "{problems:?}");
    }

    #[test]
    fn a_camel_case_viewbox_is_read() {
        let html = svg_block("width=\"100%\" viewBox=\"0 -8 920 334\"");
        assert_eq!(check_built_page(ONE_FENCE, &html), Vec::<String>::new());
    }

    #[test]
    fn an_svg_without_text_is_a_problem() {
        let no_text = DRAWN.replace("<text", "<tspan");
        let problems = check_built_page(ONE_FENCE, &no_text);
        assert!(problems.iter().any(|p| p.contains("<text")), "{problems:?}");
    }

    #[test]
    fn a_block_without_an_svg_is_a_problem() {
        let html = "<div class=\"mermaid-mmdr-svg\">\n</div>\n";
        let problems = check_built_page(ONE_FENCE, html);
        assert!(
            problems.iter().any(|p| p.contains("no <svg")),
            "{problems:?}"
        );
    }

    #[test]
    fn a_page_without_fences_and_blocks_passes() {
        assert_eq!(
            check_built_page("# A\n\ntext\n", "<main></main>"),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_tilde_fence_counts() {
        let source = ONE_FENCE.replace("```", "~~~");
        assert_eq!(check_built_page(&source, DRAWN), Vec::<String>::new());
    }

    #[test]
    fn a_fence_with_a_title_or_inside_another_fence_does_not_count() {
        let titled = ONE_FENCE.replace("```mermaid", "```mermaid title");
        assert_ne!(check_built_page(&titled, DRAWN), Vec::<String>::new());
        let nested = format!("````markdown\n{ONE_FENCE}````\n");
        assert_ne!(check_built_page(&nested, DRAWN), Vec::<String>::new());
    }

    #[test]
    fn a_crlf_source_counts_its_fences() {
        let source = ONE_FENCE.replace('\n', "\r\n");
        assert_eq!(check_built_page(&source, DRAWN), Vec::<String>::new());
    }
}
