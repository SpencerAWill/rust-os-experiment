//! `cargo xtask close-out <NNN> --pr <n>`: the mechanical edits of stage 7 step 3 (028-R4, R5).
//!
//! It sets the status line of the chunk's `spec.md`, `plan.md` and `log.toml` and changes nothing
//! else, then prints what still needs a hand as `todo:` lines (they do not change the exit
//! status). It never calls `gh`, and it does not edit trial files (they are under
//! `.claude/skills`, which the sandbox forbids).

use std::collections::BTreeSet;
use std::path::Path;

use crate::check_docs::trials::{check_trial, is_kebab, recorded};
use crate::chunk_status::{escape, git, is_chunk_number, issue_and_tier, status_line};
use crate::log::{
    edit_locked, find_chunk_folder, format_stamp, read_locked, reject_symlink, replace_status_line,
};
use crate::logfile;

/// `close-out <NNN> --pr <n>`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) chunk: String,
    pub(crate) pr: u32,
}

const USAGE: &str = "close-out <NNN> --pr <n>";

/// Parses what follows `close-out`: a chunk number (three digits) and `--pr <n>`, either order.
pub(crate) fn parse(args: &[&str]) -> Result<Args, String> {
    let (mut chunk, mut pr) = (None, None);
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        if arg == "--pr" {
            if pr.is_some() {
                return Err("`--pr` given twice".to_string());
            }
            let n = rest
                .next()
                .ok_or_else(|| format!("`--pr` needs a pull request number: {USAGE}"))?;
            if n.is_empty() || !n.bytes().all(|b| b.is_ascii_digit()) {
                return Err(format!("`--pr` needs a number (digits only), got `{n}`"));
            }
            match n.parse::<u32>() {
                Ok(v) if v > 0 => pr = Some(v),
                _ => {
                    return Err(format!(
                        "`--pr` needs a number from 1 to {}, got `{n}`",
                        u32::MAX
                    ));
                }
            }
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag `{arg}` for `close-out`: {USAGE}"));
        } else if chunk.is_some() {
            return Err(format!(
                "`close-out` takes one chunk number, got `{arg}` too: {USAGE}"
            ));
        } else if is_chunk_number(arg) {
            chunk = Some(arg.to_string());
        } else {
            return Err(format!(
                "`{arg}` is not a chunk number (three digits): {USAGE}"
            ));
        }
    }
    match (chunk, pr) {
        (Some(chunk), Some(pr)) => Ok(Args { chunk, pr }),
        _ => Err(format!(
            "`close-out` needs a chunk number and `--pr <n>`: {USAGE}"
        )),
    }
}

/// The three files whose status line is set.
#[derive(Clone, Copy, Debug)]
enum File {
    Spec,
    Plan,
    Log,
}

impl File {
    const ALL: [File; 3] = [File::Spec, File::Plan, File::Log];

    fn name(self) -> &'static str {
        match self {
            File::Spec => "spec.md",
            File::Plan => "plan.md",
            File::Log => crate::log::LOG_FILE,
        }
    }

    /// The text before the PR number's date and the text after the date.
    fn frame(self, pr: u32) -> (String, &'static str) {
        match self {
            File::Spec => (format!("Implemented (PR #{pr}, "), ")"),
            File::Plan => (
                format!("Historical: executed in PR #{pr} ("),
                "); the spec and the code are authoritative",
            ),
            File::Log => (format!("Historical: PR #{pr} ("), ")"),
        }
    }
}

/// The status text of `file` for `pr` on `date`.
fn status_text(file: File, pr: u32, date: &str) -> String {
    let (before, after) = file.frame(pr);
    format!("{before}{date}{after}")
}

fn is_date(text: &str) -> bool {
    text.len() == 10
        && text.bytes().enumerate().all(|(i, b)| match i {
            4 | 7 => b == b'-',
            _ => b.is_ascii_digit(),
        })
}

/// The status text to set: `current` when it already holds this `pr` (so its date stays), else
/// the new one.
fn new_status(file: File, current: &str, pr: u32, date: &str) -> String {
    let (before, after) = file.frame(pr);
    let held = current
        .strip_prefix(before.as_str())
        .and_then(|r| r.strip_suffix(after))
        .is_some_and(is_date);
    if held {
        current.to_string()
    } else {
        status_text(file, pr, date)
    }
}

impl File {
    /// The current status text of `text`, the Markdown `- **Status:**` line or the `status` of
    /// the TOML log.
    fn current_status(self, text: &str) -> Result<String, String> {
        match self {
            File::Log => logfile::parse(text).map(|log| log.status),
            File::Spec | File::Plan => {
                status_line(text).ok_or_else(|| "it has no `- **Status:**` line".to_string())
            }
        }
    }

    /// `text` with its status set to `status`, keeping its line ending.
    fn set_status(self, text: &str, status: &str) -> Result<String, String> {
        match self {
            File::Log => logfile::set_status(text, status),
            File::Spec | File::Plan => replace_status_line(text, status)
                .ok_or_else(|| "it has no `- **Status:**` line".to_string()),
        }
    }
}

/// The lines of the first `## ` section whose heading contains `word`, up to the next `## `.
fn section<'a>(text: &'a str, word: &str) -> Option<Vec<&'a str>> {
    let mut lines = text.lines().map(|l| l.trim_end_matches('\r'));
    lines.find(|l| l.starts_with("## ") && l.contains(word))?;
    Some(lines.take_while(|l| !l.starts_with("## ")).collect())
}

/// Whether an item's text holds a non-empty parenthesised note.
fn has_note(item: &str) -> bool {
    item.find('(')
        .and_then(|open| {
            item[open..]
                .find(')')
                .map(|close| &item[open + 1..open + close])
        })
        .is_some_and(|inner| !inner.trim().is_empty())
}

/// The unticked items of the spec's done-when section that carry no note; `None` without the
/// section.
fn unticked_without_note(spec: &str) -> Option<Vec<String>> {
    Some(
        section(spec, "Done when")?
            .into_iter()
            .filter_map(|l| {
                let item = l.strip_prefix("- [ ]")?.trim();
                (!has_note(item)).then(|| item.to_string())
            })
            .collect(),
    )
}

/// Whether the plan's Deviations section holds nothing but blank lines and HTML comments; `None`
/// without the section.
fn deviations_empty(plan: &str) -> Option<bool> {
    let mut body = section(plan, "Deviations")?.join("\n");
    while let Some(start) = body.find("<!--") {
        let end = body[start..]
            .find("-->")
            .map_or(body.len(), |e| start + e + 3);
        body.replace_range(start..end, "");
    }
    Some(body.trim().is_empty())
}

/// Whether `changelog` has a line beginning `- <chunk> (#<issue>)`.
fn changelog_has(changelog: &str, chunk: &str, issue: &str) -> bool {
    let want = format!("- {chunk} (#{issue})");
    changelog
        .lines()
        .any(|l| l.trim_end_matches('\r').starts_with(&want))
}

/// The commit of a `**Recorded:**` value `<date>, against <commit>[, from <ref>]`.
fn recorded_commit(value: &str) -> Option<&str> {
    let (_, rest) = value.split_once(", against ")?;
    let commit = rest.split([',', ' ']).next()?;
    (!commit.is_empty()).then_some(commit)
}

/// The report line for a trial file recorded on this branch without the `from pull/<pr>/head`
/// ref, for each such trial under `.claude/skills/*/trials/`. A malformed trial is an error
/// (the same check as `check-docs`, xtask-16).
fn trial_todos(root: &Path, pr: u32) -> Result<Vec<String>, String> {
    let skills = root.join(".claude/skills");
    if std::fs::symlink_metadata(&skills).is_err() {
        return Ok(Vec::new());
    }
    reject_symlink(&skills)?;
    let listed = git(root, &["ls-files", "-z"])?;
    let files: BTreeSet<String> = listed
        .split('\0')
        .filter(|p| !p.is_empty())
        .map(str::to_string)
        .collect();
    let branch = git(root, &["rev-list", "main..HEAD"]);
    let mut todos = Vec::new();
    let mut paths: Vec<(String, String, String)> = Vec::new();
    let read_dir = |dir: &Path| -> Result<Vec<std::fs::DirEntry>, String> {
        let mut out = Vec::new();
        for entry in
            std::fs::read_dir(dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?
        {
            out.push(entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?);
        }
        out.sort_by_key(std::fs::DirEntry::file_name);
        Ok(out)
    };
    for skill in read_dir(&skills)? {
        let skill_name = skill.file_name().to_string_lossy().into_owned();
        let trials = skill.path().join("trials");
        reject_symlink(&skill.path())?;
        if !skill.path().is_dir() || std::fs::symlink_metadata(&trials).is_err() {
            continue;
        }
        reject_symlink(&trials)?;
        for entry in read_dir(&trials)? {
            let file = entry.file_name().to_string_lossy().into_owned();
            let Some(stem) = file.strip_suffix(".md") else {
                continue;
            };
            let path = format!(".claude/skills/{skill_name}/trials/{file}");
            if !is_kebab(&skill_name) || !is_kebab(stem) {
                return Err(format!(
                    "{}: trial skill and file name must be kebab case",
                    escape(&path)
                ));
            }
            paths.push((path, skill_name.clone(), stem.to_string()));
        }
    }
    for (path, skill, stem) in paths {
        let full = root.join(&path);
        reject_symlink(&full)?;
        let text = std::fs::read_to_string(&full)
            .map_err(|e| format!("{}: cannot read: {}", escape(&path), escape(&e.to_string())))?;
        if let Some(problem) = check_trial(&path, &skill, &stem, &text, &files).first() {
            return Err(format!(
                "{}: malformed trial file: {}",
                escape(&path),
                escape(&problem.to_string())
            ));
        }
        let Some(line) = recorded(&text) else {
            continue;
        };
        let Some(commit) = recorded_commit(line) else {
            continue;
        };
        match &branch {
            Ok(list) => {
                let on_branch = list.lines().any(|h| h.starts_with(commit));
                if on_branch && !line.contains(&format!("pull/{pr}/head")) {
                    todos.push(format!(
                        "todo: {} is recorded on this branch ({}) without the ref: add `, from `pull/{pr}/head`` to its **Recorded:** line (under .claude/skills; by hand)",
                        escape(&path),
                        escape(commit)
                    ));
                }
            }
            Err(e) => {
                return Ok(vec![format!(
                    "todo: could not list `git rev-list main..HEAD`, so trial refs are unchecked: {}",
                    escape(e)
                )]);
            }
        }
    }
    Ok(todos)
}

/// Sets the three status lines of chunk `args.chunk` and reports what is left (028-R4, R5).
/// Nothing is written unless all three lines can be set.
fn close_out_in(root: &Path, args: &Args, today: &str) -> Result<Vec<String>, String> {
    let folder = find_chunk_folder(root, Some(&args.chunk))?;
    let (mut spec, mut plan_text) = (String::new(), String::new());
    let mut plan: Vec<(File, std::path::PathBuf, String, String)> = Vec::new();
    for file in File::ALL {
        let path = folder.join(file.name());
        reject_symlink(&path)?;
        let text = read_locked(&path)?;
        let current = file
            .current_status(&text)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        let status = new_status(file, &current, args.pr, today);
        file.set_status(&text, &status)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        match file {
            File::Spec => spec = text,
            File::Plan => plan_text = text,
            File::Log => {}
        }
        plan.push((file, path, current, status));
    }
    // Every check that can fail runs before the first write.
    let issue = issue_and_tier(&spec).0;
    let changelog_todo = match &issue {
        None => Some(
            "todo: spec.md has no readable `**Issue:**` number, so CHANGELOG.md is unchecked"
                .to_string(),
        ),
        Some(issue) => {
            let path = root.join("CHANGELOG.md");
            reject_symlink(&path)?;
            let found = match std::fs::symlink_metadata(&path) {
                Ok(_) => changelog_has(&read_locked(&path)?, &args.chunk, issue),
                Err(_) => false,
            };
            (!found).then(|| {
                format!(
                    "todo: CHANGELOG.md has no line beginning `- {} (#{issue})`",
                    args.chunk
                )
            })
        }
    };
    let trial_todos = trial_todos(root, args.pr)?;
    let mut out = Vec::new();
    for (file, path, current, status) in &plan {
        if current == status {
            out.push(format!("{}: unchanged ({})", file.name(), escape(status)));
        } else {
            edit_locked(path, |text| file.set_status(text, status))?;
            out.push(format!("{}: set to {}", file.name(), escape(status)));
        }
    }
    match unticked_without_note(&spec) {
        None => out.push("todo: spec.md has no done-when section".to_string()),
        Some(items) => out.extend(items.iter().map(|i| {
            format!(
                "todo: spec.md done-when item unticked without a note: {}",
                escape(i)
            )
        })),
    }
    out.extend(changelog_todo);
    match deviations_empty(&plan_text) {
        None => out.push("todo: plan.md has no Deviations section".to_string()),
        Some(true) => out.push(
            "todo: plan.md Deviations section is empty (write `None` if nothing differed)"
                .to_string(),
        ),
        Some(false) => {}
    }
    out.extend(trial_todos);
    Ok(out)
}

/// Runs `close-out`.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    let root = crate::metrics::repository_root()?;
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("the clock is before 1970: {e}"))?
        .as_secs();
    let secs = i64::try_from(secs).map_err(|_| "the clock is out of range".to_string())?;
    let today = format_stamp(secs);
    for line in close_out_in(&root, args, &today[..10])? {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::git_command;
    use std::path::{Path, PathBuf};

    const SPEC: &str = "\
# 009: thing

- **Status:** Accepted (2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3 · **Depends on:** none
- **Issue:** #77, the chunk issue

## 9. Done when

- [x] Done (evidence).
- [ ] CI green (pending: run on the PR).
- [ ] Left without a word.

## 10. Open questions
";

    const PLAN: &str = "\
# 009 plan: thing

- **Status:** Accepted (2026-12-18)
- **Spec:** [spec.md](spec.md).

## 5. Deviations

<!-- fill in -->
";

    const LOG: &str = "\
# Chunk log.
title = \"009 log: thing\"
status = \"Living (2026-12-18)\"

[[entry]]
time = \"2026-12-18T10:00Z\"
tag = \"done\"
text = \"something\"
";

    // ---- the status texts ----

    #[test]
    fn the_three_status_texts_have_the_spec_s_form() {
        assert_eq!(
            status_text(File::Spec, 170, "2026-12-19"),
            "Implemented (PR #170, 2026-12-19)"
        );
        assert_eq!(
            status_text(File::Plan, 170, "2026-12-19"),
            "Historical: executed in PR #170 (2026-12-19); the spec and the code are authoritative"
        );
        assert_eq!(
            status_text(File::Log, 170, "2026-12-19"),
            "Historical: PR #170 (2026-12-19)"
        );
    }

    #[test]
    fn a_status_that_holds_the_same_pr_keeps_its_date() {
        for file in [File::Spec, File::Plan, File::Log] {
            let before = status_text(file, 170, "2026-12-18");
            assert_eq!(new_status(file, &before, 170, "2026-12-30"), before);
            // Another pull request rewrites it, and so does a status that never held one.
            assert_eq!(
                new_status(file, &before, 171, "2026-12-30"),
                status_text(file, 171, "2026-12-30")
            );
            assert_eq!(
                new_status(file, "Accepted (2026-12-18)", 170, "2026-12-30"),
                status_text(file, 170, "2026-12-30")
            );
        }
    }

    #[test]
    fn a_pr_number_is_not_matched_as_a_prefix_of_a_longer_one() {
        // PR #17 against a line that holds PR #170 or #17x must rewrite.
        let held = status_text(File::Spec, 170, "2026-12-18");
        assert_eq!(
            new_status(File::Spec, &held, 17, "2026-12-30"),
            status_text(File::Spec, 17, "2026-12-30")
        );
        // A line of the right shape but a damaged date is not kept.
        assert_eq!(
            new_status(File::Log, "Historical: PR #170 (soon)", 170, "2026-12-30"),
            status_text(File::Log, 170, "2026-12-30")
        );
    }

    #[test]
    fn set_status_changes_only_the_first_status_line_and_keeps_line_endings() {
        let text = "# t\r\n\r\n- **Status:** Accepted (x)\r\n- **Status:** second\r\n";
        assert_eq!(
            File::Spec
                .set_status(text, "Implemented (PR #1, d)")
                .expect("sets"),
            "# t\r\n\r\n- **Status:** Implemented (PR #1, d)\r\n- **Status:** second\r\n"
        );
        let err = File::Plan
            .set_status("# t\n\nno status\n", "x")
            .expect_err("none");
        assert!(err.contains("Status"), "{err}");
    }

    // ---- the reports ----

    #[test]
    fn an_unticked_done_when_item_needs_a_note() {
        assert_eq!(
            unticked_without_note(SPEC),
            Some(vec!["Left without a word.".to_string()])
        );
        // An empty parenthesis is not a note, and a ticked item needs none.
        let spec = "## 9. Done when\n\n- [ ] A ().\n- [ ] B (waits).\n- [X] C\n\n## 10. x\n- [ ] outside\n";
        assert_eq!(unticked_without_note(spec), Some(vec!["A ().".to_string()]));
        assert_eq!(unticked_without_note("# no section\n"), None);
    }

    #[test]
    fn a_deviations_section_is_empty_when_it_holds_only_blank_lines_and_comments() {
        let plan = |body: &str| format!("# p\n\n## 5. Deviations\n\n{body}\n## 6. Next\n\nx\n");
        assert_eq!(deviations_empty(&plan("")), Some(true));
        assert_eq!(deviations_empty(&plan("<!-- one line -->\n")), Some(true));
        assert_eq!(
            deviations_empty(&plan("<!-- multi\nline -->\n\n")),
            Some(true)
        );
        assert_eq!(deviations_empty(&plan("None.\n")), Some(false));
        assert_eq!(
            deviations_empty(&plan("<!-- c -->\n- Step 1: x\n")),
            Some(false)
        );
        // The last section of the file ends at the end of the file.
        assert_eq!(deviations_empty("## 5. Deviations\n\n- x\n"), Some(false));
        assert_eq!(deviations_empty("# no section\n"), None);
    }

    #[test]
    fn the_changelog_line_is_matched_by_number_and_closed_issue() {
        let log = "## Unreleased\n\n- 027 (#147): a\n- 026 (#137): b\n";
        assert!(changelog_has(log, "027", "147"));
        assert!(!changelog_has(log, "027", "14"));
        assert!(!changelog_has(log, "028", "147"));
        // Only a line that begins with it counts.
        assert!(!changelog_has("see - 027 (#147)\n", "027", "147"));
        assert!(changelog_has("- 027 (#147): a\r\n", "027", "147"));
    }

    #[test]
    fn the_recorded_commit_is_read_from_the_header_value() {
        assert_eq!(
            recorded_commit("2026-12-17, against 97cc056, from `pull/157/head`"),
            Some("97cc056")
        );
        assert_eq!(
            recorded_commit("2026-11-27, against 5544987"),
            Some("5544987")
        );
        assert_eq!(recorded_commit("no commit"), None);
    }

    // ---- the command line ----

    #[test]
    fn parse_takes_a_chunk_and_a_pr() {
        let ok = |a: &[&str]| parse(a);
        assert_eq!(
            ok(&["028", "--pr", "170"]),
            Ok(Args {
                chunk: "028".to_string(),
                pr: 170
            })
        );
        assert_eq!(ok(&["--pr", "170", "028"]), ok(&["028", "--pr", "170"]));
        for bad in [
            &[][..],
            &["028"],
            &["--pr", "170"],
            &["28", "--pr", "170"],
            &["028", "--pr"],
            &["028", "--pr", "0"],
            &["028", "--pr", "x"],
            &["028", "--pr", "-1"],
            &["028", "--pr", "1", "--pr", "2"],
            &["028", "029", "--pr", "1"],
            &["028", "--pr", "1", "--force"],
            &["028", "--pr", "99999999999999999999"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }

    // ---- scratch repositories ----

    struct Scratch(PathBuf);

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.0
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
    }

    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("xtask-co-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    fn git(dir: &Path, args: &[&str]) -> String {
        let mut full: Vec<String> = ["-c", "user.name=t", "-c", "user.email=t@example.com"]
            .into_iter()
            .chain(["-c", "commit.gpgsign=false"])
            .map(String::from)
            .collect();
        full.extend(args.iter().map(|a| (*a).to_string()));
        let out = git_command(dir, &full).output().expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).into_owned()
    }

    fn write(dir: &Path, name: &str, body: &str) {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(path, body).expect("write");
    }

    fn read(dir: &Path, name: &str) -> String {
        std::fs::read_to_string(dir.join(name)).expect("read")
    }

    fn commit(dir: &Path, name: &str, body: &str, subject: &str) {
        write(dir, name, body);
        git(dir, &["add", "--", name]);
        git(dir, &["commit", "-q", "-m", subject]);
    }

    fn trial(from: &str) -> String {
        format!(
            "# Trial: demo\n\n- **Skill:** chunk · **Entry:** `e`\n- **Recorded:** 2026-12-05, against {from}\n- **Reads:** `README.md`\n\n## Brief\n\nb\n\n## Fixture\n\nf\n\n## Gaps\n\nNone.\n"
        )
    }

    const FOLDER: &str = "docs/chunks/009-thing";

    /// A repository on branch `chunk/009-thing`, `main` one commit behind, the three files and a
    /// `CHANGELOG.md` with the chunk's line committed on the branch.
    fn repo(name: &str) -> Scratch {
        let dir = scratch(name);
        git(&dir, &["init", "-q", "-b", "main"]);
        commit(&dir, "README.md", "x\n", "base");
        commit(&dir, ".claude/skills/chunk/SKILL.md", "# s\n", "skill");
        git(&dir, &["checkout", "-q", "-b", "chunk/009-thing"]);
        commit(&dir, &format!("{FOLDER}/spec.md"), SPEC, "spec");
        commit(&dir, &format!("{FOLDER}/plan.md"), PLAN, "plan");
        commit(&dir, &format!("{FOLDER}/log.toml"), LOG, "log");
        commit(&dir, "CHANGELOG.md", "- 009 (#77): thing\n", "changelog");
        dir
    }

    fn args() -> Args {
        Args {
            chunk: "009".to_string(),
            pr: 170,
        }
    }

    fn changed_lines(before: &str, after: &str) -> usize {
        let (b, a): (Vec<_>, Vec<_>) = (before.lines().collect(), after.lines().collect());
        assert_eq!(b.len(), a.len(), "line count changed");
        b.iter().zip(&a).filter(|(x, y)| x != y).count()
    }

    #[test]
    fn it_changes_one_line_in_each_of_the_three_files_and_a_second_run_changes_nothing() {
        let dir = repo("three");
        let out = close_out_in(&dir, &args(), "2026-12-19").expect("runs");
        for (name, before) in [("spec.md", SPEC), ("plan.md", PLAN), ("log.toml", LOG)] {
            let after = read(&dir, &format!("{FOLDER}/{name}"));
            assert_eq!(changed_lines(before, &after), 1, "{name}");
        }
        assert!(
            read(&dir, &format!("{FOLDER}/spec.md"))
                .contains("- **Status:** Implemented (PR #170, 2026-12-19)\n")
        );
        assert!(out.iter().any(|l| l.contains("spec.md")), "{out:?}");
        let tree = |d: &Path| {
            ["spec.md", "plan.md", "log.toml"].map(|n| read(d, &format!("{FOLDER}/{n}")))
        };
        let first = tree(&dir);
        let again = close_out_in(&dir, &args(), "2027-01-05").expect("runs again");
        assert_eq!(
            tree(&dir),
            first,
            "a later run on the same PR changed a file"
        );
        assert!(again.iter().any(|l| l.contains("unchanged")), "{again:?}");
        // Another PR number rewrites each line.
        let other = Args {
            chunk: "009".to_string(),
            pr: 171,
        };
        close_out_in(&dir, &other, "2027-01-05").expect("other pr");
        assert!(
            read(&dir, &format!("{FOLDER}/log.toml"))
                .contains("status = \"Historical: PR #171 (2027-01-05)\"\n")
        );
    }

    #[test]
    fn a_crlf_chunk_keeps_its_line_endings() {
        let dir = repo("crlf");
        let crlf = |s: &str| s.replace('\n', "\r\n");
        commit(&dir, &format!("{FOLDER}/spec.md"), &crlf(SPEC), "crlf spec");
        commit(&dir, &format!("{FOLDER}/plan.md"), &crlf(PLAN), "crlf plan");
        commit(&dir, &format!("{FOLDER}/log.toml"), &crlf(LOG), "crlf log");
        close_out_in(&dir, &args(), "2026-12-19").expect("runs");
        let spec = read(&dir, &format!("{FOLDER}/spec.md"));
        assert!(spec.contains("- **Status:** Implemented (PR #170, 2026-12-19)\r\n"));
        assert!(
            !spec.replace("\r\n", "").contains('\n'),
            "a bare LF appeared"
        );
    }

    #[test]
    fn a_symlinked_folder_or_file_is_refused_and_nothing_is_written() {
        let other = scratch("link-target");
        for name in ["spec.md", "plan.md", "log.toml"] {
            write(
                &other,
                name,
                &read(&repo("link-src"), &format!("{FOLDER}/{name}")),
            );
        }
        let before = |n: &str| read(&other, n);
        let kept = ["spec.md", "plan.md", "log.toml"].map(before);

        // The folder is a symlink.
        let dir = repo("link-folder");
        std::fs::remove_dir_all(dir.join(FOLDER)).expect("remove");
        std::os::unix::fs::symlink(&*other, dir.join(FOLDER)).expect("symlink");
        let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("folder symlink");
        assert!(err.contains("symlink"), "{err}");

        // One file is a symlink: the other two must stay as they were.
        for victim in ["spec.md", "plan.md", "log.toml"] {
            let dir = repo(&format!("link-{victim}"));
            let target = other.join(victim);
            std::fs::remove_file(dir.join(format!("{FOLDER}/{victim}"))).expect("remove");
            std::os::unix::fs::symlink(&target, dir.join(format!("{FOLDER}/{victim}")))
                .expect("symlink");
            let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("file symlink");
            assert!(err.contains("symlink"), "{victim}: {err}");
            for name in ["spec.md", "plan.md", "log.toml"] {
                if name != victim {
                    let orig = match name {
                        "spec.md" => SPEC,
                        "plan.md" => PLAN,
                        _ => LOG,
                    };
                    assert_eq!(
                        read(&dir, &format!("{FOLDER}/{name}")),
                        orig,
                        "{victim}/{name}"
                    );
                }
            }
        }
        // The targets of the symlinks were never written.
        assert_eq!(["spec.md", "plan.md", "log.toml"].map(before), kept);
    }

    #[test]
    fn a_log_that_does_not_parse_fails_naming_the_path_and_writes_nothing() {
        let dir = repo("brokenlog");
        commit(&dir, &format!("{FOLDER}/log.toml"), "title = \n", "bad log");
        let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("fails");
        assert!(err.contains("log.toml"), "{err}");
        assert_eq!(read(&dir, &format!("{FOLDER}/spec.md")), SPEC);
        assert_eq!(read(&dir, &format!("{FOLDER}/plan.md")), PLAN);
    }

    #[test]
    fn a_missing_status_line_fails_and_writes_nothing() {
        let dir = repo("nostatus");
        commit(
            &dir,
            &format!("{FOLDER}/plan.md"),
            "# plan\n\nno status here\n",
            "bad plan",
        );
        let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("fails");
        assert!(err.contains("plan.md"), "{err}");
        assert_eq!(read(&dir, &format!("{FOLDER}/spec.md")), SPEC);
        assert_eq!(read(&dir, &format!("{FOLDER}/log.toml")), LOG);
        // A missing file fails the same way.
        let dir = repo("nolog");
        std::fs::remove_file(dir.join(format!("{FOLDER}/log.toml"))).expect("remove");
        let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("fails");
        assert!(err.contains("log.toml"), "{err}");
        assert_eq!(read(&dir, &format!("{FOLDER}/spec.md")), SPEC);
    }

    fn todos(lines: &[String]) -> Vec<&str> {
        lines
            .iter()
            .filter_map(|l| l.strip_prefix("todo: "))
            .collect()
    }

    #[test]
    fn a_finished_chunk_reports_nothing_and_each_unmet_check_is_reported() {
        let dir = repo("reports");
        // Plan with a filled Deviations section and a spec with every item ticked or noted.
        let spec = SPEC.replace("- [ ] Left without a word.\n", "");
        commit(&dir, &format!("{FOLDER}/spec.md"), &spec, "tidy spec");
        commit(
            &dir,
            &format!("{FOLDER}/plan.md"),
            &PLAN.replace("<!-- fill in -->", "None."),
            "plan",
        );
        let out = close_out_in(&dir, &args(), "2026-12-19").expect("runs");
        assert_eq!(todos(&out), Vec::<&str>::new(), "{out:?}");

        // Each unmet check by itself: an unticked item, the changelog, the deviations.
        let dir = repo("reports2");
        commit(&dir, "CHANGELOG.md", "- 009 (#78): other\n", "changelog");
        let out = close_out_in(&dir, &args(), "2026-12-19").expect("runs");
        let todos = todos(&out);
        assert_eq!(todos.len(), 3, "{todos:?}");
        assert!(
            todos.iter().any(|t| t.contains("Left without a word.")),
            "{todos:?}"
        );
        assert!(
            todos
                .iter()
                .any(|t| t.contains("CHANGELOG.md") && t.contains("- 009 (#77)")),
            "{todos:?}"
        );
        assert!(todos.iter().any(|t| t.contains("Deviations")), "{todos:?}");
    }

    #[test]
    fn a_trial_recorded_on_this_branch_without_the_pr_ref_is_reported() {
        let dir = repo("trials");
        let head = git(&dir, &["rev-parse", "--short=7", "HEAD"])
            .trim()
            .to_string();
        let base = git(&dir, &["rev-parse", "--short=7", "main"])
            .trim()
            .to_string();
        // One trial recorded against a commit of the branch, one against main's, one with the ref.
        commit(
            &dir,
            ".claude/skills/chunk/trials/on-branch.md",
            &trial(&head).replace("demo", "on-branch"),
            "t1",
        );
        commit(
            &dir,
            ".claude/skills/chunk/trials/on-main.md",
            &trial(&base).replace("demo", "on-main"),
            "t2",
        );
        commit(
            &dir,
            ".claude/skills/chunk/trials/has-ref.md",
            &trial(&format!("{head}, from `pull/170/head`")).replace("demo", "has-ref"),
            "t3",
        );
        let out = close_out_in(&dir, &args(), "2026-12-19").expect("runs");
        let found: Vec<&str> = todos(&out)
            .into_iter()
            .filter(|t| t.contains("trials/"))
            .collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(
            found[0].contains("on-branch.md") && found[0].contains("pull/170/head"),
            "{found:?}"
        );
    }

    #[test]
    fn a_malformed_trial_file_fails_naming_the_file() {
        let dir = repo("badtrial");
        commit(
            &dir,
            ".claude/skills/chunk/trials/bad.md",
            "# not a trial\n",
            "bad",
        );
        let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("fails");
        assert!(
            err.contains("trials/bad.md") && err.contains("malformed"),
            "{err}"
        );
        // The failure came before any write.
        assert_eq!(read(&dir, &format!("{FOLDER}/spec.md")), SPEC);
        assert_eq!(read(&dir, &format!("{FOLDER}/plan.md")), PLAN);
        assert_eq!(read(&dir, &format!("{FOLDER}/log.toml")), LOG);
    }

    #[test]
    fn a_symlinked_changelog_fails_and_writes_nothing() {
        let dir = repo("linkchangelog");
        std::fs::remove_file(dir.join("CHANGELOG.md")).expect("remove");
        std::os::unix::fs::symlink(dir.join("README.md"), dir.join("CHANGELOG.md"))
            .expect("symlink");
        let err = close_out_in(&dir, &args(), "2026-12-19").expect_err("fails");
        assert!(
            err.contains("CHANGELOG.md") && err.contains("symlink"),
            "{err}"
        );
        assert_eq!(read(&dir, &format!("{FOLDER}/spec.md")), SPEC);
        assert_eq!(read(&dir, &format!("{FOLDER}/plan.md")), PLAN);
        assert_eq!(read(&dir, &format!("{FOLDER}/log.toml")), LOG);
    }

    #[test]
    fn the_recorded_commit_comes_from_the_parsed_header() {
        let dir = repo("title");
        let head = git(&dir, &["rev-parse", "--short=7", "HEAD"])
            .trim()
            .to_string();
        let text = trial(&head).replace(
            "**Entry:** `e`",
            "**Entry:** `e` **Recorded:** 2000-01-01, against 1234567",
        );
        assert_eq!(
            crate::check_docs::trials::recorded(&text),
            Some(format!("2026-12-05, against {head}").as_str())
        );
        commit(&dir, ".claude/skills/chunk/trials/demo.md", &text, "t");
        let out = close_out_in(&dir, &args(), "2026-12-19").expect("runs");
        let found: Vec<&str> = todos(&out)
            .into_iter()
            .filter(|t| t.contains("trials/"))
            .collect();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains(&head), "{found:?}");
    }

    #[test]
    fn text_from_the_chunk_is_escaped_in_the_report() {
        let dir = repo("escape");
        let spec = SPEC.replace("Left without a word.", "evil \u{202e}x\u{1b}y");
        commit(&dir, &format!("{FOLDER}/spec.md"), &spec, "evil");
        let out = close_out_in(&dir, &args(), "2026-12-19")
            .expect("runs")
            .join("\n");
        assert!(
            !out.contains('\u{202e}') && !out.contains('\u{1b}'),
            "{out:?}"
        );
        assert!(out.contains("\\u{202e}"), "{out:?}");
    }

    #[test]
    fn the_source_never_spawns_gh() {
        let src = include_str!("close_out.rs");
        let production = src.split("#[cfg(test)]\nmod tests").next().expect("split");
        let spawn = ["Command::new(\"", "g", "h\")"].concat();
        assert!(!production.contains(&spawn));
        assert!(!production.contains("\"gh\""));
    }
}
