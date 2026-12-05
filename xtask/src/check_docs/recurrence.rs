//! A lesson's recurrence fields (chunk 007 spec §4.1, §4.2): `*Recurred:*`, `*Enforced by:*`
//! and `*Not enforced:*`.
//!
//! Each field's value is the text after its marker, trimmed, up to the next ` · ` or the end of
//! the bullet. Markers are read only after the bullet's `*From:*`, so a *Why:* that quotes one is
//! not read as a field.

use std::collections::BTreeSet;

use super::Problem;

const RECURRED: &str = "*Recurred:*";
const ENFORCED: &str = "*Enforced by:*";
const NOT_ENFORCED: &str = "*Not enforced:*";

/// Checks the recurrence fields of one lesson bullet: `source` is its text, `line` its line and
/// `name` the label `check_lesson` builds for it.
pub(super) fn check(
    path: &str,
    line: usize,
    name: &str,
    source: &str,
    files: &BTreeSet<String>,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut report = |message: String| {
        problems.push(Problem::new(
            path,
            Some(line),
            &format!("lesson {name} {message}"),
        ));
    };
    let Some((_, fields)) = source.split_once("*From:*") else {
        return problems;
    };
    misplaced_colons(fields).for_each(&mut report);
    let [recurred, enforced, not_enforced] = [RECURRED, ENFORCED, NOT_ENFORCED].map(|marker| {
        let mut values = fields.match_indices(marker).map(|(at, _)| {
            let rest = &fields[at + marker.len()..];
            rest.split_once(" · ")
                .map_or(rest, |(value, _)| value)
                .trim()
        });
        let first = values.next();
        if values.next().is_some() {
            report(format!(
                "has `{marker}` more than once; merge them into one field"
            ));
        }
        first
    });
    let mut recurrences = 0;
    if let Some(value) = recurred {
        if value.is_empty() {
            report(format!(
                "has an empty `{RECURRED}`; list the chunks (`<NNN>`) or chores (`#<issue>`) it recurred in, or remove the field"
            ));
        } else {
            let mut seen = BTreeSet::new();
            for entry in value.split(',').map(str::trim) {
                recurrences += 1;
                let chunk = is_chunk(entry);
                if !(chunk || is_issue(entry)) {
                    report(format!(
                        "has `{RECURRED}` entry `{entry}`: write a chunk as three digits (`003`) or a chore as `#<issue>`"
                    ));
                } else if !seen.insert(entry) {
                    report(format!("lists `{entry}` twice in `{RECURRED}`; remove one"));
                } else if chunk {
                    let folder = format!("docs/chunks/{entry}-");
                    if !files.iter().any(|f| f.starts_with(&folder)) {
                        report(format!(
                            "has `{RECURRED}` entry `{entry}` with no folder `docs/chunks/{entry}-*`; fix the number"
                        ));
                    }
                }
            }
        }
    }
    if let Some(value) = enforced {
        if value.is_empty() {
            report(format!(
                "has an empty `{ENFORCED}`; name the file that catches the mistake as a backticked path"
            ));
        } else {
            for entry in value.split(',').map(str::trim) {
                match backticked(entry) {
                    None => report(format!(
                        "has `{ENFORCED}` entry `{entry}`: write one backticked path per entry, separated by `, `"
                    )),
                    Some(file) if !files.contains(file) => report(format!(
                        "names `{file}` in `{ENFORCED}`, which is not a tracked file; fix the path"
                    )),
                    Some(_) => {}
                }
            }
        }
    }
    if let Some(value) = not_enforced {
        if value.is_empty() {
            report(format!(
                "has an empty `{NOT_ENFORCED}`; give the reason it is not enforced"
            ));
        } else if value
            .get(..7)
            .is_some_and(|start| start.eq_ignore_ascii_case("not yet"))
            && !names_issue(value)
        {
            report(format!(
                "has `{NOT_ENFORCED}` \"not yet\" with no follow-up issue; write `not yet; follow-up #<n>`"
            ));
        }
    }
    match (enforced, not_enforced) {
        (Some(_), Some(_)) => report(format!(
            "has both `{ENFORCED}` and `{NOT_ENFORCED}`; keep one"
        )),
        (None, None) if recurrences >= 2 => report(format!(
            "recurred twice or more and has neither `{ENFORCED}` nor `{NOT_ENFORCED}`; enforce it and add `{ENFORCED}`, or add `{NOT_ENFORCED}` with a reason"
        )),
        _ => {}
    }
    problems
}

/// One message per marker in `fields` written with its colon outside the emphasis (such as
/// `*Recurred*:`), which the field reads would skip.
fn misplaced_colons(fields: &str) -> impl Iterator<Item = String> + '_ {
    [RECURRED, ENFORCED, NOT_ENFORCED]
        .into_iter()
        .flat_map(move |marker| {
            let misplaced = format!("*{}*:", &marker[1..marker.len() - 2]);
            let count = fields.matches(&misplaced).count();
            std::iter::repeat_n(
                format!(
                    "writes `{misplaced}` with its colon outside the emphasis; write `{marker}`"
                ),
                count,
            )
        })
}

/// A chunk number: exactly three ASCII digits.
fn is_chunk(entry: &str) -> bool {
    entry.len() == 3 && entry.bytes().all(|b| b.is_ascii_digit())
}

/// A chore: `#` and a positive decimal integer with no leading zero.
fn is_issue(entry: &str) -> bool {
    entry.strip_prefix('#').is_some_and(|n| {
        n.bytes().all(|b| b.is_ascii_digit()) && n.starts_with(|c: char| ('1'..='9').contains(&c))
    })
}

/// The path inside one backtick pair, if `entry` is exactly that.
fn backticked(entry: &str) -> Option<&str> {
    let inner = entry.strip_prefix('`')?.strip_suffix('`')?;
    (!inner.is_empty() && !inner.contains('`')).then_some(inner)
}

/// Whether `text` holds `#` followed by a positive decimal integer.
fn names_issue(text: &str) -> bool {
    text.match_indices('#').any(|(at, _)| {
        let rest = &text[at + 1..];
        let end = rest
            .find(|c: char| !c.is_ascii_digit())
            .unwrap_or(rest.len());
        rest[..end].parse::<u64>().is_ok_and(|n| n > 0)
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_docs::fixture;

    const PATH: &str = "docs/lessons/demo.md";
    const NAME: &str = "`demo-1`";
    const VALID: &str = "**demo-1.** Do x. *Why:* y. *From:* 001 · *Recurred:* 003, #12 · *Enforced by:* `xtask/src/a.rs` · *Confirmed:* 2026-11-15";
    const NOT_YET: &str = "**demo-1.** Do x. *Why:* y. *From:* 001 · *Recurred:* 003 · *Not enforced:* not yet; follow-up #5 · *Confirmed:* 2026-11-15";

    fn run(source: &str) -> Vec<String> {
        let (files, _) = fixture(&[
            ("docs/chunks/003-a/spec.md", ""),
            ("docs/chunks/004-b/spec.md", ""),
            ("xtask/src/a.rs", ""),
        ]);
        check(PATH, 9, NAME, source, &files)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// `VALID` with `from` replaced by `to`, which must occur in it.
    fn valid_with(from: &str, to: &str) -> String {
        assert!(VALID.contains(from), "{from}");
        VALID.replace(from, to)
    }

    /// `source` as a bullet wrapped before each ` · ` with CRLF line endings (lesson xtask-2).
    fn crlf(source: &str) -> String {
        format!("{}\r", source.replace(" · ", "\r\n  · "))
    }

    /// Exactly one problem, at line 9, naming the lesson and containing `fragment`, for `source`
    /// and for its CRLF copy.
    fn expect_one(source: &str, fragment: &str) {
        for source in [source.to_string(), crlf(source)] {
            let problems = run(&source);
            assert_eq!(problems.len(), 1, "{source:?}\n{problems:#?}");
            let p = &problems[0];
            assert!(p.starts_with(&format!("{PATH}:9: lesson {NAME} ")), "{p:?}");
            assert!(p.contains(fragment), "{p:?}");
        }
    }

    #[test]
    fn valid_fields_report_nothing() {
        assert_eq!(run(VALID), Vec::<String>::new());
        assert_eq!(run(NOT_YET), Vec::<String>::new());
        // No fields at all, and one recurrence without enforcement.
        assert_eq!(
            run("**demo-1.** Do x. *Why:* y. *From:* 001 · *Confirmed:* 2026-11-15"),
            Vec::<String>::new()
        );
        assert_eq!(
            run(&valid_with(" · *Enforced by:* `xtask/src/a.rs`", "").replace("003, #12", "004")),
            Vec::<String>::new()
        );
        // Two backticked paths, and a reason that is not "not yet".
        assert_eq!(
            run(&valid_with(
                "`xtask/src/a.rs`",
                "`xtask/src/a.rs`, `docs/chunks/003-a/spec.md`"
            )),
            Vec::<String>::new()
        );
        assert_eq!(
            run(&valid_with(
                "*Enforced by:* `xtask/src/a.rs`",
                "*Not enforced:* a reviewer catches it"
            )),
            Vec::<String>::new()
        );
    }

    #[test]
    fn a_crlf_bullet_reports_nothing() {
        let wrapped = VALID.replace(" · *Enforced by:*", "\r\n  · *Enforced by:*");
        assert_eq!(run(&format!("{wrapped}\r")), Vec::<String>::new());
        let wrapped = VALID.replace("003, #12", "003,\r\n  #12");
        assert_eq!(run(&wrapped), Vec::<String>::new());
    }

    #[test]
    fn a_marker_quoted_before_from_is_not_a_field() {
        let source = VALID.replace(
            "*Why:* y.",
            "*Why:* y wrote `*Recurred:* 0031, 0031` and *Not enforced:* not yet.",
        );
        assert_eq!(run(&source), Vec::<String>::new());
    }

    #[test]
    fn case_1_a_repeated_marker() {
        expect_one(
            &valid_with(" · *Confirmed:*", " · *Recurred:* 004 · *Confirmed:*"),
            "`*Recurred:*` more than once",
        );
    }

    #[test]
    fn case_2_an_empty_or_malformed_recurrence() {
        expect_one(&valid_with("003, #12", ""), "an empty `*Recurred:*`");
        // A naive parse would take the leading digits (`003` of `0031`, `03`) or the number of
        // `#012`; each is malformed as a whole.
        for bad in ["0031", "03", "#012", "#0", "#", "3a", "M1"] {
            expect_one(
                &valid_with("003, #12", &format!("003, {bad}")),
                &format!("`{bad}`"),
            );
        }
    }

    #[test]
    fn case_3_a_chunk_with_no_folder() {
        expect_one(&valid_with("003, #12", "003, 005"), "`docs/chunks/005-*`");
    }

    #[test]
    fn case_4_a_repeated_entry() {
        expect_one(&valid_with("003, #12", "003, 003"), "`003` twice");
        expect_one(&valid_with("003, #12", "#12, 003, #12"), "`#12` twice");
    }

    #[test]
    fn case_5_an_empty_unquoted_or_missing_enforcement_path() {
        expect_one(
            &valid_with("`xtask/src/a.rs`", ""),
            "an empty `*Enforced by:*`",
        );
        expect_one(
            &valid_with("`xtask/src/a.rs`", "xtask/src/a.rs"),
            "one backticked path",
        );
        expect_one(
            &valid_with("`xtask/src/a.rs`", "`xtask/src/a.rs` and more"),
            "one backticked path",
        );
        expect_one(
            &valid_with("`xtask/src/a.rs`", "`xtask/src/a.rs`, `xtask/src/b.rs`"),
            "`xtask/src/b.rs` in `*Enforced by:*`, which is not a tracked file",
        );
    }

    #[test]
    fn case_6_an_empty_reason() {
        expect_one(
            &valid_with("*Enforced by:* `xtask/src/a.rs`", "*Not enforced:*"),
            "an empty `*Not enforced:*`",
        );
    }

    #[test]
    fn case_7_both_enforcement_fields() {
        expect_one(
            &valid_with(
                " · *Confirmed:*",
                " · *Not enforced:* a reason · *Confirmed:*",
            ),
            "both `*Enforced by:*` and `*Not enforced:*`",
        );
    }

    #[test]
    fn case_8_two_recurrences_without_enforcement() {
        expect_one(
            &valid_with(" · *Enforced by:* `xtask/src/a.rs`", ""),
            "recurred twice or more",
        );
    }

    #[test]
    fn case_9_not_yet_without_an_issue() {
        for reason in [
            "not yet, see later",
            "not yet; follow-up #0",
            "not yet #",
            "Not yet, no issue",
            "NOT YET",
        ] {
            expect_one(
                &valid_with(
                    "*Enforced by:* `xtask/src/a.rs`",
                    &format!("*Not enforced:* {reason}"),
                ),
                "follow-up issue",
            );
        }
    }

    #[test]
    fn case_10_a_colon_outside_the_emphasis() {
        for (bad, good) in [
            ("*Recurred*:", "*Recurred:*"),
            ("*Enforced by*:", "*Enforced by:*"),
            ("*Not enforced*:", "*Not enforced:*"),
        ] {
            // The malformed marker is the only field after `*From:*`; a copy quoted in *Why:*
            // before it is ignored.
            let source = format!(
                "**demo-1.** Do x. *Why:* y wrote `{bad} 0031`. *From:* 001 · {bad} 003, 004 · *Confirmed:* 2026-11-15"
            );
            expect_one(&source, &format!("`{bad}`"));
            expect_one(&source, &format!("write `{good}`"));
        }
        // Lesson xtask-6's shape: two recurrences under a malformed marker and no enforcement
        // field. The field is not read, so case 8 does not fire; only case 10 does.
        expect_one(
            "**demo-1.** Do x. *Why:* y. *From:* 001 · *Recurred*: 003, 004 · *Confirmed:* 2026-11-15",
            "`*Recurred*:`",
        );
        // Beside a well-formed field, the malformed marker is still reported on its own.
        expect_one(
            &valid_with(
                " · *Confirmed:*",
                " · *Not enforced*: a reason · *Confirmed:*",
            ),
            "`*Not enforced*:`",
        );
    }

    #[test]
    fn a_crlf_copy_of_a_valid_bullet_reports_nothing() {
        for source in [VALID, NOT_YET] {
            assert_eq!(run(&crlf(source)), Vec::<String>::new());
        }
    }
}
