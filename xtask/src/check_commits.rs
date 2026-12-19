//! `check-commits`: the grammar of conventional commit subjects and pull request titles
//! (spec 029 §4.1). One parser returns data, so the command and later users (the changelog,
//! the breaking-change gate) share it.

use std::fmt;

/// The commit types the repository accepts (CONTRIBUTING.md "Commits and pull requests").
pub(crate) const TYPES: [&str; 8] = [
    "feat", "fix", "perf", "refactor", "test", "docs", "ci", "chore",
];

/// A parsed conventional commit subject.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Subject {
    /// One of [`TYPES`].
    pub commit_type: String,
    /// The text between the parentheses, if any.
    pub scope: Option<String>,
    /// `!` directly before the colon.
    pub breaking: bool,
    /// The text between `: ` and the trailing ` (#<n>)`.
    pub description: String,
    /// The trailing number; `None` only when it was optional and absent.
    pub issue: Option<u64>,
}

/// A parsed pull request title.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Title {
    /// A conventional subject.
    Conventional(Subject),
    /// A revert title as GitHub's revert button writes it.
    Revert {
        /// The text between the quotes.
        text: String,
        /// The trailing number, if any.
        issue: Option<u64>,
    },
}

/// Why a subject or title was rejected.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Reason {
    /// A `fixup!` subject.
    Fixup,
    /// A `squash!` subject.
    Squash,
    /// A `Revert "..."` subject (allowed as a title only).
    RevertAsSubject,
    /// No colon, or nothing before it.
    NoType,
    /// A type that is not in [`TYPES`].
    UnknownType,
    /// A type in [`TYPES`] with an uppercase letter.
    UppercaseType,
    /// A scope that is empty or not lowercase groups joined by single `-`.
    BadScope,
    /// Something between the type, scope, `!` and the colon that does not belong.
    MalformedHeader,
    /// The colon is not followed by exactly one space.
    MissingSpace,
    /// Nothing after `: `.
    EmptyDescription,
    /// The description starts or ends with whitespace.
    PaddedDescription,
    /// No trailing ` (#<n>)`.
    MissingNumber,
    /// The trailing `(#...)` holds something other than digits.
    NonDigitNumber,
    /// The number is not the last thing in the subject.
    NumberNotLast,
    /// The number does not fit in 64 bits.
    NumberTooLarge,
    /// A `Revert "` title that is not `Revert "<text>"` with an optional number.
    MalformedRevert,
    /// A `Revert ""` title.
    EmptyRevert,
}

impl fmt::Display for Reason {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Reason::Fixup => "a fixup! commit must be squashed before merging",
            Reason::Squash => "a squash! commit must be squashed before merging",
            Reason::RevertAsSubject => {
                "a commit subject cannot be a Revert \"...\" title; reword it to a conventional subject"
            }
            Reason::NoType => "no `<type>:` at the start",
            Reason::UnknownType => {
                "unknown type (expected feat, fix, perf, refactor, test, docs, ci or chore)"
            }
            Reason::UppercaseType => "the type must be lowercase",
            Reason::BadScope => {
                "the scope must be lowercase letters and digits in groups joined by single `-`"
            }
            Reason::MalformedHeader => "expected `<type>(<scope>)!:`, with the scope and `!` optional",
            Reason::MissingSpace => "the colon must be followed by exactly one space",
            Reason::EmptyDescription => "the description is empty",
            Reason::PaddedDescription => "the description has leading or trailing whitespace",
            Reason::MissingNumber => "no trailing ` (#<n>)`",
            Reason::NonDigitNumber => "the number in `(#...)` must be digits only",
            Reason::NumberNotLast => "the ` (#<n>)` must end the subject",
            Reason::NumberTooLarge => "the number in `(#<n>)` is too large",
            Reason::MalformedRevert => "expected `Revert \"<text>\"` with an optional ` (#<n>)`",
            Reason::EmptyRevert => "the text of the revert title is empty",
        })
    }
}

/// What the trailing ` (#<n>)` search found.
enum Number {
    /// A well-formed number ending the text, which starts at this byte offset.
    Found(usize, u64),
    /// No number ends the text.
    Absent(Reason),
}

/// Finds a ` (#<n>)` that ends `text`. The reason in `Absent` is what a required number
/// reports; an optional one is absent unless the text ends in a `(#...)` that is not a number.
fn trailing_number(text: &str, optional: bool) -> Result<Number, Reason> {
    let Some(pos) = text.rfind(" (#") else {
        return Ok(Number::Absent(Reason::MissingNumber));
    };
    let tail = &text[pos + 3..];
    let Some(close) = tail.find(')') else {
        return Ok(Number::Absent(Reason::MissingNumber));
    };
    let (inner, after) = (&tail[..close], &tail[close + 1..]);
    if !inner.is_empty() && inner.bytes().all(|b| b.is_ascii_digit()) {
        if !after.is_empty() {
            return Ok(Number::Absent(Reason::NumberNotLast));
        }
        return inner
            .parse()
            .map(|n| Number::Found(pos, n))
            .map_err(|_| Reason::NumberTooLarge);
    }
    if optional && !after.is_empty() {
        return Ok(Number::Absent(Reason::NonDigitNumber));
    }
    Err(Reason::NonDigitNumber)
}

/// `type`, `scope` and `!` of the text before the first colon.
fn parse_header(header: &str) -> Result<(String, Option<String>, bool), Reason> {
    let type_len = header
        .find(|c: char| !c.is_ascii_alphabetic())
        .unwrap_or(header.len());
    let (commit_type, rest) = header.split_at(type_len);
    if commit_type.is_empty() {
        return Err(Reason::NoType);
    }
    if !TYPES.contains(&commit_type) {
        return Err(
            if TYPES.contains(&commit_type.to_ascii_lowercase().as_str()) {
                Reason::UppercaseType
            } else {
                Reason::UnknownType
            },
        );
    }
    let (scope, rest) = if let Some(open) = rest.strip_prefix('(') {
        let close = open.find(')').ok_or(Reason::BadScope)?;
        let scope = &open[..close];
        let valid = !scope.is_empty()
            && scope.split('-').all(|group| {
                !group.is_empty()
                    && group
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
            });
        if !valid {
            return Err(Reason::BadScope);
        }
        (Some(scope.to_owned()), &open[close + 1..])
    } else {
        (None, rest)
    };
    match rest {
        "" => Ok((commit_type.to_owned(), scope, false)),
        "!" => Ok((commit_type.to_owned(), scope, true)),
        _ => Err(Reason::MalformedHeader),
    }
}

/// Parses a commit subject (or a whole title) as `<type>[(<scope>)][!]: <description> (#<n>)`.
/// With `number_optional` the trailing number may be absent.
pub(crate) fn parse_subject(text: &str, number_optional: bool) -> Result<Subject, Reason> {
    if text.starts_with("fixup!") {
        return Err(Reason::Fixup);
    }
    if text.starts_with("squash!") {
        return Err(Reason::Squash);
    }
    if text.starts_with("Revert \"") {
        return Err(Reason::RevertAsSubject);
    }
    let colon = text.find(':').ok_or(Reason::NoType)?;
    let (commit_type, scope, breaking) = parse_header(&text[..colon])?;
    let body = &text[colon + 1..];
    if !body.starts_with(' ') {
        return Err(Reason::MissingSpace);
    }
    let (raw, issue) = match trailing_number(body, number_optional)? {
        Number::Found(pos, n) => (&body[..pos], Some(n)),
        Number::Absent(reason) => {
            if !number_optional {
                // An empty description is the more useful report for `feat: `.
                if body.trim().is_empty() {
                    return Err(Reason::EmptyDescription);
                }
                return Err(reason);
            }
            (body, None)
        }
    };
    // `raw` is empty only for `feat: (#1)`, where the space belongs to the number.
    let description = raw.strip_prefix(' ').unwrap_or(raw);
    if description.trim().is_empty() {
        return Err(Reason::EmptyDescription);
    }
    if description.trim() != description {
        return Err(Reason::PaddedDescription);
    }
    Ok(Subject {
        commit_type,
        scope,
        breaking,
        description: description.to_owned(),
        issue,
    })
}

/// Parses a pull request title: a conventional subject, or a revert title.
pub(crate) fn parse_title(text: &str, number_optional: bool) -> Result<Title, Reason> {
    let Some(rest) = text.strip_prefix("Revert \"") else {
        return parse_subject(text, number_optional).map(Title::Conventional);
    };
    let (rest, issue) = match trailing_number(rest, true) {
        Ok(Number::Found(pos, n)) => (&rest[..pos], Some(n)),
        _ => (rest, None),
    };
    let inner = rest.strip_suffix('"').ok_or(Reason::MalformedRevert)?;
    if inner.is_empty() {
        return Err(Reason::EmptyRevert);
    }
    Ok(Title::Revert {
        text: inner.to_owned(),
        issue,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[allow(clippy::unnecessary_wraps, reason = "table cells are Results")]
    fn ok(
        commit_type: &str,
        scope: Option<&str>,
        breaking: bool,
        description: &str,
        issue: Option<u64>,
    ) -> Result<Subject, Reason> {
        Ok(Subject {
            commit_type: commit_type.into(),
            scope: scope.map(Into::into),
            breaking,
            description: description.into(),
            issue,
        })
    }

    /// `(input, number_optional, expected)`.
    #[allow(
        clippy::type_complexity,
        clippy::too_many_lines,
        reason = "a table of rows"
    )]
    fn rows() -> Vec<(&'static str, bool, Result<Subject, Reason>)> {
        vec![
            // Accepted: each type.
            ("feat: a (#1)", false, ok("feat", None, false, "a", Some(1))),
            ("fix: a (#2)", false, ok("fix", None, false, "a", Some(2))),
            ("perf: a (#3)", false, ok("perf", None, false, "a", Some(3))),
            (
                "refactor: a (#4)",
                false,
                ok("refactor", None, false, "a", Some(4)),
            ),
            ("test: a (#5)", false, ok("test", None, false, "a", Some(5))),
            ("docs: a (#6)", false, ok("docs", None, false, "a", Some(6))),
            ("ci: a (#7)", false, ok("ci", None, false, "a", Some(7))),
            (
                "chore: a (#8)",
                false,
                ok("chore", None, false, "a", Some(8)),
            ),
            // Accepted: scope, `!`, hyphenated scope, digits in scope.
            (
                "fix(xtask): a b (#10)",
                false,
                ok("fix", Some("xtask"), false, "a b", Some(10)),
            ),
            ("feat!: a (#1)", false, ok("feat", None, true, "a", Some(1))),
            (
                "feat(abi)!: a (#1)",
                false,
                ok("feat", Some("abi"), true, "a", Some(1)),
            ),
            (
                "ci(check-docs): a (#1)",
                false,
                ok("ci", Some("check-docs"), false, "a", Some(1)),
            ),
            (
                "ci(x86-64): a (#1)",
                false,
                ok("ci", Some("x86-64"), false, "a", Some(1)),
            ),
            // Accepted: a number inside the description, and a description with a colon.
            (
                "feat: fix (#1) (#2)",
                false,
                ok("feat", None, false, "fix (#1)", Some(2)),
            ),
            (
                "fix: a: b (#3)",
                false,
                ok("fix", None, false, "a: b", Some(3)),
            ),
            (
                "feat: a (#18446744073709551615)",
                false,
                ok("feat", None, false, "a", Some(u64::MAX)),
            ),
            // Number optional: accepted with and without it.
            (
                "chore(deps): Bump x",
                true,
                ok("chore", Some("deps"), false, "Bump x", None),
            ),
            (
                "chore(deps): Bump x (#9)",
                true,
                ok("chore", Some("deps"), false, "Bump x", Some(9)),
            ),
            (
                "feat: a (#1) b",
                true,
                ok("feat", None, false, "a (#1) b", None),
            ),
            // Rejected: one row per reason.
            ("Add a thing (#1)", false, Err(Reason::NoType)),
            (": a (#1)", false, Err(Reason::NoType)),
            ("", false, Err(Reason::NoType)),
            ("feature: a (#1)", false, Err(Reason::UnknownType)),
            ("wip: a (#1)", false, Err(Reason::UnknownType)),
            ("Feat: a (#1)", false, Err(Reason::UppercaseType)),
            ("FIX(x): a (#1)", false, Err(Reason::UppercaseType)),
            ("feat(): a (#1)", false, Err(Reason::BadScope)),
            ("feat(Xtask): a (#1)", false, Err(Reason::BadScope)),
            ("feat(a--b): a (#1)", false, Err(Reason::BadScope)),
            ("feat(-a): a (#1)", false, Err(Reason::BadScope)),
            ("feat(a-): a (#1)", false, Err(Reason::BadScope)),
            ("feat(a b): a (#1)", false, Err(Reason::BadScope)),
            ("feat(a: a (#1)", false, Err(Reason::BadScope)),
            ("feat typo: a (#1)", false, Err(Reason::MalformedHeader)),
            ("feat(a)x: a (#1)", false, Err(Reason::MalformedHeader)),
            ("feat!(a): a (#1)", false, Err(Reason::MalformedHeader)),
            ("feat:a (#1)", false, Err(Reason::MissingSpace)),
            ("feat:", false, Err(Reason::MissingSpace)),
            ("feat: ", false, Err(Reason::EmptyDescription)),
            ("feat: (#1)", false, Err(Reason::EmptyDescription)),
            ("feat:   (#1)", false, Err(Reason::EmptyDescription)),
            ("feat:  a (#1)", false, Err(Reason::PaddedDescription)),
            ("feat: a  (#1)", false, Err(Reason::PaddedDescription)),
            ("feat: a ", true, Err(Reason::PaddedDescription)),
            ("feat: a", false, Err(Reason::MissingNumber)),
            ("feat: a (#1", false, Err(Reason::MissingNumber)),
            ("feat: a(#1)", false, Err(Reason::MissingNumber)),
            ("feat: a (1)", false, Err(Reason::MissingNumber)),
            ("feat: a (#x)", false, Err(Reason::NonDigitNumber)),
            ("feat: a (#)", false, Err(Reason::NonDigitNumber)),
            ("feat: a (#-1)", false, Err(Reason::NonDigitNumber)),
            ("feat: a (#1x)", false, Err(Reason::NonDigitNumber)),
            (
                "feat: a (#18446744073709551616)",
                false,
                Err(Reason::NumberTooLarge),
            ),
            ("feat: a (#1) b", false, Err(Reason::NumberNotLast)),
            ("feat: a (#1) ", false, Err(Reason::NumberNotLast)),
            ("fixup! feat: a (#1)", false, Err(Reason::Fixup)),
            ("squash! feat: a (#1)", false, Err(Reason::Squash)),
            ("fixup! x", true, Err(Reason::Fixup)),
            ("Revert \"x\"", false, Err(Reason::RevertAsSubject)),
            (
                "Revert \"feat: x (#1)\" (#2)",
                true,
                Err(Reason::RevertAsSubject),
            ),
            // The flag relaxes only the number: other reasons stay.
            ("feature: a", true, Err(Reason::UnknownType)),
            ("feat: ", true, Err(Reason::EmptyDescription)),
            ("feat: a (#x)", true, Err(Reason::NonDigitNumber)),
        ]
    }

    #[test]
    fn subject_table() {
        let mut failures = Vec::new();
        for (input, optional, expected) in rows() {
            let got = parse_subject(input, optional);
            if got != expected {
                failures.push(format!(
                    "{input:?} optional={optional}: {got:?}, wanted {expected:?}"
                ));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn rows_cover_every_reason() {
        let seen: Vec<Reason> = rows().into_iter().filter_map(|(_, _, r)| r.err()).collect();
        // Reasons only a title can give are tested in `title_table`.
        for reason in [
            Reason::Fixup,
            Reason::Squash,
            Reason::RevertAsSubject,
            Reason::NoType,
            Reason::UnknownType,
            Reason::UppercaseType,
            Reason::BadScope,
            Reason::MalformedHeader,
            Reason::MissingSpace,
            Reason::EmptyDescription,
            Reason::PaddedDescription,
            Reason::MissingNumber,
            Reason::NonDigitNumber,
            Reason::NumberNotLast,
            Reason::NumberTooLarge,
        ] {
            assert!(seen.contains(&reason), "no row for {reason:?}");
        }
    }

    #[test]
    fn every_type_is_a_row() {
        for t in TYPES {
            let got = parse_subject(&format!("{t}: a (#1)"), false).expect("accepted");
            assert_eq!(got.commit_type, t);
        }
    }

    #[test]
    fn display_messages_are_non_empty() {
        for (_, _, r) in rows() {
            if let Err(r) = r {
                assert_ne!(r.to_string(), "");
            }
        }
    }

    #[allow(clippy::unnecessary_wraps, reason = "table cells are Results")]
    fn revert(text: &str, issue: Option<u64>) -> Result<Title, Reason> {
        Ok(Title::Revert {
            text: text.into(),
            issue,
        })
    }

    #[test]
    fn title_table() {
        let conv = |s: &str, o: bool| parse_subject(s, o).map(Title::Conventional);
        let cases: Vec<(&str, bool, Result<Title, Reason>)> = vec![
            (
                "Revert \"feat: x (#1)\"",
                false,
                revert("feat: x (#1)", None),
            ),
            (
                "Revert \"feat: x (#1)\" (#2)",
                false,
                revert("feat: x (#1)", Some(2)),
            ),
            (
                "Revert \"feat: x (#1)\"",
                true,
                revert("feat: x (#1)", None),
            ),
            ("Revert \"a\"", false, revert("a", None)),
            ("Revert \"\"", false, Err(Reason::EmptyRevert)),
            ("Revert \"\" (#2)", false, Err(Reason::EmptyRevert)),
            ("Revert \"x", false, Err(Reason::MalformedRevert)),
            ("Revert \"x\" y", false, Err(Reason::MalformedRevert)),
            ("Revert \"x\" (#a)", false, Err(Reason::MalformedRevert)),
            ("Revert \"x\" (#1) y", false, Err(Reason::MalformedRevert)),
            ("feat: a (#1)", false, conv("feat: a (#1)", false)),
            (
                "chore(deps): Bump x",
                true,
                conv("chore(deps): Bump x", true),
            ),
            ("chore(deps): Bump x", false, Err(Reason::MissingNumber)),
            ("revert: x (#1)", false, Err(Reason::UnknownType)),
            ("fixup! feat: a (#1)", false, Err(Reason::Fixup)),
        ];
        let mut failures = Vec::new();
        for (input, optional, expected) in cases {
            let got = parse_title(input, optional);
            if got != expected {
                failures.push(format!(
                    "{input:?} optional={optional}: {got:?}, wanted {expected:?}"
                ));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }
}
