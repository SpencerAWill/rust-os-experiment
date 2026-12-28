//! The chunk log as `log.toml` (spec 043): parse, encode, append, set the status, show and list
//! review results. Pure functions on strings; `log.rs` keeps the lock, the symlink checks and
//! the file IO.
//!
//! Appends and status edits are line based over the text, then checked by parsing the result with
//! the `toml` crate: a result that does not parse, or does not read back with the same fields,
//! is an error and nothing is written.

use std::fmt::Write as _;

use crate::log::REVIEW_AGENTS;

/// The five tags a new entry may carry.
pub(crate) const TAGS: [&str; 5] = ["done", "decision", "surprise", "dead-end", "lesson?"];

/// The longest entry text, in bytes.
pub(crate) const MAX_TEXT: usize = 1000;

/// The column a text line is wrapped at (spec 4.2); a wrap adds the `\`, so a wrapped line has at
/// most this many columns.
const WRAP: usize = 100;

/// The keys of a top-level table.
const TOP_KEYS: [&str; 3] = ["title", "status", "entry"];

/// The keys of an `[[entry]]`.
const ENTRY_KEYS: [&str; 5] = ["time", "tag", "agent", "findings", "text"];

/// The keys of `findings`, as in `metrics.toml`.
const FINDING_KEYS: [&str; 3] = ["blocker", "should_fix", "nit"];

/// A parsed log.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct LogFile {
    pub(crate) title: String,
    pub(crate) status: String,
    pub(crate) entries: Vec<Entry>,
}

/// One `[[entry]]`.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Entry {
    /// `YYYY-MM-DDTHH:MMZ` or `YYYY-MM-DD`.
    pub(crate) time: String,
    pub(crate) tag: String,
    /// The text; empty only for a review result without a note.
    pub(crate) text: String,
    pub(crate) review: Option<Review>,
}

/// The `agent` and `findings` of a review result.
#[derive(Debug, PartialEq, Eq, Clone)]
pub(crate) struct Review {
    pub(crate) agent: String,
    pub(crate) blocker: u64,
    pub(crate) should_fix: u64,
    pub(crate) nit: u64,
}

/// Whether `time` is `YYYY-MM-DD` or `YYYY-MM-DDTHH:MMZ` (digits only; not a calendar check).
fn is_time(time: &str) -> bool {
    let b = time.as_bytes();
    let digits =
        |r: std::ops::Range<usize>| b.get(r).is_some_and(|d| d.iter().all(u8::is_ascii_digit));
    let date = digits(0..4)
        && b.get(4) == Some(&b'-')
        && digits(5..7)
        && b.get(7) == Some(&b'-')
        && digits(8..10);
    match b.len() {
        10 => date,
        17 => {
            date && b[10] == b'T'
                && digits(11..13)
                && b[13] == b':'
                && digits(14..16)
                && b[16] == b'Z'
        }
        _ => false,
    }
}

/// The string at `key` of `table`, or an error naming `what`.
fn get_str(table: &toml::Table, key: &str, what: &str) -> Result<String, String> {
    match table.get(key) {
        Some(toml::Value::String(s)) => Ok(s.clone()),
        Some(_) => Err(format!("{what}: `{key}` must be a string")),
        None => Err(format!("{what}: missing `{key}`")),
    }
}

/// The `findings` of an entry: exactly the three non-negative integer keys.
fn parse_findings(value: &toml::Value, what: &str) -> Result<[u64; 3], String> {
    let toml::Value::Table(table) = value else {
        return Err(format!("{what}: `findings` must be a table"));
    };
    if let Some(key) = table.keys().find(|k| !FINDING_KEYS.contains(&k.as_str())) {
        return Err(format!("{what}: unknown key `{key}` in `findings`"));
    }
    let mut counts = [0; 3];
    for (slot, key) in counts.iter_mut().zip(FINDING_KEYS) {
        match table.get(key) {
            Some(toml::Value::Integer(n)) => {
                *slot = u64::try_from(*n)
                    .map_err(|_| format!("{what}: `findings.{key}` must not be negative"))?;
            }
            Some(_) => return Err(format!("{what}: `findings.{key}` must be an integer")),
            None => return Err(format!("{what}: `findings` lacks `{key}`")),
        }
    }
    Ok(counts)
}

/// One `[[entry]]` table.
fn parse_entry(value: &toml::Value, number: usize) -> Result<Entry, String> {
    let what = format!("entry {number}");
    let toml::Value::Table(table) = value else {
        return Err(format!("{what}: not a table"));
    };
    if let Some(key) = table.keys().find(|k| !ENTRY_KEYS.contains(&k.as_str())) {
        return Err(format!("{what}: unknown key `{key}`"));
    }
    let time = get_str(table, "time", &what)?;
    if !is_time(&time) {
        return Err(format!(
            "{what}: malformed time {time:?} (`YYYY-MM-DDTHH:MMZ` or `YYYY-MM-DD`)"
        ));
    }
    let tag = get_str(table, "tag", &what)?;
    let review = match (table.get("agent"), table.get("findings")) {
        (None, None) => None,
        (Some(_), None) => return Err(format!("{what}: `agent` without `findings`")),
        (None, Some(_)) => return Err(format!("{what}: `findings` without `agent`")),
        (Some(_), Some(findings)) => {
            let [blocker, should_fix, nit] = parse_findings(findings, &what)?;
            let agent = get_str(table, "agent", &what)?;
            if !REVIEW_AGENTS.contains(&agent.as_str()) {
                return Err(format!(
                    "{what}: unknown review agent {agent:?} (one of {})",
                    REVIEW_AGENTS.join(", ")
                ));
            }
            if tag != "done" {
                return Err(format!(
                    "{what}: a review result has the tag `done`, not {tag:?}"
                ));
            }
            Some(Review {
                agent,
                blocker,
                should_fix,
                nit,
            })
        }
    };
    // A review result may lack `text` (an empty note).
    let text = if review.is_some() && !table.contains_key("text") {
        String::new()
    } else {
        get_str(table, "text", &what)?
    };
    Ok(Entry {
        time,
        tag,
        text,
        review,
    })
}

/// Parses a `log.toml`. An error names the problem (a TOML syntax error carries its line).
pub(crate) fn parse(text: &str) -> Result<LogFile, String> {
    // The `toml` crate keeps the CR of a CRLF line end inside a multi-line string, which is not
    // part of the text. An escaped `\r` is two characters and stays.
    let table: toml::Table = text
        .replace("\r\n", "\n")
        .parse()
        .map_err(|e| format!("{e}"))?;
    if let Some(key) = table.keys().find(|k| !TOP_KEYS.contains(&k.as_str())) {
        return Err(format!("unknown key `{key}`"));
    }
    let title = get_str(&table, "title", "the log")?;
    let status = get_str(&table, "status", "the log")?;
    let entries = match table.get("entry") {
        None => Vec::new(),
        Some(toml::Value::Array(items)) => items
            .iter()
            .enumerate()
            .map(|(i, v)| parse_entry(v, i + 1))
            .collect::<Result<_, _>>()?,
        Some(_) => return Err("`entry` must be an array of tables (`[[entry]]`)".to_string()),
    };
    Ok(LogFile {
        title,
        status,
        entries,
    })
}

/// Appends `c` as it is written inside a basic string (not a newline; the caller places those).
fn escape_char(c: char, out: &mut String) {
    match c {
        '\\' => out.push_str("\\\\"),
        '"' => out.push_str("\\\""),
        '\t' => out.push_str("\\t"),
        c if c.is_control() => {
            let _ = write!(out, "\\u{:04X}", u32::from(c));
        }
        c => out.push(c),
    }
}

/// One line of a text (no newline in it) as the lines of a multi-line basic string: wrapped
/// with a `\` after a single space that follows a non-space and is followed by a non-space, so
/// the parser trims nothing that was text.
fn wrap_line(line: &str) -> Vec<String> {
    let mut segments = Vec::new();
    let mut cur = String::new();
    let mut cols = 0;
    let mut last_break: Option<usize> = None;
    let mut before = [' '; 2];
    for (seen, c) in line.chars().enumerate() {
        if c != ' ' && seen >= 2 && before[1] == ' ' && before[0] != ' ' {
            last_break = Some(cur.len());
        }
        let mut esc = String::new();
        escape_char(c, &mut esc);
        let width = esc.chars().count();
        if cols + width > WRAP - 1
            && let Some(at) = last_break.take()
        {
            let rest = cur.split_off(at);
            cur.push('\\');
            segments.push(std::mem::replace(&mut cur, rest));
            cols = cur.chars().count();
        }
        cur.push_str(&esc);
        cols += width;
        before = [before[1], c];
    }
    segments.push(cur);
    segments
}

/// `text` as a TOML basic string with its delimiters: `"..."`, or `"""` with the text starting
/// on the next line when it has a newline or is longer than 100 columns. Newlines are `eol`.
fn encode_string(text: &str, eol: &str) -> String {
    if !text.contains('\n') && text.chars().count() <= WRAP {
        let mut out = String::from("\"");
        text.chars().for_each(|c| escape_char(c, &mut out));
        out.push('"');
        return out;
    }
    let lines: Vec<String> = text.split('\n').map(|l| wrap_line(l).join(eol)).collect();
    format!("\"\"\"{eol}{}\"\"\"", lines.join(eol))
}

/// The line ending of `text`: CRLF when it holds one, else LF.
pub(crate) fn eol_of(text: &str) -> &'static str {
    if text.contains("\r\n") { "\r\n" } else { "\n" }
}

/// Checks the fields a new entry must have.
fn check_new_entry(entry: &Entry) -> Result<(), String> {
    if !TAGS.contains(&entry.tag.as_str()) {
        return Err(format!(
            "unknown tag {:?} (one of {})",
            entry.tag,
            TAGS.join(", ")
        ));
    }
    if entry.text.is_empty() && entry.review.is_none() {
        return Err("the text is empty".to_string());
    }
    if entry.text.len() > MAX_TEXT {
        return Err(format!(
            "the text is {} bytes, over {MAX_TEXT}",
            entry.text.len()
        ));
    }
    if let Some(c) = entry
        .text
        .chars()
        .find(|c| c.is_control() && !matches!(*c, '\t' | '\n' | '\r'))
    {
        return Err(format!(
            "the text has a control character (U+{:04X})",
            u32::from(c)
        ));
    }
    Ok(())
}

/// `text` with `entry` appended as an `[[entry]]` table, in the line ending of `text`. An error
/// (the input does not parse, the entry breaks a rule, or the result does not read back with the
/// same fields) leaves the caller with its input.
pub(crate) fn append(text: &str, entry: &Entry) -> Result<String, String> {
    let before = parse(text).map_err(|e| format!("the log does not parse: {e}"))?;
    check_new_entry(entry)?;
    let eol = eol_of(text);
    let mut out = text.to_string();
    if !out.is_empty() && !out.ends_with('\n') {
        out.push_str(eol);
    }
    out.push_str(eol);
    out.push_str("[[entry]]");
    out.push_str(eol);
    let _ = write!(out, "time = {}{eol}", encode_string(&entry.time, eol));
    let _ = write!(out, "tag = {}{eol}", encode_string(&entry.tag, eol));
    if let Some(r) = &entry.review {
        let _ = write!(out, "agent = {}{eol}", encode_string(&r.agent, eol));
        let _ = write!(
            out,
            "findings = {{ blocker = {}, should_fix = {}, nit = {} }}{eol}",
            r.blocker, r.should_fix, r.nit
        );
    }
    if !(entry.review.is_some() && entry.text.is_empty()) {
        let _ = write!(out, "text = {}{eol}", encode_string(&entry.text, eol));
    }
    let after = parse(&out)
        .map_err(|e| format!("the appended log does not parse, nothing written: {e}"))?;
    let mut expected = before.entries;
    expected.push(entry.clone());
    if after.entries != expected || after.title != before.title || after.status != before.status {
        return Err("the appended entry does not read back the same, nothing written".to_string());
    }
    Ok(out)
}

/// The offset just past the line that closes the multi-line basic string whose body starts at
/// `from` (a `\` escapes the next character, so `\"` does not close).
fn multiline_end(text: &str, from: usize) -> Option<usize> {
    let bytes = text.as_bytes();
    let mut i = from;
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 2,
            b'"' if bytes[i..].starts_with(b"\"\"\"") => {
                let rest = &text[i..];
                return Some(i + rest.find('\n').map_or(rest.len(), |n| n + 1));
            }
            _ => i += 1,
        }
    }
    None
}

/// `text` with the value of its `status` line set to `status`, keeping the line ending.
pub(crate) fn set_status(text: &str, status: &str) -> Result<String, String> {
    if !(status.starts_with("Living (") || status.starts_with("Historical: PR #")) {
        return Err("the status text must start `Living (` or `Historical: PR #`".to_string());
    }
    if status.contains('\n') {
        return Err("the status text must be one line".to_string());
    }
    if let Some(c) = status.chars().find(|c| c.is_control() && *c != '\t') {
        return Err(format!(
            "the status text has a control character (U+{:04X})",
            u32::from(c)
        ));
    }
    if status.len() > MAX_TEXT {
        return Err(format!(
            "the status text is {} bytes, over {MAX_TEXT}; shorten it",
            status.len()
        ));
    }
    let before = parse(text).map_err(|e| format!("the log does not parse: {e}"))?;
    let mut offset = 0;
    let mut out = None;
    for raw in text.split_inclusive('\n') {
        if raw.trim_end() == "[[entry]]" {
            break;
        }
        let key_end = raw.find('=');
        if key_end.is_some_and(|at| raw[..at].trim() == "status") {
            let eol = &raw[raw.trim_end_matches(['\r', '\n']).len()..];
            let value = &raw[key_end.unwrap_or(0) + 1..];
            // A multi-line value runs through the line holding its closing `"""`.
            let end = if value.trim_start().starts_with("\"\"\"") {
                let open = offset
                    + key_end.unwrap_or(0)
                    + 1
                    + (value.len() - value.trim_start().len())
                    + 3;
                multiline_end(text, open)
                    .ok_or_else(|| "the `status` string is not closed".to_string())?
            } else {
                offset + raw.len()
            };
            out = Some(format!(
                "{}status = {}{eol}{}",
                &text[..offset],
                encode_string(status, eol),
                &text[end..]
            ));
            break;
        }
        offset += raw.len();
    }
    let out = out.ok_or_else(|| "the log has no `status` line".to_string())?;
    let after =
        parse(&out).map_err(|e| format!("the edited log does not parse, nothing written: {e}"))?;
    if after.status != status || after.entries != before.entries || after.title != before.title {
        return Err("the edited status does not read back the same, nothing written".to_string());
    }
    Ok(out)
}

/// The first line of `text` and the lines after it, each without a trailing `\r`.
fn text_lines(text: &str) -> Vec<&str> {
    text.split('\n')
        .map(|l| l.strip_suffix('\r').unwrap_or(l))
        .collect()
}

/// The text of a review result as `review <agent> <b>/<s>/<n>` and the first line of its note.
fn review_head(review: &Review, first: &str) -> String {
    let mut head = format!(
        "review {} {}/{}/{}",
        review.agent, review.blocker, review.should_fix, review.nit
    );
    if !first.is_empty() {
        head.push_str(": ");
        head.push_str(first);
    }
    head
}

/// The lines `log show` prints (spec 4.3): `- <time> <tag> <text>` per entry, a review result as
/// `- <time> done review <agent> <b>/<s>/<n>[: <text>]`; entries whose tag is in `tags` (all when
/// empty), the last `tail` of them; with `full`, the lines of a multi-line text after the first.
pub(crate) fn show(
    text: &str,
    tags: &[String],
    tail: Option<usize>,
    full: bool,
) -> Result<Vec<String>, String> {
    let log = parse(text)?;
    let mut picked: Vec<&Entry> = log
        .entries
        .iter()
        .filter(|e| tags.is_empty() || tags.contains(&e.tag))
        .collect();
    if let Some(n) = tail {
        picked.drain(..picked.len().saturating_sub(n));
    }
    let mut lines = Vec::new();
    for entry in picked {
        let parts = text_lines(&entry.text);
        let first = parts.first().copied().unwrap_or("");
        let head = match &entry.review {
            Some(r) => format!("- {} done {}", entry.time, review_head(r, first)),
            None => format!("- {} {} {first}", entry.time, entry.tag),
        };
        lines.push(head);
        if full {
            lines.extend(parts.iter().skip(1).map(|l| (*l).to_string()));
        }
    }
    Ok(lines)
}

/// The review results of a log as `review <agent> <b>/<s>/<n>[: <text>]`, in order (the text
/// cut at its first line).
pub(crate) fn review_lines(text: &str) -> Result<Vec<String>, String> {
    let log = parse(text)?;
    Ok(log
        .entries
        .iter()
        .filter_map(|e| {
            let r = e.review.as_ref()?;
            let first = text_lines(&e.text).first().copied().unwrap_or("");
            Some(review_head(r, first))
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    const BASE: &str = "# Chunk log. Append-only.\ntitle = \"043 log: x\"\nstatus = \"Living (2026-12-28)\"\n\n[[entry]]\ntime = \"2026-12-28T20:04Z\"\ntag = \"done\"\ntext = \"first\"\n";

    fn crlf(text: &str) -> String {
        text.replace('\n', "\r\n")
    }

    fn entry(tag: &str, text: &str) -> Entry {
        Entry {
            time: "2026-12-28T21:00Z".to_string(),
            tag: tag.to_string(),
            text: text.to_string(),
            review: None,
        }
    }

    fn review(agent: &str, counts: [u64; 3], text: &str) -> Entry {
        Entry {
            time: "2026-12-28T21:10Z".to_string(),
            tag: "done".to_string(),
            text: text.to_string(),
            review: Some(Review {
                agent: agent.to_string(),
                blocker: counts[0],
                should_fix: counts[1],
                nit: counts[2],
            }),
        }
    }

    /// Appends `text` to the LF base and to its CRLF copy; both must read back the text, show it
    /// whole, and the CRLF file must hold no bare LF.
    fn round_trip(text: &str) {
        for base in [BASE.to_string(), crlf(BASE)] {
            let out = append(&base, &entry("done", text)).expect("append");
            let log = parse(&out).expect("parse");
            assert_eq!(log.entries.last().expect("entry").text, text);
            let lines = show(&out, &[], Some(1), true).expect("show");
            let mut expected = text_lines(text).into_iter();
            assert_eq!(
                lines[0],
                format!(
                    "- 2026-12-28T21:00Z done {}",
                    expected.next().expect("first")
                )
            );
            let rest: Vec<&str> = expected.collect();
            assert_eq!(lines[1..], rest);
            if base.contains("\r\n") {
                assert!(
                    !out.replace("\r\n", "").contains('\n'),
                    "bare LF in {out:?}"
                );
            }
            assert!(out.starts_with(&base));
        }
    }

    fn long_text() -> String {
        "word ".repeat(40) + "end"
    }

    #[test]
    fn round_trip_plain() {
        round_trip("plain text");
    }

    #[test]
    fn round_trip_quotes() {
        round_trip("say \"hi\" and 'bye' and \"\"\"three\"\"\"");
    }

    #[test]
    fn round_trip_backslashes() {
        round_trip("a\\b \\\\ c\\ \\n ends with one\\");
    }

    #[test]
    fn round_trip_newline() {
        round_trip("one\ntwo\n  indented\nlast");
    }

    #[test]
    fn round_trip_text_starting_with_newline() {
        round_trip("\nafter a newline");
    }

    #[test]
    fn round_trip_a_run_of_spaces() {
        round_trip("a  b     c   ");
    }

    #[test]
    fn round_trip_leading_spaces_of_a_multiline_text() {
        round_trip("   leading\n  second");
    }

    #[test]
    fn round_trip_three_single_quotes() {
        round_trip("it's ''' odd '''");
    }

    #[test]
    fn round_trip_a_line_over_100_columns() {
        round_trip(&long_text());
    }

    #[test]
    fn round_trip_a_long_line_without_a_space() {
        round_trip(&"x".repeat(150));
    }

    #[test]
    fn round_trip_a_long_line_with_runs_of_spaces() {
        round_trip(&format!(
            "{}  {}   {}",
            "a".repeat(60),
            "b".repeat(30),
            "c ".repeat(30)
        ));
    }

    #[test]
    fn round_trip_non_ascii() {
        round_trip("h\u{e9}llo \u{2014} \u{65e5}\u{672c}\u{8a9e} \u{1f600}");
    }

    #[test]
    fn round_trip_a_long_non_ascii_line() {
        round_trip(&"\u{e9}t\u{e9} ".repeat(50));
    }

    #[test]
    fn round_trip_a_tab_and_a_lone_cr() {
        round_trip("a\tb\rc");
    }

    #[test]
    fn a_wrap_is_never_beside_a_second_space() {
        // A double space sits where the line must break: the break goes at the earlier single space.
        let text = format!("{} {}  {}", "x".repeat(40), "a".repeat(54), "b".repeat(30));
        round_trip(&text);
        let out = append(BASE, &entry("done", &text)).expect("append");
        for (i, line) in out.lines().enumerate() {
            if let Some(body) = line.strip_suffix('\\') {
                assert!(
                    body.ends_with(' ') && !body.ends_with("  "),
                    "line {i}: {line:?}"
                );
                assert!(!out.lines().nth(i + 1).expect("next").starts_with(' '));
            }
            assert!(line.chars().count() <= 100, "line {i} too long: {line:?}");
        }
    }

    #[test]
    fn a_text_of_100_columns_stays_on_one_line_and_one_more_does_not() {
        let out = append(BASE, &entry("done", &"a".repeat(100))).expect("append");
        assert!(out.contains(&format!("text = \"{}\"\n", "a".repeat(100))));
        let out = append(BASE, &entry("done", &format!("{} b", "a".repeat(100)))).expect("append");
        assert!(out.contains("text = \"\"\"\n"));
    }

    #[test]
    fn append_adds_one_blank_line_the_table_and_a_line_break() {
        let out = append(BASE, &entry("decision", "next")).expect("append");
        assert_eq!(
            out,
            format!(
                "{BASE}\n[[entry]]\ntime = \"2026-12-28T21:00Z\"\ntag = \"decision\"\ntext = \"next\"\n"
            )
        );
    }

    #[test]
    fn append_adds_the_missing_final_line_break() {
        let out = append(BASE.trim_end(), &entry("done", "next")).expect("append");
        assert!(out.contains("text = \"first\"\n\n[[entry]]"));
    }

    #[test]
    fn append_to_a_log_without_entries_works() {
        let head = "title = \"t\"\nstatus = \"Living (2026-12-28)\"\n";
        let out = append(head, &entry("done", "x")).expect("append");
        assert_eq!(parse(&out).expect("parse").entries.len(), 1);
    }

    #[test]
    fn append_keeps_a_crlf_file_crlf() {
        let out = append(&crlf(BASE), &entry("done", "next")).expect("append");
        assert_eq!(out.matches("\r\n").count(), out.matches('\n').count());
        assert!(out.ends_with("text = \"next\"\r\n"));
    }

    #[test]
    fn append_writes_a_review_result_with_findings() {
        let out = append(BASE, &review("review-code", [0, 1, 2], "two fixed")).expect("append");
        assert!(out.contains("agent = \"review-code\"\nfindings = { blocker = 0, should_fix = 1, nit = 2 }\ntext = \"two fixed\"\n"));
    }

    #[test]
    fn append_writes_a_review_result_without_a_note_and_without_text() {
        let out = append(BASE, &review("review-spec", [0, 0, 0], "")).expect("append");
        assert!(!out.ends_with("text = \"\"\n"));
        let log = parse(&out).expect("parse");
        assert_eq!(log.entries[1].text, "");
        assert!(log.entries[1].review.is_some());
    }

    #[test]
    fn append_refuses_an_unparsable_log() {
        let err = append("title = \n", &entry("done", "x")).expect_err("must refuse");
        assert!(err.contains("does not parse"), "{err}");
    }

    #[test]
    fn append_refuses_an_entry_that_does_not_read_back() {
        // A malformed time makes the result fail the parse.
        let mut bad = entry("done", "x");
        bad.time = "yesterday".to_string();
        let err = append(BASE, &bad).expect_err("must refuse");
        assert!(err.contains("nothing written"), "{err}");
    }

    #[test]
    fn append_refuses_an_unknown_tag() {
        assert!(append(BASE, &entry("note", "x")).is_err());
    }

    #[test]
    fn append_refuses_empty_text() {
        assert!(append(BASE, &entry("done", "")).is_err());
    }

    #[test]
    fn append_refuses_text_over_1000_bytes() {
        assert!(append(BASE, &entry("done", &"a".repeat(1001))).is_err());
        assert!(append(BASE, &entry("done", &"a".repeat(1000))).is_ok());
    }

    #[test]
    fn append_refuses_a_control_character() {
        assert!(append(BASE, &entry("done", "a\u{7}b")).is_err());
    }

    #[test]
    fn set_status_replaces_the_value_in_place() {
        let out = set_status(BASE, "Historical: PR #9 (2026-12-29)").expect("status");
        assert_eq!(
            out,
            BASE.replace("Living (2026-12-28)", "Historical: PR #9 (2026-12-29)")
        );
    }

    #[test]
    fn set_status_keeps_crlf() {
        let out = set_status(&crlf(BASE), "Living (2026-12-30)").expect("status");
        assert_eq!(out, crlf(BASE).replace("2026-12-28)", "2026-12-30)"));
    }

    #[test]
    fn set_status_does_not_touch_a_status_in_an_entry() {
        let log = format!(
            "{BASE}\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"done\"\ntext = \"status = x\"\n"
        );
        let out = set_status(&log, "Living (2026-12-30)").expect("status");
        assert!(out.contains("text = \"status = x\""));
        assert_eq!(parse(&out).expect("parse").status, "Living (2026-12-30)");
    }

    #[test]
    fn set_status_refuses_a_bad_value() {
        assert!(set_status(BASE, "Done").is_err());
        assert!(set_status(BASE, "Living (a\nb)").is_err());
        assert!(set_status(BASE, "Living (a\u{7})").is_err());
    }

    #[test]
    fn set_status_refuses_a_log_without_a_status() {
        let err = set_status("title = \"t\"\n", "Living (x)").expect_err("must refuse");
        assert!(err.contains("status"), "{err}");
    }

    const MULTI: &str = "title = \"t\"\nstatus = \"\"\"\nLiving (2026-12-28) \\\nmore\"\"\"\n\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"done\"\ntext = \"x\"\n";

    #[test]
    fn set_status_replaces_a_multiline_value_whole() {
        for base in [MULTI.to_string(), crlf(MULTI)] {
            assert!(parse(&base).is_ok(), "fixture parses");
            let out = set_status(&base, "Historical: PR #9 (2026-12-29)").expect("status");
            let log = parse(&out).expect("parse");
            assert_eq!(log.status, "Historical: PR #9 (2026-12-29)");
            assert_eq!(log.entries.len(), 1);
            assert!(!out.contains("more"));
            if base.contains("\r\n") {
                assert!(!out.replace("\r\n", "").contains('\n'));
            }
        }
    }

    #[test]
    fn set_status_twice_on_its_own_long_output() {
        let long = format!("Living ({})", "word ".repeat(30) + "end");
        let once = set_status(BASE, &long).expect("first");
        assert!(once.contains("status = \"\"\"\n"));
        let twice = set_status(&once, "Historical: PR #9 (2026-12-29)").expect("second");
        assert_eq!(
            parse(&twice).expect("parse").status,
            "Historical: PR #9 (2026-12-29)"
        );
        let again = set_status(&twice, &long).expect("third");
        assert_eq!(parse(&again).expect("parse").status, long);
    }

    fn rejects(text: &str, needle: &str) {
        let err = parse(text).expect_err("must reject");
        assert!(err.contains(needle), "{needle:?} not in {err:?}");
    }

    #[test]
    fn parse_reads_the_base() {
        let log = parse(BASE).expect("parse");
        assert_eq!(log.title, "043 log: x");
        assert_eq!(log.status, "Living (2026-12-28)");
        assert_eq!(
            log.entries,
            vec![Entry {
                time: "2026-12-28T20:04Z".into(),
                tag: "done".into(),
                text: "first".into(),
                review: None
            }]
        );
    }

    #[test]
    fn parse_rejects_a_missing_title() {
        rejects("status = \"Living (x)\"\n", "title");
    }

    #[test]
    fn parse_rejects_a_missing_status() {
        rejects("title = \"t\"\n", "status");
    }

    #[test]
    fn parse_rejects_an_entry_without_time() {
        rejects(&BASE.replace("time = \"2026-12-28T20:04Z\"\n", ""), "time");
    }

    #[test]
    fn parse_rejects_an_entry_without_tag() {
        rejects(&BASE.replace("tag = \"done\"\n", ""), "tag");
    }

    #[test]
    fn parse_rejects_an_entry_without_text() {
        rejects(&BASE.replace("text = \"first\"\n", ""), "text");
    }

    #[test]
    fn parse_rejects_an_unknown_top_level_key() {
        rejects(&format!("extra = 1\n{BASE}"), "extra");
    }

    #[test]
    fn parse_rejects_an_unknown_entry_key() {
        rejects(&format!("{BASE}note = \"x\"\n"), "note");
    }

    #[test]
    fn parse_rejects_agent_without_findings() {
        rejects(
            &format!("{BASE}agent = \"review-code\"\n"),
            "without `findings`",
        );
    }

    #[test]
    fn parse_rejects_findings_without_agent() {
        rejects(
            &format!("{BASE}findings = {{ blocker = 0, should_fix = 0, nit = 0 }}\n"),
            "without `agent`",
        );
    }

    #[test]
    fn parse_rejects_findings_with_a_missing_or_extra_key() {
        let head = format!("{BASE}agent = \"review-code\"\n");
        rejects(
            &format!("{head}findings = {{ blocker = 0, should_fix = 0 }}\n"),
            "nit",
        );
        rejects(
            &format!("{head}findings = {{ blocker = 0, should_fix = 0, nit = 0, more = 1 }}\n"),
            "more",
        );
    }

    #[test]
    fn parse_rejects_findings_that_are_not_non_negative_integers() {
        let head = format!("{BASE}agent = \"review-code\"\n");
        rejects(
            &format!("{head}findings = {{ blocker = \"0\", should_fix = 0, nit = 0 }}\n"),
            "integer",
        );
        rejects(
            &format!("{head}findings = {{ blocker = -1, should_fix = 0, nit = 0 }}\n"),
            "negative",
        );
    }

    #[test]
    fn parse_rejects_an_agent_that_log_review_does_not_accept() {
        let log = format!(
            "{BASE}\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"done\"\nagent = \"nobody\"\nfindings = {{ blocker = 0, should_fix = 0, nit = 0 }}\n"
        );
        rejects(&log, "entry 2");
        rejects(&log, "nobody");
    }

    #[test]
    fn parse_rejects_a_review_result_with_a_tag_other_than_done() {
        let log = format!(
            "{BASE}\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"surprise\"\nagent = \"review-code\"\nfindings = {{ blocker = 0, should_fix = 0, nit = 0 }}\ntext = \"review review-code 9/9/9\"\n"
        );
        rejects(&log, "entry 2");
        rejects(&log, "`done`");
    }

    #[test]
    fn parse_accepts_every_review_agent() {
        for agent in crate::log::REVIEW_AGENTS {
            let log = append(BASE, &review(agent, [0, 0, 0], "")).expect(agent);
            assert!(parse(&log).is_ok());
        }
    }

    #[test]
    fn parse_accepts_a_review_result_without_text() {
        let log = format!(
            "{BASE}\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"done\"\nagent = \"review-code\"\nfindings = {{ blocker = 0, should_fix = 0, nit = 0 }}\n"
        );
        assert_eq!(parse(&log).expect("parse").entries[1].text, "");
    }

    #[test]
    fn parse_rejects_each_malformed_time() {
        for time in [
            "2026-12-28T20:04",
            "26-12-28",
            "2026-12-28T20:04Z ",
            "2026/12/28",
            "2026-12-28T2004Z",
            "",
            "2026-12-28T20:04z",
            "2026-1-28",
        ] {
            let text = BASE.replace("2026-12-28T20:04Z", time);
            rejects(&text, "malformed time");
        }
    }

    #[test]
    fn parse_accepts_both_time_forms() {
        assert!(parse(&BASE.replace("2026-12-28T20:04Z", "2026-12-28")).is_ok());
        assert!(parse(BASE).is_ok());
    }

    #[test]
    fn parse_rejects_text_that_is_not_toml() {
        assert!(parse("title = \n").is_err());
    }

    #[test]
    fn parse_rejects_a_non_string_text() {
        rejects(&BASE.replace("text = \"first\"", "text = 5"), "string");
    }

    #[test]
    fn parse_reads_a_crlf_file() {
        assert_eq!(
            parse(&crlf(BASE)).expect("parse"),
            parse(BASE).expect("parse")
        );
    }

    fn sample() -> String {
        let mut log = BASE.to_string();
        log = append(&log, &entry("decision", "chose x")).expect("a");
        log = append(&log, &review("review-code", [0, 2, 3], "two fixed")).expect("b");
        log = append(&log, &entry("surprise", "line one\n  line two\nline three")).expect("c");
        log = append(&log, &review("review-docs", [1, 0, 0], "")).expect("d");
        log
    }

    #[test]
    fn show_prints_every_entry_in_the_line_form() {
        assert_eq!(
            show(&sample(), &[], None, false).expect("show"),
            [
                "- 2026-12-28T20:04Z done first",
                "- 2026-12-28T21:00Z decision chose x",
                "- 2026-12-28T21:10Z done review review-code 0/2/3: two fixed",
                "- 2026-12-28T21:00Z surprise line one",
                "- 2026-12-28T21:10Z done review review-docs 1/0/0",
            ]
        );
    }

    #[test]
    fn show_full_prints_the_rest_of_a_text_as_stored() {
        let lines = show(&sample(), &["surprise".to_string()], None, true).expect("show");
        assert_eq!(
            lines,
            [
                "- 2026-12-28T21:00Z surprise line one",
                "  line two",
                "line three"
            ]
        );
    }

    #[test]
    fn show_full_of_a_crlf_file_drops_the_cr() {
        let lines = show(&crlf(&sample()), &["surprise".to_string()], None, true).expect("show");
        assert_eq!(
            lines,
            [
                "- 2026-12-28T21:00Z surprise line one",
                "  line two",
                "line three"
            ]
        );
    }

    #[test]
    fn show_filters_by_tag() {
        let tags = ["decision".to_string(), "surprise".to_string()];
        let lines = show(&sample(), &tags, None, false).expect("show");
        assert_eq!(lines.len(), 2);
        assert!(lines[0].contains("decision") && lines[1].contains("surprise"));
    }

    #[test]
    fn show_tag_done_selects_review_results_too() {
        let lines = show(&sample(), &["done".to_string()], None, false).expect("show");
        assert_eq!(lines.len(), 3);
    }

    #[test]
    fn show_tail_counts_entries_not_lines() {
        let lines = show(&sample(), &[], Some(2), true).expect("show");
        assert_eq!(
            lines,
            [
                "- 2026-12-28T21:00Z surprise line one",
                "  line two",
                "line three",
                "- 2026-12-28T21:10Z done review review-docs 1/0/0",
            ]
        );
    }

    #[test]
    fn show_tail_applies_after_the_tag_filter() {
        let lines = show(&sample(), &["done".to_string()], Some(1), false).expect("show");
        assert_eq!(lines, ["- 2026-12-28T21:10Z done review review-docs 1/0/0"]);
    }

    #[test]
    fn show_prints_an_entry_with_an_unknown_tag_and_selects_it() {
        let log = format!(
            "{BASE}\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"decision:\"\ntext = \"old\"\n"
        );
        assert_eq!(
            show(&log, &[], Some(1), false).expect("show"),
            ["- 2026-12-28 decision: old"]
        );
        assert_eq!(
            show(&log, &["decision:".to_string()], None, false)
                .expect("show")
                .len(),
            1
        );
    }

    #[test]
    fn show_of_a_log_that_does_not_parse_is_an_error() {
        assert!(show("title = \n", &[], None, false).is_err());
    }

    #[test]
    fn show_without_full_cuts_a_wrapped_text_to_its_whole_first_line() {
        let out = append(BASE, &entry("done", &long_text())).expect("append");
        let lines = show(&out, &[], Some(1), false).expect("show");
        assert_eq!(lines, [format!("- 2026-12-28T21:00Z done {}", long_text())]);
    }

    #[test]
    fn review_lines_lists_only_review_results() {
        assert_eq!(
            review_lines(&sample()).expect("lines"),
            [
                "review review-code 0/2/3: two fixed",
                "review review-docs 1/0/0"
            ]
        );
        assert_eq!(review_lines(&crlf(&sample())).expect("lines").len(), 2);
    }

    #[test]
    fn review_lines_of_a_broken_log_is_an_error() {
        assert!(review_lines("not toml [").is_err());
    }
}
