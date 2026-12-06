//! `cargo xtask metrics`: review counts and stage times per chunk.
//!
//! This part reads the `## Metrics` block of a chunk's `log.md` (010 spec
//! section 4.2). Everything here is a pure function over a string.

// Step 1 of 010: nothing calls the parser until the command is wired in.
#![allow(dead_code)]

use toml::{Table, Value};

/// What one chunk's `## Metrics` block says. `None` prints as `-`: it was not
/// recorded or could not be read, and is never guessed.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct LogMetrics {
    pub(crate) rounds: Option<u32>,
    pub(crate) blocker: Option<u32>,
    pub(crate) should_fix: Option<u32>,
    pub(crate) nit: Option<u32>,
    pub(crate) lesson_covered: Option<u32>,
    pub(crate) simplify_lines: Option<u32>,
    pub(crate) backfilled: bool,
    pub(crate) notes: Vec<String>,
}

/// The text of the first fenced `toml` block after the `## Metrics` heading.
fn metrics_block(text: &str) -> Result<String, String> {
    let mut lines = text.lines();
    if !lines.any(|l| l.trim_end() == "## Metrics") {
        return Err("no `## Metrics` heading".to_string());
    }
    if !lines.any(|l| l.trim_end() == "```toml") {
        return Err("no toml block under `## Metrics`".to_string());
    }
    let mut block = String::new();
    for line in lines {
        if line.trim_end() == "```" {
            return Ok(block);
        }
        block.push_str(line);
        block.push('\n');
    }
    Err("the toml block under `## Metrics` is not closed".to_string())
}

fn count(value: &Value) -> Option<u32> {
    value.as_integer().and_then(|n| u32::try_from(n).ok())
}

fn table<'a>(parent: &'a Table, key: &str) -> Option<&'a Table> {
    parent.get(key).and_then(Value::as_table)
}

/// Read the review counts from a chunk's `log.md` text.
pub(crate) fn parse_log(text: &str) -> LogMetrics {
    let mut out = LogMetrics::default();
    let block = match metrics_block(text) {
        Ok(block) => block,
        Err(why) => {
            out.notes.push(why);
            return out;
        }
    };
    let root: Table = match block.parse() {
        Ok(root) => root,
        Err(e) => {
            out.notes
                .push(format!("the metrics block does not parse: {}", e.message()));
            return out;
        }
    };

    out.backfilled = root.get("backfilled").and_then(Value::as_bool) == Some(true);

    let rounds = table(&root, "rounds");
    out.rounds = rounds.and_then(|r| {
        r.values()
            .map(count)
            .try_fold(0u32, |sum, n| n.and_then(|n| sum.checked_add(n)))
    });
    if out.rounds.is_none() {
        out.notes
            .push("rounds are missing or unreadable".to_string());
    }

    let findings = table(&root, "findings");
    // Kinds to sum: every `[findings.<kind>]` present, plus every kind in
    // `[rounds]`. A kind with no findings table counts 0 only when its
    // rounds are 0 (010-R2a); otherwise the findings columns are unknown.
    let mut kinds: Vec<&String> = findings.map_or_default(|f| f.keys().collect());
    if let Some(r) = rounds {
        for kind in r.keys() {
            if !kinds.contains(&kind) {
                kinds.push(kind);
            }
        }
    }
    kinds.sort();

    let mut totals = [Some(0u32), Some(0u32), Some(0u32)];
    let mut any = false;
    let mut unknown_kinds = Vec::new();
    for kind in kinds {
        let kind_table = findings.and_then(|f| table(f, kind));
        let Some(kind_table) = kind_table else {
            let zero = rounds.and_then(|r| r.get(kind)).and_then(count) == Some(0);
            if zero {
                any = true;
            } else {
                unknown_kinds.push(kind.clone());
            }
            continue;
        };
        any = true;
        for (slot, key) in totals.iter_mut().zip(["blocker", "should_fix", "nit"]) {
            let value = kind_table.get(key).and_then(count);
            *slot = match (*slot, value) {
                (Some(sum), Some(n)) => sum.checked_add(n),
                _ => None,
            };
        }
    }
    if !unknown_kinds.is_empty() {
        totals = [None; 3];
        out.notes.push(format!(
            "no findings table for: {}",
            unknown_kinds.join(", ")
        ));
    } else if !any {
        totals = [None; 3];
        out.notes.push("no findings recorded".to_string());
    } else if totals.iter().any(Option::is_none) {
        out.notes
            .push("a findings count is missing or unreadable".to_string());
    }
    [out.blocker, out.should_fix, out.nit] = totals;

    out.lesson_covered = table(&root, "lesson_covered")
        .and_then(|t| t.get("count"))
        .and_then(count);
    out.simplify_lines = table(&root, "simplify")
        .and_then(|t| t.get("lines"))
        .and_then(count);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run `check` on the LF text and on a CRLF copy (xtask-2).
    fn both(text: &str, check: impl Fn(LogMetrics)) {
        check(parse_log(text));
        check(parse_log(&text.replace('\n', "\r\n")));
    }

    const FULL: &str = "# log\n\n- entry\n\n## Metrics\n\n<!-- comment -->\n\n```toml\n\
[rounds]\ncode = 2\nsecurity = 1\n\n\
[findings.code]\nblocker = 1\nshould_fix = 3\nnit = 5\n\n\
[findings.security]\nblocker = 0\nshould_fix = 2\nnit = 7\n\n\
[lesson_covered]\ncount = 4\nids = [\"xtask-1\"]\n\n\
[simplify]\nfiles = 2\nlines = 31\n```\n";

    #[test]
    fn full_block_gives_the_sums() {
        both(FULL, |m| {
            assert_eq!(m.rounds, Some(3));
            assert_eq!(m.blocker, Some(1));
            assert_eq!(m.should_fix, Some(5));
            assert_eq!(m.nit, Some(12));
            assert_eq!(m.lesson_covered, Some(4));
            assert_eq!(m.simplify_lines, Some(31));
            assert!(!m.backfilled);
            assert!(m.notes.is_empty(), "{:?}", m.notes);
        });
    }

    #[test]
    fn no_metrics_heading_gives_dashes_and_a_note() {
        both("# log\n\n```toml\n[rounds]\ncode = 1\n```\n", |m| {
            assert_eq!(
                m,
                LogMetrics {
                    notes: vec!["no `## Metrics` heading".to_string()],
                    ..LogMetrics::default()
                }
            );
        });
    }

    #[test]
    fn block_before_the_heading_is_not_used() {
        let text = "```toml\n[rounds]\ncode = 1\n```\n## Metrics\n\nnothing\n";
        both(text, |m| {
            assert_eq!(m.rounds, None);
            assert_eq!(m.notes, vec!["no toml block under `## Metrics`"]);
        });
    }

    #[test]
    fn syntax_error_gives_dashes_and_a_note() {
        both("## Metrics\n\n```toml\n[rounds\ncode = 1\n```\n", |m| {
            assert_eq!(m.rounds, None);
            assert_eq!(m.blocker, None);
            assert_eq!(m.lesson_covered, None);
            assert_eq!(m.simplify_lines, None);
            assert_eq!(m.notes.len(), 1);
            assert!(m.notes[0].starts_with("the metrics block does not parse"));
        });
    }

    #[test]
    fn unclosed_block_gives_a_note() {
        both("## Metrics\n\n```toml\n[rounds]\ncode = 1\n", |m| {
            assert_eq!(m.rounds, None);
            assert_eq!(
                m.notes,
                vec!["the toml block under `## Metrics` is not closed"]
            );
        });
    }

    #[test]
    fn missing_findings_table_with_zero_rounds_counts_zero() {
        let text = "## Metrics\n\n```toml\n[rounds]\ncode = 0\nsecurity = 1\n\n\
[findings.security]\nblocker = 1\nshould_fix = 2\nnit = 3\n```\n";
        both(text, |m| {
            assert_eq!(m.rounds, Some(1));
            assert_eq!(m.blocker, Some(1));
            assert_eq!(m.should_fix, Some(2));
            assert_eq!(m.nit, Some(3));
            assert!(m.notes.is_empty(), "{:?}", m.notes);
        });
    }

    #[test]
    fn missing_findings_table_with_rounds_makes_findings_dashes() {
        let text = "## Metrics\n\n```toml\n[rounds]\ncode = 2\nsecurity = 1\n\n\
[findings.security]\nblocker = 1\nshould_fix = 2\nnit = 3\n\n\
[simplify]\nlines = 9\n```\n";
        both(text, |m| {
            assert_eq!(m.rounds, Some(3));
            assert_eq!(m.blocker, None);
            assert_eq!(m.should_fix, None);
            assert_eq!(m.nit, None);
            assert_eq!(m.simplify_lines, Some(9));
            assert_eq!(m.notes, vec!["no findings table for: code"]);
        });
    }

    #[test]
    fn findings_table_for_a_kind_not_in_rounds_still_counts() {
        let text = "## Metrics\n\n```toml\n[rounds]\ncode = 1\n\n\
[findings.code]\nblocker = 1\nshould_fix = 0\nnit = 0\n\n\
[findings.docs]\nblocker = 0\nshould_fix = 4\nnit = 0\n```\n";
        both(text, |m| {
            assert_eq!(m.blocker, Some(1));
            assert_eq!(m.should_fix, Some(4));
        });
    }

    #[test]
    fn missing_count_key_makes_that_column_a_dash() {
        let text = "## Metrics\n\n```toml\n[rounds]\ncode = 1\n\n\
[findings.code]\nblocker = 2\nnit = 6\n```\n";
        both(text, |m| {
            assert_eq!(m.blocker, Some(2));
            assert_eq!(m.should_fix, None);
            assert_eq!(m.nit, Some(6));
            assert_eq!(m.lesson_covered, None);
            assert_eq!(m.simplify_lines, None);
            assert_eq!(m.notes.len(), 1);
        });
    }

    #[test]
    fn backfilled_sets_the_mark() {
        let text = "## Metrics\n\n```toml\nbackfilled = true\n\n[rounds]\ncode = 0\n```\n";
        both(text, |m| {
            assert!(m.backfilled);
            assert_eq!(m.rounds, Some(0));
            assert_eq!(m.blocker, Some(0));
        });
        let text = "## Metrics\n\n```toml\nbackfilled = false\n[rounds]\ncode = 0\n```\n";
        both(text, |m| assert!(!m.backfilled));
    }
}
