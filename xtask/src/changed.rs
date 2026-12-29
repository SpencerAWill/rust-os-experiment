//! `cargo xtask changed`: whether a change is documentation only (040-R1, R4).
//!
//! The docs-only set is defined here and nowhere else: the three lists below,
//! a chunk folder's `metrics.toml` and `log.toml` (`is_chunk_data_file`) and [`is_docs_only`].

use std::path::Path;

use crate::check_commits::default_base;
use crate::check_docs::is_markdown;
use crate::chunk_status::escape;
use crate::metrics;

/// What `changed` was asked.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    /// `--base`; the default is `origin/main`, then `main`.
    pub base: Option<String>,
}

/// The base revision: `--base`, else `origin/main`, else `main` (R3: a base that could be an
/// option or carries a control character is refused).
fn resolve_base(root: &Path, base: Option<&str>) -> Result<String, String> {
    if let Some(base) = base {
        if base.is_empty() || base.starts_with('-') || base.chars().any(char::is_control) {
            return Err(format!(
                "`--base` {} is not a revision",
                escape(&format!("{base:?}"))
            ));
        }
        return Ok(base.to_owned());
    }
    default_base(root)?.ok_or_else(|| {
        "neither `origin/main` nor `main` exists, so the base cannot be chosen; pass `--base <rev>`"
            .to_owned()
    })
}

/// The paths changed between the merge base of `base` and `HEAD` and `HEAD`, renames split into
/// a deletion and an addition so both sides are seen.
fn changed_paths(root: &Path, base: &str) -> Result<Vec<String>, String> {
    let range = format!("{base}...HEAD");
    let args: Vec<String> = [
        "diff",
        "--no-renames",
        "--name-only",
        "-z",
        "--end-of-options",
        &range,
        "--",
    ]
    .map(String::from)
    .to_vec();
    let out = metrics::git_command(root, &args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git diff` of {} failed: {}",
            escape(&format!("{range:?}")),
            escape(String::from_utf8_lossy(&out.stderr).trim())
        ));
    }
    split_paths(&out.stdout)
}

/// The NUL-separated paths of `git diff -z`, each checked to be UTF-8.
fn split_paths(stdout: &[u8]) -> Result<Vec<String>, String> {
    stdout
        .split(|&b| b == 0)
        .filter(|p| !p.is_empty())
        .map(|p| {
            String::from_utf8(p.to_vec())
                .map_err(|_| "a changed path is not UTF-8, so it cannot be classified".to_owned())
        })
        .collect()
}

/// `docs-only` or `full` for the change since `base`.
fn classify(root: &Path, base: Option<&str>) -> Result<&'static str, String> {
    let base = resolve_base(root, base)?;
    let paths = changed_paths(root, &base)?;
    let refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    Ok(if is_docs_only(&refs) {
        "docs-only"
    } else {
        "full"
    })
}

/// Runs `changed`: prints `docs-only` or `full`; any failure is an error and prints neither.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    let root = metrics::repository_root()?;
    println!("{}", classify(&root, args.base.as_deref())?);
    Ok(())
}

/// Directories whose Markdown files are docs-only (whole directory names).
const ALLOWED_PREFIXES: [&str; 4] = [
    "docs/",
    ".claude/skills/",
    ".claude/agents/",
    ".claude/rules/",
];

/// A directory under an allowed prefix that is not docs-only.
const EXCLUDED_PREFIX: &str = "docs/adr/";

/// Markdown files at the repository root that are docs-only.
const ROOT_FILES: [&str; 4] = ["AGENTS.md", "CONTRIBUTING.md", "README.md", "CHANGELOG.md"];

/// Whether every path is in the docs-only set; an empty list is not.
pub(crate) fn is_docs_only(paths: &[&str]) -> bool {
    !paths.is_empty() && paths.iter().all(|p| path_is_docs_only(p))
}

/// The files of a chunk folder that are docs-only (`metrics.toml`, 042; `log.toml`, 043-R10).
const CHUNK_FILES: [&str; 2] = ["metrics.toml", "log.toml"];

/// Whether `path` is `docs/chunks/<NNN>-<slug>/<file>` for a file in [`CHUNK_FILES`]: three or
/// more digits, a hyphen, then a slug of lower-case letters, digits and hyphens. `_template`
/// does not match.
fn is_chunk_data_file(path: &str) -> bool {
    let Some(dir) = path.strip_prefix("docs/chunks/").and_then(|rest| {
        CHUNK_FILES
            .iter()
            .find_map(|f| rest.strip_suffix(f)?.strip_suffix('/'))
    }) else {
        return false;
    };
    let Some((digits, slug)) = dir.split_once('-') else {
        return false;
    };
    digits.len() >= 3
        && digits.bytes().all(|b| b.is_ascii_digit())
        && !slug.is_empty()
        && slug
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Whether one path is in the set.
fn path_is_docs_only(path: &str) -> bool {
    if is_chunk_data_file(path) {
        return true;
    }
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

    use std::path::PathBuf;

    /// A repository in `$TMPDIR` with `main` holding `a.rs`, `docs/a.md` and `b.rs`, and a
    /// `topic` branch checked out.
    struct Repo(PathBuf);

    impl Repo {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("xtask-changed-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("docs")).unwrap();
            let repo = Repo(dir);
            repo.git(&["init", "--quiet", "--initial-branch=main"]);
            for f in ["a.rs", "docs/a.md", "b.rs"] {
                repo.write(f, "x\n");
            }
            repo.commit("root");
            repo.git(&["checkout", "--quiet", "-b", "topic"]);
            repo
        }

        fn git(&self, args: &[&str]) -> String {
            let mut full: Vec<String> = [
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ]
            .iter()
            .map(ToString::to_string)
            .collect();
            full.extend(args.iter().map(ToString::to_string));
            let out = metrics::git_command(&self.0, &full).output().unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).into_owned()
        }

        fn write(&self, name: &str, text: &str) {
            let path = self.0.join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }

        fn commit(&self, subject: &str) {
            self.git(&["add", "-A"]);
            self.git(&["commit", "--quiet", "-m", subject]);
        }

        fn classify(&self, base: Option<&str>) -> Result<&'static str, String> {
            classify(&self.0, base)
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn a_modified_doc_is_docs_only() {
        let repo = Repo::new("mod-doc");
        repo.write("docs/a.md", "y\n");
        repo.commit("edit");
        assert_eq!(repo.classify(None), Ok("docs-only"));
    }

    #[test]
    fn a_deleted_rs_file_is_full() {
        let repo = Repo::new("del-rs");
        repo.git(&["rm", "--quiet", "--", "a.rs"]);
        repo.commit("rm");
        assert_eq!(repo.classify(None), Ok("full"));
    }

    #[test]
    fn a_deleted_doc_is_docs_only() {
        let repo = Repo::new("del-doc");
        repo.git(&["rm", "--quiet", "--", "docs/a.md"]);
        repo.commit("rm");
        assert_eq!(repo.classify(None), Ok("docs-only"));
    }

    #[test]
    fn a_rename_from_code_to_a_doc_is_full() {
        let repo = Repo::new("rs-to-md");
        repo.git(&["mv", "a.rs", "docs/b.md"]);
        repo.commit("mv");
        assert_eq!(repo.classify(None), Ok("full"));
    }

    #[test]
    fn a_rename_from_a_doc_to_code_is_full() {
        let repo = Repo::new("md-to-rs");
        repo.git(&["mv", "docs/a.md", "c.rs"]);
        repo.commit("mv");
        assert_eq!(repo.classify(None), Ok("full"));
    }

    #[test]
    fn docs_and_code_together_are_full() {
        let repo = Repo::new("mixed");
        repo.write("docs/a.md", "y\n");
        repo.write("b.rs", "y\n");
        repo.commit("both");
        assert_eq!(repo.classify(None), Ok("full"));
    }

    #[test]
    fn a_doc_with_glob_characters_in_its_name_is_docs_only() {
        let repo = Repo::new("glob");
        repo.write("docs/notes[1] x.md", "y\n");
        repo.commit("add");
        assert_eq!(repo.classify(None), Ok("docs-only"));
    }

    #[test]
    fn an_empty_change_is_full() {
        let repo = Repo::new("empty");
        assert_eq!(repo.classify(None), Ok("full"));
    }

    #[test]
    fn a_non_utf8_path_is_an_error() {
        assert!(split_paths(b"docs/a.md\0docs/\xff.md\0").is_err());
    }

    #[test]
    fn paths_split_on_nul_only() {
        assert_eq!(
            split_paths(b"docs/a b.md\0docs/c\nd.md\0"),
            Ok(vec!["docs/a b.md".to_owned(), "docs/c\nd.md".to_owned()])
        );
    }

    #[test]
    fn the_base_is_the_merge_base_not_the_tip_of_main() {
        let repo = Repo::new("merge-base");
        repo.write("docs/a.md", "y\n");
        repo.commit("doc on topic");
        repo.git(&["checkout", "--quiet", "main"]);
        repo.write("b.rs", "y\n");
        repo.commit("code on main");
        repo.git(&["checkout", "--quiet", "topic"]);
        assert_eq!(repo.classify(None), Ok("docs-only"));
    }

    #[test]
    fn an_explicit_base_is_used() {
        let repo = Repo::new("explicit");
        repo.write("b.rs", "y\n");
        repo.commit("code");
        repo.write("docs/a.md", "y\n");
        repo.commit("doc");
        assert_eq!(repo.classify(Some("HEAD~1")), Ok("docs-only"));
        assert_eq!(repo.classify(Some("main")), Ok("full"));
    }

    #[test]
    fn origin_main_is_preferred_over_main() {
        let repo = Repo::new("origin");
        repo.write("b.rs", "y\n");
        repo.commit("code");
        repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD"]);
        repo.write("docs/a.md", "y\n");
        repo.commit("doc");
        assert_eq!(repo.classify(None), Ok("docs-only"));
    }

    #[test]
    fn an_unknown_base_is_an_error() {
        let repo = Repo::new("unknown");
        assert!(repo.classify(Some("no-such-rev")).is_err());
    }

    #[test]
    fn a_base_starting_with_a_dash_is_refused() {
        let repo = Repo::new("dash");
        let err = repo.classify(Some("-x")).unwrap_err();
        assert!(err.contains("not a revision"), "{err}");
    }

    #[test]
    fn an_empty_base_is_refused() {
        let repo = Repo::new("empty-base");
        let err = repo.classify(Some("")).unwrap_err();
        assert!(err.contains("not a revision"), "{err}");
    }

    #[test]
    fn a_base_with_a_control_character_is_refused() {
        let repo = Repo::new("ctl");
        let err = repo.classify(Some("ma\nin")).unwrap_err();
        assert!(err.contains("not a revision"), "{err}");
        assert!(!err.contains('\n'), "{err:?}");
    }

    #[test]
    fn no_default_base_is_an_error() {
        let repo = Repo::new("no-base");
        repo.git(&["branch", "--quiet", "-m", "main", "trunk"]);
        let err = repo.classify(None).unwrap_err();
        assert!(err.contains("neither `origin/main` nor `main`"), "{err}");
    }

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
    fn a_chunk_folders_metrics_toml_is_docs_only() {
        for p in [
            "docs/chunks/001-x/metrics.toml",
            "docs/chunks/042-metrics-toml/metrics.toml",
            "docs/chunks/1234-a-b-9/metrics.toml",
        ] {
            assert!(one(p), "{p}");
        }
    }

    #[test]
    fn other_metrics_toml_paths_are_not_docs_only() {
        for p in [
            "docs/chunks/_template/metrics.toml",
            "docs/chunks/01-x/metrics.toml",
            "docs/chunks/001-/metrics.toml",
            "docs/chunks/001/metrics.toml",
            "docs/chunks/001-X/metrics.toml",
            "docs/chunks/001-x_y/metrics.toml",
            "docs/chunks/00a-x/metrics.toml",
            "docs/chunks/001-x/sub/metrics.toml",
            "docs/chunks/001-x/metrics.toml.bak",
            "docs/chunks/001-x/other.toml",
            "docs/chunks/001-x/xmetrics.toml",
            "docs/chunks/metrics.toml",
            "docs/chunks/../001-x/metrics.toml",
            "docs/chunks/001-x/../metrics.toml",
            "docs/chunks/001-x/data.json",
            "xdocs/chunks/001-x/metrics.toml",
            "metrics.toml",
        ] {
            assert!(!one(p), "{p}");
        }
    }

    #[test]
    fn a_chunk_folders_log_toml_is_docs_only() {
        for p in [
            "docs/chunks/001-x/log.toml",
            "docs/chunks/042-metrics-toml/log.toml",
            "docs/chunks/1234-a-b-9/log.toml",
        ] {
            assert!(one(p), "{p}");
        }
    }

    #[test]
    fn other_log_toml_paths_are_not_docs_only() {
        for p in [
            "docs/chunks/_template/log.toml",
            "docs/chunks/01-x/log.toml",
            "docs/chunks/001-/log.toml",
            "docs/chunks/001/log.toml",
            "docs/chunks/001-X/log.toml",
            "docs/chunks/001-x_y/log.toml",
            "docs/chunks/001-x/sub/log.toml",
            "docs/chunks/001-x/log.toml.bak",
            "docs/chunks/001-x/xlog.toml",
            "docs/chunks/log.toml",
            "docs/chunks/../001-x/log.toml",
            "docs/chunks/001-x/../log.toml",
            "xdocs/chunks/001-x/log.toml",
            "log.toml",
        ] {
            assert!(!one(p), "{p}");
        }
    }

    #[test]
    fn a_chunk_metrics_file_with_a_doc_is_docs_only() {
        let repo = Repo::new("metrics-doc");
        repo.write("docs/chunks/001-x/metrics.toml", "x = 1\n");
        repo.write("docs/a.md", "y\n");
        repo.commit("both");
        assert_eq!(repo.classify(None), Ok("docs-only"));
    }

    #[test]
    fn a_chunk_metrics_file_with_code_is_full() {
        let repo = Repo::new("metrics-code");
        repo.write("docs/chunks/001-x/metrics.toml", "x = 1\n");
        repo.write("docs/a.md", "y\n");
        repo.write("b.rs", "y\n");
        repo.commit("all");
        assert_eq!(repo.classify(None), Ok("full"));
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
            let (stem, ext) = f.rsplit_once('.').expect("an extension");
            assert!(
                !one(&format!("{}.{ext}", change_last_letter(stem))),
                "last letter of the stem changed: {f}"
            );
        }
    }
}
