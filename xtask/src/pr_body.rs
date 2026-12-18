//! `cargo xtask pr-body <NNN>`: the mechanical parts of a pull request body (028-R6).
//!
//! It prints Markdown to standard output and writes nothing. Reviews come only from `review`
//! entries of the chunk's `log.md`, Lessons only from `Lesson-outcome:` trailers of the commits
//! of `main..HEAD`, reduced to an ID or file and an outcome word (tooling-8). Everything read is
//! data: control and bidi characters are escaped, and no `@` mention or closing keyword is
//! produced. It never calls `gh`.

use std::path::Path;

use crate::chunk_status::{escape, git, header_line, issue_and_tier, review_lines};
use crate::log::{find_chunk_folder, read_locked, reject_symlink, repo_top};

/// `pr-body <NNN>`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) chunk: String,
}

const USAGE: &str = "pr-body <NNN>";

/// Parses what follows `pr-body`: one chunk number (three digits).
pub(crate) fn parse(args: &[&str]) -> Result<Args, String> {
    match args {
        [arg] if arg.len() == 3 && arg.bytes().all(|b| b.is_ascii_digit()) => Ok(Args {
            chunk: (*arg).to_string(),
        }),
        [arg] if arg.starts_with('-') => {
            Err(format!("unknown flag `{arg}` for `pr-body`: {USAGE}"))
        }
        [arg] => Err(format!(
            "`{arg}` is not a chunk number (three digits): {USAGE}"
        )),
        _ => Err(format!("`pr-body` takes one chunk number: {USAGE}")),
    }
}

/// `text` escaped, with `@` and `#` written as `\u{...}` too, so that GitHub finds neither a
/// mention nor a closing keyword with an issue number in it.
fn defang(text: &str) -> String {
    escape(text)
        .replace('@', "\\u{0040}")
        .replace('#', "\\u{0023}")
}

/// The `Chunk`, `Kind`, `Spec` and `Plan` lines, from the folder name and the spec header.
fn header(folder: &str, spec: &str, has_plan: bool) -> Vec<String> {
    let (issue, _) = issue_and_tier(spec);
    let kind = header_line(spec, "Kind")
        .and_then(|l| l.split_whitespace().next().map(str::to_string))
        .filter(|k| matches!(k.as_str(), "build" | "research"))
        .unwrap_or_else(|| "unknown".to_string());
    let folder = escape(folder);
    let issue = issue.map_or("issue unknown".to_string(), |i| format!("issue {i}"));
    vec![
        format!("- Chunk: {folder} ({issue})"),
        format!("- Kind: {kind}"),
        format!("- Spec: docs/chunks/{folder}/spec.md"),
        if has_plan {
            format!("- Plan: docs/chunks/{folder}/plan.md")
        } else {
            "- Plan: none".to_string()
        },
    ]
}

/// One list line per `review` entry of the log.
fn reviews(log: &str) -> Vec<String> {
    review_lines(log)
        .iter()
        .map(|text| format!("- {}", defang(text)))
        .collect()
}

/// Whether `s` is a lesson ID (`tooling-22`) or a repository file path, by characters only.
fn is_id_or_file(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 120
        && s.bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'/'))
}

/// The ID or file and the outcome word of a `Lesson-outcome:` line's value, else `None`.
fn parse_outcome(value: &str) -> Option<(&str, &str)> {
    let mut words = value.split_whitespace();
    let (id, outcome) = (words.next()?, words.next()?);
    (words.next().is_none()
        && is_id_or_file(id)
        && matches!(outcome, "added" | "edited" | "recurred"))
    .then_some((id, outcome))
}

/// One list line per `Lesson-outcome:` trailer of `commits`, the output of
/// `git log --format=%H%x1f%B%x1e`: `<id or file> <outcome>`, or `<hash> unparsed`.
fn lessons(commits: &str) -> Vec<String> {
    let mut out = Vec::new();
    for record in commits.split('\u{1e}') {
        let Some((hash, body)) = record.split_once('\u{1f}') else {
            continue;
        };
        let hash: String = hash
            .trim()
            .chars()
            .filter(char::is_ascii_hexdigit)
            .take(12)
            .collect();
        for line in body.lines() {
            let Some(value) = line.trim_end_matches('\r').strip_prefix("Lesson-outcome:") else {
                continue;
            };
            out.push(match parse_outcome(value) {
                Some((id, outcome)) => format!("- {id} {outcome}"),
                None => format!("- {hash} unparsed"),
            });
        }
    }
    out
}

/// A plain file's text, or `None` if it is absent; a symlink is refused (xtask-18).
fn read_optional(path: &Path) -> Result<Option<String>, String> {
    reject_symlink(path)?;
    if std::fs::symlink_metadata(path).is_err() {
        return Ok(None);
    }
    read_locked(path).map(Some)
}

/// The Markdown lines for chunk `chunk` in the repository at `root`.
fn render(root: &Path, chunk: &str) -> Result<Vec<String>, String> {
    let folder = find_chunk_folder(root, Some(chunk))?;
    reject_symlink(&folder)?;
    let name = folder
        .file_name()
        .map_or(String::new(), |n| n.to_string_lossy().into_owned());
    let spec = read_optional(&folder.join("spec.md"))?
        .ok_or_else(|| format!("{} has no spec.md", folder.display()))?;
    let has_plan = read_optional(&folder.join("plan.md"))?.is_some();
    let log = read_optional(&folder.join("log.md"))?.unwrap_or_default();
    let commits = git(root, &["log", "--format=%H%x1f%B%x1e", "main..HEAD"])?;

    let mut out = header(&name, &spec, has_plan);
    out.push(String::new());
    out.push("## Reviews".to_string());
    out.push(String::new());
    out.extend(reviews(&log));
    out.push(String::new());
    out.push("## Lessons".to_string());
    out.push(String::new());
    out.extend(lessons(&commits));
    out.push(String::new());
    out.push(
        "<!-- Walkthrough and Follow-ups: for the author; sort the Reviews under the template's rows and write `n/a` for the rest. -->"
            .to_string(),
    );
    Ok(out)
}

/// Runs `pr-body`.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    let root = repo_top()?;
    for line in render(&root, &args.chunk)? {
        println!("{line}");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SPEC: &str = "\
# 009: thing

- **Status:** Accepted (2026-12-18)
- **Kind:** build · **Tier:** full · **Milestone:** M3
- **Issue:** #77, the chunk issue
";

    #[test]
    fn parse_takes_one_three_digit_number() {
        assert_eq!(
            parse(&["028"]),
            Ok(Args {
                chunk: "028".to_string()
            })
        );
        assert!(parse(&[]).is_err());
        assert!(parse(&["28"]).is_err());
        assert!(parse(&["028", "029"]).is_err());
        assert!(parse(&["--pr"]).unwrap_err().contains("unknown flag"));
    }

    #[test]
    fn reviews_keeps_only_review_entries_and_escapes_text() {
        let log = "\
- 2026-12-18 done review review-code 0/1/2: bad \u{1b}[31m byte \u{202e} flip
- 2026-12-18 done wrote the review of the thing
- 2026-12-18 done review review-docs 0/0/0
- 2026-12-18 surprise review review-code 9/9/9
- 2026-12-18 done review nobody 0/0/0
";
        assert_eq!(
            reviews(log),
            vec![
                "- review review-code 0/1/2: bad \\u{001b}[31m byte \\u{202e} flip".to_string(),
                "- review review-docs 0/0/0".to_string(),
            ]
        );
    }

    #[test]
    fn reviews_never_print_a_mention_or_a_closing_keyword() {
        let log = "- 2026-12-18 done review review-code 0/0/0: ping @someone, Closes #5\n";
        let out = reviews(log).join("\n");
        assert!(!out.contains('@') && !out.contains('#'), "{out}");
    }

    #[test]
    fn lessons_keep_the_id_and_the_outcome_word_only() {
        let commits = "aaaa1111bbbb2222\u{1f}feat: x (#1)\n\nbody\n\nLesson-outcome: tooling-22 recurred\nLesson-outcome: docs/lessons/xtask.md edited\n\u{1e}\ncccc3333\u{1f}fix\n\nLesson-outcome: specs-3 added\r\n\u{1e}\n";
        assert_eq!(
            lessons(commits),
            vec![
                "- tooling-22 recurred".to_string(),
                "- docs/lessons/xtask.md edited".to_string(),
                "- specs-3 added".to_string(),
            ]
        );
    }

    #[test]
    fn lessons_list_an_unparsable_trailer_by_hash() {
        let commits = "deadbeef0123456789\u{1f}x\n\nLesson-outcome: tooling-22 recurred, ping @someone Closes #5\nLesson-outcome: only-id\nLesson-outcome: a b added\nLesson-outcome: @x added\nLesson-outcome: x#1 added\nLesson-outcome: tooling-22 deleted\n\u{1e}";
        let out = lessons(commits);
        assert_eq!(out, vec!["- deadbeef0123 unparsed".to_string(); 6]);
        let joined = out.join("\n");
        assert!(!joined.contains('@') && !joined.contains('#'));
    }

    #[test]
    fn lessons_ignore_a_trailer_not_at_the_line_start() {
        let commits =
            "abc123\u{1f}x\n\n text Lesson-outcome: a added\n  Lesson-outcome: b added\n\u{1e}";
        assert_eq!(lessons(commits).len(), 0);
    }

    #[test]
    fn header_comes_from_the_spec() {
        assert_eq!(
            header("009-thing", SPEC, true),
            vec![
                "- Chunk: 009-thing (issue 77)".to_string(),
                "- Kind: build".to_string(),
                "- Spec: docs/chunks/009-thing/spec.md".to_string(),
                "- Plan: docs/chunks/009-thing/plan.md".to_string(),
            ]
        );
        let h = header("009-thing", "# x\n- **Kind:** bogus\n", false);
        assert_eq!(h[0], "- Chunk: 009-thing (issue unknown)");
        assert_eq!(h[1], "- Kind: unknown");
        assert_eq!(h[3], "- Plan: none");
    }

    #[test]
    fn production_code_never_spawns_gh() {
        let src = include_str!("pr_body.rs");
        let production = src.split("#[cfg(test)]\nmod tests").next().expect("split");
        assert!(!production.contains(&["\"g", "h\""].concat()));
    }
}
