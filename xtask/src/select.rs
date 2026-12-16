//! `cargo xtask lessons <paths...>`: the lessons that apply to the paths a change touches.
//!
//! The selection is a pure function over the tracked files, a reader and the arguments;
//! [`run`] finds the root and reads the tree, as `check-docs` does.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_docs::{frontmatter, glob};

const USAGE: &str = "usage: cargo xtask lessons <paths...>";
const SUMMARY_CHARS: usize = 160;

/// Checks one argument and returns it, or an error with the argument escaped (xtask-10).
fn check_argument(arg: &str) -> Result<&str, String> {
    let bad = |why: &str| Err(format!("bad argument `{}`: {why}", arg.escape_debug()));
    if arg.is_empty() {
        return bad("empty; give a repository-relative path or glob");
    }
    if arg.starts_with('/') {
        return bad("absolute; give a repository-relative path");
    }
    if arg.contains("..") {
        return bad("contains `..`; give a path inside the repository");
    }
    match glob::validate(arg) {
        Ok(()) => Ok(arg),
        Err(why) => bad(&why),
    }
}

fn has_glob_char(arg: &str) -> bool {
    arg.contains(['*', '?'])
}

/// Whether `arg` selects a file whose `applies_to` holds `globs`: as a literal path or as
/// glob text, or, for a glob argument, through a tracked file it expands to.
fn selects(arg: &str, globs: &[String], files: &BTreeSet<String>) -> bool {
    globs.iter().any(|g| {
        glob::matches(g, arg)
            || (has_glob_char(arg)
                && files
                    .iter()
                    .any(|f| glob::matches(arg, f) && glob::matches(g, f)))
    })
}

/// The lesson text after its ID, cut at `*Why:*` or at 160 characters, on one line.
fn summary(source: &str) -> String {
    let after_id = source.split_once(".**").map_or(source, |(_, rest)| rest);
    let cut = after_id.split("*Why:*").next().unwrap_or(after_id);
    let one_line = cut.split_whitespace().collect::<Vec<_>>().join(" ");
    one_line.chars().take(SUMMARY_CHARS).collect()
}

/// The lessons of every lesson file that applies to an argument, or `no lessons apply`.
pub(crate) fn lessons(
    files: &BTreeSet<String>,
    read: &dyn Fn(&str) -> Result<String, String>,
    args: &[&str],
) -> Result<String, String> {
    if args.is_empty() {
        return Err(USAGE.to_string());
    }
    let args = args
        .iter()
        .map(|a| check_argument(a))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for path in files {
        let Some(stem) = path
            .strip_prefix("docs/lessons/")
            .and_then(|n| n.strip_suffix(".md"))
            .filter(|s| !s.contains('/') && *s != "README")
        else {
            continue;
        };
        let text = read(path).map_err(|e| format!("{path}: cannot read: {}", e.escape_debug()))?;
        let globs = frontmatter::applies_to(&text);
        if globs.is_empty() {
            return Err(format!("{path}: no `applies_to` globs in its frontmatter"));
        }
        if let Some(why) = globs.iter().find_map(|g| glob::validate(g).err()) {
            return Err(format!("{path}: bad `applies_to` glob: {why}"));
        }
        if !args.iter().any(|a| selects(a, &globs, files)) {
            continue;
        }
        out.push(path.clone());
        for (id, source) in frontmatter::lesson_entries(stem, &text) {
            out.push(format!("{id}: {}", summary(&source)));
        }
    }
    if out.is_empty() {
        Ok("no lessons apply".to_string())
    } else {
        Ok(out.join("\n"))
    }
}

/// A git command in `dir` without the variables that would point it at another repository
/// (`git rev-parse --local-env-vars`, xtask-11).
fn git_command(dir: &Path, args: &[&str]) -> Command {
    let mut cmd = Command::new("git");
    cmd.current_dir(dir).args(args);
    for var in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
        "GIT_OBJECT_DIRECTORY",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_GRAFT_FILE",
        "GIT_INDEX_FILE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
        "GIT_PREFIX",
        "GIT_SHALLOW_FILE",
        "GIT_COMMON_DIR",
    ] {
        cmd.env_remove(var);
    }
    cmd
}

fn git_stdout(dir: &Path, args: &[&str]) -> Result<Vec<u8>, String> {
    let output = git_command(dir, args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if output.status.success() {
        Ok(output.stdout)
    } else {
        Err(format!(
            "`git {}` failed: {}",
            args.join(" "),
            String::from_utf8_lossy(&output.stderr)
                .trim()
                .escape_debug()
        ))
    }
}

/// The repository root, from `git rev-parse --show-toplevel` (xtask-1).
fn root() -> Result<PathBuf, String> {
    let out = git_stdout(Path::new("."), &["rev-parse", "--show-toplevel"])?;
    let text = String::from_utf8_lossy(&out);
    let line = text.strip_suffix('\n').unwrap_or(&text);
    Ok(PathBuf::from(line.strip_suffix('\r').unwrap_or(line)))
}

/// The tracked and untracked-but-not-ignored regular files under `root`.
fn tracked(root: &Path) -> Result<BTreeSet<String>, String> {
    let out = git_stdout(
        root,
        &[
            "ls-files",
            "-z",
            "--cached",
            "--others",
            "--exclude-standard",
        ],
    )?;
    Ok(String::from_utf8_lossy(&out)
        .split('\0')
        .filter(|p| {
            !p.is_empty() && std::fs::symlink_metadata(root.join(p)).is_ok_and(|m| m.is_file())
        })
        .map(ToString::to_string)
        .collect())
}

/// `cargo xtask lessons <paths...>`: prints the selection.
pub(crate) fn run(paths: &[String]) -> Result<(), String> {
    let args: Vec<&str> = paths.iter().map(String::as_str).collect();
    if args.is_empty() {
        return Err(USAGE.to_string());
    }
    // Refuse a malformed argument before the first git call or read.
    for arg in &args {
        check_argument(arg)?;
    }
    let root = root()?;
    let files = tracked(&root)?;
    let text = lessons(
        &files,
        &|p| std::fs::read_to_string(root.join(p)).map_err(|e| e.to_string()),
        &args,
    )?;
    println!("{text}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;
    use std::collections::BTreeSet;

    use super::*;

    const ALPHA: &str = "---\napplies_to:\n  - \"xtask/src/**\"\n---\n# Lessons: alpha\n\n- Status: Living (2026-12-15)\n- **alpha-1.** Do the thing. *Why:* because. *From:* x · *Confirmed:* y\n- **alpha-2.** Second thing without a reason cut. *Why:* z. *From:* x · *Confirmed:* y\n";
    const BETA: &str = "---\napplies_to:\n  - \"docs/**\"\n---\n# Lessons: beta\n\n- Status: Living (2026-12-15)\n- **beta-1.** Beta rule. *Why:* b. *From:* x · *Confirmed:* y\n";
    const GAMMA: &str = "---\napplies_to:\n  - \"crates/**\"\n---\n# Lessons: gamma\n\n- Status: Living (2026-12-15)\n- **gamma-1.** Gamma rule. *Why:* g. *From:* x · *Confirmed:* y\n";
    const DELTA: &str = "---\napplies_to:\n  - \"crates/foo/lib.rs\"\n---\n# Lessons: delta\n\n- Status: Living (2026-12-15)\n- **delta-1.** Delta rule. *Why:* d. *From:* x · *Confirmed:* y\n";
    const EPSILON: &str = "---\napplies_to:\n  - \"a/**\"\n  - \"b/**\"\n---\n# Lessons: epsilon\n\n- Status: Living (2026-12-15)\n- **epsilon-1.** Epsilon rule. *Why:* e. *From:* x · *Confirmed:* y\n";
    const README: &str = "# Lessons\n\n- **readme-1.** Not a lesson. *Why:* r.\n";

    fn tree(extra: &[(&str, &str)]) -> (BTreeSet<String>, Vec<(String, String)>) {
        let mut entries: Vec<(&str, &str)> = vec![
            ("docs/lessons/README.md", README),
            ("docs/lessons/alpha.md", ALPHA),
            ("docs/lessons/beta.md", BETA),
            ("docs/lessons/gamma.md", GAMMA),
        ];
        entries.extend_from_slice(extra);
        let files = entries.iter().map(|(p, _)| (*p).to_string()).collect();
        let texts = entries
            .iter()
            .map(|(p, t)| ((*p).to_string(), (*t).to_string()))
            .collect();
        (files, texts)
    }

    fn run(extra: &[(&str, &str)], tracked: &[&str], args: &[&str]) -> Result<String, String> {
        let (mut files, texts) = tree(extra);
        files.extend(tracked.iter().map(|p| (*p).to_string()));
        lessons(
            &files,
            &|p| {
                texts
                    .iter()
                    .find(|(k, _)| k == p)
                    .map(|(_, t)| t.clone())
                    .ok_or_else(|| format!("no such file {p}"))
            },
            args,
        )
    }

    #[test]
    fn one_file_matches() {
        assert_eq!(
            run(&[], &[], &["xtask/src/a.rs"]).unwrap(),
            "docs/lessons/alpha.md\nalpha-1: Do the thing.\nalpha-2: Second thing without a reason cut."
        );
    }

    #[test]
    fn several_files_print_in_file_name_order_once() {
        let want = "docs/lessons/alpha.md\nalpha-1: Do the thing.\nalpha-2: Second thing without a reason cut.\ndocs/lessons/gamma.md\ngamma-1: Gamma rule.";
        assert_eq!(
            run(
                &[],
                &[],
                &["crates/x/lib.rs", "xtask/src/a.rs", "xtask/src/b.rs"]
            )
            .unwrap(),
            want
        );
    }

    #[test]
    fn nothing_matching_says_so() {
        assert_eq!(
            run(&[], &[], &["zzz/none.txt"]).unwrap(),
            "no lessons apply"
        );
    }

    #[test]
    fn a_glob_argument_expands_to_tracked_files() {
        // The lesson glob is a literal path the argument's own text does not match.
        let out = run(
            &[("docs/lessons/delta.md", DELTA)],
            &["crates/foo/lib.rs"],
            &["crates/*/lib.rs"],
        )
        .unwrap();
        assert!(
            out.contains("docs/lessons/delta.md\ndelta-1: Delta rule."),
            "{out}"
        );
    }

    #[test]
    fn a_glob_argument_matches_as_text() {
        // No tracked file is under docs/chunks, so only the text reading can match `docs/**`.
        let out = run(&[], &[], &["docs/chunks/**"]).unwrap();
        assert_eq!(out, "docs/lessons/beta.md\nbeta-1: Beta rule.");
    }

    #[test]
    fn an_untracked_literal_path_matches() {
        let out = run(&[], &[], &["xtask/src/brand_new.rs"]).unwrap();
        assert!(out.starts_with("docs/lessons/alpha.md\n"), "{out}");
    }

    #[test]
    fn any_glob_of_a_file_can_match() {
        let out = run(&[("docs/lessons/epsilon.md", EPSILON)], &[], &["b/x.txt"]).unwrap();
        assert_eq!(out, "docs/lessons/epsilon.md\nepsilon-1: Epsilon rule.");
    }

    #[test]
    fn the_readme_is_skipped() {
        let out = run(&[], &[], &["docs/lessons/anything.md"]).unwrap();
        assert!(!out.contains("readme"), "{out}");
    }

    #[test]
    fn a_long_lesson_is_cut_at_160_characters() {
        let long = format!(
            "---\napplies_to:\n  - \"long/**\"\n---\n# Lessons: long\n\n- Status: Living (2026-12-15)\n- **long-1.** {} *Why:* w.\n",
            "é".repeat(200)
        );
        let out = run(&[("docs/lessons/long.md", &long)], &[], &["long/a"]).unwrap();
        let line = out.lines().nth(1).unwrap();
        assert_eq!(line, format!("long-1: {}", "é".repeat(160)));
    }

    #[test]
    fn a_reason_before_160_characters_wins() {
        let out = run(&[], &[], &["xtask/src/a.rs"]).unwrap();
        assert!(!out.contains("because"), "{out}");
    }

    #[test]
    fn malformed_arguments_fail_before_any_read() {
        let reads = Cell::new(0);
        let files = BTreeSet::new();
        for args in [
            &[][..],
            &[""],
            &["/abs"],
            &["a/../b"],
            &["!x"],
            &["{a,b}"],
            &["[a]"],
            &["ok", "bad/.."],
        ] {
            let result = lessons(
                &files,
                &|_| {
                    reads.set(reads.get() + 1);
                    Ok(String::new())
                },
                args,
            );
            assert!(result.is_err(), "{args:?}");
        }
        assert_eq!(reads.get(), 0);
    }

    #[test]
    fn argument_text_is_printed_escaped() {
        let err = run(&[], &[], &["a\n/../b"]).unwrap_err();
        assert!(!err.contains('\n'), "{err:?}");
        assert!(err.contains("\\n"), "{err:?}");
    }

    #[test]
    fn no_argument_prints_the_usage() {
        assert!(
            run(&[], &[], &[])
                .unwrap_err()
                .contains("usage: cargo xtask lessons <paths...>")
        );
    }

    #[test]
    fn a_malformed_lesson_file_is_named() {
        let err = run(
            &[("docs/lessons/bad.md", "# no frontmatter\n")],
            &[],
            &["x"],
        )
        .unwrap_err();
        assert!(err.contains("docs/lessons/bad.md"), "{err}");
        let bad_glob = "---\napplies_to:\n  - \"{a,b}\"\n---\n# Lessons: bad\n";
        let err = run(&[("docs/lessons/bad.md", bad_glob)], &[], &["x"]).unwrap_err();
        assert!(err.contains("docs/lessons/bad.md"), "{err}");
    }

    #[test]
    fn git_runs_without_the_callers_repository_variables() {
        // xtask-11: ask git which variables are local to a repository.
        let out = std::process::Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .expect("run git");
        let local: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        assert!(local.iter().any(|v| v == "GIT_DIR"), "{local:?}");
        let cmd = git_command(std::path::Path::new("."), &["status"]);
        let removed: Vec<String> = cmd
            .get_envs()
            .filter(|(_, v)| v.is_none())
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        for var in &local {
            assert!(removed.contains(var), "{var} is not cleared");
        }
    }
}
