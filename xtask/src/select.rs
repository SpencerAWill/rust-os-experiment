//! `cargo xtask lessons <paths...>`: the lessons that apply to the paths a change touches;
//! `cargo xtask trials [<paths...>]`: the skill trials to replay for them, with no path for the
//! files changed since `main` (the three-dot diff `main...HEAD`).
//!
//! The selection is a pure function over the tracked files, a reader and the arguments;
//! [`run`] finds the root and reads the tree, as `check-docs` does.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_docs::trials::{
    SKILLS, check_trial, is_kebab, is_safe_ref, reads, recorded_from, trial_parts,
};
use crate::check_docs::{existing_files, frontmatter, glob};

const USAGE: &str = "usage: cargo xtask lessons <paths...>";
const SUMMARY_CHARS: usize = 160;

/// Checks one argument and returns it, or an error with the argument escaped (xtask-10).
fn check_argument(arg: &str) -> Result<&str, String> {
    let bad = |why: &str| Err(format!("bad argument `{}`: {why}", show(arg)));
    if arg.is_empty() {
        return bad("empty; give a repository-relative path or glob");
    }
    if arg.starts_with('-') {
        return bad("flags are not supported; give a path");
    }
    if arg.starts_with('/') {
        return bad("absolute; give a repository-relative path");
    }
    if arg.contains("..") {
        return bad("contains `..`; give a path inside the repository");
    }
    if arg.split('/').any(|segment| segment == ".") {
        return bad("contains a `.` segment; give the path without it");
    }
    match glob::validate(arg) {
        Ok(()) => Ok(arg),
        Err(why) => bad(&why),
    }
}

/// `text` with control and format (bidi, zero-width) characters escaped and everything else,
/// quotes and backslashes included, unchanged, so a quoted shell command stays readable.
fn show(text: &str) -> String {
    let format_char = |c: char| {
        matches!(c,
            '\u{ad}' | '\u{61c}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}'
            | '\u{2060}'..='\u{2064}' | '\u{2066}'..='\u{206f}' | '\u{180e}' | '\u{feff}'
            | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e007f}')
    };
    text.chars()
        .flat_map(|c| {
            let escape = c.is_control() || format_char(c);
            let mut out = String::new();
            if escape {
                out.extend(c.escape_debug());
            } else {
                out.push(c);
            }
            out.chars().collect::<Vec<_>>()
        })
        .collect()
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
        let shown = show(path);
        if !is_kebab(stem) {
            return Err(format!("{shown}: lesson file name is not kebab case"));
        }
        let text = read(path).map_err(|e| format!("{shown}: cannot read: {}", show(&e)))?;
        // The same checks as `check-docs`, so nothing it rejects is skipped silently here.
        if let Some(problem) = frontmatter::check_lesson(path, &text, files).first() {
            return Err(format!(
                "{shown}: malformed lesson file: {}",
                show(&problem.to_string())
            ));
        }
        let globs = frontmatter::applies_to(&text);
        if globs.is_empty() {
            return Err(format!("{shown}: no `applies_to` globs in its frontmatter"));
        }
        if let Some(why) = globs.iter().find_map(|g| glob::validate(g).err()) {
            return Err(format!("{shown}: bad `applies_to` glob: {}", show(&why)));
        }
        if !args.iter().any(|a| selects(a, &globs, files)) {
            continue;
        }
        out.push(path.clone());
        for (id, source) in frontmatter::lesson_entries(stem, &text) {
            out.push(format!("{}: {}", show(&id), show(&summary(&source))));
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
            show(String::from_utf8_lossy(&output.stderr).trim())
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
    Ok(existing_files(root, &String::from_utf8_lossy(&out)))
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

/// The skill of a trial file `.claude/skills/<skill>/trials/<stem>.md`: `Ok(None)` for any other
/// path, an error (path escaped) when the skill or the stem is not kebab case, so that a printed
/// path cannot forge a line.
fn trial_skill(path: &str) -> Result<Option<&str>, String> {
    let Some((skill, name)) = trial_parts(path) else {
        return Ok(None);
    };
    let Some(stem) = name.strip_suffix(".md").filter(|s| !s.contains('/')) else {
        return Ok(None);
    };
    if is_kebab(skill) && is_kebab(stem) {
        Ok(Some(skill))
    } else {
        Err(format!(
            "{}: trial skill and file name must be kebab case",
            show(path)
        ))
    }
}

/// The trials a change to `paths` calls for, one per line sorted, `<path>\tfetch <ref>` for a
/// trial recorded `from <ref>`, or `no trials to replay`. `literal` paths (from the diff) are
/// never globs and are not checked. A malformed trial file is an error, and so is an unsafe ref in a selected trial, and prints no
/// list.
pub(crate) fn trials(
    files: &BTreeSet<String>,
    read: &dyn Fn(&str) -> Result<String, String>,
    paths: &[&str],
    literal: &[&str],
) -> Result<String, String> {
    let args = paths
        .iter()
        .map(|a| check_argument(a))
        .collect::<Result<Vec<_>, _>>()?;
    let mut out = Vec::new();
    for path in files {
        let Some(skill) = trial_skill(path)? else {
            continue;
        };
        let shown = show(path);
        let text = read(path).map_err(|e| format!("{shown}: cannot read: {}", show(&e)))?;
        // The same checks as `check-docs`, so nothing it rejects is selected or skipped silently.
        if let Some((_, name)) = trial_parts(path) {
            let stem = name.strip_suffix(".md").unwrap_or(name);
            if let Some(problem) = check_trial(path, skill, stem, &text, files).first() {
                return Err(format!(
                    "{shown}: malformed trial file: {}",
                    show(&problem.to_string())
                ));
            }
        }
        let mut globs = reads(&text);
        if let Some(why) = globs.iter().find_map(|g| glob::validate(g).err()) {
            return Err(format!("{shown}: bad `**Reads:**` glob: {why}"));
        }
        // The trailing `/` keeps `skills/chunk-x/` out of `skills/chunk/`.
        globs.push(format!("{SKILLS}{skill}/**"));
        if !args.iter().any(|a| selects(a, &globs, files))
            && !literal
                .iter()
                .any(|p| globs.iter().any(|g| glob::matches(g, p)))
        {
            continue;
        }
        match recorded_from(&text) {
            Some(r) if !is_safe_ref(&r) => {
                return Err(format!(
                    "{shown}: `from` ref `{}` is not a safe ref (letters, digits, `.`, `_`, `/`, `-`, not starting with `-`)",
                    show(&r)
                ));
            }
            Some(r) => out.push(format!("{path}\tfetch {r}")),
            None => out.push(path.clone()),
        }
    }
    if out.is_empty() {
        Ok("no trials to replay".to_string())
    } else {
        Ok(out.join("\n"))
    }
}

/// The files changed on this branch since it left `main`: `main...HEAD` (three dots: from the
/// merge base), run in `root`.
fn changed_paths(root: &Path) -> Result<Vec<String>, String> {
    let out = git_stdout(
        root,
        &["diff", "--no-renames", "--name-only", "-z", "main...HEAD"],
    )?;
    Ok(String::from_utf8_lossy(&out)
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(ToString::to_string)
        .collect())
}

/// `cargo xtask trials [<paths...>]`: prints the selection; with no path, the files changed
/// since `main`.
pub(crate) fn run_trials(paths: &[String]) -> Result<(), String> {
    let args: Vec<&str> = paths.iter().map(String::as_str).collect();
    // Refuse a malformed argument before the first git call or read.
    for arg in &args {
        check_argument(arg)?;
    }
    println!("{}", trials_in(&root()?, &args)?);
    Ok(())
}

/// The selection for `args` in the repository at `root`; with none, for the changed paths.
fn trials_in(root: &Path, args: &[&str]) -> Result<String, String> {
    let changed;
    let (args, literal) = if args.is_empty() {
        changed = changed_paths(root)?;
        (Vec::new(), changed.iter().map(String::as_str).collect())
    } else {
        (args.to_vec(), Vec::new())
    };
    let files = tracked(root)?;
    trials(
        &files,
        &|p| std::fs::read_to_string(root.join(p)).map_err(|e| e.to_string()),
        &args,
        &literal,
    )
}

#[cfg(test)]
mod tests {
    use std::cell::Cell;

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
        // check_lesson wants every `applies_to` glob to match a tracked file.
        for anchor in [
            "xtask/src/anchor.rs",
            "crates/foo/lib.rs",
            "crates/anchor.rs",
            "a/anchor",
            "b/anchor",
            "long/anchor",
        ] {
            files.insert(anchor.to_string());
        }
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
            "---\napplies_to:\n  - \"long/**\"\n---\n# Lessons: long\n\n- Status: Living (2026-12-15)\n- **long-1.** {} *Why:* w. *From:* x · *Confirmed:* y\n",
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
        let files: BTreeSet<String> = ["docs/lessons/alpha.md".to_string()].into();
        for args in [
            &[][..],
            &[""],
            &["/abs"],
            &["a/../b"],
            &["./xtask/src/a.rs"],
            &["a/./b"],
            &["."],
            &["a/."],
            &["!x"],
            &["{a,b}"],
            &["[a]"],
            &["ok", "bad/.."],
            &["--quick"],
            &["--help"],
            &["-x.md"],
            &["ok", "-x"],
        ] {
            let result = lessons(
                &files,
                &|_| {
                    reads.set(reads.get() + 1);
                    Ok(ALPHA.to_string())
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
    fn what_check_docs_rejects_fails_lessons_too() {
        // An unquoted glob line is skipped by the glob reader; `lessons` must not read past it.
        let unquoted = "---\napplies_to:\n  - xtask/src/**\n---\n# Lessons: bad\n\n- Status: Living (2026-12-15)\n- **bad-1.** R. *Why:* w. *From:* x · *Confirmed:* y\n";
        let err = run(
            &[("docs/lessons/bad.md", unquoted)],
            &[],
            &["xtask/src/main.rs"],
        )
        .unwrap_err();
        assert!(err.contains("docs/lessons/bad.md"), "{err}");
        // A bullet with a malformed ID is dropped by the entry reader.
        let bullet = "---\napplies_to:\n  - \"xtask/src/**\"\n---\n# Lessons: bad\n\n- Status: Living (2026-12-15)\n- **bad1.** R. *Why:* w. *From:* x · *Confirmed:* y\n";
        let err = run(
            &[("docs/lessons/bad.md", bullet)],
            &[],
            &["xtask/src/main.rs"],
        )
        .unwrap_err();
        assert!(err.contains("docs/lessons/bad.md"), "{err}");
        assert!(err.contains("lesson ID"), "{err}");
    }

    #[test]
    fn git_runs_without_the_callers_repository_variables() {
        // xtask-11: ask git which variables are local to a repository.
        let out = Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .expect("run git");
        let local: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .filter(|l| !l.is_empty())
            .map(str::to_string)
            .collect();
        assert!(local.iter().any(|v| v == "GIT_DIR"), "{local:?}");
        let cmd = git_command(Path::new("."), &["status"]);
        let removed: Vec<String> = cmd
            .get_envs()
            .filter(|(_, v)| v.is_none())
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        for var in &local {
            assert!(removed.contains(var), "{var} is not cleared");
        }
    }

    // ---- trials ----

    /// A trial that `check-docs` accepts when `reads` match tracked files (`TRACKED`).
    fn trial_text(stem: &str, skill: &str, reads: &str, from: Option<&str>) -> String {
        let from = from.map_or(String::new(), |r| format!(", from `{r}`"));
        format!(
            "# Trial: {stem}\n\n- **Skill:** {skill} · **Entry:** `e`\n- **Recorded:** 2026-12-05, against 2224d28{from}\n- **Reads:** {reads}\n\n## Brief\n\nb\n\n## Fixture\n\nf\n\n## Gaps\n\nNone.\n"
        )
    }

    const CHUNK_NEXT: &str = ".claude/skills/chunk/trials/next.md";
    const CHUNK_OTHER: &str = ".claude/skills/chunk/trials/other.md";
    const GRILL_DRAFT: &str = ".claude/skills/grill/trials/draft.md";

    /// The files the trials of `trial_tree` read.
    const TRACKED: [&str; 4] = [
        "docs/workflow.md",
        "docs/maintainers.md",
        "a/x/b.rs",
        "docs/grill.md",
    ];

    /// A tree of trials: `chunk` has two (one reading `docs/workflow.md`), `grill` one.
    fn trial_tree(extra: &[(&str, String)]) -> Vec<(String, String)> {
        let mut entries = vec![
            (
                CHUNK_NEXT.to_string(),
                trial_text("next", "chunk", "`docs/workflow.md`", Some("pull/70/head")),
            ),
            (
                CHUNK_OTHER.to_string(),
                trial_text("other", "chunk", "`docs/maintainers.md`, `a/x/b.rs`", None),
            ),
            (
                GRILL_DRAFT.to_string(),
                trial_text("draft", "grill", "`docs/grill.md`", None),
            ),
            (".claude/skills/chunk/SKILL.md".to_string(), String::new()),
            (".claude/skills/chunk-x/SKILL.md".to_string(), String::new()),
        ];
        for (path, text) in extra {
            entries.retain(|(p, _)| p != path);
            entries.push(((*path).to_string(), text.clone()));
        }
        entries
    }

    fn select_trials(
        entries: &[(String, String)],
        tracked: &[&str],
        args: &[&str],
    ) -> Result<String, String> {
        let mut files: BTreeSet<String> = entries.iter().map(|(p, _)| p.clone()).collect();
        files.extend(TRACKED.iter().map(|p| (*p).to_string()));
        files.extend(tracked.iter().map(|p| (*p).to_string()));
        trials(
            &files,
            &|p| {
                entries
                    .iter()
                    .find(|(k, _)| k == p)
                    .map(|(_, t)| t.clone())
                    .ok_or_else(|| format!("no such file {p}"))
            },
            args,
            &[],
        )
    }

    const CHUNK_LINES: &str = ".claude/skills/chunk/trials/next.md\tfetch pull/70/head\n.claude/skills/chunk/trials/other.md";

    #[test]
    fn a_changed_skill_file_selects_its_trials_sorted() {
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &[], &[".claude/skills/chunk/SKILL.md"]).unwrap(),
            CHUNK_LINES
        );
    }

    #[test]
    fn a_skill_whose_name_extends_another_is_not_selected() {
        // Compared without the trailing `/`, `chunk-x` would select `chunk`.
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &[], &[".claude/skills/chunk-x/SKILL.md"]).unwrap(),
            "no trials to replay"
        );
    }

    #[test]
    fn a_reads_match_selects_only_that_trial() {
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &[], &["docs/workflow.md"]).unwrap(),
            ".claude/skills/chunk/trials/next.md\tfetch pull/70/head"
        );
    }

    #[test]
    fn a_path_matching_only_another_skills_reads_selects_that_skill() {
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &[], &["docs/grill.md"]).unwrap(),
            GRILL_DRAFT
        );
    }

    #[test]
    fn a_non_matching_path_selects_nothing() {
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &[], &["xtask/src/main.rs", "docs/other.md"]).unwrap(),
            "no trials to replay"
        );
    }

    #[test]
    fn a_trial_only_edit_selects_all_of_its_skills_trials() {
        let t = trial_tree(&[]);
        assert_eq!(select_trials(&t, &[], &[CHUNK_OTHER]).unwrap(), CHUNK_LINES);
    }

    #[test]
    fn several_paths_print_each_trial_once_sorted() {
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &[], &["docs/grill.md", "docs/workflow.md", CHUNK_OTHER]).unwrap(),
            format!("{CHUNK_LINES}\n{GRILL_DRAFT}")
        );
    }

    #[test]
    fn a_glob_argument_expands_to_tracked_files_for_reads() {
        let t = trial_tree(&[]);
        assert_eq!(
            select_trials(&t, &["a/x/b.rs"], &["a/*/b.rs"]).unwrap(),
            CHUNK_OTHER
        );
        // As text: the argument is itself a glob inside the skill directory.
        assert_eq!(
            select_trials(&t, &[], &[".claude/skills/grill/**"]).unwrap(),
            GRILL_DRAFT
        );
    }

    #[test]
    fn no_path_prints_no_trials() {
        let t = trial_tree(&[]);
        assert_eq!(select_trials(&t, &[], &[]).unwrap(), "no trials to replay");
    }

    #[test]
    fn an_unsafe_ref_fails_the_run_naming_the_trial_escaped() {
        let bad = trial_text("draft", "grill", "`docs/grill.md`", Some("a\u{1b}[31m;b"));
        let t = trial_tree(&[(GRILL_DRAFT, bad)]);
        let err = select_trials(&t, &[], &["docs/grill.md", "docs/workflow.md"]).unwrap_err();
        assert!(err.contains(GRILL_DRAFT), "{err}");
        assert!(!err.contains('\u{1b}'), "{err:?}");
        assert!(err.contains("\\u{1b}"), "{err:?}");
        // `check-docs` rejects the file, so it fails the run even when it is not selected.
        assert!(select_trials(&t, &[], &["docs/workflow.md"]).is_err());
        // An option-looking ref is unsafe too.
        let dash = trial_text("draft", "grill", "`docs/grill.md`", Some("-x"));
        let t = trial_tree(&[(GRILL_DRAFT, dash)]);
        assert!(select_trials(&t, &[], &["docs/grill.md"]).is_err());
    }

    #[test]
    fn trials_share_the_argument_rules() {
        let t = trial_tree(&[]);
        for arg in [
            "", "/abs", "a/../b", "./a.rs", "a/./b", "a/.", ".", "!x", "{a,b}", "[a]", "--quick",
            "--help", "-x.md",
        ] {
            assert!(select_trials(&t, &[], &[arg]).is_err(), "{arg:?}");
        }
        let err = select_trials(&t, &[], &["a\n/../b"]).unwrap_err();
        assert!(!err.contains('\n'), "{err:?}");
        assert!(err.contains("\\n"), "{err:?}");
    }

    #[test]
    fn a_malformed_reads_glob_is_named() {
        let bad = trial_text("draft", "grill", "`{a,b}`", None);
        let t = trial_tree(&[(GRILL_DRAFT, bad)]);
        let err = select_trials(&t, &[], &["docs/x"]).unwrap_err();
        assert!(err.contains(GRILL_DRAFT), "{err}");
    }

    #[test]
    fn a_trial_that_check_docs_rejects_fails_the_run_naming_it_escaped() {
        // The first `**Reads:**` entry is not backticked; `check-docs` rejects it.
        let bad = trial_text("draft", "grill", "docs/grill.md, `docs/workflow.md`", None);
        let t = trial_tree(&[(GRILL_DRAFT, bad)]);
        let err = select_trials(&t, &[], &["docs/maintainers.md"]).unwrap_err();
        assert!(err.contains(GRILL_DRAFT), "{err}");
        assert!(err.contains("Reads"), "{err}");
        // A `from` ref with a trailing period is rejected too, and so is a bad heading.
        let bad = trial_text("draft", "grill", "`docs/grill.md`", Some("pull/70/head"))
            .replace("head`\n", "head`.\n");
        let t = trial_tree(&[(GRILL_DRAFT, bad)]);
        let err = select_trials(&t, &[], &["docs/maintainers.md"]).unwrap_err();
        assert!(err.contains(GRILL_DRAFT), "{err}");
        let bad = trial_text("other", "grill", "`docs/grill.md`", None);
        let t = trial_tree(&[(GRILL_DRAFT, bad)]);
        assert!(select_trials(&t, &[], &["docs/maintainers.md"]).is_err());
        // The problem text is escaped.
        let bad = trial_text("draft", "grill", "`docs/grill.md`", Some("a\u{1b}b"))
            .replace("b`\n", "b`.\n");
        let t = trial_tree(&[(GRILL_DRAFT, bad)]);
        let err = select_trials(&t, &[], &["docs/maintainers.md"]).unwrap_err();
        assert!(!err.contains('\u{1b}'), "{err:?}");
    }

    #[test]
    fn a_trial_path_that_is_not_kebab_case_fails_the_run_escaped() {
        for bad in [
            ".claude/skills/chunk/trials/a\tfetch --upload-pack=evil.md",
            ".claude/skills/chunk/trials/a\nb.md",
            ".claude/skills/chunk/trials/A.md",
            ".claude/skills/ch\nunk/trials/a.md",
            ".claude/skills/chunk/trials/a_b.md",
        ] {
            let t = trial_tree(&[(bad, trial_text("a", "chunk", "`x`", None))]);
            let err = select_trials(&t, &[], &["docs/workflow.md"]).unwrap_err();
            assert!(!err.contains(['\n', '\t']), "{err:?}");
            assert!(err.contains("kebab"), "{err:?}");
        }
    }

    #[test]
    fn a_lesson_file_that_is_not_kebab_case_fails_the_run_escaped() {
        for bad in [
            "docs/lessons/a\nb.md",
            "docs/lessons/A.md",
            "docs/lessons/a_b.md",
        ] {
            let err = run(&[(bad, ALPHA)], &[], &["xtask/src/a.rs"]).unwrap_err();
            assert!(!err.contains('\n'), "{err:?}");
            assert!(err.contains("kebab"), "{err:?}");
        }
    }

    #[test]
    fn quotes_and_backslashes_in_a_summary_are_unchanged() {
        let text = ALPHA.replace("alpha", "quote").replace(
            "Do the thing.",
            "Run `sed -E -i '' \"x\" a\\b` \u{1b}[31m \u{202e}.",
        );
        let out = run(
            &[("docs/lessons/quote.md", &text)],
            &[],
            &["xtask/src/a.rs"],
        )
        .unwrap();
        assert!(out.contains("sed -E -i '' \"x\" a\\b"), "{out}");
        assert!(out.contains("\\u{1b}[31m \\u{202e}."), "{out}");
        assert!(!out.contains(['\u{1b}', '\u{202e}']), "{out:?}");
    }

    #[test]
    fn line_and_paragraph_separators_are_escaped() {
        // A summary is split on whitespace, which already folds them, so check `show` and an
        // argument error, which print them verbatim otherwise.
        assert_eq!(show("a\u{2028}b\u{2029}c"), "a\\u{2028}b\\u{2029}c");
        let err = run(&[], &[], &["a\u{2028}/../b"]).unwrap_err();
        assert!(err.contains("\\u{2028}"), "{err:?}");
        assert!(!err.contains(['\u{2028}', '\u{2029}']), "{err:?}");
    }

    #[test]
    fn other_invisible_format_characters_are_escaped() {
        assert_eq!(
            show("a\u{180e}b\u{fff9}c\u{fffb}d\u{e0000}e\u{e0041}f\u{e007f}g"),
            "a\\u{180e}b\\u{fff9}c\\u{fffb}d\\u{e0000}e\\u{e0041}f\\u{e007f}g"
        );
        // The neighbours stay as they are.
        assert_eq!(show("\u{fffc}\u{e0080}"), "\u{fffc}\u{e0080}");
    }

    #[test]
    fn lesson_summaries_are_printed_escaped() {
        let evil = ALPHA
            .replace("alpha", "evil")
            .replace("Do the thing.", "Do\u{1b}[31m the thing.");
        let out = run(&[("docs/lessons/evil.md", &evil)], &[], &["xtask/src/a.rs"]).unwrap();
        assert!(!out.contains('\u{1b}'), "{out:?}");
        assert!(out.contains("\\u{1b}"), "{out:?}");
    }

    // ---- git ----

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-select-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        dir
    }

    /// Runs git in `dir` with the repository variables cleared (xtask-11) and a fixed identity.
    fn git(dir: &Path, args: &[&str]) -> String {
        let mut full = vec![
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "-c",
            "commit.gpgsign=false",
        ];
        full.extend_from_slice(args);
        let out = git_command(dir, &full).output().expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn commit(dir: &Path, file: &str, message: &str) {
        let path = dir.join(file);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, message).unwrap();
        git(dir, &["add", "--", file]);
        git(dir, &["commit", "-m", message]);
    }

    /// `main`: before-base, base, then (after the branch point) later; `work` adds one file.
    fn fixture(name: &str) -> PathBuf {
        let dir = scratch(name);
        git(&dir, &["init", "-b", "main"]);
        commit(
            &dir,
            ".claude/skills/grill/before.md",
            "before the merge base",
        );
        commit(&dir, "base.txt", "base");
        git(&dir, &["switch", "-c", "work"]);
        commit(&dir, ".claude/skills/chunk/SKILL.md", "branch change");
        git(&dir, &["switch", "main"]);
        commit(&dir, ".claude/skills/triage/later.md", "main moved on");
        git(&dir, &["switch", "work"]);
        dir
    }

    #[test]
    fn the_default_range_is_the_three_dot_diff_from_the_merge_base() {
        let dir = fixture("range");
        // Not the commit before the merge base, nor what main gained since the branch point.
        assert_eq!(
            changed_paths(&dir).unwrap(),
            vec![".claude/skills/chunk/SKILL.md".to_string()]
        );
    }

    #[test]
    fn diff_paths_are_literals_not_arguments() {
        let dir = scratch("literal");
        git(&dir, &["init", "-b", "main"]);
        commit(
            &dir,
            ".claude/skills/grill/trials/draft.md",
            &trial_text("draft", "grill", "`docs/**`", None),
        );
        commit(&dir, "base.txt", "base");
        git(&dir, &["switch", "-c", "work"]);
        commit(&dir, "docs/notes[1].md", "n");
        commit(&dir, "docs/a..b.md", "n");
        assert_eq!(
            trials_in(&dir, &[]).unwrap(),
            ".claude/skills/grill/trials/draft.md"
        );
        // A path with `*` is not expanded against the other tracked files.
        let dir = scratch("literal-star");
        git(&dir, &["init", "-b", "main"]);
        commit(
            &dir,
            ".claude/skills/grill/trials/draft.md",
            &trial_text("draft", "grill", "`docsy/**`", None),
        );
        commit(&dir, "docsy/x.md", "tracked");
        git(&dir, &["switch", "-c", "work"]);
        commit(&dir, "docs*/x.md", "n");
        assert_eq!(trials_in(&dir, &[]).unwrap(), "no trials to replay");
        // A diff path starting with `-` stays a literal (a root-level `-x.md`, under `*.md`).
        let dir = scratch("literal-dash");
        git(&dir, &["init", "-b", "main"]);
        commit(
            &dir,
            ".claude/skills/grill/trials/draft.md",
            &trial_text("draft", "grill", "`*.md`", None),
        );
        commit(&dir, "base.md", "base");
        git(&dir, &["switch", "-c", "work"]);
        commit(&dir, "-x.md", "n");
        assert_eq!(
            trials_in(&dir, &[]).unwrap(),
            ".claude/skills/grill/trials/draft.md"
        );
        let dir = scratch("literal");
        git(&dir, &["init", "-b", "main"]);
        commit(&dir, "base.txt", "base");
        git(&dir, &["switch", "-c", "work"]);
        // An explicit argument keeps the rules.
        assert!(trials_in(&dir, &["docs/notes[1].md"]).is_err());
        assert!(trials_in(&dir, &["docs/a..b.md"]).is_err());
    }

    #[test]
    fn a_failing_git_is_an_error() {
        let dir = scratch("not-a-repository");
        assert!(changed_paths(&dir).is_err());
        // A repository without `main` fails too.
        let other = scratch("no-main");
        git(&other, &["init", "-b", "other"]);
        commit(&other, "a.txt", "a");
        assert!(changed_paths(&other).is_err());
    }

    /// Run only by `a_repository_environment_does_not_redirect_git`, as a child process.
    #[test]
    fn child_probe_changed_paths() {
        let Some(dir) = std::env::var_os("XTASK_SELECT_PROBE_DIR") else {
            return;
        };
        println!("PROBE {:?}", changed_paths(Path::new(&dir)));
    }

    #[test]
    fn a_repository_environment_does_not_redirect_git() {
        let dir = fixture("env-inner");
        let outer = fixture("env-outer");
        // The outer repository's diff names a different path from the inner one's.
        git(&outer, &["switch", "-c", "other", "main"]);
        commit(&outer, "outer-only.txt", "outer");
        git(&outer, &["switch", "-C", "work", "other"]);
        let refs = |d: &Path| {
            format!(
                "{}{}",
                git(d, &["for-each-ref"]),
                git(d, &["rev-parse", "HEAD"])
            )
        };
        let before = refs(&outer);
        let out = Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "select::tests::child_probe_changed_paths",
                "--nocapture",
            ])
            .env("XTASK_SELECT_PROBE_DIR", &dir)
            .env("GIT_DIR", outer.join(".git"))
            .env("GIT_WORK_TREE", &outer)
            .output()
            .expect("run the test binary");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert!(
            stdout.contains("PROBE Ok([\".claude/skills/chunk/SKILL.md\"])"),
            "{stdout}"
        );
        assert_eq!(refs(&outer), before);
    }
}
