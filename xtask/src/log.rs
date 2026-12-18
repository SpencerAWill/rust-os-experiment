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

/// A parsed `cargo xtask log ...`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Args {
    Append(Append),
    Show(Show),
}

/// `log <tag> "<text>" [--attach <file>] [--chunk <NNN>]`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Append {
    pub(crate) tag: String,
    pub(crate) text: String,
    pub(crate) chunk: Option<String>,
    pub(crate) attach: Option<String>,
}

/// `log show [--tag a,b] [--tail n] [--full] [--chunk <NNN>]`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Show {
    pub(crate) tags: Vec<String>,
    pub(crate) tail: Option<usize>,
    pub(crate) full: bool,
    pub(crate) chunk: Option<String>,
}

/// Parses what follows `log`: `show ...`, or a tag and a text.
pub(crate) fn parse(args: &[&str]) -> Result<Args, String> {
    match args.split_first() {
        Some((&"show", rest)) => parse_show(rest).map(Args::Show),
        _ => parse_append(args).map(Args::Append),
    }
}

/// The value of `--chunk`: three digits.
fn chunk_value(value: Option<&&str>) -> Result<String, String> {
    match value {
        Some(&n) if n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()) => Ok(n.to_string()),
        Some(&n) => Err(format!("`--chunk` needs three digits, got `{n}`")),
        None => Err("`--chunk` needs a chunk number (three digits)".to_string()),
    }
}

/// Parses what follows `log show`.
fn parse_show(args: &[&str]) -> Result<Show, String> {
    const USAGE: &str = "log show [--tag a,b] [--tail n] [--full] [--chunk <NNN>]";
    let mut show = Show {
        tags: Vec::new(),
        tail: None,
        full: false,
        chunk: None,
    };
    let mut have_tags = false;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "--tag" => {
                if have_tags {
                    return Err("`--tag` given twice".to_string());
                }
                have_tags = true;
                let list = rest.next().ok_or("`--tag` needs a list: --tag a,b")?;
                for tag in list.split(',') {
                    if !TAGS.contains(&tag) {
                        return Err(format!(
                            "unknown tag {tag:?} in `--tag` (one of {})",
                            TAGS.join(", ")
                        ));
                    }
                    show.tags.push(tag.to_string());
                }
            }
            "--tail" => {
                if show.tail.is_some() {
                    return Err("`--tail` given twice".to_string());
                }
                let n = rest.next().ok_or("`--tail` needs a count")?;
                show.tail = Some(n.parse().map_err(|_| {
                    format!("`--tail` needs a non-negative whole number, got `{n}`")
                })?);
            }
            "--full" => {
                if show.full {
                    return Err("`--full` given twice".to_string());
                }
                show.full = true;
            }
            "--chunk" => {
                if show.chunk.is_some() {
                    return Err("`--chunk` given twice".to_string());
                }
                show.chunk = Some(chunk_value(rest.next())?);
            }
            _ if arg.starts_with("--") => {
                return Err(format!("unknown flag `{arg}` for `log show`"));
            }
            _ => return Err(format!("`log show` takes no word, got `{arg}`: {USAGE}")),
        }
    }
    Ok(show)
}

/// Parses what follows `log` for an append. A word starting `--` is a flag; any other word is
/// the tag, then the text (so a text may start with a single dash).
fn parse_append(args: &[&str]) -> Result<Append, String> {
    const USAGE: &str = "log <tag> \"<text>\" [--attach <file>] [--chunk <NNN>]";
    let mut words = Vec::new();
    let mut chunk = None;
    let mut attach = None;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        if arg == "--attach" {
            if attach.is_some() {
                return Err("`--attach` given twice".to_string());
            }
            let file = rest.next().ok_or("`--attach` needs a file")?;
            attach = Some((*file).to_string());
        } else if arg == "--chunk" {
            if chunk.is_some() {
                return Err("`--chunk` given twice".to_string());
            }
            chunk = Some(chunk_value(rest.next())?);
        } else if arg.starts_with("--") {
            return Err(format!("unknown flag `{arg}` for `log`"));
        } else {
            words.push(arg);
        }
    }
    match words.as_slice() {
        [tag, text] => Ok(Append {
            tag: (*tag).to_string(),
            text: (*text).to_string(),
            chunk,
            attach,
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

/// The file name of an attachment: the last component of `path`, only `[A-Za-z0-9._-]` (027-R4).
fn attach_name(path: &Path) -> Result<String, String> {
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| format!("{} has no usable file name", path.display()))?;
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
    {
        return Err(format!(
            "the attachment name {name:?} must use only A-Z, a-z, 0-9, `.`, `_` and `-`; rename the file"
        ));
    }
    Ok(name.to_string())
}

/// Copies `src` into `<folder>/attachments/` and appends an entry that points to it (027-R4).
/// Everything is checked before anything is written: the source is a regular file (not a
/// symlink), its name is plain, `attachments` is a real directory, no other file has the
/// destination name, and the entry with its pointer is valid for a log that has the heading. A file
/// already at the destination is not copied. The copy goes to a temporary name and is linked to
/// its final name, which fails if the name exists, so no attachment is overwritten.
fn attach_and_append(
    folder: &Path,
    tag: &str,
    text: &str,
    src: &Path,
    secs: i64,
) -> Result<(), String> {
    let meta = std::fs::symlink_metadata(src)
        .map_err(|e| format!("cannot read {}: {e}", src.display()))?;
    if meta.file_type().is_symlink() {
        return Err(format!(
            "{} is a symlink; attach the file itself",
            src.display()
        ));
    }
    if !meta.file_type().is_file() {
        return Err(format!("{} is not a regular file", src.display()));
    }
    let name = attach_name(src)?;
    let text = format!("{} (see attachments/{name})", strip_cr(text));
    validate_entry(tag, &text)?;
    let log = folder.join("log.md");
    let current =
        std::fs::read_to_string(&log).map_err(|e| format!("cannot read {}: {e}", log.display()))?;
    append_entry(&current, "- x")?;

    let dir = folder.join("attachments");
    match std::fs::symlink_metadata(&dir) {
        Ok(m) if m.file_type().is_dir() => {}
        Ok(_) => {
            return Err(format!(
                "{} is not a plain directory (a symlink or a file); nothing written",
                dir.display()
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            std::fs::create_dir(&dir)
                .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
        }
        Err(e) => return Err(format!("cannot read {}: {e}", dir.display())),
    }
    let dest = dir.join(&name);
    if std::fs::symlink_metadata(&dest).is_ok() {
        let same = matches!(
            (std::fs::canonicalize(src), std::fs::canonicalize(&dest)),
            (Ok(a), Ok(b)) if a == b
        );
        if !same {
            return Err(format!(
                "{} exists; rename the file or remove the old attachment",
                dest.display()
            ));
        }
    } else {
        let temp = dir.join(format!(".{name}.tmp{}", std::process::id()));
        let copied = (|| -> std::io::Result<()> {
            let mut from = std::fs::File::open(src)?;
            let mut to = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&temp)?;
            std::io::copy(&mut from, &mut to)?;
            to.sync_all()?;
            std::fs::hard_link(&temp, &dest)
        })();
        let _ = std::fs::remove_file(&temp);
        copied.map_err(|e| format!("cannot copy {} to {}: {e}", src.display(), dest.display()))?;
    }
    append_to_file(&log, tag, &text, secs)
}

/// The repository root, from the current directory.
fn repo_top() -> Result<PathBuf, String> {
    let out = git_command(
        Path::new("."),
        &["rev-parse".into(), "--show-toplevel".into()],
    )
    .output()
    .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err("not inside a git repository".to_string());
    }
    Ok(PathBuf::from(
        String::from_utf8_lossy(&out.stdout).trim_end_matches('\n'),
    ))
}

/// Runs `log`.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    match args {
        Args::Append(append) => run_append(append),
        Args::Show(show) => run_show(show),
    }
}

fn run_append(args: &Append) -> Result<(), String> {
    validate_entry(&args.tag, &args.text)?;
    let top = repo_top()?;
    let folder = find_chunk_folder(&top, args.chunk.as_deref())?;
    let secs = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| format!("the clock is before 1970: {e}"))?
        .as_secs();
    let secs = i64::try_from(secs).map_err(|e| format!("the clock is out of range: {e}"))?;
    let log = folder.join("log.md");
    match &args.attach {
        Some(file) => attach_and_append(&folder, &args.tag, &args.text, Path::new(file), secs)?,
        None => append_to_file(&log, &args.tag, &args.text, secs)?,
    }
    println!(
        "logged to {}",
        log.strip_prefix(&top).unwrap_or(&log).display()
    );
    Ok(())
}

fn run_show(args: &Show) -> Result<(), String> {
    let top = repo_top()?;
    let log = find_chunk_folder(&top, args.chunk.as_deref())?.join("log.md");
    let text =
        std::fs::read_to_string(&log).map_err(|e| format!("cannot read {}: {e}", log.display()))?;
    for line in show(&text, &args.tags, args.tail, args.full) {
        println!("{line}");
    }
    Ok(())
}

/// The tag word of an entry line `- <date> <tag> <text>`, the date being `YYYY-MM-DD` or
/// `YYYY-MM-DDTHH:MMZ`; `None` for any other line. The tag may be unknown.
fn entry_tag(line: &str) -> Option<&str> {
    let rest = line.strip_prefix("- ")?;
    let bytes = rest.as_bytes();
    let digits = |range: std::ops::Range<usize>| {
        bytes
            .get(range)
            .is_some_and(|b| b.iter().all(u8::is_ascii_digit))
    };
    if !(digits(0..4)
        && bytes.get(4) == Some(&b'-')
        && digits(5..7)
        && bytes.get(7) == Some(&b'-')
        && digits(8..10))
    {
        return None;
    }
    let after = if bytes.get(10) == Some(&b'T') {
        if !(digits(11..13)
            && bytes.get(13) == Some(&b':')
            && digits(14..16)
            && bytes.get(16) == Some(&b'Z'))
        {
            return None;
        }
        17
    } else {
        10
    };
    let tag = rest.get(after..)?.strip_prefix(' ')?;
    Some(tag.split(' ').next().unwrap_or(tag))
}

/// The entries of `log` for `log show` (027-R5): lines with a date and a known tag, above the
/// `## Metrics` heading and outside comments, kept when `tags` is empty or names their tag, the
/// last `tail` of them. With `full`, an entry's continuation lines follow it, up to a blank line,
/// a heading or the next entry. Line endings are dropped.
pub(crate) fn show(log: &str, tags: &[String], tail: Option<usize>, full: bool) -> Vec<String> {
    let mut entries: Vec<Vec<String>> = Vec::new();
    let mut in_comment = false;
    let mut open = false;
    for raw in log.lines() {
        let line = strip_cr(raw);
        if line.trim_end() == "## Metrics" {
            break;
        }
        if in_comment {
            in_comment = !line.contains("-->");
            continue;
        }
        if line.trim_start().starts_with("<!--") {
            in_comment = !line.contains("-->");
            open = false;
            continue;
        }
        if let Some(tag) = entry_tag(line) {
            open = TAGS.contains(&tag) && (tags.is_empty() || tags.iter().any(|t| t == tag));
            if open {
                entries.push(vec![line.to_string()]);
            }
        } else if line.trim().is_empty() || line.starts_with('#') {
            open = false;
        } else if let (true, Some(entry)) = (open && full, entries.last_mut()) {
            entry.push(line.to_string());
        }
    }
    let skip = tail.map_or(0, |n| entries.len().saturating_sub(n));
    entries.into_iter().skip(skip).flatten().collect()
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

    // ---- show (027-R5) ----

    const QUIRKY: &str = "# 027 log: x\n\n- **Status:** Living (2026-12-18)\n\n<!-- Append-only:\n- 2026-01-01 done in a comment\n-->\n\n- 2026-12-17 done old form\n  continued here\n  and here\n\n  after a blank line\n- 2026-12-18T10:05Z decision new form\n- 2026-12-18T10:06Z note unknown tag\n  continuation of the unknown\n- 2026-12-18 surprise third\n- 2026-12-18 lesson? fourth\n- 2026-12-18 donee not a tag\n- 2026-12-18 done\n\n## Metrics\n\n```toml\n- 2026-12-19 done in metrics\n```\n";

    fn tags(list: &[&str]) -> Vec<String> {
        list.iter().map(|t| (*t).to_string()).collect()
    }

    #[test]
    fn show_prints_known_entries_in_both_date_forms_only() {
        assert_eq!(
            show(QUIRKY, &[], None, false),
            [
                "- 2026-12-17 done old form",
                "- 2026-12-18T10:05Z decision new form",
                "- 2026-12-18 surprise third",
                "- 2026-12-18 lesson? fourth",
                "- 2026-12-18 done",
            ]
        );
    }

    #[test]
    fn show_filters_by_tag() {
        assert_eq!(
            show(QUIRKY, &tags(&["decision", "lesson?"]), None, false),
            [
                "- 2026-12-18T10:05Z decision new form",
                "- 2026-12-18 lesson? fourth"
            ]
        );
        assert_eq!(
            show(QUIRKY, &tags(&["dead-end"]), None, false),
            Vec::<String>::new()
        );
        // An unknown tag in the filter matches nothing, even though the log has one.
        assert_eq!(
            show(QUIRKY, &tags(&["note"]), None, false),
            Vec::<String>::new()
        );
    }

    #[test]
    fn show_full_adds_continuation_lines_up_to_a_blank_line_or_the_next_entry() {
        assert_eq!(
            show(QUIRKY, &tags(&["done"]), Some(1), true),
            ["- 2026-12-18 done"]
        );
        let all = show(QUIRKY, &tags(&["done"]), None, true);
        assert_eq!(
            all,
            [
                "- 2026-12-17 done old form",
                "  continued here",
                "  and here",
                "- 2026-12-18 done"
            ]
        );
        // The continuation of an unknown-tag entry is not shown under the entry before it.
        let all = show(QUIRKY, &tags(&["decision"]), None, true);
        assert_eq!(all, ["- 2026-12-18T10:05Z decision new form"]);
    }

    #[test]
    fn show_tail_counts_entries_after_the_filter() {
        assert_eq!(
            show(QUIRKY, &[], Some(2), false),
            ["- 2026-12-18 lesson? fourth", "- 2026-12-18 done"]
        );
        assert_eq!(
            show(QUIRKY, &tags(&["done"]), Some(1), true),
            ["- 2026-12-18 done"]
        );
        assert_eq!(
            show(QUIRKY, &tags(&["done"]), Some(2), true).len(),
            4,
            "two entries with their continuation lines"
        );
        assert_eq!(show(QUIRKY, &[], Some(0), false), Vec::<String>::new());
        assert_eq!(show(QUIRKY, &[], Some(99), false).len(), 5);
    }

    #[test]
    fn show_reads_a_crlf_log_without_carriage_returns() {
        let crlf = QUIRKY.replace('\n', "\r\n");
        assert_eq!(show(&crlf, &[], None, true), show(QUIRKY, &[], None, true));
        assert!(
            show(&crlf, &[], None, true)
                .iter()
                .all(|l| !l.contains('\r'))
        );
        assert_ne!(show(&crlf, &[], None, true), Vec::<String>::new());
    }

    #[test]
    fn show_stops_at_the_metrics_heading() {
        let out = show(QUIRKY, &[], None, true);
        assert!(out.iter().all(|l| !l.contains("metrics")), "{out:?}");
        assert!(out.iter().all(|l| !l.contains("comment")), "{out:?}");
        assert!(out.iter().all(|l| !l.contains("Status")), "{out:?}");
    }

    #[test]
    fn show_reads_every_real_log() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut seen = 0;
        for entry in std::fs::read_dir(root.join("docs/chunks")).expect("chunks") {
            let log = entry.expect("entry").path().join("log.md");
            let Ok(text) = std::fs::read_to_string(&log) else {
                continue;
            };
            let dated = text.lines().any(|l| {
                l.strip_prefix("- ").is_some_and(|r| {
                    r.len() > 10
                        && r.as_bytes()[..10].iter().enumerate().all(|(i, b)| {
                            if i == 4 || i == 7 {
                                *b == b'-'
                            } else {
                                b.is_ascii_digit()
                            }
                        })
                })
            });
            if dated {
                assert!(
                    !show(&text, &[], None, false).is_empty(),
                    "{}",
                    log.display()
                );
                seen += 1;
            }
        }
        assert!(seen > 0, "no log with a dated line was found");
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

    fn ok(args: &[&str]) -> Append {
        match parse(args).expect("parses") {
            Args::Append(append) => append,
            Args::Show(show) => panic!("expected an append, got {show:?}"),
        }
    }

    fn ok_show(args: &[&str]) -> Show {
        match parse(args).expect("parses") {
            Args::Show(show) => show,
            Args::Append(append) => panic!("expected show, got {append:?}"),
        }
    }

    #[test]
    fn parse_show_accepts_the_documented_forms() {
        let none = Show {
            tags: vec![],
            tail: None,
            full: false,
            chunk: None,
        };
        assert_eq!(ok_show(&["show"]), none);
        assert_eq!(
            ok_show(&[
                "show",
                "--tag",
                "done,lesson?",
                "--tail",
                "3",
                "--full",
                "--chunk",
                "027"
            ]),
            Show {
                tags: tags(&["done", "lesson?"]),
                tail: Some(3),
                full: true,
                chunk: Some("027".into())
            }
        );
        assert_eq!(ok_show(&["show", "--full", "--tail", "0"]).tail, Some(0));
    }

    #[test]
    fn parse_show_rejects_the_rest() {
        for args in [
            &["show", "done"][..],
            &["show", "--tag"],
            &["show", "--tag", "note"],
            &["show", "--tag", "done,"],
            &["show", "--tag", "done", "--tag", "decision"],
            &["show", "--tail"],
            &["show", "--tail", "x"],
            &["show", "--tail", "-1"],
            &["show", "--tail", "1", "--tail", "2"],
            &["show", "--full", "--full"],
            &["show", "--chunk", "27"],
            &["show", "--bogus"],
            &["show", "--attach", "f"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    #[test]
    fn parse_accepts_the_documented_forms() {
        assert_eq!(
            ok(&["done", "text"]),
            Append {
                tag: "done".into(),
                text: "text".into(),
                chunk: None,
                attach: None
            }
        );
        let with_chunk = Append {
            tag: "lesson?".into(),
            text: "a b".into(),
            chunk: Some("027".into()),
            attach: None,
        };
        assert_eq!(ok(&["lesson?", "a b", "--chunk", "027"]), with_chunk);
        assert_eq!(ok(&["--chunk", "027", "lesson?", "a b"]), with_chunk);
        // A text that starts with a single dash is text, not a flag.
        assert_eq!(ok(&["done", "- x"]).text, "- x");
        let attached = ok(&["done", "t", "--attach", "out.txt", "--chunk", "027"]);
        assert_eq!(attached.attach.as_deref(), Some("out.txt"));
        assert_eq!(attached.chunk.as_deref(), Some("027"));
    }

    #[test]
    fn parse_rejects_the_rest() {
        for args in [
            &[][..],
            &["done"],
            &["done", "a", "b"],
            &["done", "a", "--bogus"],
            &["done", "a", "--attach"],
            &["done", "a", "--attach", "f", "--attach", "g"],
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

    // ---- --attach (027-R4) ----

    /// A chunk folder with a log, and a sibling directory holding source files.
    fn chunk_with_log(name: &str) -> (PathBuf, PathBuf) {
        let root = scratch(name);
        let folder = root.join("chunk");
        std::fs::create_dir_all(&folder).expect("mkdir");
        std::fs::write(folder.join("log.md"), LOG).expect("log");
        let src = root.join("src");
        std::fs::create_dir_all(&src).expect("mkdir");
        (folder, src)
    }

    /// Everything under `dir`, as relative paths with their kind, to compare before and after.
    fn tree(dir: &Path) -> Vec<String> {
        fn walk(base: &Path, dir: &Path, out: &mut Vec<String>) {
            for entry in std::fs::read_dir(dir).expect("read_dir") {
                let path = entry.expect("entry").path();
                let rel = path
                    .strip_prefix(base)
                    .expect("prefix")
                    .display()
                    .to_string();
                out.push(rel);
                if path.is_dir() && !path.is_symlink() {
                    walk(base, &path, out);
                }
            }
        }
        let mut out = Vec::new();
        walk(dir, dir, &mut out);
        out.sort();
        out
    }

    #[test]
    fn attach_copies_the_file_and_logs_a_pointer() {
        let (folder, src) = chunk_with_log("attach-ok");
        let file = src.join("out-1.txt");
        std::fs::write(&file, "raw output\n").expect("write");
        attach_and_append(&folder, "done", "ran it", &file, 1_797_629_520).expect("attach");
        assert_eq!(
            std::fs::read_to_string(folder.join("attachments/out-1.txt")).expect("copy"),
            "raw output\n"
        );
        let text = std::fs::read_to_string(folder.join("log.md")).expect("log");
        assert_eq!(
            text,
            LOG.replace(
                "first\n\n## Metrics",
                "first\n- 2026-12-18T21:32Z done ran it (see attachments/out-1.txt)\n\n## Metrics"
            )
        );
        // No temporary file is left behind.
        assert_eq!(tree(&folder.join("attachments")), ["out-1.txt"]);
    }

    #[test]
    fn attach_of_a_file_already_in_attachments_only_logs_the_pointer() {
        let (folder, _) = chunk_with_log("attach-in-place");
        std::fs::create_dir_all(folder.join("attachments")).expect("mkdir");
        let file = folder.join("attachments/already.txt");
        std::fs::write(&file, "kept\n").expect("write");
        attach_and_append(&folder, "done", "see", &file, 0).expect("attach");
        assert_eq!(std::fs::read_to_string(&file).expect("read"), "kept\n");
        assert_eq!(tree(&folder.join("attachments")), ["already.txt"]);
        let text = std::fs::read_to_string(folder.join("log.md")).expect("log");
        assert!(
            text.contains("done see (see attachments/already.txt)"),
            "{text}"
        );
        // The same file named through a `..` segment is the same file.
        let indirect = folder.join("attachments/../attachments/already.txt");
        attach_and_append(&folder, "done", "again", &indirect, 0).expect("attach");
        assert_eq!(tree(&folder.join("attachments")), ["already.txt"]);
    }

    #[test]
    fn attach_resolves_a_relative_path_against_the_working_directory() {
        // A relative path is passed through to the filesystem unchanged; an absent one errors.
        let (folder, _) = chunk_with_log("attach-relative");
        let err = attach_and_append(&folder, "done", "x", Path::new("no/such/file.txt"), 0)
            .expect_err("absent");
        assert!(err.contains("no/such/file.txt"), "{err}");
    }

    /// Runs `attach_and_append` on `src` and asserts that it fails with `needle` in the message
    /// and leaves the whole chunk folder unchanged.
    fn attach_rejected(folder: &Path, src: &Path, needle: &str) {
        let before = tree(folder);
        let log = std::fs::read_to_string(folder.join("log.md")).expect("log");
        let err = attach_and_append(folder, "done", "x", src, 0).expect_err("must be rejected");
        assert!(err.contains(needle), "{err}");
        assert_eq!(tree(folder), before, "nothing may be written");
        assert_eq!(
            std::fs::read_to_string(folder.join("log.md")).expect("log"),
            log
        );
    }

    #[test]
    fn attach_rejects_a_symlink() {
        let (folder, src) = chunk_with_log("attach-symlink");
        let target = src.join("real.txt");
        std::fs::write(&target, "x").expect("write");
        let link = src.join("link.txt");
        std::os::unix::fs::symlink(&target, &link).expect("symlink");
        attach_rejected(&folder, &link, "symlink");
    }

    #[test]
    fn attach_rejects_a_directory_and_a_missing_file() {
        let (folder, src) = chunk_with_log("attach-dir");
        let dir = src.join("adir");
        std::fs::create_dir_all(&dir).expect("mkdir");
        attach_rejected(&folder, &dir, "regular file");
        attach_rejected(&folder, &src.join("absent.txt"), "absent.txt");
    }

    #[test]
    fn attach_rejects_a_name_outside_the_allowed_characters() {
        let (folder, src) = chunk_with_log("attach-name");
        for name in ["a b.txt", "a;b.txt", "é.txt", "a$b", "a\"b", ".."] {
            let file = src.join(name);
            if std::fs::write(&file, "x").is_err() {
                continue;
            }
            attach_rejected(&folder, &file, "name");
        }
        // The names the rule allows pass the name check on their own.
        for name in ["a.txt", "A-b_c.1", "x"] {
            assert_eq!(attach_name(Path::new(name)), Ok(name.to_string()));
        }
        for name in ["", ".", "..", "a b", "a\u{0}b"] {
            assert!(attach_name(Path::new(name)).is_err(), "{name:?}");
        }
    }

    #[test]
    fn attach_rejects_an_existing_destination_that_is_another_file() {
        let (folder, src) = chunk_with_log("attach-exists");
        std::fs::create_dir_all(folder.join("attachments")).expect("mkdir");
        std::fs::write(folder.join("attachments/out.txt"), "old").expect("write");
        let file = src.join("out.txt");
        std::fs::write(&file, "new").expect("write");
        attach_rejected(&folder, &file, "exists");
        assert_eq!(
            std::fs::read_to_string(folder.join("attachments/out.txt")).expect("read"),
            "old"
        );
    }

    #[test]
    fn attach_rejects_a_dangling_symlink_as_the_destination() {
        let (folder, src) = chunk_with_log("attach-dest-link");
        std::fs::create_dir_all(folder.join("attachments")).expect("mkdir");
        std::os::unix::fs::symlink(src.join("nowhere"), folder.join("attachments/out.txt"))
            .expect("symlink");
        let file = src.join("out.txt");
        std::fs::write(&file, "new").expect("write");
        attach_rejected(&folder, &file, "exists");
    }

    #[test]
    fn attach_rejects_an_attachments_folder_that_is_a_symlink() {
        let (folder, src) = chunk_with_log("attach-dir-link");
        let elsewhere = src.join("elsewhere");
        std::fs::create_dir_all(&elsewhere).expect("mkdir");
        std::os::unix::fs::symlink(&elsewhere, folder.join("attachments")).expect("symlink");
        let file = src.join("out.txt");
        std::fs::write(&file, "new").expect("write");
        attach_rejected(&folder, &file, "attachments");
        assert_eq!(tree(&elsewhere), Vec::<String>::new());
    }

    #[test]
    fn attach_applies_the_line_limit_to_the_entry_with_its_pointer() {
        let (folder, src) = chunk_with_log("attach-limit");
        let file = src.join("o.txt");
        std::fs::write(&file, "x").expect("write");
        let pointer = " (see attachments/o.txt)";
        let fits = "a".repeat(MAX_TEXT - pointer.len());
        attach_and_append(&folder, "done", &fits, &file, 0).expect("exactly at the limit");
        let (folder, src) = chunk_with_log("attach-limit-over");
        let file = src.join("o.txt");
        std::fs::write(&file, "x").expect("write");
        let over = "a".repeat(MAX_TEXT - pointer.len() + 1);
        let before = tree(&folder);
        let err = attach_and_append(&folder, "done", &over, &file, 0).expect_err("over");
        assert!(err.contains("1001 bytes"), "{err}");
        assert_eq!(
            tree(&folder),
            before,
            "no copy for an entry that cannot be written"
        );
    }

    #[test]
    fn attach_with_a_bad_tag_or_a_log_without_a_heading_writes_nothing() {
        let (folder, src) = chunk_with_log("attach-bad-entry");
        let file = src.join("o.txt");
        std::fs::write(&file, "x").expect("write");
        let before = tree(&folder);
        assert!(attach_and_append(&folder, "bogus", "t", &file, 0).is_err());
        assert!(attach_and_append(&folder, "done", "a\nb", &file, 0).is_err());
        assert_eq!(tree(&folder), before);
        std::fs::write(folder.join("log.md"), "no heading\n").expect("write");
        attach_rejected(&folder, &file, "## Metrics");
    }
}
