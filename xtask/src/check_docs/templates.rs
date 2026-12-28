//! Rules on the real chunk logs and templates (chunk 040 spec §4.4, 040-R9; chunk 043 spec 4.4):
//! the checks that used to be tests reading Markdown, which `cargo xtask test` must not do.
//!
//! - every tracked `docs/chunks/*/log.toml` parses as a chunk log, and no `log.md` is left in a
//!   chunk folder or the template (043-R6, R7);
//! - `docs/chunks/_template/log.toml` can be appended to, shown and given a status, and
//!   `docs/chunks/_template/metrics.toml` can be read and edited by each metrics operation of
//!   `cargo xtask log` (chunk 042 spec 4.4), each failure reported by name;
//! - `docs/chunks/_template/summary.md` passes the summary shape check.
//!
//! The rules take text, not a path, so tests build their inputs from strings; the TOML files are
//! read through the `read` function of [`super::check`], as they are not Markdown.

use std::collections::{BTreeMap, BTreeSet};

use super::{Problem, summary};
use crate::{log, logfile, metrics};

const LOG_TEMPLATE: &str = "docs/chunks/_template/log.toml";
/// The metrics template; not Markdown, so read through `read`.
pub(super) const METRICS_TEMPLATE: &str = "docs/chunks/_template/metrics.toml";
const SUMMARY_TEMPLATE: &str = "docs/chunks/_template/summary.md";

/// The folder name of `path` when it is `docs/chunks/<dir>/<file>`, and the file name.
fn chunk_file(path: &str) -> Option<(&str, &str)> {
    let (dir, file) = path.strip_prefix("docs/chunks/")?.split_once('/')?;
    (!file.contains('/')).then_some((dir, file))
}

/// Every problem with the chunk logs and the templates in the tree `files`, whose Markdown
/// contents are `texts` and whose other files `read` gives. A tree with no chunk folder is not
/// checked; one with any must have the log template, and the log template needs the metrics
/// template.
pub(super) fn check(
    files: &BTreeSet<String>,
    texts: &BTreeMap<String, String>,
    read: &dyn Fn(&str) -> Result<String, String>,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    for path in files {
        let Some((dir, file)) = chunk_file(path) else {
            continue;
        };
        if file == "log.md" {
            problems.push(Problem::new(
                path,
                None,
                "is a Markdown log; the log is `log.toml` now (`docs/chunks/README.md#log`): convert the entries and delete this file",
            ));
        } else if file == "log.toml" && dir != "_template" {
            match read(path) {
                Ok(text) => problems.extend(check_chunk_log(path, &text)),
                Err(reason) => problems.push(Problem::new(
                    path,
                    None,
                    &format!(
                        "cannot read the file ({reason}); check that it exists and is readable"
                    ),
                )),
            }
        }
    }
    if !files.contains(LOG_TEMPLATE) && files.iter().any(|p| chunk_file(p).is_some()) {
        problems.push(Problem::new(
            LOG_TEMPLATE,
            None,
            "is missing; every chunk folder copies it when the chunk is claimed",
        ));
    }
    if files.contains(LOG_TEMPLATE) {
        match read(LOG_TEMPLATE) {
            Ok(text) => problems.extend(check_log_template(LOG_TEMPLATE, &text)),
            Err(reason) => problems.push(Problem::new(
                LOG_TEMPLATE,
                None,
                &format!("cannot read the file ({reason}); check that it exists and is readable"),
            )),
        }
        if files.contains(METRICS_TEMPLATE) {
            match read(METRICS_TEMPLATE) {
                Ok(text) => problems.extend(check_metrics_template(METRICS_TEMPLATE, &text)),
                Err(reason) => problems.push(Problem::new(
                    METRICS_TEMPLATE,
                    None,
                    &format!(
                        "cannot read the file ({reason}); check that it exists and is readable"
                    ),
                )),
            }
        } else {
            problems.push(Problem::new(
                METRICS_TEMPLATE,
                None,
                "is missing; every chunk folder copies it when the chunk is claimed",
            ));
        }
    }
    if files.contains(SUMMARY_TEMPLATE)
        && let Some(text) = texts.get(SUMMARY_TEMPLATE)
    {
        problems.extend(summary::check_text(SUMMARY_TEMPLATE, text));
    }
    problems
}

/// A chunk's `log.toml` must parse as a log (spec 4.4): the parser reports a syntax error, a
/// missing or unknown key, an entry without its fields, `agent` without `findings` or the
/// reverse, and a malformed time.
fn check_chunk_log(path: &str, text: &str) -> Vec<Problem> {
    match logfile::parse(text) {
        Ok(_) => Vec::new(),
        Err(why) => vec![Problem::new(
            path,
            None,
            &format!(
                "does not parse as a chunk log ({why}); fix it by hand, `docs/chunks/README.md#log` has the format"
            ),
        )],
    }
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

/// The operations of chunk 043 spec 4.4 on the log template's text, each failure named. A key
/// deleted from the template is caught by the parser (xtask-26).
fn check_log_template(path: &str, text: &str) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut fail = |message: String| problems.push(Problem::new(path, None, &message));

    if let Err(why) = logfile::parse(text) {
        fail(format!(
            "does not parse as a chunk log ({why}); keep `title` and `status` and no entry"
        ));
        return problems;
    }
    let entry = logfile::Entry {
        time: "2000-01-01T00:00Z".to_string(),
        tag: "done".to_string(),
        text: "template check".to_string(),
        review: None,
    };
    let line = "- 2000-01-01T00:00Z done template check";
    match logfile::append(text, &entry) {
        Ok(appended) => {
            if logfile::show(&appended, &[], None, false).as_deref() != Ok(&[line.to_string()]) {
                fail(
                    "`logfile::append` then `logfile::show` do not give back one entry; keep the template without an `[[entry]]`"
                        .to_string(),
                );
            }
        }
        Err(why) => fail(format!(
            "`logfile::append` fails on the template ({why}); keep it a valid log with no `[[entry]]`"
        )),
    }
    if let Err(why) = logfile::set_status(text, "Living (2000-01-01)") {
        fail(format!(
            "`logfile::set_status` fails on the template ({why}); keep `status = \"...\"` on one line before any entry"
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

    const LOG: &str = include_str!("../../fixtures/log-toml-template.txt");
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
    fn a_template_without_lesson_ids_fails_add_lesson_id() {
        for m in both(&METRICS.replace("ids = []\n", "")) {
            let m = metrics_problems(&m);
            assert!(m.contains("add_lesson_id"), "{m}");
        }
    }

    #[test]
    fn a_template_summary_without_its_mermaid_fence_is_reported() {
        for summary in both(&SUMMARY.replace("```mermaid", "```text")) {
            let (files, texts) = crate::check_docs::fixture(&[(SUMMARY_TEMPLATE, &summary)]);
            let none = |_: &str| Err("not found".to_string());
            let m = messages(&check(&files, &texts, &none));
            assert!(m.contains("mermaid") && m.contains(SUMMARY_TEMPLATE), "{m}");
        }
    }

    fn log_problems(text: &str) -> String {
        messages(&check_chunk_log("docs/chunks/001-x/log.toml", text))
    }

    /// `check` on a tree of `entries`; the reader serves every path of the tree.
    fn run(entries: &[(&str, &str)]) -> String {
        let (files, texts) = crate::check_docs::fixture(entries);
        let read = |path: &str| {
            entries
                .iter()
                .find(|(p, _)| *p == path)
                .map(|(_, t)| (*t).to_string())
                .ok_or_else(|| "not found".to_string())
        };
        messages(&check(&files, &texts, &read))
    }

    const REVIEW: &str =
        "agent = \"code-review\"\nfindings = { blocker = 0, should_fix = 1, nit = 2 }\n";

    /// A chunk log that passes: a plain entry and a review result without a text.
    fn good() -> String {
        format!(
            "title = \"001 log: x\"\nstatus = \"Living (2026-12-28)\"\n\n[[entry]]\ntime = \"2026-12-28T10:00Z\"\ntag = \"done\"\ntext = \"first\"\n\n[[entry]]\ntime = \"2026-12-28\"\ntag = \"done\"\n{REVIEW}"
        )
    }

    #[test]
    fn a_good_chunk_log_passes_with_either_line_ending() {
        // A review result may lack its `text`.
        for log in both(&good()) {
            assert_eq!(log_problems(&log), "");
        }
    }

    #[test]
    fn a_log_that_does_not_parse_is_reported() {
        for log in both(&format!("{}\n[[entry\n", good())) {
            let m = log_problems(&log);
            assert!(m.starts_with("docs/chunks/001-x/log.toml:"), "{m}");
            assert!(m.contains("does not parse"), "{m}");
        }
    }

    #[test]
    fn a_log_without_a_title_is_reported() {
        for log in both(&good().replace("title = \"001 log: x\"\n", "")) {
            assert!(log_problems(&log).contains("missing `title`"));
        }
    }

    #[test]
    fn a_log_without_a_status_is_reported() {
        for log in both(&good().replace("status = \"Living (2026-12-28)\"\n", "")) {
            assert!(log_problems(&log).contains("missing `status`"));
        }
    }

    #[test]
    fn an_entry_without_a_time_is_reported() {
        for log in both(&good().replacen("time = \"2026-12-28T10:00Z\"\n", "", 1)) {
            assert!(log_problems(&log).contains("missing `time`"));
        }
    }

    #[test]
    fn an_entry_without_a_tag_is_reported() {
        for log in both(&good().replacen("tag = \"done\"\ntext", "text", 1)) {
            assert!(log_problems(&log).contains("missing `tag`"));
        }
    }

    #[test]
    fn an_entry_without_a_text_is_reported_unless_it_is_a_review() {
        for log in both(&good().replacen("text = \"first\"\n", "", 1)) {
            assert!(log_problems(&log).contains("missing `text`"));
        }
    }

    #[test]
    fn an_unknown_key_is_reported_in_the_entry_and_at_the_top() {
        for log in both(&good().replacen("tag = \"done\"", "tag = \"done\"\ncolour = \"red\"", 1)) {
            assert!(log_problems(&log).contains("unknown key `colour`"));
        }
        for log in both(&good().replacen("title =", "extra = 1\ntitle =", 1)) {
            assert!(log_problems(&log).contains("unknown key `extra`"));
        }
    }

    #[test]
    fn an_agent_without_findings_is_reported() {
        for log in both(&good().replace(REVIEW, "agent = \"code-review\"\n")) {
            assert!(log_problems(&log).contains("`agent` without `findings`"));
        }
    }

    #[test]
    fn findings_without_an_agent_are_reported() {
        let findings = REVIEW.lines().nth(1).expect("findings line");
        for log in both(&good().replace(REVIEW, &format!("{findings}\n"))) {
            assert!(log_problems(&log).contains("`findings` without `agent`"));
        }
    }

    #[test]
    fn a_malformed_time_is_reported() {
        for bad in ["2026-12-28T10:00", "28/12/2026", "2026-12-28T10:00:00Z"] {
            for log in both(&good().replace("2026-12-28T10:00Z", bad)) {
                let m = log_problems(&log);
                assert!(m.contains("malformed time"), "{bad}: {m}");
            }
        }
    }

    fn template_tree<'a>(extra: &[(&'a str, &'a str)]) -> Vec<(&'a str, &'a str)> {
        let mut tree = vec![
            ("docs/chunks/_template/log.toml", LOG),
            ("docs/chunks/_template/metrics.toml", METRICS),
        ];
        tree.extend_from_slice(extra);
        tree
    }

    #[test]
    fn a_log_md_left_in_a_chunk_folder_is_reported() {
        let g = good();
        let ok = template_tree(&[("docs/chunks/001-x/log.toml", &g)]);
        assert_eq!(run(&ok), "");
        let old = template_tree(&[
            ("docs/chunks/001-x/log.toml", &g),
            ("docs/chunks/001-x/log.md", "# old\n"),
        ]);
        let m = run(&old);
        assert!(
            m.contains("docs/chunks/001-x/log.md:") && m.contains("log.toml"),
            "{m}"
        );
    }

    #[test]
    fn a_log_md_left_in_the_template_is_reported() {
        let old = template_tree(&[("docs/chunks/_template/log.md", "# old\n")]);
        let m = run(&old);
        assert!(m.contains("docs/chunks/_template/log.md:"), "{m}");
    }

    #[test]
    fn a_missing_log_template_is_reported() {
        let g = good();
        let m = run(&[
            ("docs/chunks/_template/metrics.toml", METRICS),
            ("docs/chunks/001-x/log.toml", &g),
        ]);
        assert!(
            m.contains("docs/chunks/_template/log.toml:") && m.contains("missing"),
            "{m}"
        );
        // A tree with no chunk folder at all is not checked.
        assert_eq!(run(&[]), "");
    }

    #[test]
    fn a_missing_or_unreadable_metrics_template_is_a_problem() {
        // 042-R7: with the log template in the tree, the metrics template must be there too.
        let m = run(&[("docs/chunks/_template/log.toml", LOG)]);
        assert!(m.contains(METRICS_TEMPLATE) && m.contains("missing"), "{m}");
        let (files, texts) = crate::check_docs::fixture(&template_tree(&[]));
        let unreadable = |_: &str| Err("denied".to_string());
        let m = messages(&check(&files, &texts, &unreadable));
        assert!(m.contains("cannot read") && m.contains("denied"), "{m}");
    }

    #[test]
    fn a_chunk_log_in_the_tree_is_read_and_checked() {
        let bad = good().replacen("tag = \"done\"", "tag = \"done\"\ncolour = 1", 1);
        let m = run(&template_tree(&[("docs/chunks/001-x/log.toml", &bad)]));
        assert!(
            m.contains("docs/chunks/001-x/log.toml:") && m.contains("colour"),
            "{m}"
        );
        // A `log.toml` deeper down is not a chunk's log.
        let deep = template_tree(&[("docs/chunks/001-x/attachments/log.toml", "not toml [")]);
        assert_eq!(run(&deep), "");
    }

    #[test]
    fn a_template_with_a_key_deleted_fails_the_parser() {
        // xtask-26: the parser's missing-field errors catch a deleted key.
        for log in both(&LOG.replace("title = ", "# title = ")) {
            assert!(template_problems(&log).contains("missing `title`"));
        }
        let no_status = LOG
            .lines()
            .filter(|l| !l.starts_with("status = "))
            .collect::<Vec<_>>()
            .join("\n");
        for log in both(&no_status) {
            assert!(template_problems(&log).contains("missing `status`"));
        }
    }

    #[test]
    fn a_template_with_an_entry_fails_the_append_and_show_check() {
        for log in both(&good()) {
            let m = template_problems(&log);
            assert!(m.contains("`logfile::append` then `logfile::show`"), "{m}");
        }
    }

    #[test]
    fn a_template_whose_status_cannot_be_set_is_reported() {
        // A quoted key parses, but the line-based edit does not find it.
        for log in both(&LOG.replace("status = ", "\"status\" = ")) {
            let m = template_problems(&log);
            assert!(m.contains("`logfile::set_status`"), "{m}");
            assert!(!m.contains("append"), "{m}");
        }
    }
}
