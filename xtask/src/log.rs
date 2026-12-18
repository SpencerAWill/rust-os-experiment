//! `cargo xtask log`: appends validated entries to a chunk's `log.md` without the caller reading
//! the file (spec 027). The entry text, the append and the time stamp are pure functions on
//! strings; the IO layer finds the chunk folder, takes the lock and writes.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::metrics::git_command;

/// The tags an entry may carry.
const TAGS: [&str; 5] = ["done", "decision", "surprise", "dead-end", "lesson?"];

/// The longest entry text, in bytes.
const MAX_TEXT: usize = 1000;

/// A parsed `cargo xtask log <tag> "<text>" [--chunk <NNN>]`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) tag: String,
    pub(crate) text: String,
    pub(crate) chunk: Option<String>,
}

/// Parses what follows `log`. A word starting `--` is a flag; any other word is the tag, then
/// the text (so a text may start with a single dash).
pub(crate) fn parse(args: &[&str]) -> Result<Args, String> {
    const USAGE: &str = "log <tag> \"<text>\" [--chunk <NNN>]";
    let mut words = Vec::new();
    let mut chunk = None;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        if arg == "--chunk" {
            if chunk.is_some() {
                return Err("`--chunk` given twice".to_string());
            }
            match rest.next() {
                Some(&n) if n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()) => {
                    chunk = Some(n.to_string());
                }
                Some(&n) => return Err(format!("`--chunk` needs three digits, got `{n}`")),
                None => return Err("`--chunk` needs a chunk number (three digits)".to_string()),
            }
        } else if arg.starts_with("--") {
            return Err(format!("unknown flag `{arg}` for `log`"));
        } else {
            words.push(arg);
        }
    }
    match words.as_slice() {
        [tag, text] => Ok(Args {
            tag: (*tag).to_string(),
            text: (*text).to_string(),
            chunk,
        }),
        [] | [_] => Err(format!("`log` needs a tag and a text: {USAGE}")),
        [_, _, extra, ..] => Err(format!(
            "`log` takes a tag and one text, got `{extra}` too (quote the text): {USAGE}"
        )),
    }
}

/// `text` without one trailing CR (a log may use CRLF).
fn strip_cr(text: &str) -> &str {
    text.strip_suffix('\r').unwrap_or(text)
}

/// Checks a tag and an entry text (027-R2). A tab is allowed and one trailing CR is ignored.
pub(crate) fn validate_entry(tag: &str, text: &str) -> Result<(), String> {
    if !TAGS.contains(&tag) {
        return Err(format!("unknown tag {tag:?} (one of {})", TAGS.join(", ")));
    }
    let text = strip_cr(text);
    if text.is_empty() {
        return Err("the text is empty".to_string());
    }
    if text.contains('\n') {
        return Err("the text has a line break; one line only, or put the output in a file and use --attach".to_string());
    }
    if let Some(c) = text.chars().find(|c| c.is_control() && *c != '\t') {
        return Err(format!(
            "the text has a control character (U+{:04X})",
            u32::from(c)
        ));
    }
    if text.len() > MAX_TEXT {
        return Err(format!(
            "the text is {} bytes, over {MAX_TEXT}; shorten it or put the output in a file and use --attach",
            text.len()
        ));
    }
    Ok(())
}

/// `YYYY-MM-DDTHH:MM` and a `Z`, in UTC, from seconds since the Unix epoch (seconds dropped).
pub(crate) fn format_stamp(secs: i64) -> String {
    let days = secs.div_euclid(86_400);
    let rem = secs.rem_euclid(86_400);
    let (hour, minute) = (rem / 3600, rem % 3600 / 60);
    // Days since 1970-01-01 to a civil date: shift to a year starting 1 March, split into
    // 400-year eras, then read the year, month and day off the day of the era.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}Z")
}

/// Inserts `line` (no line break) as the last entry above the first exact `## Metrics` line,
/// keeping a blank line before it, and returns the new text (027-R1). The line ending of the
/// heading is used for the new line.
pub(crate) fn append_entry(log: &str, line: &str) -> Result<String, String> {
    let mut offset = 0;
    let mut heading = None;
    for raw in log.split_inclusive('\n') {
        if raw.trim_end() == "## Metrics" {
            heading = Some((offset, raw.ends_with("\r\n")));
            break;
        }
        offset += raw.len();
    }
    let (at, crlf) = heading.ok_or("the log has no `## Metrics` heading; nothing written")?;
    let eol = if crlf { "\r\n" } else { "\n" };
    let before = &log[..at];
    let body = before.trim_end();
    let gap = &before[body.len()..];
    let gap = if gap.matches('\n').count() >= 2 {
        gap.to_string()
    } else {
        format!("{eol}{eol}")
    };
    let lead = if body.is_empty() { "" } else { eol };
    Ok(format!("{body}{lead}{line}{gap}{}", &log[at..]))
}

/// The chunk folder: the one whose `spec.md` this branch added, or `docs/chunks/<chunk>-*` when
/// `chunk` is given (027-R7, spec 4.1).
pub(crate) fn find_chunk_folder(root: &Path, chunk: Option<&str>) -> Result<PathBuf, String> {
    let chunks = root.join("docs/chunks");
    if let Some(number) = chunk {
        let prefix = format!("{number}-");
        let mut found = Vec::new();
        let entries = std::fs::read_dir(&chunks)
            .map_err(|e| format!("cannot read {}: {e}", chunks.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("cannot read {}: {e}", chunks.display()))?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if name.starts_with(&prefix) && entry.path().is_dir() {
                found.push(entry.path());
            }
        }
        return match found.as_slice() {
            [one] => Ok(one.clone()),
            _ => Err(format!(
                "expected one folder docs/chunks/{number}-*, found {}",
                found.len()
            )),
        };
    }
    let git = |args: &[&str]| -> Result<Vec<u8>, String> {
        let args: Vec<String> = args.iter().map(|a| (*a).to_string()).collect();
        let out = git_command(root, &args)
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if out.status.success() {
            Ok(out.stdout)
        } else {
            Err(format!(
                "`git {}` failed: {}",
                args.join(" "),
                String::from_utf8_lossy(&out.stderr).trim()
            ))
        }
    };
    let branch = String::from_utf8_lossy(&git(&["rev-parse", "--abbrev-ref", "HEAD"])?)
        .trim()
        .to_string();
    if branch.starts_with("chore/") {
        return Err(format!(
            "branch `{branch}` is a chore branch, which has no chunk folder; use --chunk <NNN> to name one"
        ));
    }
    let added = git(&[
        "diff",
        "-z",
        "--find-renames",
        "--name-only",
        "--diff-filter=A",
        "origin/main...HEAD",
        "--",
        "docs/chunks/*/spec.md",
    ])?;
    let folders: Vec<&str> = added
        .split(|b| *b == 0)
        .filter_map(|p| std::str::from_utf8(p).ok())
        .filter_map(|p| p.strip_prefix("docs/chunks/")?.strip_suffix("/spec.md"))
        .filter(|d| !d.is_empty() && !d.contains('/'))
        .collect();
    match folders.as_slice() {
        [one] => Ok(chunks.join(one)),
        _ => Err(format!(
            "expected this branch to add exactly one docs/chunks/*/spec.md, found {}; use --chunk <NNN> to name the chunk",
            folders.len()
        )),
    }
}

/// Appends an entry stamped `secs` to the log at `path`, under an exclusive lock held across the
/// read and the write (027-R3). Nothing is written when validation fails.
fn append_to_file(path: &Path, tag: &str, text: &str, secs: i64) -> Result<(), String> {
    validate_entry(tag, text)?;
    let line = format!("- {} {tag} {}", format_stamp(secs), strip_cr(text));
    let describe = |what: &str, e: std::io::Error| format!("{what} {}: {e}", path.display());
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| describe("cannot open", e))?;
    file.lock().map_err(|e| describe("cannot lock", e))?;
    let mut current = String::new();
    file.read_to_string(&mut current)
        .map_err(|e| describe("cannot read", e))?;
    let new = append_entry(&current, &line)?;
    file.set_len(0).map_err(|e| describe("cannot write", e))?;
    file.seek(SeekFrom::Start(0))
        .map_err(|e| describe("cannot write", e))?;
    file.write_all(new.as_bytes())
        .map_err(|e| describe("cannot write", e))?;
    Ok(())
}

/// Runs `log`.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    validate_entry(&args.tag, &args.text)?;
    let top = {
        let out = git_command(
            Path::new("."),
            &["rev-parse".into(), "--show-toplevel".into()],
        )
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            return Err("not inside a git repository".to_string());
        }
        PathBuf::from(String::from_utf8_lossy(&out.stdout).trim_end_matches('\n'))
    };
    let folder = find_chunk_folder(&top, args.chunk.as_deref())?;
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("the clock is before 1970: {e}"))?
        .as_secs();
    let secs = i64::try_from(secs).map_err(|e| format!("the clock is out of range: {e}"))?;
    let log = folder.join("log.md");
    append_to_file(&log, &args.tag, &args.text, secs)?;
    println!(
        "logged to {}",
        log.strip_prefix(&top).unwrap_or(&log).display()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::{Path, PathBuf};

    const LOG: &str = "# 027 log: x\n\n- **Status:** Living (2026-12-18)\n\n<!-- Append-only. -->\n\n- 2026-12-18 done first\n\n## Metrics\n\n```toml\n[rounds]\ncode = 0\n```\n";

    // ---- validate_entry (027-R2) ----

    fn rejected(tag: &str, text: &str) -> String {
        validate_entry(tag, text).expect_err("must be rejected")
    }

    #[test]
    fn every_known_tag_is_accepted() {
        for tag in ["done", "decision", "surprise", "dead-end", "lesson?"] {
            assert_eq!(validate_entry(tag, "text"), Ok(()), "{tag}");
        }
    }

    #[test]
    fn an_unknown_tag_is_rejected() {
        assert!(rejected("note", "text").contains("unknown tag"));
        assert!(rejected("", "text").contains("unknown tag"));
        assert!(rejected("Done", "text").contains("unknown tag"));
    }

    #[test]
    fn empty_text_is_rejected() {
        assert!(rejected("done", "").contains("empty"));
        // A lone CR is stripped first, leaving nothing.
        assert!(rejected("done", "\r").contains("empty"));
    }

    #[test]
    fn text_is_limited_to_1000_bytes() {
        assert_eq!(validate_entry("done", &"a".repeat(1000)), Ok(()));
        let err = rejected("done", &"a".repeat(1001));
        assert!(err.contains("--attach"), "{err}");
        // Bytes, not characters: 501 two-byte characters are 1002 bytes.
        assert!(rejected("done", &"é".repeat(501)).contains("--attach"));
        assert_eq!(validate_entry("done", &"é".repeat(500)), Ok(()));
    }

    #[test]
    fn a_newline_is_rejected_with_the_attach_hint() {
        let err = rejected("done", "a\nb");
        assert!(err.contains("--attach"), "{err}");
        assert!(rejected("done", "a\r\nb").contains("--attach"));
        assert!(rejected("done", "a\n").contains("--attach"));
    }

    #[test]
    fn another_control_character_is_rejected() {
        for text in ["a\u{0}b", "a\u{1b}[0m", "a\u{7f}", "a\u{85}b", "a\rb"] {
            let err = rejected("done", text);
            assert!(err.contains("control character"), "{text:?}: {err}");
        }
    }

    #[test]
    fn a_tab_and_a_trailing_cr_are_accepted() {
        assert_eq!(validate_entry("done", "a\tb"), Ok(()));
        assert_eq!(validate_entry("done", "text\r"), Ok(()));
        // Only one trailing CR is stripped.
        assert!(rejected("done", "text\r\r").contains("control character"));
    }

    // ---- append_entry (027-R1, R2) ----

    #[test]
    fn append_puts_one_line_above_metrics_and_changes_nothing_else() {
        let line = "- 2026-12-18T21:32Z done second";
        let out = append_entry(LOG, line).expect("append");
        let expected = LOG.replace(
            "- 2026-12-18 done first\n\n## Metrics",
            "- 2026-12-18 done first\n- 2026-12-18T21:32Z done second\n\n## Metrics",
        );
        assert_eq!(out, expected);
    }

    #[test]
    fn append_keeps_one_blank_line_before_the_heading() {
        // No blank line before the heading: one is added.
        let out = append_entry("# t\n\n- a\n## Metrics\n", "- b").expect("append");
        assert_eq!(out, "# t\n\n- a\n- b\n\n## Metrics\n");
        // Several blank lines: left as they were.
        let out = append_entry("# t\n\n- a\n\n\n## Metrics\n", "- b").expect("append");
        assert_eq!(out, "# t\n\n- a\n- b\n\n\n## Metrics\n");
    }

    #[test]
    fn append_to_a_crlf_log_writes_a_crlf_line() {
        let crlf = LOG.replace('\n', "\r\n");
        let out = append_entry(&crlf, "- 2026-12-18T21:32Z done second").expect("append");
        let expected = LOG
            .replace(
                "- 2026-12-18 done first\n\n## Metrics",
                "- 2026-12-18 done first\n- 2026-12-18T21:32Z done second\n\n## Metrics",
            )
            .replace('\n', "\r\n");
        assert_eq!(out, expected);
    }

    #[test]
    fn append_without_a_metrics_heading_is_an_error() {
        let err = append_entry("# t\n\n- a\n", "- b").expect_err("no heading");
        assert!(err.contains("## Metrics"), "{err}");
    }

    #[test]
    fn a_metrics_look_alike_line_is_not_the_heading() {
        // Chunk 024's line 65 starts the same but is not the heading.
        let only_look_alike = "# t\n\n- a\n\n## Metrics` heading\n";
        assert!(append_entry(only_look_alike, "- b").is_err());
        let both =
            "# t\n\n- a\n\n## Metrics` heading\n  ## Metrics\n\n## Metrics\n\n```toml\n```\n";
        let out = append_entry(both, "- b").expect("append");
        assert_eq!(
            out,
            "# t\n\n- a\n\n## Metrics` heading\n  ## Metrics\n- b\n\n## Metrics\n\n```toml\n```\n"
        );
    }

    // ---- format_stamp ----

    #[test]
    fn stamps_are_utc_to_the_minute() {
        assert_eq!(format_stamp(0), "1970-01-01T00:00Z");
        assert_eq!(format_stamp(946_684_740), "1999-12-31T23:59Z");
        assert_eq!(format_stamp(1_709_211_900), "2024-02-29T13:05Z");
        assert_eq!(format_stamp(1_797_629_520), "2026-12-18T21:32Z");
        // Seconds are dropped, not rounded.
        assert_eq!(format_stamp(1_797_629_579), "2026-12-18T21:32Z");
    }

    // ---- parse ----

    fn ok(args: &[&str]) -> Args {
        parse(args).expect("parses")
    }

    #[test]
    fn parse_accepts_the_documented_forms() {
        assert_eq!(
            ok(&["done", "text"]),
            Args {
                tag: "done".into(),
                text: "text".into(),
                chunk: None
            }
        );
        let with_chunk = Args {
            tag: "lesson?".into(),
            text: "a b".into(),
            chunk: Some("027".into()),
        };
        assert_eq!(ok(&["lesson?", "a b", "--chunk", "027"]), with_chunk);
        assert_eq!(ok(&["--chunk", "027", "lesson?", "a b"]), with_chunk);
        // A text that starts with a single dash is text, not a flag.
        assert_eq!(ok(&["done", "- x"]).text, "- x");
    }

    #[test]
    fn parse_rejects_the_rest() {
        for args in [
            &[][..],
            &["done"],
            &["done", "a", "b"],
            &["done", "a", "--bogus"],
            &["done", "a", "--attach", "f"],
            &["done", "a", "--chunk"],
            &["done", "a", "--chunk", "27"],
            &["done", "a", "--chunk", "0270"],
            &["done", "a", "--chunk", "abc"],
            &["done", "a", "--chunk", "../x"],
            &["done", "a", "--chunk", "001", "--chunk", "002"],
            &["done", "--chunk", "--chunk"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    // ---- find_chunk_folder (027-R7) ----

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("xtask-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        dir
    }

    /// Runs git in `dir` with the repository variables cleared (xtask-11) and a fixed identity.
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

    fn add_file(dir: &Path, name: &str, body: &str) {
        let path = dir.join(name);
        std::fs::create_dir_all(path.parent().expect("parent")).expect("mkdir");
        std::fs::write(&path, body).expect("write");
        git(dir, &["add", "--", name]);
        git(dir, &["commit", "-m", name]);
    }

    /// A repository whose `origin/main` is a base commit that already holds chunk 001 (a witness:
    /// its spec was added before the base, so it must not count), on branch `branch`.
    fn repo(name: &str, branch: &str) -> PathBuf {
        let dir = scratch(name);
        git(&dir, &["init", "-q", "-b", "main"]);
        add_file(&dir, "docs/chunks/001-old/spec.md", "old\n");
        add_file(&dir, "docs/chunks/001-old/log.md", "old\n");
        git(&dir, &["update-ref", "refs/remotes/origin/main", "HEAD"]);
        git(&dir, &["checkout", "-q", "-b", branch]);
        dir
    }

    #[test]
    fn the_folder_is_the_one_spec_the_branch_added() {
        let dir = repo("one", "chunk/147-x");
        add_file(&dir, "docs/chunks/027-new/spec.md", "new\n");
        // Other files of the folder and of others do not count.
        add_file(&dir, "docs/chunks/027-new/log.md", "log\n");
        let found = find_chunk_folder(&dir, None).expect("one spec");
        assert_eq!(found, dir.join("docs/chunks/027-new"));
    }

    #[test]
    fn zero_added_specs_is_an_error_naming_the_count() {
        let dir = repo("zero", "chunk/147-x");
        add_file(&dir, "notes.md", "n\n");
        let err = find_chunk_folder(&dir, None).expect_err("zero");
        assert!(err.contains("found 0"), "{err}");
    }

    #[test]
    fn several_added_specs_is_an_error_naming_the_count() {
        let dir = repo("several", "chunk/147-x");
        add_file(&dir, "docs/chunks/027-a/spec.md", "a\n");
        add_file(&dir, "docs/chunks/028-b/spec.md", "b\n");
        let err = find_chunk_folder(&dir, None).expect_err("two");
        assert!(err.contains("found 2"), "{err}");
    }

    #[test]
    fn a_chore_branch_is_an_error_even_with_an_added_spec() {
        let dir = repo("chore", "chore/150-x");
        add_file(&dir, "docs/chunks/027-new/spec.md", "new\n");
        let err = find_chunk_folder(&dir, None).expect_err("chore");
        assert!(err.contains("chore"), "{err}");
    }

    #[test]
    fn chunk_overrides_the_branch() {
        let dir = repo("override", "chore/150-x");
        let found = find_chunk_folder(&dir, Some("001")).expect("--chunk");
        assert_eq!(found, dir.join("docs/chunks/001-old"));
        // On a branch with several added specs, too.
        add_file(&dir, "docs/chunks/027-a/spec.md", "a\n");
        add_file(&dir, "docs/chunks/028-b/spec.md", "b\n");
        let found = find_chunk_folder(&dir, Some("028")).expect("--chunk");
        assert_eq!(found, dir.join("docs/chunks/028-b"));
    }

    #[test]
    fn chunk_with_no_folder_or_two_is_an_error() {
        let dir = repo("nofolder", "chunk/147-x");
        let err = find_chunk_folder(&dir, Some("099")).expect_err("none");
        assert!(err.contains("099"), "{err}");
        std::fs::create_dir_all(dir.join("docs/chunks/001-twin")).expect("mkdir");
        let err = find_chunk_folder(&dir, Some("001")).expect_err("two");
        assert!(err.contains("001"), "{err}");
    }

    #[test]
    fn a_file_named_like_a_flag_is_found_as_a_literal() {
        let dir = repo("literal", "chunk/147-x");
        add_file(&dir, "docs/chunks/027-new/spec.md", "new\n");
        add_file(&dir, "-x.md", "x\n");
        assert!(find_chunk_folder(&dir, None).is_ok());
    }

    #[test]
    fn git_runs_without_the_callers_repository_variables() {
        let list = git(Path::new("."), &["rev-parse", "--local-env-vars"]);
        let cmd = git_command(Path::new("."), &["status".to_string()]);
        for var in list.lines() {
            assert!(
                cmd.get_envs().any(|(k, v)| k == var && v.is_none()),
                "{var} is not cleared"
            );
        }
    }

    // ---- the whole write, on files (027-R1, R3 at one process) ----

    #[test]
    fn append_to_file_writes_one_entry_and_a_bad_one_writes_nothing() {
        let dir = scratch("file");
        let path = dir.join("log.md");
        std::fs::write(&path, LOG).expect("write");
        append_to_file(&path, "done", "second", 1_797_629_520).expect("append");
        let text = std::fs::read_to_string(&path).expect("read");
        assert_eq!(
            text,
            LOG.replace(
                "first\n\n## Metrics",
                "first\n- 2026-12-18T21:32Z done second\n\n## Metrics"
            )
        );
        assert!(append_to_file(&path, "bogus", "x", 0).is_err());
        assert!(append_to_file(&path, "done", "a\nb", 0).is_err());
        assert_eq!(std::fs::read_to_string(&path).expect("read"), text);
        std::fs::write(&path, "no heading\n").expect("write");
        assert!(append_to_file(&path, "done", "x", 0).is_err());
        assert_eq!(
            std::fs::read_to_string(&path).expect("read"),
            "no heading\n"
        );
    }
}
