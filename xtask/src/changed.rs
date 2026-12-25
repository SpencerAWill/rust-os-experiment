//! `cargo xtask changed`: whether a change is documentation only (040-R1, R4).
//!
//! The docs-only set is defined here and nowhere else: the three lists below
//! and [`is_docs_only`].

use crate::check_docs::is_markdown;

/// Directories whose Markdown files are docs-only (whole directory names).
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "used by `changed` in step 2 of chunk 040")
)]
const ALLOWED_PREFIXES: [&str; 4] = [
    "docs/",
    ".claude/skills/",
    ".claude/agents/",
    ".claude/rules/",
];

/// A directory under an allowed prefix that is not docs-only.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "used by `changed` in step 2 of chunk 040")
)]
const EXCLUDED_PREFIX: &str = "docs/adr/";

/// Markdown files at the repository root that are docs-only.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "used by `changed` in step 2 of chunk 040")
)]
const ROOT_FILES: [&str; 4] = ["AGENTS.md", "CONTRIBUTING.md", "README.md", "CHANGELOG.md"];

/// Whether every path is in the docs-only set; an empty list is not.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "used by `changed` in step 2 of chunk 040")
)]
pub(crate) fn is_docs_only(paths: &[&str]) -> bool {
    !paths.is_empty() && paths.iter().all(|p| path_is_docs_only(p))
}

/// Whether one path is in the set.
fn path_is_docs_only(path: &str) -> bool {
    if !is_markdown(path) {
        return false;
    }
    if ROOT_FILES.contains(&path) {
        return true;
    }
    ALLOWED_PREFIXES.iter().any(|p| path.starts_with(p)) && !path.starts_with(EXCLUDED_PREFIX)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn one(p: &str) -> bool {
        is_docs_only(&[p])
    }

    #[test]
    fn docs_markdown_is_docs_only() {
        assert!(one("docs/workflow.md"));
        assert!(one("docs/chunks/040-x/spec.md"));
    }

    #[test]
    fn claude_skills_agents_rules_are_docs_only() {
        assert!(one(".claude/skills/chunk/SKILL.md"));
        assert!(one(".claude/agents/builder.md"));
        assert!(one(".claude/rules/xtask.md"));
    }

    #[test]
    fn root_files_are_docs_only() {
        for f in ["AGENTS.md", "CONTRIBUTING.md", "README.md", "CHANGELOG.md"] {
            assert!(one(f), "{f}");
        }
    }

    #[test]
    fn adr_is_not_docs_only() {
        assert!(!one("docs/adr/x.md"));
    }

    #[test]
    fn non_markdown_under_docs_is_not_docs_only() {
        assert!(!one("docs/x.png"));
    }

    #[test]
    fn nested_readme_is_not_docs_only() {
        assert!(!one("crates/README.md"));
    }

    #[test]
    fn claude_settings_is_not_docs_only() {
        assert!(!one(".claude/settings.json"));
    }

    #[test]
    fn claude_hook_is_not_docs_only() {
        assert!(!one(".claude/hooks/x.sh"));
    }

    #[test]
    fn cargo_toml_is_not_docs_only() {
        assert!(!one("Cargo.toml"));
    }

    #[test]
    fn xtask_source_is_not_docs_only() {
        assert!(!one("xtask/src/x.rs"));
    }

    #[test]
    fn docs_md_at_root_is_not_docs_only() {
        assert!(!one("docs.md"));
    }

    #[test]
    fn empty_list_is_not_docs_only() {
        assert!(!is_docs_only(&[]));
    }

    #[test]
    fn one_code_file_among_docs_is_not_docs_only() {
        assert!(!is_docs_only(&["docs/a.md", "xtask/src/x.rs", "README.md"]));
    }

    #[test]
    fn all_docs_together_are_docs_only() {
        assert!(is_docs_only(&[
            "docs/a.md",
            "README.md",
            ".claude/rules/x.md"
        ]));
    }

    #[test]
    fn upper_case_extension_counts_as_markdown() {
        assert!(one("docs/X.MD"));
    }

    /// `s` with its last letter changed to another letter.
    fn change_last_letter(s: &str) -> String {
        let (i, c) = s
            .char_indices()
            .rev()
            .find(|(_, c)| c.is_ascii_alphabetic())
            .expect("a letter");
        let other = if c == 'z' { 'y' } else { 'z' };
        format!("{}{other}{}", &s[..i], &s[i + 1..])
    }

    #[test]
    fn every_allowed_prefix_matches_whole_directories() {
        for p in ALLOWED_PREFIXES {
            assert!(one(&format!("{p}x.md")), "member under {p}");
            assert!(one(&format!("{p}sub/x.md")), "nested member under {p}");
            let dir = p.trim_end_matches('/');
            assert!(
                !one(&format!("{dir}x/x.md")),
                "sibling with the same start of {p}"
            );
            assert!(
                !one(&format!("{}x.md", change_last_letter(p))),
                "last letter of {p}"
            );
            assert!(!one(&format!("{p}x.png")), "non-Markdown under {p}");
        }
    }

    #[test]
    fn excluded_prefix_is_excluded_by_whole_directory() {
        let p = EXCLUDED_PREFIX;
        assert!(
            ALLOWED_PREFIXES.iter().any(|a| p.starts_with(a)),
            "inside an allowed prefix"
        );
        assert!(!one(&format!("{p}x.md")));
        assert!(!one(&format!("{p}sub/x.md")));
        let dir = p.trim_end_matches('/');
        assert!(
            one(&format!("{dir}x/x.md")),
            "sibling with the same start stays docs-only"
        );
        assert!(
            one(&format!("{}/x.md", change_last_letter(dir))),
            "last letter changed"
        );
    }

    #[test]
    fn every_root_file_matches_by_exact_name() {
        for f in ROOT_FILES {
            assert!(one(f), "{f}");
            assert!(!one(&format!("sub/{f}")), "below the root: {f}");
            assert!(!one(&format!("x{f}")), "longer name: {f}");
            assert!(
                !one(&format!("{}.x", f.trim_end_matches(".md"))),
                "other extension: {f}"
            );
            assert!(!one(&change_last_letter(f)), "last letter changed: {f}");
        }
    }
}
