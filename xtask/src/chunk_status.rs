//! `cargo xtask chunk status`: the stage of a chunk and the facts it rests on (028-R2, R3).
//!
//! Read-only and offline: it reads the chunk folder and runs `git` (never the GitHub CLI), and
//! prints one `key: value` per line. Text taken from the repository is data and is printed
//! escaped (xtask-10). The claim, fork and merged-head checks stay with the command it prints.

use std::fmt::Write as _;
use std::path::Path;

use crate::log::{
    REVIEW_AGENTS, find_chunk_folder, is_counts, read_locked, reject_symlink, repo_top, show,
};
use crate::metrics::git_command;

/// `chunk status [--chunk <NNN>]`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) chunk: Option<String>,
}

/// Whether `s` is a chunk number: exactly three ASCII digits.
pub(crate) fn is_chunk_number(s: &str) -> bool {
    s.len() == 3 && s.bytes().all(|b| b.is_ascii_digit())
}

/// Parses what follows `chunk`: `status [--chunk <NNN>]`.
pub(crate) fn parse(args: &[&str]) -> Result<Args, String> {
    const USAGE: &str = "chunk status [--chunk <NNN>]";
    let Some((&"status", rest)) = args.split_first() else {
        return Err(format!("`chunk` takes `status`: {USAGE}"));
    };
    let mut chunk = None;
    let mut rest = rest.iter();
    while let Some(&arg) = rest.next() {
        if arg == "--chunk" {
            if chunk.is_some() {
                return Err("`--chunk` given twice".to_string());
            }
            match rest.next() {
                Some(&n) if is_chunk_number(n) => {
                    chunk = Some(n.to_string());
                }
                Some(&n) => return Err(format!("`--chunk` needs three digits, got `{n}`")),
                None => return Err("`--chunk` needs a chunk number (three digits)".to_string()),
            }
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag `{arg}` for `chunk status`: {USAGE}"));
        } else {
            return Err(format!(
                "`chunk status` takes no argument, got `{arg}`: {USAGE}"
            ));
        }
    }
    Ok(Args { chunk })
}

/// The facts the stage rules of spec 4.2 rest on.
#[derive(Debug, PartialEq, Eq)]
struct Facts {
    /// The status word of the spec (`Draft`, `Accepted`, `Implemented`).
    spec_word: String,
    /// Steps ticked and steps in total; `None` when the chunk has no plan.
    plan: Option<(usize, usize)>,
    /// How many `review` lines the log holds.
    reviews: usize,
    /// The status word of the log (`Living`, `Historical`).
    log_word: String,
}

/// The stage and the rule that picked it, in the order of spec 4.2.
fn infer_stage(facts: &Facts) -> String {
    let Facts {
        spec_word,
        plan,
        reviews,
        log_word,
    } = facts;
    match (spec_word.as_str(), *plan) {
        ("Implemented", _) if log_word == "Historical" => {
            "7: close-out done; run the gh command to tell waiting from merged".to_string()
        }
        ("Implemented", _) => "7: close-out unfinished".to_string(),
        ("Draft", _) => "1/2 (spec is Draft)".to_string(),
        ("Accepted", None) => "3 (spec Accepted, no plan)".to_string(),
        ("Accepted", Some((ticked, total))) if total > 0 && ticked < total => {
            "4 (the plan has unticked steps)".to_string()
        }
        ("Accepted", Some((_, total))) if total > 0 && *reviews == 0 => {
            "5 (all steps ticked, no review line)".to_string()
        }
        ("Accepted", Some((_, total))) if total > 0 => {
            "6, or 7 before the close-out commit (a review line exists; the gh command tells which)"
                .to_string()
        }
        _ => {
            let plan = plan.map_or("no plan".to_string(), |(t, n)| {
                format!("plan {t} of {n} steps ticked")
            });
            format!(
                "unknown: spec {}, {plan}, {reviews} review lines, log {}",
                escape(spec_word),
                escape(log_word)
            )
        }
    }
}

/// Whether `c` is in the listed set of invisible format characters: soft hyphen, bidi marks,
/// zero-width characters, interlinear annotation marks, tag characters, the Arabic and Syriac
/// prepended marks, Kaithi and Egyptian format controls, shorthand format controls and
/// musical symbol format controls. It is a list of known ranges, not every Unicode `Cf`
/// character. The one set that `escape` and the argument display of `select` both use
/// (xtask-10).
pub(crate) fn is_format_char(c: char) -> bool {
    matches!(c,
        '\u{ad}' | '\u{600}'..='\u{605}' | '\u{61c}' | '\u{6dd}' | '\u{70f}'
        | '\u{890}'..='\u{891}' | '\u{8e2}' | '\u{180e}' | '\u{200b}'..='\u{200f}'
        | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{feff}'
        | '\u{fff9}'..='\u{fffb}' | '\u{110bd}' | '\u{110cd}' | '\u{13430}'..='\u{1343f}'
        | '\u{1bca0}'..='\u{1bca3}' | '\u{1d173}'..='\u{1d17a}' | '\u{e0000}'..='\u{e007f}')
}

/// `text` with control and format characters (bidi marks, zero-width characters) written as
/// `\u{xxxx}`. Not `str::escape_debug`, which also escapes quotes and backslashes (xtask-10).
pub(crate) fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        if c.is_control() || is_format_char(c) {
            let _ = write!(out, "\\u{{{:04x}}}", c as u32);
        } else {
            out.push(c);
        }
    }
    out
}

/// The first word of a status text, up to a space or `(`, without a trailing `:`.
fn status_word(text: &str) -> &str {
    let end = text.find([' ', '(']).unwrap_or(text.len());
    text[..end].trim_end_matches(':')
}

/// Whether `branch` is exactly `chunk/<digits>-<slug>` with a slug of `a-z`, `0-9` and `-`.
fn is_chunk_branch(branch: &str) -> bool {
    let Some(rest) = branch.strip_prefix("chunk/") else {
        return false;
    };
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    let slug = &rest[digits..];
    digits > 0
        && slug.len() > 1
        && slug.starts_with('-')
        && slug[1..]
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
}

/// Whether `text` is a `review` entry: `review <agent> <b>/<s>/<n>[: <text>]`, the format
/// `log review` writes. One strict reader (xtask-16): a legacy free-text line is not one.
fn is_review_text(text: &str) -> bool {
    let Some(rest) = text.strip_prefix("review ") else {
        return false;
    };
    let Some((agent, rest)) = rest.split_once(' ') else {
        return false;
    };
    if !REVIEW_AGENTS.contains(&agent) {
        return false;
    }
    let (counts, note) = match rest.split_once(':') {
        Some((counts, note)) => (counts, Some(note)),
        None => (rest, None),
    };
    is_counts(counts) && note.is_none_or(|n| n.starts_with(' ') && !n.trim().is_empty())
}

/// The `review` entries of a log, as their text (without the date and the tag), in order.
pub(crate) fn review_lines(log: &str) -> Vec<String> {
    show(log, &["done".to_string()], None, false)
        .iter()
        .filter_map(|line| {
            // `- <date> done <text>`: the date has no space.
            let text = line.splitn(4, ' ').nth(3)?;
            is_review_text(text).then(|| text.to_string())
        })
        .collect()
}

/// A step of the plan.
#[derive(Debug, PartialEq, Eq)]
struct Step {
    /// The step number as written (`2`).
    number: String,
    /// The heading without `### `.
    title: String,
    ticked: bool,
    /// The backticked names of the `**Files:**` line.
    files: Vec<String>,
}

#[derive(Debug, PartialEq, Eq)]
struct Plan {
    status: String,
    steps: Vec<Step>,
}

/// The text of the first `- **Status:**` line of `text`.
pub(crate) fn status_line(text: &str) -> Option<String> {
    header_line(text, "Status")
}

/// Reads the plan: its status line and its `### Step N:` sections, each with the first
/// `- [ ]`/`- [x]` line (an error when missing) and the backticked names of `- **Files:**`.
fn parse_plan(text: &str) -> Result<Plan, String> {
    let status = status_line(text).ok_or("the plan has no `- **Status:**` line")?;
    let mut steps: Vec<Step> = Vec::new();
    let mut ticked: Option<bool> = None;
    let mut open = false;
    let finish = |steps: &mut Vec<Step>, ticked: &mut Option<bool>| -> Result<(), String> {
        if let Some(step) = steps.last_mut() {
            step.ticked = ticked.take().ok_or_else(|| {
                format!("{} has no checkbox line (`- [ ]` or `- [x]`)", step.title)
            })?;
        }
        Ok(())
    };
    for raw in text.lines() {
        let line = raw.trim_end_matches('\r');
        if let Some(title) = line.strip_prefix("### ") {
            if open {
                finish(&mut steps, &mut ticked)?;
                open = false;
            }
            let number = title
                .strip_prefix("Step ")
                .map(|r| r.bytes().take_while(u8::is_ascii_digit).count())
                .filter(|n| *n > 0)
                .map(|n| title["Step ".len().."Step ".len() + n].to_string());
            if let Some(number) = number {
                steps.push(Step {
                    number,
                    title: title.to_string(),
                    ticked: false,
                    files: Vec::new(),
                });
                open = true;
            }
        } else if line.starts_with("## ") {
            if open {
                finish(&mut steps, &mut ticked)?;
                open = false;
            }
        } else if open {
            if ticked.is_none()
                && (line.starts_with("- [ ] ")
                    || line.starts_with("- [x] ")
                    || line.starts_with("- [X] "))
            {
                ticked = Some(!line.starts_with("- [ ] "));
            } else if let (Some(files), Some(step)) =
                (line.strip_prefix("- **Files:**"), steps.last_mut())
            {
                step.files = files
                    .split('`')
                    .skip(1)
                    .step_by(2)
                    .map(str::to_string)
                    .collect();
            }
        }
    }
    if open {
        finish(&mut steps, &mut ticked)?;
    }
    Ok(Plan { status, steps })
}

/// `step N` for the first unticked step whose file list names `path` (else the first step that
/// does), or `stray`. A name ending in `/` covers what is under it. `path` is a literal from git
/// (xtask-17).
fn tag_path(plan: &Plan, path: &str) -> String {
    let names = |step: &&Step| {
        step.files
            .iter()
            .any(|f| f == path || (f.ends_with('/') && path.starts_with(f.as_str())))
    };
    plan.steps
        .iter()
        .filter(|s| !s.ticked)
        .find(names)
        .or_else(|| plan.steps.iter().find(names))
        .map_or_else(|| "stray".to_string(), |s| format!("step {}", s.number))
}

/// Runs git in `root` (the caller's repository variables cleared, xtask-11); its stdout, or the
/// first line of its stderr.
pub(crate) fn git(root: &Path, args: &[&str]) -> Result<String, String> {
    let args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
    let out = git_command(root, &args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(escape(err.lines().next().unwrap_or("git failed")))
    }
}

/// The line of a `- **<key>:**` header of the spec, trimmed.
pub(crate) fn header_line(text: &str, key: &str) -> Option<String> {
    let prefix = format!("- **{key}:**");
    text.lines().find_map(|l| {
        l.trim_end_matches('\r')
            .strip_prefix(&prefix)
            .map(|s| s.trim().to_string())
    })
}

/// A plain file's text, or `None` when it is absent; a symlink is refused (xtask-18).
pub(crate) fn read_optional(path: &Path) -> Result<Option<String>, String> {
    reject_symlink(path)?;
    if std::fs::symlink_metadata(path).is_err() {
        return Ok(None);
    }
    read_locked(path).map(Some)
}

/// The issue number (digits after `#`) and the tier word of the spec header.
pub(crate) fn issue_and_tier(spec: &str) -> (Option<String>, Option<String>) {
    let issue = header_line(spec, "Issue").and_then(|l| {
        let rest = l.strip_prefix('#')?;
        let n = rest.bytes().take_while(u8::is_ascii_digit).count();
        (n > 0).then(|| rest[..n].to_string())
    });
    let tier = header_line(spec, "Kind")
        .and_then(|l| {
            l.split_once("**Tier:**")
                .map(|(_, r)| r.split_whitespace().next().unwrap_or("").to_string())
        })
        .filter(|t| !t.is_empty());
    (issue, tier)
}

/// The commits on the branch: counted since the plan commit (the newest `docs: add the ... plan
/// (#<issue>)`), else since `main`.
fn commits_summary(root: &Path, issue: Option<&str>) -> Result<String, String> {
    let base = ["main", "origin/main"].into_iter().find(|b| {
        git(
            root,
            &[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{b}^{{commit}}"),
            ],
        )
        .is_ok()
    });
    let Some(base) = base else {
        return Ok("unknown (no main or origin/main)".to_string());
    };
    let subjects = git(root, &["log", "--format=%s", &format!("{base}..HEAD")])?;
    let subjects: Vec<&str> = subjects.lines().collect();
    let ending = issue.map(|i| format!("plan (#{i})"));
    let at = ending.and_then(|e| {
        subjects
            .iter()
            .position(|s| s.starts_with("docs: add the") && s.ends_with(&e))
    });
    Ok(match at {
        Some(n) => format!("{n} since the plan commit"),
        None => format!("{} since {base}", subjects.len()),
    })
}

/// The uncommitted paths, as git prints them (literals, xtask-17). `--no-optional-locks` keeps
/// `git status` from refreshing the index (R2).
fn uncommitted_paths(root: &Path) -> Result<Vec<String>, String> {
    let porcelain = git(
        root,
        &[
            "--no-optional-locks",
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
        ],
    )?;
    let mut paths = Vec::new();
    let mut entries = porcelain.split('\0').filter(|e| !e.is_empty());
    while let Some(entry) = entries.next() {
        let (xy, path) = entry.split_at(entry.len().min(3));
        if xy.contains(['R', 'C']) {
            entries.next(); // the original name of a rename or copy
        }
        paths.push(path.to_string());
    }
    Ok(paths)
}

/// Whether the branch is on `origin`, by `git ls-remote`; a failure is `unknown`, not `not pushed`.
fn origin_state(root: &Path, branch: &str) -> String {
    if !is_chunk_branch(branch) {
        return "unknown (not a chunk branch)".to_string();
    }
    match git(root, &["ls-remote", "--heads", "origin", branch]) {
        Ok(out) => {
            let want = format!("\trefs/heads/{branch}");
            if out.lines().any(|l| l.ends_with(&want)) {
                "pushed".to_string()
            } else {
                "not pushed".to_string()
            }
        }
        Err(e) => format!("unknown ({e})"),
    }
}

/// The status lines of the facts of chunk `chunk` (the folder `find_chunk_folder` picks) in the
/// repository at `root`.
fn gather(root: &Path, chunk: Option<&str>) -> Result<Vec<String>, String> {
    let folder = find_chunk_folder(root, chunk)?;
    reject_symlink(&folder)?;
    let name = folder
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let spec = read_optional(&folder.join("spec.md"))?
        .ok_or_else(|| format!("{} has no spec.md", folder.display()))?;
    let plan_text = read_optional(&folder.join("plan.md"))?;
    let log_text = read_optional(&folder.join("log.md"))?;

    let spec_status = header_line(&spec, "Status").ok_or("the spec has no `- **Status:**` line")?;
    let (issue, tier) = issue_and_tier(&spec);
    let plan = plan_text.as_deref().map(parse_plan).transpose()?;
    let reviews = log_text.as_deref().map_or_default(review_lines);
    let log_status = log_text.as_deref().and_then(status_line);

    let branch = git(root, &["rev-parse", "--abbrev-ref", "HEAD"])?
        .trim_end()
        .to_string();

    let commits = commits_summary(root, issue.as_deref())?;
    let paths = uncommitted_paths(root)?;
    let origin = origin_state(root, &branch);

    let facts = Facts {
        spec_word: status_word(&spec_status).to_string(),
        plan: plan
            .as_ref()
            .map(|p| (p.steps.iter().filter(|s| s.ticked).count(), p.steps.len())),
        reviews: reviews.len(),
        log_word: log_status
            .as_deref()
            .map_or(String::new(), |s| status_word(s).to_string()),
    };

    let mut out = vec![
        format!("chunk: {}", escape(&name)),
        format!("branch: {}", escape(&branch)),
        format!(
            "issue: {}",
            issue
                .as_ref()
                .map_or("unknown".to_string(), |i| format!("#{i}"))
        ),
        format!("spec: {}", escape(&spec_status)),
        format!(
            "tier: {}",
            tier.as_deref().map_or("unknown".to_string(), escape)
        ),
    ];
    out.push(match &plan {
        None => "plan: none".to_string(),
        Some(p) => {
            let (ticked, total) = facts.plan.unwrap_or((0, 0));
            let first = p
                .steps
                .iter()
                .find(|s| !s.ticked)
                .map_or("none".to_string(), |s| escape(&s.title));
            format!(
                "plan: {}; {ticked} of {total} steps ticked; first unticked: {first}",
                escape(&p.status)
            )
        }
    });
    out.push(format!("commits: {commits}"));
    out.push(format!("reviews: {}", reviews.len()));
    out.extend(reviews.iter().map(|r| format!("  {}", escape(r))));
    out.push(format!(
        "log: {}",
        log_status.as_deref().map_or("absent".to_string(), escape)
    ));
    if paths.is_empty() {
        out.push("uncommitted: none".to_string());
    } else {
        out.push(format!("uncommitted: {}", paths.len()));
        for path in &paths {
            let tag = plan
                .as_ref()
                .map_or("stray".to_string(), |p| tag_path(p, path));
            out.push(format!("  {} ({tag})", escape(path)));
        }
    }
    out.push(format!("origin: {origin}"));
    let stage = if is_chunk_branch(&branch) {
        infer_stage(&facts)
    } else {
        "unknown (the branch is not chunk/<NNN>-<slug>)".to_string()
    };
    if is_chunk_branch(&branch) {
        out.push(format!(
            "gh: gh pr list --head {branch} --state all --limit 1000 --json number,state,isCrossRepository,headRefOid"
        ));
    }
    out.push(format!("stage: {stage}"));
    Ok(out)
}

/// Runs `chunk status`.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    let root = repo_top()?;
    for line in gather(&root, args.chunk.as_deref())? {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::metrics::git_command;
    use std::path::{Path, PathBuf};

    fn facts(spec: &str, plan: Option<(usize, usize)>, reviews: usize, log: &str) -> Facts {
        Facts {
            spec_word: spec.to_string(),
            plan,
            reviews,
            log_word: log.to_string(),
        }
    }

    #[test]
    fn a_draft_spec_is_stage_1_2() {
        assert!(infer_stage(&facts("Draft", None, 0, "Living")).starts_with("1/2"));
        // A plan or a review line does not change what a Draft spec means.
        assert!(infer_stage(&facts("Draft", Some((1, 3)), 1, "Living")).starts_with("1/2"));
    }

    #[test]
    fn an_accepted_spec_without_a_plan_is_stage_3() {
        assert!(infer_stage(&facts("Accepted", None, 0, "Living")).starts_with("3 "));
    }

    #[test]
    fn unticked_steps_are_stage_4() {
        let s = infer_stage(&facts("Accepted", Some((1, 3)), 0, "Living"));
        assert!(s.starts_with("4 "), "{s}");
        // Even with a review line from an earlier round: unticked work comes first.
        let s = infer_stage(&facts("Accepted", Some((0, 3)), 2, "Living"));
        assert!(s.starts_with("4 "), "{s}");
    }

    #[test]
    fn all_ticked_without_a_review_line_is_stage_5() {
        let s = infer_stage(&facts("Accepted", Some((3, 3)), 0, "Living"));
        assert!(s.starts_with("5 "), "{s}");
    }

    #[test]
    fn all_ticked_with_a_review_line_is_stage_6_or_7() {
        let s = infer_stage(&facts("Accepted", Some((3, 3)), 1, "Living"));
        assert!(s.starts_with("6, or 7 before the close-out commit"), "{s}");
    }

    #[test]
    fn implemented_with_a_historical_log_is_close_out_done() {
        let s = infer_stage(&facts("Implemented", Some((3, 3)), 2, "Historical"));
        assert_eq!(
            s,
            "7: close-out done; run the gh command to tell waiting from merged"
        );
    }

    #[test]
    fn implemented_without_a_historical_log_is_close_out_unfinished() {
        let s = infer_stage(&facts("Implemented", Some((3, 3)), 2, "Living"));
        assert_eq!(s, "7: close-out unfinished");
    }

    #[test]
    fn an_unmatched_state_is_unknown_with_the_facts() {
        // An Accepted spec whose plan has no steps, and a status word nobody knows.
        let s = infer_stage(&facts("Accepted", Some((0, 0)), 0, "Living"));
        assert!(s.starts_with("unknown: "), "{s}");
        assert!(s.contains("Accepted") && s.contains("0 of 0"), "{s}");
        let s = infer_stage(&facts("Withdrawn", None, 0, "Living"));
        assert!(s.starts_with("unknown: ") && s.contains("Withdrawn"), "{s}");
    }

    #[test]
    fn only_review_lines_count_and_a_legacy_line_does_not() {
        let log = "\
# 9 log: x

- **Status:** Living (2026-12-18)

- 2026-12-18T10:00Z done review review-code 0/2/3: two fixed
- 2026-12-18T10:01Z done review-code found nothing, 0 blockers
- 2026-12-18T10:02Z done review nobody 0/0/0
- 2026-12-18T10:03Z done review review-docs 0/0
- 2026-12-18T10:04Z done review review-docs 1/0/0
- 2026-12-18T10:05Z surprise review review-code 0/0/0
- 2026-12-18T10:06Z done review review-security 0/0/0:x
- 2026-12-18T10:07Z done review review-spec 0/0/0: ok

## Metrics
";
        assert_eq!(
            review_lines(log),
            vec![
                "review review-code 0/2/3: two fixed",
                "review review-docs 1/0/0",
                "review review-spec 0/0/0: ok",
            ]
        );
        let crlf = log.replace('\n', "\r\n");
        assert_eq!(review_lines(&crlf), review_lines(log));
    }

    #[test]
    fn status_words_are_cut_at_a_space_a_paren_or_a_colon() {
        assert_eq!(status_word("Accepted (2026-12-18)"), "Accepted");
        assert_eq!(
            status_word("Implemented (PR #1, 2026-12-18)"),
            "Implemented"
        );
        assert_eq!(
            status_word("Historical: PR #160 (2026-12-18)"),
            "Historical"
        );
        assert_eq!(status_word("Living (2026-12-18)"), "Living");
        assert_eq!(status_word("Draft"), "Draft");
    }

    #[test]
    fn a_chunk_branch_name_is_checked_exactly() {
        assert!(is_chunk_branch("chunk/161-workflow-tools"));
        assert!(is_chunk_branch("chunk/1-a"));
        for bad in [
            "main",
            "chunk/",
            "chunk/161",
            "chunk/161-",
            "chunk/x-y",
            "chunk/161-A",
            "chunk/161-a b",
            "chunk/161-a/b",
            "chunk/161-a\n",
            "chunk/-1-a",
            "xchunk/161-a",
        ] {
            assert!(!is_chunk_branch(bad), "{bad:?}");
        }
    }

    #[test]
    fn control_and_bidi_characters_are_escaped_but_quotes_are_not() {
        assert_eq!(escape("a\nb\u{1b}[0m"), "a\\u{000a}b\\u{001b}[0m");
        assert_eq!(
            escape("x\u{202e}y\u{2066}z\u{200b}"),
            "x\\u{202e}y\\u{2066}z\\u{200b}"
        );
        assert_eq!(escape("it's \"q\" \\ done"), "it's \"q\" \\ done");
    }

    #[test]
    fn parse_takes_status_and_an_optional_chunk() {
        assert_eq!(parse(&["status"]), Ok(Args { chunk: None }));
        assert_eq!(
            parse(&["status", "--chunk", "028"]),
            Ok(Args {
                chunk: Some("028".to_string())
            })
        );
        for bad in [
            &[][..],
            &["other"],
            &["status", "--chunk"],
            &["status", "--chunk", "28"],
            &["status", "--chunk", "028", "--chunk", "029"],
            &["status", "--x"],
            &["status", "extra"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }

    const PLAN: &str = "\
# 9 plan

- **Status:** Accepted (2026-12-18)

## 2. Steps

### Step 1: first (R1)

- [x] **Who:** builder
- **Files:** `a/one.rs`, `docs/` (the dir)
- **Test first:** none

### Step 2: second (R2)

- [ ] **Who:** builder
- **Files:** `b/two.rs` (new), `a/one.rs`

### Step 3: third

- [ ] **Who:** main session
- **Files:** `c.md`

## 3. Final verification

- [ ] not a step
";

    #[test]
    fn the_plan_is_read_into_steps_with_ticks_and_files() {
        let plan = parse_plan(PLAN).expect("parses");
        assert_eq!(plan.status, "Accepted (2026-12-18)");
        assert_eq!(plan.steps.len(), 3);
        assert_eq!(
            plan.steps.iter().map(|s| s.ticked).collect::<Vec<_>>(),
            [true, false, false]
        );
        assert_eq!(plan.steps[1].number, "2");
        assert_eq!(plan.steps[1].files, ["b/two.rs", "a/one.rs"]);
        assert_eq!(plan.steps[1].title, "Step 2: second (R2)");
        let crlf = parse_plan(&PLAN.replace('\n', "\r\n")).expect("parses");
        assert_eq!(crlf, plan);
    }

    #[test]
    fn a_step_without_a_checkbox_is_an_error() {
        let text = "- **Status:** Accepted (2026-12-18)\n\n### Step 1: x\n\n- **Files:** `a`\n";
        let err = parse_plan(text).expect_err("no checkbox");
        assert!(err.contains("Step 1") && err.contains("checkbox"), "{err}");
    }

    #[test]
    fn a_changed_path_is_tagged_with_its_step_or_stray() {
        let plan = parse_plan(PLAN).expect("parses");
        // Named by step 1 (ticked) and step 2 (unticked): the unticked one wins.
        assert_eq!(tag_path(&plan, "a/one.rs"), "step 2");
        assert_eq!(tag_path(&plan, "b/two.rs"), "step 2");
        assert_eq!(tag_path(&plan, "c.md"), "step 3");
        // A name ending in `/` covers what is under it; only the ticked step 1 names it.
        assert_eq!(tag_path(&plan, "docs/x/y.md"), "step 1");
        assert_eq!(tag_path(&plan, "z.rs"), "stray");
        assert_eq!(tag_path(&plan, "b/two.rs.bak"), "stray");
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
        let dir = std::env::temp_dir().join(format!("xtask-cs-{name}-{}", std::process::id()));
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

    fn commit(dir: &Path, name: &str, body: &str, subject: &str) {
        write(dir, name, body);
        git(dir, &["add", "--", name]);
        git(dir, &["commit", "-q", "-m", subject]);
    }

    const SPEC: &str = "\
# 009: thing

- **Status:** Accepted (2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3 · **Depends on:** none
- **Issue:** #77, the chunk issue
";

    const LOG: &str = "\
# 009 log: thing

- **Status:** Living (2026-12-18)

- 2026-12-18T10:00Z done review review-code 0/1/2: fixed

## Metrics
";

    /// A repository on branch `branch` with `main` one commit behind, the spec committed.
    fn repo(name: &str, branch: &str) -> Scratch {
        let dir = scratch(name);
        git(&dir, &["init", "-q", "-b", "main"]);
        commit(&dir, "README.md", "x\n", "base");
        git(&dir, &["checkout", "-q", "-b", branch]);
        commit(
            &dir,
            "docs/chunks/009-thing/spec.md",
            SPEC,
            "docs: draft (#77)",
        );
        dir
    }

    fn key<'a>(lines: &'a [String], key: &str) -> Option<&'a str> {
        lines
            .iter()
            .find_map(|l| l.strip_prefix(&format!("{key}: ")))
    }

    fn tree(dir: &Path) -> Vec<(String, Vec<u8>)> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<(String, Vec<u8>)>) {
            let mut entries: Vec<_> = std::fs::read_dir(dir)
                .expect("read_dir")
                .map(|e| e.expect("entry").path())
                .collect();
            entries.sort();
            for path in entries {
                if path.file_name().is_some_and(|n| n == ".git") {
                    continue;
                }
                if path.is_dir() {
                    walk(base, &path, out);
                } else {
                    let rel = path.strip_prefix(base).expect("under base");
                    out.push((
                        rel.display().to_string(),
                        std::fs::read(&path).expect("read"),
                    ));
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out
    }

    #[test]
    fn status_prints_every_key_and_changes_nothing() {
        let dir = repo("keys", "chunk/009-thing");
        commit(
            &dir,
            "docs/chunks/009-thing/plan.md",
            PLAN,
            "docs: add the thing plan (#77)",
        );
        commit(&dir, "docs/chunks/009-thing/log.md", LOG, "log");
        commit(&dir, "a/one.rs", "1\n", "work");
        write(&dir, "b/two.rs", "new\n");
        write(&dir, "zzz.txt", "stray\n");
        let before = tree(&dir);
        let refs_before = git(&dir, &["for-each-ref"]);
        let lines = gather(&dir, Some("009")).expect("gathers");
        assert_eq!(tree(&dir), before, "the working tree changed (R2)");
        assert_eq!(git(&dir, &["for-each-ref"]), refs_before);
        for k in [
            "chunk",
            "branch",
            "issue",
            "spec",
            "tier",
            "plan",
            "commits",
            "reviews",
            "log",
            "uncommitted",
            "origin",
            "stage",
        ] {
            assert!(key(&lines, k).is_some(), "missing {k}: {lines:#?}");
        }
        assert_eq!(key(&lines, "chunk"), Some("009-thing"));
        assert_eq!(key(&lines, "branch"), Some("chunk/009-thing"));
        assert_eq!(key(&lines, "issue"), Some("#77"));
        assert_eq!(key(&lines, "spec"), Some("Accepted (2026-12-18)"));
        assert_eq!(key(&lines, "tier"), Some("full"));
        assert_eq!(
            key(&lines, "plan"),
            Some("Accepted (2026-12-18); 1 of 3 steps ticked; first unticked: Step 2: second (R2)")
        );
        // The plan commit is the newest `docs: add the ... plan (#77)`: two commits since it.
        assert_eq!(key(&lines, "commits"), Some("2 since the plan commit"));
        assert_eq!(key(&lines, "reviews"), Some("1"));
        assert!(lines.contains(&"  review review-code 0/1/2: fixed".to_string()));
        assert_eq!(key(&lines, "log"), Some("Living (2026-12-18)"));
        assert_eq!(key(&lines, "uncommitted"), Some("2"));
        assert!(
            lines.contains(&"  b/two.rs (step 2)".to_string()),
            "{lines:#?}"
        );
        assert!(
            lines.contains(&"  zzz.txt (stray)".to_string()),
            "{lines:#?}"
        );
        let stage = key(&lines, "stage").expect("stage");
        assert!(stage.starts_with("4 "), "{stage}");
        let gh: Vec<_> = lines.iter().filter(|l| l.starts_with("gh: ")).collect();
        assert_eq!(
            gh,
            [
                "gh: gh pr list --head chunk/009-thing --state all --limit 1000 --json number,state,isCrossRepository,headRefOid"
            ]
        );
        // No remote here: the answer is "unknown", not "not pushed".
        assert!(
            key(&lines, "origin")
                .expect("origin")
                .starts_with("unknown"),
            "{lines:#?}"
        );
    }

    #[test]
    fn commits_count_since_main_when_there_is_no_plan() {
        let dir = repo("noplan", "chunk/009-thing");
        commit(&dir, "x.rs", "1\n", "more");
        let lines = gather(&dir, Some("009")).expect("gathers");
        assert_eq!(key(&lines, "plan"), Some("none"));
        assert_eq!(key(&lines, "commits"), Some("2 since main"));
        assert_eq!(key(&lines, "reviews"), Some("0"));
        assert_eq!(key(&lines, "uncommitted"), Some("none"));
        let stage = key(&lines, "stage").expect("stage");
        assert!(stage.starts_with("3 "), "{stage}");
    }

    #[test]
    fn a_branch_that_is_not_a_chunk_branch_has_no_gh_command_and_an_unknown_stage() {
        let dir = repo("branch", "feature/x");
        commit(&dir, "docs/chunks/009-thing/log.md", LOG, "log");
        let lines = gather(&dir, Some("009")).expect("gathers");
        assert!(key(&lines, "stage").expect("stage").starts_with("unknown"));
        assert!(
            !lines.iter().any(|l| l.contains("gh pr list")),
            "{lines:#?}"
        );
        assert!(!lines.iter().any(|l| l.starts_with("gh:")));
    }

    #[test]
    fn a_crlf_chunk_is_read_like_an_lf_one() {
        let dir = repo("crlf", "chunk/009-thing");
        commit(
            &dir,
            "docs/chunks/009-thing/spec.md",
            &SPEC.replace('\n', "\r\n"),
            "crlf spec",
        );
        commit(
            &dir,
            "docs/chunks/009-thing/plan.md",
            &PLAN.replace('\n', "\r\n"),
            "crlf plan",
        );
        commit(
            &dir,
            "docs/chunks/009-thing/log.md",
            &LOG.replace('\n', "\r\n"),
            "crlf log",
        );
        let lines = gather(&dir, Some("009")).expect("gathers");
        assert_eq!(key(&lines, "spec"), Some("Accepted (2026-12-18)"));
        assert_eq!(key(&lines, "issue"), Some("#77"));
        assert_eq!(key(&lines, "tier"), Some("full"));
        assert_eq!(key(&lines, "log"), Some("Living (2026-12-18)"));
        assert_eq!(key(&lines, "reviews"), Some("1"));
        assert!(key(&lines, "plan").expect("plan").contains("1 of 3"));
    }

    #[test]
    fn a_symlinked_chunk_folder_or_file_is_refused() {
        let dir = repo("link", "chunk/009-thing");
        let other = scratch("link-target");
        write(&other, "spec.md", SPEC);
        std::fs::remove_dir_all(dir.join("docs/chunks/009-thing")).expect("remove");
        std::os::unix::fs::symlink(&*other, dir.join("docs/chunks/009-thing")).expect("symlink");
        let err = gather(&dir, Some("009")).expect_err("folder symlink");
        assert!(err.contains("symlink"), "{err}");

        let dir = repo("link-file", "chunk/009-thing");
        write(&other, "log.md", LOG);
        std::os::unix::fs::symlink(
            other.join("log.md"),
            dir.join("docs/chunks/009-thing/log.md"),
        )
        .expect("symlink");
        let err = gather(&dir, Some("009")).expect_err("file symlink");
        assert!(err.contains("symlink"), "{err}");
    }

    #[test]
    fn escape_covers_tag_characters_and_interlinear_annotation_marks() {
        assert_eq!(escape("a\u{e0041}b"), "a\\u{e0041}b");
        assert_eq!(escape("\u{fff9}\u{fffb}"), "\\u{fff9}\\u{fffb}");
        assert_eq!(escape("plain \"q\" \\"), "plain \"q\" \\");
    }

    #[test]
    fn escape_covers_the_prepended_and_script_format_characters() {
        for c in [
            '\u{600}',
            '\u{605}',
            '\u{6dd}',
            '\u{70f}',
            '\u{890}',
            '\u{891}',
            '\u{8e2}',
            '\u{110bd}',
            '\u{110cd}',
            '\u{13430}',
            '\u{1343f}',
            '\u{1bca0}',
            '\u{1bca3}',
            '\u{1d173}',
            '\u{1d17a}',
        ] {
            assert!(is_format_char(c), "{:x}", c as u32);
            assert_eq!(escape(&c.to_string()), format!("\\u{{{:04x}}}", c as u32));
        }
        assert!(!is_format_char('\u{606}') && !is_format_char('\u{1d17b}'));
    }

    #[test]
    fn untrusted_text_in_the_status_lines_is_escaped() {
        let dir = repo("escape", "chunk/009-thing");
        let spec = SPEC.replace("Accepted (2026-12-18)", "Accepted (x\u{202e}y\u{1b}z)");
        commit(&dir, "docs/chunks/009-thing/spec.md", &spec, "evil spec");
        let lines = gather(&dir, Some("009")).expect("gathers");
        let all = lines.join("\n");
        assert!(
            !all.contains('\u{202e}') && !all.contains('\u{1b}'),
            "{all:?}"
        );
        assert!(
            all.contains("\\u{202e}") && all.contains("\\u{001b}"),
            "{all:?}"
        );
    }

    #[test]
    fn the_source_never_spawns_gh() {
        let src = include_str!("chunk_status.rs");
        let production = src.split("#[cfg(test)]\nmod tests").next().expect("split");
        let spawn = ["Command::new(\"", "g", "h\")"].concat();
        assert!(!production.contains(&spawn));
        assert!(!production.contains("\"gh\""));
    }
}
