//! Rules on the real chunk logs and templates (chunk 040 spec §4.4, 040-R9): the checks that
//! used to be tests reading Markdown, which `cargo xtask test` must not do.
//!
//! - every `docs/chunks/*/log.md` with a dated entry yields a non-empty `log show`;
//! - `docs/chunks/_template/log.md` can be appended to, shown and given a status, and
//!   `docs/chunks/_template/metrics.toml` can be read and edited by each metrics operation of
//!   `cargo xtask log` (chunk 042 spec 4.4), each failure reported by name;
//! - `docs/chunks/_template/summary.md` passes the summary shape check.
//!
//! Each rule takes text, not a path, so tests build their inputs from strings.

use std::collections::{BTreeMap, BTreeSet};

use super::{Problem, summary};
use crate::{log, metrics};

const LOG_TEMPLATE: &str = "docs/chunks/_template/log.md";
/// The metrics template; read by [`super::check`] because it is not Markdown.
pub(super) const METRICS_TEMPLATE: &str = "docs/chunks/_template/metrics.toml";
const SUMMARY_TEMPLATE: &str = "docs/chunks/_template/summary.md";

/// Every problem with the chunk logs and the two templates in the tree `files`, whose Markdown
/// contents are `texts`. `metrics` is the read of [`METRICS_TEMPLATE`] when the tree lists it. A
/// template that is not in the tree is not checked here, except that a tree with the log template
/// must have the metrics template.
pub(super) fn check(
    files: &BTreeSet<String>,
    texts: &BTreeMap<String, String>,
    metrics: Option<&Result<String, String>>,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    for (path, text) in texts {
        let is_chunk_log = path
            .strip_prefix("docs/chunks/")
            .and_then(|rest| rest.strip_suffix("/log.md"))
            .is_some_and(|dir| !dir.contains('/'));
        if is_chunk_log {
            problems.extend(check_show(path, text));
        }
    }
    if files.contains(LOG_TEMPLATE)
        && let Some(text) = texts.get(LOG_TEMPLATE)
    {
        problems.extend(check_log_template(LOG_TEMPLATE, text));
    }
    if files.contains(LOG_TEMPLATE) {
        match metrics {
            None => problems.push(Problem::new(
                METRICS_TEMPLATE,
                None,
                "is missing; every chunk folder copies it when the chunk is claimed",
            )),
            Some(Err(reason)) => problems.push(Problem::new(
                METRICS_TEMPLATE,
                None,
                &format!("cannot read the file ({reason}); check that it exists and is readable"),
            )),
            Some(Ok(text)) => problems.extend(check_metrics_template(METRICS_TEMPLATE, text)),
        }
    }
    if files.contains(SUMMARY_TEMPLATE)
        && let Some(text) = texts.get(SUMMARY_TEMPLATE)
    {
        problems.extend(summary::check_text(SUMMARY_TEMPLATE, text));
    }
    problems
}

/// Whether `line` is a dated entry, `- YYYY-MM-DD...` (the tag is not looked at).
fn is_dated(line: &str) -> bool {
    line.strip_prefix("- ").is_some_and(|rest| {
        rest.len() > 10
            && rest.as_bytes()[..10].iter().enumerate().all(|(i, b)| {
                if i == 4 || i == 7 {
                    *b == b'-'
                } else {
                    b.is_ascii_digit()
                }
            })
    })
}

/// A log with a dated entry must show at least one entry; otherwise `cargo xtask log show` is
/// blind to a log that has them.
fn check_show(path: &str, text: &str) -> Vec<Problem> {
    if text.lines().any(is_dated) && log::show(text, &[], None, false).is_empty() {
        return vec![Problem::new(
            path,
            None,
            "has dated entries but `cargo xtask log show` prints none; check each entry's tag is one of `done`, `decision`, `surprise`, `dead-end`, `lesson?` and that no line before them opens a comment that is never closed",
        )];
    }
    Vec::new()
}

/// The dotted key of every integer in the tables of `block` (`rounds.code`,
/// `findings.code.blocker`), in order.
fn integer_keys(block: &toml::Table) -> Vec<String> {
    fn walk(prefix: &str, table: &toml::Table, out: &mut Vec<String>) {
        for (name, value) in table {
            let key = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}.{name}")
            };
            match value {
                toml::Value::Table(t) => walk(&key, t, out),
                toml::Value::Integer(_) if !prefix.is_empty() => out.push(key),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    walk("", block, &mut out);
    out
}

/// The operations of chunk 042 spec 4.4 on the log template's text, each failure named.
fn check_log_template(path: &str, text: &str) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut fail = |message: String| problems.push(Problem::new(path, None, &message));

    if text
        .lines()
        .map(str::trim_end)
        .any(|l| l == "## Metrics" || l == "```toml")
    {
        fail(
            "holds a `## Metrics` heading or a toml fence; the metrics live in `metrics.toml`"
                .to_string(),
        );
    }
    let entry = "- 2000-01-01T00:00Z done template check";
    let appended = log::append_entry(text, entry);
    if log::show(&appended, &[], None, false) != [entry] {
        fail(
            "`log::append_entry` then `log::show` do not give back one entry; keep the `<!-- ... -->` comment closed and no dated entry in the template"
                .to_string(),
        );
    }
    if let Err(why) = log::set_status(text, "Living (2000-01-01)") {
        fail(format!(
            "`log::set_status` fails on the template ({why}); keep the `- **Status:**` line"
        ));
    }
    problems
}

/// The metrics operations on the metrics template's text, each failure named.
fn check_metrics_template(path: &str, text: &str) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut fail = |message: String| problems.push(Problem::new(path, None, &message));

    let parsed = metrics::parse_metrics(text);
    let unread = [
        parsed.rounds,
        parsed.blocker,
        parsed.should_fix,
        parsed.nit,
        parsed.lesson_covered,
        parsed.simplify_lines,
    ]
    .iter()
    .any(Option::is_none);
    if unread || !parsed.notes.is_empty() {
        fail(format!(
            "`metrics::parse_metrics` cannot read the file ({}); keep the tables with every count as an integer",
            if parsed.notes.is_empty() {
                "a count is missing".to_string()
            } else {
                parsed.notes.join("; ")
            }
        ));
    }

    let keys = text
        .parse::<toml::Table>()
        .ok()
        .map_or_else(Vec::new, |table| integer_keys(&table));
    for key in &keys {
        for (name, op) in [
            ("set_metric", log::set_metric as fn(&str, &str, &str) -> _),
            ("add_metric", log::add_metric),
        ] {
            if let Err(why) = op(text, key, "1") {
                fail(format!(
                    "`log::{name}` rejects the key `{key}` ({why}); write it as `name = <digits>`"
                ));
            }
        }
    }
    if let Err(why) = log::add_lesson_id(text, "xtask-6") {
        fail(format!(
            "`log::add_lesson_id` fails on the template ({why}); keep `ids = []` under `[lesson_covered]`"
        ));
    }
    let tokens = "[tokens.\"r\".\"m\"]\ninput = 1\noutput = 2\ncache_read = 3\ncache_create = 4\n";
    if let Err(why) = log::replace_tokens(text, tokens) {
        fail(format!(
            "`log::replace_tokens` fails on the template ({why}); keep the tables as `docs/chunks/_template/metrics.toml` has them"
        ));
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;

    const LOG: &str = include_str!("../../fixtures/log-template.txt");
    const METRICS: &str = include_str!("../../fixtures/metrics-template.txt");
    const SUMMARY: &str = include_str!("../../fixtures/summary-template.txt");

    fn crlf(text: &str) -> String {
        text.replace("\r\n", "\n").replace('\n', "\r\n")
    }

    fn messages(problems: &[Problem]) -> String {
        problems
            .iter()
            .map(ToString::to_string)
            .collect::<Vec<_>>()
            .join("\n")
    }

    /// Each case runs as written and as a CRLF copy (xtask-2).
    fn both(text: &str) -> [String; 2] {
        [text.to_string(), crlf(text)]
    }

    fn template_problems(text: &str) -> String {
        messages(&check_log_template(LOG_TEMPLATE, text))
    }

    fn metrics_problems(text: &str) -> String {
        messages(&check_metrics_template(METRICS_TEMPLATE, text))
    }

    #[test]
    fn the_template_fixtures_pass() {
        for log in both(LOG) {
            assert_eq!(template_problems(&log), "");
        }
        for metrics in both(METRICS) {
            assert_eq!(metrics_problems(&metrics), "");
        }
        for summary in both(SUMMARY) {
            let p = summary::check_text(SUMMARY_TEMPLATE, &summary);
            assert_eq!(messages(&p), "");
        }
    }

    #[test]
    fn the_log_template_has_no_metrics_heading_and_no_toml_fence() {
        // 042-R1.
        assert!(!LOG.lines().any(|l| l.trim_end() == "## Metrics"));
        assert!(!LOG.lines().any(|l| l.trim_end() == "```toml"));
        for log in both(&format!("{LOG}\n## Metrics\n")) {
            assert!(template_problems(&log).contains("## Metrics"));
        }
        for log in both(&format!("{LOG}\n```toml\n```\n")) {
            assert!(template_problems(&log).contains("toml fence"));
        }
    }

    #[test]
    fn a_log_template_with_a_dated_entry_or_an_open_comment_fails_append_and_show() {
        for log in both(&LOG.replace("-->", "")) {
            let m = template_problems(&log);
            assert!(m.contains("append_entry"), "{m}");
        }
    }

    #[test]
    fn a_template_without_a_metrics_key_fails_parse_metrics() {
        for m in both(&METRICS.replace("lines = 0\n", "")) {
            let m = metrics_problems(&m.replace("lines = 0\r\n", ""));
            assert!(m.contains("parse_metrics"), "{m}");
        }
    }

    #[test]
    fn a_template_with_a_non_integer_value_fails_parse_metrics() {
        for m in both(&METRICS.replace("code = 0\n", "code = \"x\"\n")) {
            let m = metrics_problems(&m);
            assert!(m.contains("parse_metrics"), "{m}");
        }
    }

    #[test]
    fn an_integer_key_a_command_rejects_is_named() {
        // `0x10` is a TOML integer that `set` and `add` do not edit.
        for m in both(&METRICS.replacen("code = 0\n", "code = 0x10\n", 1)) {
            let m = metrics_problems(&m);
            assert!(
                m.contains("set_metric") && m.contains("`rounds.code`"),
                "{m}"
            );
            assert!(m.contains("add_metric"), "{m}");
            assert!(!m.contains("parse_metrics"), "{m}");
        }
    }

    #[test]
    fn a_template_without_a_status_line_fails_set_status() {
        for log in both(&LOG.replace("- **Status:**", "- Status:")) {
            let m = template_problems(&log);
            assert!(m.contains("set_status"), "{m}");
            assert!(!m.contains("append_entry"), "{m}");
        }
    }

    #[test]
    fn a_template_without_lesson_ids_fails_add_lesson_id() {
        for m in both(&METRICS.replace("ids = []\n", "")) {
            let m = metrics_problems(&m);
            assert!(m.contains("add_lesson_id"), "{m}");
        }
    }

    #[test]
    fn a_log_with_dated_entries_but_an_empty_show_is_reported() {
        let bad = "# 1 log\n\n- 2026-12-01T10:00Z bogus text\n";
        let good = "# 1 log\n\n- 2026-12-01T10:00Z done text\n";
        for text in both(bad) {
            let p = check_show("docs/chunks/001-x/log.md", &text);
            assert_eq!(p.len(), 1, "{}", messages(&p));
            assert!(p[0].to_string().starts_with("docs/chunks/001-x/log.md:"));
        }
        for text in both(good) {
            assert_eq!(check_show("docs/chunks/001-x/log.md", &text).len(), 0);
        }
        // No dated entry, nothing to show.
        assert_eq!(check_show("docs/chunks/001-x/log.md", "# 1 log\n").len(), 0);
    }

    #[test]
    fn a_template_summary_without_its_mermaid_fence_is_reported() {
        for summary in both(&SUMMARY.replace("```mermaid", "```text")) {
            let (files, texts) = crate::check_docs::fixture(&[(SUMMARY_TEMPLATE, &summary)]);
            let m = messages(&check(&files, &texts, None));
            assert!(m.contains("mermaid") && m.contains(SUMMARY_TEMPLATE), "{m}");
        }
    }

    #[test]
    fn check_reads_the_chunk_logs_and_the_three_templates_from_the_tree() {
        let bad = "- 2026-12-01 bogus x\n";
        let (files, texts) = crate::check_docs::fixture(&[
            ("docs/chunks/001-x/log.md", bad),
            (
                "docs/chunks/_template/log.md",
                &LOG.replace("- **Status:**", "- S:"),
            ),
            (
                "docs/chunks/_template/summary.md",
                &SUMMARY.replace("```mermaid", "```"),
            ),
        ]);
        let metrics = Ok(METRICS.replace("ids = []\n", ""));
        let m = messages(&check(&files, &texts, Some(&metrics)));
        assert!(m.contains("docs/chunks/001-x/log.md"), "{m}");
        assert!(m.contains("set_status"), "{m}");
        assert!(m.contains("mermaid"), "{m}");
        assert!(m.contains("add_lesson_id"), "{m}");
    }

    #[test]
    fn a_missing_or_unreadable_metrics_template_is_a_problem() {
        // 042-R7: with the log template in the tree, the metrics template must be there too.
        let (files, texts) = crate::check_docs::fixture(&[("docs/chunks/_template/log.md", LOG)]);
        let m = messages(&check(&files, &texts, None));
        assert!(m.contains(METRICS_TEMPLATE) && m.contains("missing"), "{m}");
        let unreadable = Err("denied".to_string());
        let m = messages(&check(&files, &texts, Some(&unreadable)));
        assert!(m.contains("cannot read") && m.contains("denied"), "{m}");
        let fine = Ok(METRICS.to_string());
        assert_eq!(messages(&check(&files, &texts, Some(&fine))), "");
        // A tree with no chunk templates at all is not checked.
        let (none, texts) = crate::check_docs::fixture(&[]);
        assert_eq!(messages(&check(&none, &texts, None)), "");
    }
}
