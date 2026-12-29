//! `cargo xtask pr-body <NNN>`: the mechanical parts of a pull request body (028-R6).
//!
//! It prints Markdown to standard output and writes nothing. Reviews come only from `review`
//! entries of the chunk's `log.toml`, Lessons only from `Lesson-outcome:` trailers of the commits
//! of `main..HEAD`, reduced to an ID or file and an outcome word (tooling-8). Everything read is
//! data: anything outside a small allowlist is escaped, and no `@` mention or closing keyword is
//! produced. It never calls `gh`.

use std::fmt::Write as _;
use std::path::Path;

use crate::chunk_status::{git, header_line, is_chunk_number, issue_and_tier, read_optional};
use crate::log::{find_chunk_folder, reject_symlink};
use crate::logfile;
use crate::metrics::repository_root;

/// `pr-body <NNN>`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) chunk: String,
}

const USAGE: &str = "pr-body <NNN>";

/// Parses what follows `pr-body`: one chunk number (three digits).
pub(crate) fn parse(args: &[&str]) -> Result<Args, String> {
    match args {
        [arg] if is_chunk_number(arg) => Ok(Args {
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

/// `text` as an allowlist: ASCII letters and digits, space and `-_.,;/()'"` are kept and every
/// other character is written as `\u{...}`. GitHub then finds no mention, closing keyword,
/// HTML comment, entity, image, Markdown link or `scheme:` URL in it. A `-` after `gh` in any
/// case is escaped too, since GitHub autolinks `GH-<n>` as an issue reference. A bare `www.`
/// autolink and a bare commit hash can still link, since `.`, `/` and hex digits are kept.
fn defang(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        let after_gh = matches!(
            out.as_bytes().last_chunk::<2>(),
            Some([b'g' | b'G', b'h' | b'H'])
        );
        if c == '-' && after_gh {
            out.push_str("\\u{002d}");
        } else if c.is_ascii_alphanumeric()
            || matches!(
                c,
                ' ' | '-' | '_' | '.' | ',' | ';' | '/' | '(' | ')' | '\'' | '"'
            )
        {
            out.push(c);
        } else {
            let _ = write!(out, "\\u{{{:04x}}}", c as u32);
        }
    }
    out
}

/// The `Chunk`, `Kind`, `Spec` and `Plan` lines, from the folder name and the spec header.
fn header(folder: &str, spec: &str, has_plan: bool) -> Vec<String> {
    let (issue, _) = issue_and_tier(spec);
    let kind = header_line(spec, "Kind")
        .and_then(|l| l.split_whitespace().next().map(str::to_string))
        .filter(|k| matches!(k.as_str(), "build" | "research"))
        .unwrap_or_else(|| "unknown".to_string());
    let folder = defang(folder);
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
fn reviews(log: &str) -> Result<Vec<String>, String> {
    Ok(logfile::review_lines(log)?
        .iter()
        .map(|text| match text.split_once(": ") {
            // `review <agent> <counts>` was built by `review_lines`; only the note is data.
            Some((head, note)) => format!("- {head}: {}", defang(note)),
            None => format!("- {text}"),
        })
        .collect())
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
                Some((id, outcome)) => format!("- {} {outcome}", defang(id)),
                None => format!("- {hash} unparsed"),
            });
        }
    }
    out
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
    let log_path = folder.join(crate::log::LOG_FILE);
    let reviews = match read_optional(&log_path)? {
        Some(log) => reviews(&log).map_err(|e| format!("{}: {e}", log_path.display()))?,
        None => Vec::new(),
    };
    let commits = git(root, &["log", "--format=%H%x1f%B%x1e", "main..HEAD"])?;

    let mut out = header(&name, &spec, has_plan);
    out.push(String::new());
    out.push("## Reviews".to_string());
    out.push(String::new());
    out.extend(reviews);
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
    let root = repository_root()?;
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

    /// A log with one entry per `[[entry]]` body in `entries`.
    fn log_of(entries: &[&str]) -> String {
        let mut log = "title = \"9 log: x\"\nstatus = \"Living (2026-12-18)\"\n".to_string();
        for e in entries {
            log.push_str("\n[[entry]]\ntime = \"2026-12-18\"\n");
            log.push_str(e);
            log.push('\n');
        }
        log
    }

    #[test]
    fn reviews_keeps_only_review_entries_and_escapes_text() {
        let log = log_of(&[
            "tag = \"done\"\nagent = \"review-code\"\nfindings = { blocker = 0, should_fix = 1, nit = 2 }\ntext = \"bad \\u001b[31m byte \\u202e flip\"",
            "tag = \"done\"\ntext = \"wrote the review of the thing\"",
            "tag = \"done\"\nagent = \"review-docs\"\nfindings = { blocker = 0, should_fix = 0, nit = 0 }",
            "tag = \"surprise\"\ntext = \"review review-code 9/9/9\"",
        ]);
        assert_eq!(
            reviews(&log).expect("reads"),
            vec![
                "- review review-code 0/1/2: bad \\u{001b}\\u{005b}31m byte \\u{202e} flip"
                    .to_string(),
                "- review review-docs 0/0/0".to_string(),
            ]
        );
    }

    #[test]
    fn a_log_that_does_not_parse_is_an_error() {
        assert!(reviews("title = \n").is_err());
    }

    #[test]
    fn a_hostile_agent_name_is_refused_not_printed() {
        for agent in [
            "x @maintainer Fixes #1 [a](https://evil.example)",
            "review-code\\n## heading",
        ] {
            let log = log_of(&[&format!(
                "tag = \"done\"\nagent = {agent:?}\nfindings = {{ blocker = 0, should_fix = 0, nit = 0 }}\ntext = \"ok\""
            )]);
            let err = reviews(&log).expect_err("refused");
            assert!(err.contains("entry 1"), "{err}");
        }
    }

    #[test]
    fn reviews_never_print_a_mention_or_a_closing_keyword() {
        let log = log_of(&[
            "tag = \"done\"\nagent = \"review-code\"\nfindings = { blocker = 0, should_fix = 0, nit = 0 }\ntext = \"ping @someone, Closes #5\"",
        ]);
        let out = reviews(&log).expect("reads").join("\n");
        assert!(!out.contains('@') && !out.contains('#'), "{out}");
    }

    #[test]
    fn defang_is_an_allowlist_so_entities_and_markup_are_escaped() {
        let out = defang("see &commat;someuser, closes &num;5 `x` *y* \\ |");
        assert_eq!(
            out,
            "see \\u{0026}commat;someuser, closes \\u{0026}num;5 \\u{0060}x\\u{0060} \\u{002a}y\\u{002a} \\u{005c} \\u{007c}"
        );
        assert_eq!(defang("a-b_c.d,e;f/g(h)'i\" j"), "a-b_c.d,e;f/g(h)'i\" j");
        assert!(!defang("&commat;").contains('&'));
    }

    #[test]
    fn defang_escapes_the_hyphen_of_a_gh_issue_reference() {
        assert_eq!(defang("Closes GH-5"), "Closes GH\\u{002d}5");
        assert_eq!(defang("gh-5"), "gh\\u{002d}5");
        assert_eq!(defang("Gh-5 gH-6"), "Gh\\u{002d}5 gH\\u{002d}6");
        assert_eq!(
            defang("tooling-8 a-b high-level"),
            "tooling-8 a-b high\\u{002d}level"
        );
        assert_eq!(defang("-gh"), "-gh");
    }

    #[test]
    fn a_lesson_id_cannot_form_a_gh_reference() {
        let commits = "abc123\u{1f}x\n\nLesson-outcome: GH-5 added\nLesson-outcome: gh-5 edited\nLesson-outcome: tooling-8 added\n\u{1e}";
        assert_eq!(
            lessons(commits),
            vec![
                "- GH\\u{002d}5 added".to_string(),
                "- gh\\u{002d}5 edited".to_string(),
                "- tooling-8 added".to_string(),
            ]
        );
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
    fn the_folder_name_is_defanged_in_the_chunk_spec_and_plan_lines() {
        let h = header("009-a@b#1\u{e0041}", SPEC, true).join("\n");
        assert!(
            !h.contains('@') && !h.contains('#') && !h.contains('\u{e0041}'),
            "{h}"
        );
    }

    #[test]
    fn review_notes_cannot_form_a_comment_an_image_a_link_or_a_url() {
        for note in [
            "<!-- hide",
            "![](https://h/x)",
            "[a](https://h/x)",
            "fixes https://github.com/o/r/issues/5",
        ] {
            let log = log_of(&[&format!(
                "tag = \"done\"\nagent = \"review-code\"\nfindings = {{ blocker = 0, should_fix = 0, nit = 0 }}\ntext = {note:?}"
            )]);
            let out = reviews(&log).expect("reads").join("\n");
            for bad in ["<", "!", "[", "]", "://", "https:"] {
                assert!(!out.contains(bad), "{note}: {out}");
            }
        }
        // The fixed prefix stays readable.
        let log = log_of(&[
            "tag = \"done\"\nagent = \"review-code\"\nfindings = { blocker = 0, should_fix = 1, nit = 2 }\ntext = \"ok\"",
        ]);
        assert_eq!(
            reviews(&log).expect("reads"),
            vec!["- review review-code 0/1/2: ok".to_string()]
        );
    }

    // ---- scratch repositories ----

    struct Scratch(std::path::PathBuf);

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
        let dir = std::env::temp_dir().join(format!("xtask-pb-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch(dir)
    }

    fn git_in(dir: &Path, args: &[&str]) {
        let mut full: Vec<String> = ["-c", "user.name=t", "-c", "user.email=t@example.com"]
            .into_iter()
            .chain(["-c", "commit.gpgsign=false"])
            .map(String::from)
            .collect();
        full.extend(args.iter().map(|a| (*a).to_string()));
        let out = crate::metrics::git_command(dir, &full)
            .output()
            .expect("run git");
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    fn write(dir: &Path, name: &str, body: &str) {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(path, body).expect("write");
    }

    fn commit(dir: &Path, name: &str, body: &str, subject: &str) {
        write(dir, name, body);
        git_in(dir, &["add", "--", name]);
        git_in(dir, &["commit", "-q", "-m", subject]);
    }

    const LOG: &str = "\
# Chunk log.
title = \"009 log: thing\"
status = \"Living (2026-12-18)\"

[[entry]]
time = \"2026-12-18T10:00Z\"
tag = \"done\"
agent = \"review-code\"
findings = { blocker = 0, should_fix = 1, nit = 2 }
text = \"fixed\"
";

    fn repo(name: &str) -> Scratch {
        let dir = scratch(name);
        git_in(&dir, &["init", "-q", "-b", "main"]);
        commit(&dir, "README.md", "x\n", "base");
        git_in(&dir, &["checkout", "-q", "-b", "chunk/009-thing"]);
        commit(&dir, "docs/chunks/009-thing/spec.md", SPEC, "spec");
        commit(&dir, "docs/chunks/009-thing/log.toml", LOG, "log");
        dir
    }

    #[test]
    fn a_crlf_chunk_renders_like_an_lf_one() {
        let dir = repo("crlf");
        let lf = render(&dir, "009").expect("renders");
        commit(
            &dir,
            "docs/chunks/009-thing/spec.md",
            &SPEC.replace('\n', "\r\n"),
            "crlf spec",
        );
        commit(
            &dir,
            "docs/chunks/009-thing/log.toml",
            &LOG.replace('\n', "\r\n"),
            "crlf log",
        );
        let crlf = render(&dir, "009").expect("renders");
        assert_eq!(crlf, lf);
        assert!(
            crlf.contains(&"- review review-code 0/1/2: fixed".to_string()),
            "{crlf:?}"
        );
    }

    #[test]
    fn a_symlinked_chunk_folder_or_file_is_refused() {
        let other = scratch("link-target");
        write(&other, "spec.md", SPEC);
        let dir = repo("link-folder");
        std::fs::remove_dir_all(dir.join("docs/chunks/009-thing")).expect("remove");
        std::os::unix::fs::symlink(&*other, dir.join("docs/chunks/009-thing")).expect("symlink");
        let err = render(&dir, "009").expect_err("folder symlink");
        assert!(err.contains("symlink"), "{err}");

        let dir = repo("link-file");
        write(&other, "log.toml", LOG);
        std::fs::remove_file(dir.join("docs/chunks/009-thing/log.toml")).expect("remove");
        std::os::unix::fs::symlink(
            other.join("log.toml"),
            dir.join("docs/chunks/009-thing/log.toml"),
        )
        .expect("symlink");
        let err = render(&dir, "009").expect_err("file symlink");
        assert!(err.contains("symlink"), "{err}");
    }

    #[test]
    fn production_code_never_spawns_gh() {
        let src = include_str!("pr_body.rs");
        let production = src.split("#[cfg(test)]\nmod tests").next().expect("split");
        assert!(!production.contains(&["\"g", "h\""].concat()));
    }
}
