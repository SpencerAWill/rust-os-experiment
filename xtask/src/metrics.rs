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

/// One commit of a chunk: committer time (Unix seconds) and subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Commit {
    pub(crate) time: i64,
    pub(crate) subject: String,
}

// The subject patterns of 010 spec section 4.3, anchored at both ends; `*`
// matches any text. Compared after every trailing ` (#<n>)` is removed.
const START: &str = "docs: start chunk*";
const ACCEPT: &str = "docs: accept the * spec";
const PLAN: &str = "docs: add the * plan";
const SIMPLIFY: &str = "refactor: simplify";
const LESSONS: &str = "docs: record the lessons of chunk *";
const CLOSE: &str = "docs: close out chunk *";

/// Durations in seconds; `None` prints as `-` (010-R4: never estimated).
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct StageTimes {
    pub(crate) spec: Option<i64>,
    pub(crate) plan: Option<i64>,
    pub(crate) work: Option<i64>,
    pub(crate) review: Option<i64>,
    pub(crate) compound: Option<i64>,
    pub(crate) close_out: Option<i64>,
    /// Plan commit to the commit just before the lessons commit; needs no
    /// simplify commit (010-R4a).
    pub(crate) work_review: Option<i64>,
    /// Plan commit to the next commit (010-R5).
    pub(crate) plan_pause: Option<i64>,
}

/// The subject without any trailing ` (#<n>)` suffixes.
fn strip_issue(subject: &str) -> &str {
    let mut s = subject.trim_end();
    while let Some(head) = s.strip_suffix(')') {
        let Some((rest, digits)) = head.rsplit_once(" (#") else {
            break;
        };
        if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
            break;
        }
        s = rest.trim_end();
    }
    s
}

/// `pattern` matches `text` whole; one `*` stands for any text.
fn glob(pattern: &str, text: &str) -> bool {
    match pattern.split_once('*') {
        None => pattern == text,
        Some((head, tail)) => {
            text.len() >= head.len() + tail.len() && text.starts_with(head) && text.ends_with(tail)
        }
    }
}

/// Index of the last commit whose subject matches `pattern`.
fn last_match(commits: &[Commit], pattern: &str) -> Option<usize> {
    commits
        .iter()
        .rposition(|c| glob(pattern, strip_issue(&c.subject)))
}

/// Stage durations of one chunk from its commits, oldest first (§4.3).
pub(crate) fn stage_times(commits: &[Commit]) -> StageTimes {
    let time = |i: Option<usize>| i.map(|i| commits[i].time);
    let span = |from: Option<usize>, to: Option<usize>| Some(time(to)? - time(from)?);
    // The commit just before the one at `i`.
    let before = |i: Option<usize>| i.and_then(|i| i.checked_sub(1));

    let start = last_match(commits, START);
    let accept = last_match(commits, ACCEPT);
    let plan = last_match(commits, PLAN);
    let simplify = last_match(commits, SIMPLIFY);
    let lessons = last_match(commits, LESSONS);
    let close = last_match(commits, CLOSE);
    let work_end = before(simplify);
    let review_end = before(lessons);
    let after_plan = plan.map(|i| i + 1).filter(|&i| i < commits.len());

    StageTimes {
        spec: span(start, accept),
        plan: span(accept, plan),
        work: span(plan, work_end),
        review: span(work_end, review_end),
        compound: span(review_end, lessons),
        close_out: span(lessons, close),
        work_review: span(plan, review_end),
        plan_pause: span(plan, after_plan),
    }
}

/// `1h05m`, `12m`, `3d02h`; `-` for none or a negative span.
pub(crate) fn format_duration(secs: Option<i64>) -> String {
    let Some(secs) = secs.filter(|&s| s >= 0) else {
        return "-".to_string();
    };
    let (days, hours, minutes) = (secs / 86_400, secs % 86_400 / 3_600, secs % 3_600 / 60);
    if days > 0 {
        format!("{days}d{hours:02}h")
    } else if hours > 0 {
        format!("{hours}h{minutes:02}m")
    } else {
        format!("{minutes}m")
    }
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

    fn commits(list: &[(i64, &str)]) -> Vec<Commit> {
        list.iter()
            .map(|(time, subject)| Commit {
                time: *time,
                subject: (*subject).to_string(),
            })
            .collect()
    }

    /// A full build-chunk history, oldest first. Times are in seconds.
    fn build_history() -> Vec<Commit> {
        commits(&[
            (1_000, "docs: start chunk 010 (#40)"),
            (1_100, "docs: add a column to the xtask metrics spec (#40)"),
            (1_700, "docs: accept the xtask metrics spec (#40)"),
            (2_000, "docs: add the xtask metrics plan (#40)"),
            (3_000, "feat(xtask): read a chunk's metrics block (#40)"),
            (4_000, "feat(xtask): compute stage times (#40)"),
            (5_000, "refactor: simplify (#40)"),
            (6_000, "fix: review findings (#40)"),
            (8_000, "docs: record the lessons of chunk 010 (#40)"),
            (9_000, "docs: close out chunk 010 (#40)"),
        ])
    }

    #[test]
    fn spec_runs_from_start_to_accept() {
        assert_eq!(stage_times(&build_history()).spec, Some(700));
    }

    #[test]
    fn plan_runs_from_accept_to_the_plan_commit() {
        assert_eq!(stage_times(&build_history()).plan, Some(300));
    }

    #[test]
    fn work_runs_from_plan_to_the_commit_before_simplify() {
        assert_eq!(stage_times(&build_history()).work, Some(2_000));
    }

    #[test]
    fn review_runs_from_work_end_to_the_commit_before_lessons() {
        assert_eq!(stage_times(&build_history()).review, Some(2_000));
    }

    #[test]
    fn compound_runs_from_review_end_to_lessons() {
        assert_eq!(stage_times(&build_history()).compound, Some(2_000));
    }

    #[test]
    fn close_out_runs_from_lessons_to_close_out() {
        assert_eq!(stage_times(&build_history()).close_out, Some(1_000));
    }

    #[test]
    fn work_review_and_plan_pause() {
        let t = stage_times(&build_history());
        assert_eq!(t.work_review, Some(4_000));
        assert_eq!(t.plan_pause, Some(1_000));
    }

    #[test]
    fn trailing_issue_pairs_are_stripped() {
        let list = commits(&[
            (10, "docs: start chunk 010 (#40) (#76)"),
            (20, "docs: accept the x spec (#40) (#76)"),
        ]);
        assert_eq!(stage_times(&list).spec, Some(10));
    }

    #[test]
    fn two_matches_take_the_last() {
        let list = commits(&[
            (10, "docs: start chunk 010 (#40)"),
            (20, "docs: accept the x spec (#40)"),
            (50, "docs: accept the y spec (#40)"),
        ]);
        assert_eq!(stage_times(&list).spec, Some(40));
    }

    #[test]
    fn no_simplify_commit_leaves_work_and_review_empty() {
        let list = commits(&[
            (0, "docs: start chunk 011 (#9)"),
            (10, "docs: accept the x spec (#9)"),
            (20, "docs: add the x plan (#9)"),
            (30, "docs: write the findings (#9)"),
            (60, "docs: record the lessons of chunk 011 (#9)"),
            (70, "docs: close out chunk 011 (#9)"),
        ]);
        let t = stage_times(&list);
        assert_eq!(t.work, None);
        assert_eq!(t.review, None);
        assert_eq!(t.work_review, Some(10));
        assert_eq!(t.plan_pause, Some(10));
        assert_eq!(t.close_out, Some(10));
    }

    #[test]
    fn missing_plan_commit_empties_plan_work_and_pauses() {
        let list = commits(&[
            (0, "docs: start chunk 012 (#9)"),
            (10, "docs: accept the x spec (#9)"),
            (30, "feat: thing (#9)"),
            (40, "refactor: simplify (#9)"),
            (50, "docs: record the lessons of chunk 012 (#9)"),
        ]);
        let t = stage_times(&list);
        assert_eq!(t.spec, Some(10));
        assert_eq!(t.plan, None);
        assert_eq!(t.work, None);
        assert_eq!(t.work_review, None);
        assert_eq!(t.plan_pause, None);
        assert_eq!(t.close_out, None);
    }

    #[test]
    fn lessons_chore_and_other_subjects_do_not_match() {
        let list = commits(&[
            (0, "docs: start chunk 1 (#1)"),
            (5, "docs: record the lessons of chore 34 (#34)"),
            (9, "docs: close out M1.7 (M1.7)"),
        ]);
        let t = stage_times(&list);
        assert_eq!(t.compound, None);
        assert_eq!(t.close_out, None);
    }

    #[test]
    fn durations_print_as_hours_minutes_days() {
        assert_eq!(format_duration(Some(3_900)), "1h05m");
        assert_eq!(format_duration(Some(720)), "12m");
        assert_eq!(format_duration(Some(3 * 86_400 + 2 * 3_600 + 59)), "3d02h");
        assert_eq!(format_duration(None), "-");
        assert_eq!(format_duration(Some(0)), "0m");
        assert_eq!(format_duration(Some(-5)), "-");
    }
}
