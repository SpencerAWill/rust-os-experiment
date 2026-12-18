//! `cargo xtask log`: appends validated entries to a chunk's `log.md` without the caller reading
//! the file (spec 027). The entry text, the append and the time stamp are pure functions on
//! strings; the IO layer finds the chunk folder, takes the lock and writes.

use std::io::{Read, Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

use crate::chunk_status::is_chunk_number;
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
    Metrics(MetricsArgs),
    Status(StatusArgs),
    Review(Review),
}

/// One edit of the Metrics block (`log metrics ...`).
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum MetricsOp {
    Set { key: String, value: String },
    Add { key: String, value: String },
    IdsAdd(String),
    Tokens,
}

/// `log metrics <op> [--chunk <NNN>]`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct MetricsArgs {
    pub(crate) op: MetricsOp,
    pub(crate) chunk: Option<String>,
}

/// `log status "<text>" [--chunk <NNN>]`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StatusArgs {
    pub(crate) text: String,
    pub(crate) chunk: Option<String>,
}

/// The agents `log review` names: the file names of `.claude/agents/` that review or replay.
pub(crate) const REVIEW_AGENTS: [&str; 7] = [
    "review-code",
    "review-security",
    "review-docs",
    "review-spec",
    "review-conditional",
    "review-sources",
    "trial-replay",
];

/// `log review <agent> <b>/<s>/<n> ["<text>"] [--chunk <NNN>]` (028-R1).
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Review {
    pub(crate) agent: String,
    /// Blockers, should-fix and nits: three decimal counts joined by `/`.
    pub(crate) counts: String,
    pub(crate) text: Option<String>,
    pub(crate) chunk: Option<String>,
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
        Some((&"metrics", rest)) => parse_metrics(rest).map(Args::Metrics),
        Some((&"status", rest)) => parse_status(rest).map(Args::Status),
        Some((&"review", rest)) => parse_review(rest).map(Args::Review),
        _ => parse_append(args).map(Args::Append),
    }
}

/// The value of `--chunk`: three digits.
fn chunk_value(value: Option<&&str>) -> Result<String, String> {
    match value {
        Some(&n) if is_chunk_number(n) => Ok(n.to_string()),
        Some(&n) => Err(format!("`--chunk` needs three digits, got `{n}`")),
        None => Err("`--chunk` needs a chunk number (three digits)".to_string()),
    }
}

/// Splits `args` into words and the value of `--chunk` (any other flag is an error).
fn words_and_chunk<'a>(
    args: &[&'a str],
    command: &str,
) -> Result<(Vec<&'a str>, Option<String>), String> {
    let mut words = Vec::new();
    let mut chunk = None;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        if arg == "--chunk" {
            if chunk.is_some() {
                return Err("`--chunk` given twice".to_string());
            }
            chunk = Some(chunk_value(rest.next())?);
        } else if arg.starts_with("--") {
            return Err(format!("unknown flag `{arg}` for `{command}`"));
        } else {
            words.push(arg);
        }
    }
    Ok((words, chunk))
}

/// Parses what follows `log metrics`.
fn parse_metrics(args: &[&str]) -> Result<MetricsArgs, String> {
    const USAGE: &str = "log metrics set <key> <n> | add <key> <n> | ids add <lesson-id> | tokens (stdin) [--chunk <NNN>]";
    let (words, chunk) = words_and_chunk(args, "log metrics")?;
    let op = match words.as_slice() {
        ["set", key, value] => MetricsOp::Set {
            key: (*key).to_string(),
            value: (*value).to_string(),
        },
        ["add", key, value] => MetricsOp::Add {
            key: (*key).to_string(),
            value: (*value).to_string(),
        },
        ["ids", "add", id] => MetricsOp::IdsAdd((*id).to_string()),
        ["tokens"] => MetricsOp::Tokens,
        _ => return Err(format!("`log metrics` needs one of: {USAGE}")),
    };
    Ok(MetricsArgs { op, chunk })
}

/// Parses what follows `log status`.
fn parse_status(args: &[&str]) -> Result<StatusArgs, String> {
    const USAGE: &str = "log status \"<text>\" [--chunk <NNN>]";
    let (words, chunk) = words_and_chunk(args, "log status")?;
    match words.as_slice() {
        [text] => Ok(StatusArgs {
            text: (*text).to_string(),
            chunk,
        }),
        _ => Err(format!("`log status` takes one quoted text: {USAGE}")),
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

/// Whether `counts` is `<b>/<s>/<n>`: three non-empty decimal numbers.
pub(crate) fn is_counts(counts: &str) -> bool {
    let mut parts = counts.split('/');
    let decimal = |p: &str| !p.is_empty() && p.bytes().all(|b| b.is_ascii_digit());
    parts.by_ref().take(3).filter(|p| decimal(p)).count() == 3 && parts.next().is_none()
}

/// Parses what follows `log review`.
fn parse_review(args: &[&str]) -> Result<Review, String> {
    const USAGE: &str = "log review <agent> <b>/<s>/<n> [\"<text>\"] [--chunk <NNN>]";
    let (words, chunk) = words_and_chunk(args, "log review")?;
    let (agent, counts, text) = match words.as_slice() {
        [agent, counts] => (*agent, *counts, None),
        [agent, counts, text] => (*agent, *counts, Some((*text).to_string())),
        [] | [_] => return Err(format!("`log review` needs an agent and counts: {USAGE}")),
        [_, _, _, extra, ..] => {
            return Err(format!(
                "`log review` takes one text, got `{extra}` too (quote the text): {USAGE}"
            ));
        }
    };
    if !REVIEW_AGENTS.contains(&agent) {
        return Err(format!(
            "unknown review agent {agent:?} (one of {})",
            REVIEW_AGENTS.join(", ")
        ));
    }
    if !is_counts(counts) {
        return Err(format!(
            "the counts must be <blockers>/<should-fix>/<nits>, three decimal numbers, got {counts:?}"
        ));
    }
    Ok(Review {
        agent: agent.to_string(),
        counts: counts.to_string(),
        text,
        chunk,
    })
}

/// The `done` text of a review: `review <agent> <b>/<s>/<n>` and `: <text>` if given. Checked
/// as `log done` is.
fn review_entry(review: &Review) -> Result<String, String> {
    let mut text = format!("review {} {}", review.agent, review.counts);
    if let Some(extra) = &review.text {
        if strip_cr(extra).trim().is_empty() {
            return Err("the text is empty or blank".to_string());
        }
        text.push_str(": ");
        text.push_str(extra);
    }
    validate_entry("done", &text)?;
    Ok(text)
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
    // 400-year eras, then read the year, month and day off the day of the era. This follows the
    // published design of Howard Hinnant, "chrono-Compatible Low-Level Date Algorithms",
    // https://howardhinnant.github.io/date_algorithms.html, section `civil_from_days`
    // (ADR 0001: cited because the steps follow it).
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
    // Trailing whitespace-only lines go; the last entry keeps its own trailing spaces.
    let trimmed = match before.trim_end().len() {
        0 => "",
        end => {
            let line_end = before[end..].find('\n').map_or(before.len(), |i| end + i);
            before[..line_end].trim_end_matches(['\r', '\n'])
        }
    };
    let (body, gap) = (trimmed, &before[trimmed.len()..]);
    let gap = eol.repeat(gap.matches('\n').count().max(2));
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
            if !name.starts_with(&prefix) {
                continue;
            }
            let kind = entry
                .file_type()
                .map_err(|e| format!("cannot read {}: {e}", entry.path().display()))?;
            if kind.is_symlink() {
                return Err(format!(
                    "{} is a symlink; a chunk folder must be a plain directory",
                    entry.path().display()
                ));
            }
            if kind.is_dir() {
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
            "branch `{branch}` is a chore branch: a chore has no log.md; put its log lines in the report or the pull request"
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
        [one] => {
            let folder = chunks.join(one);
            reject_symlink(&folder)?;
            Ok(folder)
        }
        _ => Err(format!(
            "expected this branch to add exactly one docs/chunks/*/spec.md, found {}; use --chunk <NNN> to name the chunk",
            folders.len()
        )),
    }
}

/// Fails when `path` is a symlink, so that a write cannot leave the chunk folder through it. A
/// path that does not exist passes; the open that follows reports it.
pub(crate) fn reject_symlink(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(m) if m.file_type().is_symlink() => Err(format!(
            "{} is a symlink; it must be a plain file or directory",
            path.display()
        )),
        _ => Ok(()),
    }
}

/// Reads the file at `path` under a shared lock, so a writer's truncate-and-write is never seen
/// half done.
pub(crate) fn read_locked(path: &Path) -> Result<String, String> {
    let describe = |what: &str, e: std::io::Error| format!("{what} {}: {e}", path.display());
    let mut file = std::fs::File::open(path).map_err(|e| describe("cannot read", e))?;
    file.lock_shared().map_err(|e| describe("cannot lock", e))?;
    let mut text = String::new();
    file.read_to_string(&mut text)
        .map_err(|e| describe("cannot read", e))?;
    Ok(text)
}

/// Makes sure `dir` is a plain directory, creating it when absent. Two processes may create it at
/// once: that it already exists is fine if it is a plain directory (not a symlink).
fn ensure_plain_dir(dir: &Path) -> Result<(), String> {
    match std::fs::create_dir(dir) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return Err(format!("cannot create {}: {e}", dir.display())),
    }
    match std::fs::symlink_metadata(dir) {
        Ok(m) if m.file_type().is_dir() => Ok(()),
        Ok(_) => Err(format!(
            "{} is not a plain directory (a symlink or a file); nothing written",
            dir.display()
        )),
        Err(e) => Err(format!("cannot read {}: {e}", dir.display())),
    }
}

/// Reads the file at `path` under an exclusive lock held across the read and the write
/// (027-R3), and replaces its text with what `edit` returns. When `edit` fails nothing is written.
pub(crate) fn edit_locked(
    path: &Path,
    edit: impl FnOnce(&str) -> Result<String, String>,
) -> Result<(), String> {
    let describe = |what: &str, e: std::io::Error| format!("{what} {}: {e}", path.display());
    reject_symlink(path)?;
    let mut file = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(path)
        .map_err(|e| describe("cannot open", e))?;
    file.lock().map_err(|e| describe("cannot lock", e))?;
    let mut current = String::new();
    file.read_to_string(&mut current)
        .map_err(|e| describe("cannot read", e))?;
    let new = edit(&current)?;
    file.set_len(0).map_err(|e| describe("cannot write", e))?;
    file.seek(SeekFrom::Start(0))
        .map_err(|e| describe("cannot write", e))?;
    file.write_all(new.as_bytes())
        .map_err(|e| describe("cannot write", e))?;
    Ok(())
}

/// Appends an entry stamped `secs` to the log at `path`. Nothing is written when validation
/// fails.
fn append_to_file(path: &Path, tag: &str, text: &str, secs: i64) -> Result<(), String> {
    validate_entry(tag, text)?;
    let line = format!("- {} {tag} {}", format_stamp(secs), strip_cr(text));
    edit_locked(path, |current| append_entry(current, &line))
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
    let log = folder.join("log.md");
    reject_symlink(folder)?;
    reject_symlink(&log)?;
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
    append_entry(&read_locked(&log)?, "- x")?;

    let dir = folder.join("attachments");
    match std::fs::symlink_metadata(&dir) {
        Ok(m) if m.file_type().is_dir() => {}
        Ok(_) => {
            return Err(format!(
                "{} is not a plain directory (a symlink or a file); nothing written",
                dir.display()
            ));
        }
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => ensure_plain_dir(&dir)?,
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
pub(crate) fn repo_top() -> Result<PathBuf, String> {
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
        Args::Metrics(metrics) => run_metrics(metrics),
        Args::Status(status) => run_status(status),
        Args::Review(review) => run_review(review),
    }
}

fn run_review(args: &Review) -> Result<(), String> {
    let text = review_entry(args)?;
    run_append(&Append {
        tag: "done".to_string(),
        text,
        chunk: args.chunk.clone(),
        attach: None,
    })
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

/// Applies `edit` to the chunk's `log.md` and says which file changed.
fn run_edit(
    chunk: Option<&str>,
    edit: impl FnOnce(&str) -> Result<String, String>,
) -> Result<(), String> {
    let top = repo_top()?;
    let log = find_chunk_folder(&top, chunk)?.join("log.md");
    edit_locked(&log, edit)?;
    println!(
        "updated {}",
        log.strip_prefix(&top).unwrap_or(&log).display()
    );
    Ok(())
}

fn run_metrics(args: &MetricsArgs) -> Result<(), String> {
    let chunk = args.chunk.as_deref();
    match &args.op {
        MetricsOp::Set { key, value } => run_edit(chunk, |log| set_metric(log, key, value)),
        MetricsOp::Add { key, value } => run_edit(chunk, |log| add_metric(log, key, value)),
        MetricsOp::IdsAdd(id) => run_edit(chunk, |log| add_lesson_id(log, id)),
        MetricsOp::Tokens => {
            // At most 1 MiB: the tables of a chunk are a few hundred bytes.
            let mut input = String::new();
            std::io::stdin()
                .lock()
                .take(1 << 20)
                .read_to_string(&mut input)
                .map_err(|e| format!("cannot read standard input: {e}"))?;
            run_edit(chunk, |log| replace_tokens(log, &input))
        }
    }
}

fn run_status(args: &StatusArgs) -> Result<(), String> {
    run_edit(args.chunk.as_deref(), |log| set_status(log, &args.text))
}

/// Reads the chunk's `log.md` for `log show`, refusing a symlink.
fn read_log(folder: &Path) -> Result<String, String> {
    let log = folder.join("log.md");
    reject_symlink(&log)?;
    read_locked(&log)
}

fn run_show(args: &Show) -> Result<(), String> {
    let top = repo_top()?;
    let text = read_log(&find_chunk_folder(&top, args.chunk.as_deref())?)?;
    for line in show(&text, &args.tags, args.tail, args.full) {
        println!("{line}");
    }
    Ok(())
}

// ---- edits of the Metrics block and the Status line (027-R6, 027-R10) ----

/// Byte offsets of the body of the first `toml` block under `## Metrics`: from the line after
/// the opening fence to the start of the closing fence line. The same blocks `metrics_block`
/// reads, with the same errors.
fn block_span(log: &str) -> Result<(usize, usize), String> {
    let mut offset = 0;
    let mut stage = 0;
    let mut start = 0;
    for raw in log.split_inclusive('\n') {
        let line = raw.trim_end();
        match stage {
            0 if line == "## Metrics" => stage = 1,
            1 if line == "```toml" => {
                stage = 2;
                start = offset + raw.len();
            }
            2 if line == "```" => return Ok((start, offset)),
            _ => {}
        }
        offset += raw.len();
    }
    Err(match stage {
        0 => "no `## Metrics` heading".to_string(),
        1 => "no toml block under `## Metrics`".to_string(),
        _ => "the toml block under `## Metrics` is not closed".to_string(),
    })
}

/// A line of the block without its line break, and where it starts in the log.
fn block_lines(log: &str) -> Result<Vec<(usize, &str)>, String> {
    let (start, end) = block_span(log)?;
    let mut offset = start;
    let mut lines = Vec::new();
    for raw in log[start..end].split_inclusive('\n') {
        lines.push((offset, raw.trim_end_matches(['\r', '\n'])));
        offset += raw.len();
    }
    Ok(lines)
}

/// The lines of the table `[header]` (those after the header up to the next table header).
fn table_lines<'a>(log: &'a str, header: &str) -> Result<Vec<(usize, &'a str)>, String> {
    let want = format!("[{header}]");
    let mut inside = false;
    let mut found = false;
    let mut out = Vec::new();
    for (at, line) in block_lines(log)? {
        if line.trim_start().starts_with('[') {
            inside = line.trim_end() == want;
            found |= inside;
        } else if inside {
            out.push((at, line));
        }
    }
    if found {
        Ok(out)
    } else {
        Err(format!("`{header}` is not in the Metrics block"))
    }
}

fn absent(key: &str) -> String {
    format!("`{key}` is not in the Metrics block (the keys are fixed; none is created)")
}

/// Parses the number of `metrics set|add`: digits only (027-R6).
fn parse_count(value: &str) -> Result<u64, String> {
    if let Some(rest) = value.strip_prefix('-')
        && !rest.is_empty()
        && rest.bytes().all(|b| b.is_ascii_digit())
    {
        return Err(format!("`{value}` is negative; counts are not"));
    }
    if value.is_empty() || !value.bytes().all(|b| b.is_ascii_digit()) {
        return Err(format!("`{value}` is not a whole number (digits only)"));
    }
    value
        .parse()
        .map_err(|_| format!("`{value}` is too large (over {})", u64::MAX))
}

/// Edits the integer at `key` (`table.key` or `table.sub.key`) in place: only its digits change.
fn edit_integer(
    log: &str,
    key: &str,
    value: &str,
    combine: fn(u64, u64) -> Result<u64, String>,
) -> Result<String, String> {
    let n = parse_count(value)?;
    let segments: Vec<&str> = key.split('.').collect();
    let valid = (2..=3).contains(&segments.len())
        && segments
            .iter()
            .all(|s| !s.is_empty() && s.bytes().all(|b| b.is_ascii_lowercase() || b == b'_'));
    if !valid {
        return Err(format!(
            "`{key}` is not a key: use table.key or table.sub.key (lowercase and `_`)"
        ));
    }
    let (leaf, table) = segments.split_last().ok_or_else(|| absent(key))?;
    block_span(log)?;
    let lines = table_lines(log, &table.join(".")).map_err(|_| absent(key))?;
    for (at, line) in lines {
        let Some((name, rest)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != *leaf {
            continue;
        }
        let value = rest.trim_start();
        let digits = value.bytes().take_while(u8::is_ascii_digit).count();
        let after = value[digits..].chars().next();
        if digits == 0 || !matches!(after, None | Some('#' | ' ' | '\t')) {
            return Err(format!("`{key}` is not an integer in the block"));
        }
        let from = at + name.len() + 1 + (rest.len() - value.len());
        let current: u64 = value[..digits]
            .parse()
            .map_err(|_| format!("the value of `{key}` is too large"))?;
        let new = combine(current, n).map_err(|e| format!("`{key}`: {e}"))?;
        return Ok(format!("{}{new}{}", &log[..from], &log[from + digits..]));
    }
    Err(absent(key))
}

/// Sets the integer at `key` to `value`.
pub(crate) fn set_metric(log: &str, key: &str, value: &str) -> Result<String, String> {
    edit_integer(log, key, value, |_, n| Ok(n))
}

/// Adds `value` to the integer at `key`.
pub(crate) fn add_metric(log: &str, key: &str, value: &str) -> Result<String, String> {
    edit_integer(log, key, value, |current, n| {
        current
            .checked_add(n)
            .ok_or_else(|| format!("{current} + {n} would overflow"))
    })
}

/// A lesson ID as `docs/lessons/` names them: `[a-z]+-[0-9]+`.
fn is_lesson_id(id: &str) -> bool {
    id.split_once('-').is_some_and(|(area, n)| {
        !area.is_empty()
            && area.bytes().all(|b| b.is_ascii_lowercase())
            && !n.is_empty()
            && n.bytes().all(|b| b.is_ascii_digit())
    })
}

/// Appends `id` to `lesson_covered.ids`, once, keeping the list on its one line.
pub(crate) fn add_lesson_id(log: &str, id: &str) -> Result<String, String> {
    if !is_lesson_id(id) {
        return Err(format!(
            "`{id}` is not a lesson ID (like `xtask-6`: lowercase area, `-`, digits)"
        ));
    }
    let key = "lesson_covered.ids";
    block_span(log)?;
    for (at, line) in table_lines(log, "lesson_covered").map_err(|_| absent(key))? {
        let Some((name, rest)) = line.split_once('=') else {
            continue;
        };
        if name.trim() != "ids" {
            continue;
        }
        let value = rest.trim_start();
        let open = at + name.len() + 1 + (rest.len() - value.len());
        let close = value
            .find(']')
            .filter(|_| value.starts_with('['))
            .ok_or("`lesson_covered.ids` is not a one-line list")?;
        let inner = &value[1..close];
        let mut items = Vec::new();
        for item in inner.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            let quoted = item
                .strip_prefix('"')
                .and_then(|s| s.strip_suffix('"'))
                .ok_or("`lesson_covered.ids` holds an item that is not a quoted string")?;
            items.push(quoted);
        }
        if items.contains(&id) {
            return Err(format!("`{id}` is already in `lesson_covered.ids`"));
        }
        let new_inner = if items.is_empty() {
            format!("\"{id}\"")
        } else {
            format!("{}, \"{id}\"", inner.trim_end().trim_end_matches(','))
        };
        return Ok(format!(
            "{}{new_inner}{}",
            &log[..=open],
            &log[open + 1 + inner.len()..]
        ));
    }
    Err(absent(key))
}

/// Checks that `input` is `[tokens."<role>"."<model>"]` tables with the four counts each, and
/// returns its lines without blank lines at either end.
fn check_tokens(input: &str) -> Result<Vec<&str>, String> {
    let bad = |why: &str| format!("tokens input is not `cargo xtask tokens` output: {why}");
    let mut lines: Vec<&str> = input.lines().collect();
    while lines.last().is_some_and(|l| l.trim().is_empty()) {
        lines.pop();
    }
    let lead = lines.iter().take_while(|l| l.trim().is_empty()).count();
    lines.drain(..lead);
    if lines.is_empty() {
        return Err(bad("it is empty"));
    }
    for line in &lines {
        let ok = if line.starts_with('[') {
            line.starts_with("[tokens.\"") && line.ends_with("\"]")
        } else if let Some((name, n)) = line.split_once(" = ") {
            ["input", "output", "cache_read", "cache_create"].contains(&name)
                && !n.is_empty()
                && n.bytes().all(|b| b.is_ascii_digit())
        } else {
            line.is_empty()
        };
        if !ok {
            return Err(bad(&format!("unexpected line {line:?}")));
        }
    }
    let parsed: toml::Table = lines.join("\n").parse().map_err(|e| bad(&format!("{e}")))?;
    let tokens = (parsed.len() == 1)
        .then(|| parsed.get("tokens").and_then(toml::Value::as_table))
        .flatten()
        .ok_or_else(|| bad("only `[tokens.\"role\".\"model\"]` tables belong here"))?;
    for models in tokens.values() {
        let models = models
            .as_table()
            .ok_or_else(|| bad("a role is not a table"))?;
        for counts in models.values() {
            let counts = counts
                .as_table()
                .ok_or_else(|| bad("a model is not a table"))?;
            let complete = counts.len() == 4
                && ["input", "output", "cache_read", "cache_create"]
                    .iter()
                    .all(|k| counts.get(*k).is_some_and(toml::Value::is_integer));
            if !complete {
                return Err(bad(
                    "each table needs input, output, cache_read and cache_create",
                ));
            }
        }
    }
    Ok(lines)
}

/// Replaces every `[tokens."<role>"."<model>"]` table of the block with those in `input`, or adds
/// them at the end of the block when there are none.
pub(crate) fn replace_tokens(log: &str, input: &str) -> Result<String, String> {
    let new_lines = check_tokens(input)?;
    let (start, end) = block_span(log)?;
    let eol = if log.contains("\r\n") { "\r\n" } else { "\n" };
    let mut rendered = new_lines.join(eol);
    rendered.push_str(eol);
    let mut kept: Vec<&str> = Vec::new();
    let mut at = None;
    let mut skipping = false;
    for raw in log[start..end].split_inclusive('\n') {
        let line = raw.trim_end();
        if line.starts_with('[') {
            skipping = line.starts_with("[tokens.");
            if skipping && at.is_none() {
                at = Some(kept.len());
            }
        }
        if !skipping || line.starts_with('#') {
            kept.push(raw);
        }
    }
    let blank = |l: &&str| l.trim().is_empty();
    let at = if let Some(i) = at {
        i
    } else {
        while kept.last().is_some_and(blank) {
            kept.pop();
        }
        kept.len()
    };
    let mut block = kept[..at].concat();
    if at > 0 && !blank(&kept[at - 1]) {
        block.push_str(eol);
    }
    block.push_str(&rendered);
    if at < kept.len() {
        block.push_str(eol);
        block.push_str(&kept[at..].concat());
    }
    Ok(format!("{}{block}{}", &log[..start], &log[end..]))
}

/// Replaces the text of the first `- **Status:**` line.
pub(crate) fn set_status(log: &str, text: &str) -> Result<String, String> {
    let text = strip_cr(text);
    if !(text.starts_with("Living (") || text.starts_with("Historical: PR #")) {
        return Err("the status text must start `Living (` or `Historical: PR #`".to_string());
    }
    // Not `validate_entry`: its errors point to `--attach`, which `log status` does not have.
    if text.contains('\n') {
        return Err("the status text must be one line".to_string());
    }
    if let Some(c) = text.chars().find(|c| c.is_control() && *c != '\t') {
        return Err(format!(
            "the status text has a control character (U+{:04X})",
            u32::from(c)
        ));
    }
    if text.len() > MAX_TEXT {
        return Err(format!(
            "the status text is {} bytes, over {MAX_TEXT}; shorten it",
            text.len()
        ));
    }
    replace_status_line(log, text).ok_or_else(|| "the log has no `- **Status:**` line".to_string())
}

/// `text` with the first `- **Status:**` line set to `status`, keeping its line ending; `None`
/// when there is no such line.
pub(crate) fn replace_status_line(text: &str, status: &str) -> Option<String> {
    let mut offset = 0;
    for raw in text.split_inclusive('\n') {
        if raw.starts_with("- **Status:**") {
            let eol = &raw[raw.trim_end_matches(['\r', '\n']).len()..];
            return Some(format!(
                "{}- **Status:** {status}{eol}{}",
                &text[..offset],
                &text[offset + raw.len()..]
            ));
        }
        offset += raw.len();
    }
    None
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
    fn append_leaves_trailing_spaces_on_the_old_line() {
        let out = append_entry("- a\n \n## Metrics\n", "- b").expect("append");
        assert_eq!(out, "- a\n- b\n\n## Metrics\n");
        let out = append_entry("- a  \n\n## Metrics\n", "- b").expect("append");
        assert_eq!(out, "- a  \n- b\n\n## Metrics\n");
        let out = append_entry("- a \r\n\r\n## Metrics\r\n", "- b").expect("append");
        assert_eq!(out, "- a \r\n- b\r\n\r\n## Metrics\r\n");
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
            other => panic!("expected an append, got {other:?}"),
        }
    }

    fn ok_show(args: &[&str]) -> Show {
        match parse(args).expect("parses") {
            Args::Show(show) => show,
            other => panic!("expected show, got {other:?}"),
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

    /// A scratch directory (`path`) that is removed with `remove` when the test ends, except when
    /// it panicked, so a failing test leaves its files to look at.
    struct Scratch {
        path: PathBuf,
        remove: PathBuf,
    }

    impl std::ops::Deref for Scratch {
        type Target = Path;
        fn deref(&self) -> &Path {
            &self.path
        }
    }

    impl Drop for Scratch {
        fn drop(&mut self) {
            if !std::thread::panicking() {
                let _ = std::fs::remove_dir_all(&self.remove);
            }
        }
    }

    fn scratch(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("xtask-log-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create the scratch directory");
        Scratch {
            path: dir.clone(),
            remove: dir,
        }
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
    fn repo(name: &str, branch: &str) -> Scratch {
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
        assert!(err.contains("no log.md"), "{err}");
        assert!(!err.contains("--chunk"), "{err}");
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
    fn chunk_with_log(name: &str) -> (Scratch, PathBuf) {
        let mut root = scratch(name);
        let folder = root.join("chunk");
        std::fs::create_dir_all(&folder).expect("mkdir");
        std::fs::write(folder.join("log.md"), LOG).expect("log");
        let src = root.join("src");
        std::fs::create_dir_all(&src).expect("mkdir");
        root.path = folder;
        (root, src)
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
    #[cfg(unix)]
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
    #[cfg(unix)]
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
    #[cfg(unix)]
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

    // ---- symlinks never lead a write out of the chunk folder ----

    const OUTSIDE: &str = "outside\n\n## Metrics\n\n```toml\n[rounds]\ncode = 0\n```\n";

    #[test]
    #[cfg(unix)]
    fn a_symlinked_log_is_rejected_and_its_target_is_unchanged() {
        let (folder, src) = chunk_with_log("log-link");
        let target = src.join("other.md");
        std::fs::write(&target, OUTSIDE).expect("write");
        std::fs::remove_file(folder.join("log.md")).expect("remove");
        std::os::unix::fs::symlink(&target, folder.join("log.md")).expect("symlink");
        let log = folder.join("log.md");
        let err = append_to_file(&log, "done", "x", 0).expect_err("append");
        assert!(err.contains("symlink"), "{err}");
        let err = edit_locked(&log, |t| set_metric(t, "rounds.code", "5")).expect_err("edit");
        assert!(err.contains("symlink"), "{err}");
        let err = attach_and_append(&folder, "done", "x", &target, 0).expect_err("attach");
        assert!(err.contains("symlink"), "{err}");
        assert_eq!(std::fs::read_to_string(&target).expect("read"), OUTSIDE);
        assert!(!folder.join("attachments").exists());
    }

    #[test]
    #[cfg(unix)]
    fn show_rejects_a_symlinked_log() {
        let (folder, src) = chunk_with_log("show-link");
        let target = src.join("other.md");
        std::fs::write(&target, OUTSIDE).expect("write");
        std::fs::remove_file(folder.join("log.md")).expect("remove");
        std::os::unix::fs::symlink(&target, folder.join("log.md")).expect("symlink");
        let err = read_log(&folder).expect_err("show");
        assert!(err.contains("symlink"), "{err}");
        assert!(read_log(&chunk_with_log("show-plain").0).is_ok());
    }

    #[test]
    #[cfg(unix)]
    fn a_symlinked_chunk_folder_is_rejected() {
        let root = scratch("folder-link");
        std::fs::create_dir_all(root.join("docs/chunks/001-real")).expect("mkdir");
        std::fs::create_dir_all(root.join("elsewhere")).expect("mkdir");
        std::os::unix::fs::symlink(root.join("elsewhere"), root.join("docs/chunks/002-link"))
            .expect("symlink");
        let err = find_chunk_folder(&root, Some("002")).expect_err("symlink");
        assert!(err.contains("symlink"), "{err}");
        assert!(!err.contains("log.md"), "{err}");
        assert!(find_chunk_folder(&root, Some("001")).is_ok());
    }

    #[test]
    #[cfg(unix)]
    fn reject_symlink_message_names_no_log_for_a_folder() {
        let root = scratch("reject-folder-link");
        std::fs::create_dir_all(root.join("elsewhere")).expect("mkdir");
        std::os::unix::fs::symlink(root.join("elsewhere"), root.join("link")).expect("symlink");
        let err = reject_symlink(&root.join("link")).expect_err("symlink");
        assert!(err.contains("is a symlink"), "{err}");
        assert!(!err.contains("log.md"), "{err}");
    }
}

#[cfg(test)]
mod edit_tests {
    use super::*;
    use crate::metrics::parse_log;
    use crate::tokens::{Counts, Totals, render};

    /// The chunk log template, the real block the commands edit.
    fn template() -> String {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../docs/chunks/_template/log.md");
        std::fs::read_to_string(&path).expect("read the template")
    }

    /// Asserts `new` differs from `old` in exactly one line, and returns `(old line, new line)`.
    fn one_line_changed(old: &str, new: &str) -> (String, String) {
        let a: Vec<&str> = old.split_inclusive('\n').collect();
        let b: Vec<&str> = new.split_inclusive('\n').collect();
        assert_eq!(a.len(), b.len(), "line count changed");
        let diff: Vec<usize> = (0..a.len()).filter(|&i| a[i] != b[i]).collect();
        assert_eq!(diff.len(), 1, "changed lines {diff:?}");
        (a[diff[0]].to_string(), b[diff[0]].to_string())
    }

    fn totals(rows: &[(&str, &str, u64)]) -> Totals {
        let mut t = Totals::new();
        for (role, model, n) in rows {
            t.insert(
                ((*role).to_string(), (*model).to_string()),
                Counts {
                    input: *n,
                    output: n + 1,
                    cache_read: n + 2,
                    cache_create: n + 3,
                },
            );
        }
        t
    }

    // ---- set and add (027-R6) ----

    #[test]
    fn set_changes_only_the_named_integer_at_two_and_three_segments() {
        let t = template();
        let new = set_metric(&t, "rounds.code", "3").expect("set");
        assert_eq!(
            one_line_changed(&t, &new),
            ("code = 0\n".to_string(), "code = 3\n".to_string())
        );
        let new = set_metric(&t, "findings.code.should_fix", "7").expect("set");
        assert_eq!(
            one_line_changed(&t, &new),
            (
                "should_fix = 0\n".to_string(),
                "should_fix = 7\n".to_string()
            )
        );
        let new = set_metric(&t, "simplify.lines", "120").expect("set");
        assert_eq!(
            one_line_changed(&t, &new),
            ("lines = 0\n".to_string(), "lines = 120\n".to_string())
        );
    }

    #[test]
    fn set_picks_the_table_not_the_first_key_of_that_name() {
        let t = template();
        let new = set_metric(&t, "findings.security.nit", "5").expect("set");
        let (_, line) = one_line_changed(&t, &new);
        assert_eq!(line, "nit = 5\n");
        let at = new.find("nit = 5").expect("present");
        assert!(new[..at].contains("[findings.security]"));
        assert!(!new[..at].contains("[findings.docs]"));
        // `rounds.code` and `findings.code.nit` share no table with `simplify`.
        assert!(set_metric(&t, "simplify.code", "1").is_err());
    }

    #[test]
    fn set_keeps_a_trailing_comment_and_the_line_ending() {
        let log = "## Metrics\r\n\r\n```toml\r\n[rounds]\r\ncode = 4 # note\r\n```\r\n";
        let new = set_metric(log, "rounds.code", "9").expect("set");
        assert_eq!(
            new,
            "## Metrics\r\n\r\n```toml\r\n[rounds]\r\ncode = 9 # note\r\n```\r\n"
        );
    }

    fn rejects(result: Result<String, String>, needle: &str) {
        let err = result.expect_err("must be rejected");
        assert!(err.contains(needle), "{err:?} lacks {needle:?}");
    }

    #[test]
    fn set_rejects_an_absent_key() {
        let t = template();
        rejects(
            set_metric(&t, "rounds.nope", "1"),
            "not in the Metrics block",
        );
        rejects(set_metric(&t, "nope.code", "1"), "not in the Metrics block");
        rejects(
            set_metric(&t, "findings.code.nope", "1"),
            "not in the Metrics block",
        );
        rejects(
            set_metric(&t, "tokens.main.input", "1"),
            "not in the Metrics block",
        );
        // Malformed shapes are refused as well, and nothing is created.
        for key in [
            "rounds",
            "",
            "a.b.c.d",
            "rounds.",
            ".code",
            "rounds..code",
            "Rounds.code",
        ] {
            assert!(set_metric(&t, key, "1").is_err(), "{key:?}");
        }
    }

    #[test]
    fn set_rejects_a_value_that_is_not_a_non_negative_integer() {
        let t = template();
        rejects(set_metric(&t, "rounds.code", "-1"), "negative");
        for bad in ["", "1.5", "abc", "1e3", "+1", "0x10", " 1", "1 ", "1_0"] {
            rejects(set_metric(&t, "rounds.code", bad), "whole number");
        }
        rejects(
            set_metric(&t, "rounds.code", "18446744073709551616"),
            "too large",
        );
        assert!(set_metric(&t, "rounds.code", "18446744073709551615").is_ok());
    }

    #[test]
    fn set_rejects_a_line_that_is_not_an_integer() {
        let t = template();
        rejects(set_metric(&t, "lesson_covered.ids", "1"), "not an integer");
    }

    #[test]
    fn add_adds_to_the_current_value() {
        let t = template();
        let once = add_metric(&t, "findings.code.nit", "2").expect("add");
        let twice = add_metric(&once, "findings.code.nit", "3").expect("add");
        assert_eq!(one_line_changed(&t, &twice).1, "nit = 5\n");
        assert_eq!(add_metric(&t, "rounds.code", "0").expect("add"), t);
    }

    #[test]
    fn add_rejects_overflow_an_absent_key_and_bad_values() {
        let t = template();
        let top = set_metric(&t, "rounds.code", "18446744073709551615").expect("set");
        rejects(add_metric(&top, "rounds.code", "1"), "overflow");
        assert!(add_metric(&top, "rounds.code", "0").is_ok());
        rejects(
            add_metric(&t, "rounds.nope", "1"),
            "not in the Metrics block",
        );
        rejects(add_metric(&t, "rounds.code", "-1"), "negative");
        rejects(add_metric(&t, "rounds.code", "x"), "whole number");
    }

    #[test]
    fn an_edit_without_a_metrics_block_is_an_error() {
        rejects(set_metric("# x\n", "rounds.code", "1"), "Metrics");
        rejects(
            set_metric(
                "## Metrics\n\n```toml\n[rounds]\ncode = 0\n",
                "rounds.code",
                "1",
            ),
            "not closed",
        );
    }

    #[test]
    fn an_edited_log_still_parses() {
        let t = template();
        let new = set_metric(&t, "rounds.code", "3").expect("set");
        let new = add_metric(&new, "findings.code.blocker", "2").expect("add");
        let m = parse_log(&new);
        assert_eq!(m.rounds, Some(3));
        assert_eq!(m.blocker, Some(2));
    }

    // ---- ids add (027-R10) ----

    #[test]
    fn ids_add_appends_once_in_the_one_line_form() {
        let t = template();
        let one = add_lesson_id(&t, "xtask-6").expect("add");
        assert_eq!(
            one_line_changed(&t, &one),
            (
                "ids = []\n".to_string(),
                "ids = [\"xtask-6\"]\n".to_string()
            )
        );
        let two = add_lesson_id(&one, "docs-1").expect("add");
        assert_eq!(
            one_line_changed(&one, &two).1,
            "ids = [\"xtask-6\", \"docs-1\"]\n"
        );
        rejects(add_lesson_id(&two, "xtask-6"), "already");
        rejects(add_lesson_id(&two, "docs-1"), "already");
        assert_eq!(parse_log(&two).lesson_covered, Some(0));
    }

    #[test]
    fn ids_add_rejects_a_malformed_id() {
        let t = template();
        for bad in [
            "",
            "xtask",
            "xtask-",
            "-1",
            "1-2",
            "Xtask-1",
            "xtask-1x",
            "xtask--1",
            "xtask-1-2",
            "a b-1",
            "x\"y-1",
            "xtask-1\n",
        ] {
            rejects(add_lesson_id(&t, bad), "lesson ID");
        }
    }

    #[test]
    fn ids_add_rejects_a_block_without_the_ids_line() {
        let log = "## Metrics\n\n```toml\n[lesson_covered]\ncount = 0\n```\n";
        rejects(add_lesson_id(log, "xtask-6"), "not in the Metrics block");
        rejects(
            add_lesson_id("## Metrics\n\n```toml\n```\n", "xtask-6"),
            "not in the Metrics block",
        );
    }

    // ---- tokens (027-R10) ----

    #[test]
    fn tokens_are_added_at_the_end_of_the_block_when_none_exist() {
        let t = template();
        let input = render(&totals(&[("main", "opus", 10), ("builder", "sonnet", 20)]));
        let new = replace_tokens(&t, &input).expect("tokens");
        let fence = t.rfind("```\n").expect("fence");
        assert_eq!(
            &new[..fence - 1],
            &t[..fence - 1],
            "bytes before the end of the block"
        );
        assert_eq!(
            &new[fence - 1..],
            format!("\n\n{input}```\n"),
            "block end and fence"
        );
        // The real shape: header line then four counts.
        assert!(new.contains("[tokens.\"builder\".\"sonnet\"]\ninput = 20\noutput = 21\n"));
        let m = parse_log(&new);
        assert_eq!(m.rounds, Some(0));
        assert!(m.tok_main.is_some());
    }

    #[test]
    fn tokens_replace_existing_tables() {
        let t = template();
        let first = replace_tokens(
            &t,
            &render(&totals(&[("main", "opus", 10), ("old", "gone", 1)])),
        )
        .expect("tokens");
        let b = render(&totals(&[("main", "opus", 99)]));
        let second = replace_tokens(&first, &b).expect("tokens");
        assert_eq!(second, replace_tokens(&t, &b).expect("tokens"));
        assert!(!second.contains("gone"));
        assert!(second.contains("input = 99"));
        assert!(!second.contains("input = 10"));
        assert_eq!(second.matches("\n[tokens.").count(), 1);
    }

    #[test]
    fn tokens_replace_in_the_middle_and_keep_what_follows() {
        let log = "## Metrics\n\n```toml\n[rounds]\ncode = 1\n\n[tokens.\"a\".\"b\"]\ninput = 1\noutput = 1\ncache_read = 1\ncache_create = 1\n\n[simplify]\nlines = 2\n```\nafter\n";
        let input = render(&totals(&[("x", "y", 5)]));
        let new = replace_tokens(log, &input).expect("tokens");
        assert_eq!(
            new,
            format!(
                "## Metrics\n\n```toml\n[rounds]\ncode = 1\n\n{input}\n[simplify]\nlines = 2\n```\nafter\n"
            )
        );
    }

    #[test]
    fn tokens_keep_a_comment_between_the_last_table_and_the_next_header() {
        let log = "## Metrics\n\n```toml\n[tokens.\"a\".\"b\"]\ninput = 1\noutput = 1\ncache_read = 1\ncache_create = 1\n# about simplify\n[simplify]\nlines = 2\n```\n";
        let input = render(&totals(&[("x", "y", 5)]));
        let new = replace_tokens(log, &input).expect("tokens");
        assert!(new.contains("# about simplify\n[simplify]\n"), "{new}");
        assert!(!new.contains("\"a\".\"b\""), "{new}");
    }

    #[test]
    fn tokens_keep_the_text_after_the_closing_fence() {
        let log = format!("{}\ntrailing text\n", template());
        let new = replace_tokens(&log, &render(&totals(&[("m", "o", 1)]))).expect("tokens");
        assert!(new.ends_with("```\n\ntrailing text\n"), "{new}");
    }

    #[test]
    fn tokens_reject_input_that_is_not_token_tables() {
        let t = template();
        let good = render(&totals(&[("m", "o", 1)]));
        let cases: Vec<(&str, String)> = vec![
            ("empty", String::new()),
            ("blank", "\n\n".to_string()),
            ("prose", "hello\n".to_string()),
            ("other table", "[rounds]\ncode = 1\n".to_string()),
            ("one segment", "[tokens.\"a\"]\ninput = 1\noutput = 1\ncache_read = 1\ncache_create = 1\n".to_string()),
            ("missing key", "[tokens.\"a\".\"b\"]\ninput = 1\noutput = 1\ncache_read = 1\n".to_string()),
            ("extra key", format!("{good}extra = 1\n")),
            ("negative", "[tokens.\"a\".\"b\"]\ninput = -1\noutput = 1\ncache_read = 1\ncache_create = 1\n".to_string()),
            ("text value", "[tokens.\"a\".\"b\"]\ninput = \"1\"\noutput = 1\ncache_read = 1\ncache_create = 1\n".to_string()),
            ("duplicate table", format!("{good}\n{good}")),
            ("key before table", format!("input = 1\n{good}")),
            ("trailing prose", format!("{good}done\n")),
            ("bare table", "[tokens]\n".to_string()),
            ("fence in input", format!("{good}```\n")),
        ];
        for (name, input) in cases {
            let err = replace_tokens(&t, &input).expect_err(name);
            assert!(err.contains("tokens"), "{name}: {err}");
        }
    }

    // ---- status (027-R10) ----

    const LOG: &str = "# 027 log: x\n\n- **Status:** Living (2026-12-18)\n\ntext\n\n## Metrics\n\n```toml\n[rounds]\ncode = 0\n```\n";

    #[test]
    fn status_replaces_only_the_text_of_the_status_line() {
        let new = set_status(LOG, "Historical: PR #12 (2026-12-19)").expect("status");
        assert_eq!(
            one_line_changed(LOG, &new),
            (
                "- **Status:** Living (2026-12-18)\n".to_string(),
                "- **Status:** Historical: PR #12 (2026-12-19)\n".to_string()
            )
        );
        let t = template();
        let new = set_status(&t, "Living (2026-12-18)").expect("status");
        assert_eq!(
            one_line_changed(&t, &new).1,
            "- **Status:** Living (2026-12-18)\n"
        );
        let crlf = LOG.replace('\n', "\r\n");
        let new = set_status(&crlf, "Living (2026-12-20)").expect("status");
        assert!(
            new.contains("- **Status:** Living (2026-12-20)\r\n"),
            "{new:?}"
        );
    }

    #[test]
    fn status_rejects_bad_text() {
        for bad in [
            "",
            "Template (2026-12-05)",
            "Living",
            "living (x)",
            "Historical: PR 12",
            "Historical: PR#12",
            " Living (x)",
            "Living (x)\nmore",
            "Living (\u{7}x)",
        ] {
            assert!(set_status(LOG, bad).is_err(), "{bad:?}");
        }
        let long = format!("Living ({})", "a".repeat(1000));
        for bad in [long.as_str(), "Living (x)\nmore"] {
            let err = set_status(LOG, bad).expect_err("rejected");
            assert!(err.contains("status"), "{err}");
            assert!(!err.contains("--attach"), "{err}");
        }
        assert!(set_status(LOG, "Living (x)").is_ok());
    }

    #[test]
    fn status_rejects_a_log_without_a_status_line() {
        rejects(set_status("# x\n\n## Metrics\n", "Living (x)"), "Status");
    }

    // ---- parsing the forms ----

    fn parsed(args: &[&str]) -> Args {
        parse(args).expect("parse")
    }

    fn metrics(op: MetricsOp, chunk: Option<&str>) -> Args {
        Args::Metrics(MetricsArgs {
            op,
            chunk: chunk.map(String::from),
        })
    }

    #[test]
    fn the_new_forms_parse() {
        assert_eq!(
            parsed(&["metrics", "set", "rounds.code", "3"]),
            metrics(
                MetricsOp::Set {
                    key: "rounds.code".into(),
                    value: "3".into()
                },
                None
            )
        );
        assert_eq!(
            parsed(&[
                "metrics",
                "add",
                "findings.code.nit",
                "-1",
                "--chunk",
                "027"
            ]),
            metrics(
                MetricsOp::Add {
                    key: "findings.code.nit".into(),
                    value: "-1".into()
                },
                Some("027")
            )
        );
        assert_eq!(
            parsed(&["metrics", "ids", "add", "xtask-6"]),
            metrics(MetricsOp::IdsAdd("xtask-6".into()), None)
        );
        assert_eq!(
            parsed(&["metrics", "tokens", "--chunk", "027"]),
            metrics(MetricsOp::Tokens, Some("027"))
        );
        assert_eq!(
            parsed(&["status", "Living (x)", "--chunk", "027"]),
            Args::Status(StatusArgs {
                text: "Living (x)".into(),
                chunk: Some("027".into())
            })
        );
    }

    #[test]
    fn the_new_forms_reject_wrong_shapes() {
        for bad in [
            &["metrics"][..],
            &["metrics", "set", "rounds.code"],
            &["metrics", "set", "rounds.code", "1", "2"],
            &["metrics", "add"],
            &["metrics", "ids"],
            &["metrics", "ids", "add"],
            &["metrics", "ids", "remove", "x-1"],
            &["metrics", "tokens", "extra"],
            &["metrics", "bogus"],
            &["metrics", "set", "a.b", "1", "--wat"],
            &["metrics", "set", "a.b", "1", "--chunk"],
            &["metrics", "set", "a.b", "1", "--chunk", "1"],
            &["status"],
            &["status", "a", "b"],
            &["status", "Living (x)", "--attach", "f"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }
}

#[cfg(test)]
mod review_tests {
    use super::*;

    const LOG: &str = "# 028 log: x\n\n- **Status:** Living (2026-12-18)\n\n<!-- Append-only. -->\n\n- 2026-12-18 done first\n\n## Metrics\n\n```toml\n[rounds]\ncode = 0\n```\n";

    fn review(agent: &str, counts: &str, text: Option<&str>, chunk: Option<&str>) -> Args {
        Args::Review(Review {
            agent: agent.into(),
            counts: counts.into(),
            text: text.map(String::from),
            chunk: chunk.map(String::from),
        })
    }

    #[test]
    fn parse_accepts_the_documented_forms() {
        assert_eq!(
            parse(&["review", "review-code", "0/2/3"]),
            Ok(review("review-code", "0/2/3", None, None))
        );
        assert_eq!(
            parse(&["review", "review-conditional", "10/0/0", "perf pass"]),
            Ok(review(
                "review-conditional",
                "10/0/0",
                Some("perf pass"),
                None
            ))
        );
        let with_chunk = review("trial-replay", "0/0/0", Some("clean"), Some("028"));
        assert_eq!(
            parse(&["review", "trial-replay", "0/0/0", "clean", "--chunk", "028"]),
            Ok(with_chunk)
        );
        assert_eq!(
            parse(&["review", "--chunk", "028", "review-spec", "1/1/1"]),
            Ok(review("review-spec", "1/1/1", None, Some("028")))
        );
        for agent in REVIEW_AGENTS {
            assert!(parse(&["review", agent, "0/0/0"]).is_ok(), "{agent}");
        }
        assert_eq!(REVIEW_AGENTS.len(), 7);
    }

    #[test]
    fn parse_rejects_the_rest() {
        for args in [
            &["review"][..],
            &["review", "review-code"],
            &["review", "reviewer", "0/2/3"],
            &["review", "review-code", "0/2"],
            &["review", "review-code", "a/b/c"],
            &["review", "review-code", "0/2/3/4"],
            &["review", "review-code", "-1/0/0"],
            &["review", "review-code", "0/+1/0"],
            &["review", "review-code", "0//1"],
            &["review", "review-code", "0/2/3", "a", "b"],
            &["review", "review-code", "0/2/3", "--attach", "f"],
            &["review", "review-code", "0/2/3", "t", "--chunk"],
            &["review", "review-code", "0/2/3", "t", "--chunk", "1"],
        ] {
            assert!(parse(args).is_err(), "{args:?}");
        }
    }

    fn entry(args: &[&str]) -> Result<String, String> {
        match parse(args)? {
            Args::Review(r) => review_entry(&r),
            other => panic!("not a review: {other:?}"),
        }
    }

    #[test]
    fn review_entry_builds_the_done_text() {
        assert_eq!(
            entry(&["review", "review-code", "0/2/3"]).as_deref(),
            Ok("review review-code 0/2/3")
        );
        assert_eq!(
            entry(&["review", "review-code", "0/2/3", "found two"]).as_deref(),
            Ok("review review-code 0/2/3: found two")
        );
    }

    #[test]
    fn review_entry_applies_the_log_limits() {
        assert!(entry(&["review", "review-code", "0/0/0", "a\nb"]).is_err());
        assert!(entry(&["review", "review-code", "0/0/0", "a\u{1b}b"]).is_err());
        assert!(entry(&["review", "review-code", "0/0/0", ""]).is_err());
        assert!(entry(&["review", "review-code", "0/0/0", &"a".repeat(1000)]).is_err());
        assert!(entry(&["review", "review-code", "0/0/0", &"a".repeat(900)]).is_ok());
    }

    #[test]
    fn everything_review_entry_accepts_is_counted_by_review_lines() {
        for text in [
            "", " ", "  ", "\t", "\u{a0}", "\u{3000}", "x", " x", "x ", "a: b", ":", ": ", "\r",
            "ok\r",
        ] {
            let Ok(entry) = entry(&["review", "review-code", "0/1/2", text]) else {
                continue;
            };
            let log = format!("- 2026-12-18T21:32Z done {entry}\n");
            assert_eq!(
                crate::chunk_status::review_lines(&log),
                vec![entry.trim_end_matches('\r').to_string()],
                "{text:?} was accepted but not counted"
            );
        }
        assert!(entry(&["review", "review-code", "0/1/2", "   "]).is_err());
    }

    #[test]
    fn a_review_appends_one_done_line_and_a_rejected_one_writes_nothing() {
        let dir = std::env::temp_dir().join(format!("xtask-log-review-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("mkdir");
        let path = dir.join("log.md");
        std::fs::write(&path, LOG).expect("write");
        let text = entry(&["review", "review-code", "0/2/3", "ok"]).expect("entry");
        append_to_file(&path, "done", &text, 1_797_629_520).expect("append");
        let after = std::fs::read_to_string(&path).expect("read");
        assert_eq!(
            after,
            LOG.replace(
                "first\n\n## Metrics",
                "first\n- 2026-12-18T21:32Z done review review-code 0/2/3: ok\n\n## Metrics"
            )
        );
        assert!(entry(&["review", "nobody", "0/2/3"]).is_err());
        assert!(entry(&["review", "review-code", "0/2/3", "a\nb"]).is_err());
        assert_eq!(std::fs::read_to_string(&path).expect("read"), after);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
