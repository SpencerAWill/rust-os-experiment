//! `check-commits`: the grammar of conventional commit subjects and pull request titles
//! (spec 029 §4.1). One parser returns data, so the command and later users (the changelog,
//! the breaking-change gate) share it.

use std::fmt;
use std::path::Path;

use crate::chunk_status::escape;
use crate::metrics;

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

/// What `check-commits` was asked to check.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Args {
    /// `--range`; the default is `origin/main..HEAD`, then `main..HEAD`.
    pub range: Option<String>,
    /// `--title-env`: the environment variable that holds a pull request title.
    pub title_env: Option<String>,
    /// `--number-optional`: the trailing ` (#<n>)` may be absent (Dependabot).
    pub number_optional: bool,
    /// `--message-file`: a commit message file; only its subject is checked, not a range.
    pub message_file: Option<String>,
}

/// `text` quoted in Rust `Debug` form, with format characters escaped too, so it cannot start a
/// workflow command in a log (R4, xtask-10).
fn quoted(text: &str) -> String {
    escape(&format!("{text:?}"))
}

fn git(root: &Path, args: &[&str]) -> Result<Result<String, String>, String> {
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let out = metrics::git_command(root, &args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.success() {
        Ok(Ok(String::from_utf8_lossy(&out.stdout).into_owned()))
    } else {
        Ok(Err(String::from_utf8_lossy(&out.stderr).trim().to_owned()))
    }
}

/// The range to check: `--range`, else `origin/main..HEAD`, else `main..HEAD`.
fn resolve_range(root: &Path, range: Option<&str>) -> Result<String, String> {
    if let Some(range) = range {
        if range.is_empty() || range.starts_with('-') {
            return Err(format!(
                "`--range` {} is not a revision range",
                quoted(range)
            ));
        }
        return Ok(range.to_owned());
    }
    default_base(root)?.map(|base| format!("{base}..HEAD")).ok_or_else(|| {
        "neither `origin/main` nor `main` exists, so the range cannot be chosen; pass `--range <base>..<head>`".to_owned()
    })
}

/// The default base: `origin/main` if it names a commit, else `main`, else none.
pub(crate) fn default_base(root: &Path) -> Result<Option<String>, String> {
    for base in ["origin/main", "main"] {
        let spec = format!("{base}^{{commit}}");
        if git(root, &["rev-parse", "--verify", "--quiet", &spec])?.is_ok() {
            return Ok(Some(base.to_owned()));
        }
    }
    Ok(None)
}

/// The offences in a commit message as a `commit-msg` hook receives it.
/// The subject is the first line that is neither blank nor a `#` comment (spec 048 §4.4).
fn check_message(message: &str, number_optional: bool) -> Vec<String> {
    // What git counts as whitespace; `str::trim` also takes U+00A0 and other Unicode spaces.
    let space = [' ', '\t', '\r', '\n'];
    // `lines` strips the `\r` of a CRLF ending.
    let Some(subject) = message
        .lines()
        .find(|line| !line.trim_matches(space).is_empty() && !line.starts_with('#'))
    else {
        return vec!["the message has no subject line".to_owned()];
    };
    // git strips this after the hook has run.
    let subject = subject.trim_end_matches(space);
    // Accepted here only: the first three are squashed away before a merge, and `--range`
    // skips merge commits.
    if ["fixup!", "squash!", "amend!", "Merge "]
        .iter()
        .any(|prefix| subject.starts_with(prefix))
    {
        return Vec::new();
    }
    match parse_subject(subject, number_optional) {
        Ok(_) => Vec::new(),
        Err(reason) => vec![format!("commit message {}: {reason}", quoted(subject))],
    }
}

/// Checks the range's subjects and the title; returns one line per offence. `Err` when the
/// check could not be made at all (an unresolvable range, an unset variable).
fn check(
    root: &Path,
    args: &Args,
    env: &dyn Fn(&str) -> Option<String>,
) -> Result<Vec<String>, String> {
    if let Some(path) = &args.message_file {
        // As given, so a relative path is taken from the current directory, not from `root`.
        let bytes = std::fs::read(path)
            .map_err(|e| format!("cannot read the message file {}: {e}", quoted(path)))?;
        return Ok(check_message(
            &String::from_utf8_lossy(&bytes),
            args.number_optional,
        ));
    }
    let mut problems = Vec::new();
    if let Some(var) = &args.title_env {
        let title = env(var)
            .filter(|t| !t.is_empty())
            .ok_or_else(|| format!("the environment variable `{var}` is unset or empty"))?;
        if title.contains(['\n', '\r']) {
            problems.push(format!("title {}: a title is one line", quoted(&title)));
        } else if let Err(reason) = parse_title(&title, args.number_optional) {
            problems.push(format!("title {}: {reason}", quoted(&title)));
        }
    }
    let range = resolve_range(root, args.range.as_deref())?;
    let log = git(
        root,
        &[
            "log",
            "--no-merges",
            "--format=%h%x09%B%x00",
            "--end-of-options",
            &range,
            "--",
        ],
    )?
    .map_err(|e| format!("`git log {}` failed: {}", quoted(&range), escape(&e)))?;
    for record in log.split('\0').filter(|r| !r.trim().is_empty()) {
        let (hash, message) = record
            .trim_start_matches('\n')
            .split_once('\t')
            .unwrap_or(("?", record));
        let subject = message.split('\n').next().unwrap_or_default();
        if let Err(reason) = parse_subject(subject, args.number_optional) {
            problems.push(format!("commit {hash} {}: {reason}", quoted(subject)));
        }
    }
    Ok(problems)
}

/// Runs `check-commits`.
pub(crate) fn run(args: &Args) -> Result<(), String> {
    let root = metrics::repository_root()?;
    let problems = check(&root, args, &|var| std::env::var(var).ok())?;
    if problems.is_empty() {
        return Ok(());
    }
    for line in &problems {
        println!("{line}");
    }
    Err(format!(
        "{} subject(s) do not follow `<type>[(<scope>)][!]: <description> (#<n>)`",
        problems.len()
    ))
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

    // --- the command, on a temporary git repository ---

    use std::path::PathBuf;

    const NONE: [String; 0] = [];

    struct Repo(PathBuf);

    impl Repo {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir()
                .join(format!("xtask-check-commits-{name}-{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).unwrap();
            let repo = Repo(dir);
            repo.git(&["init", "--quiet", "--initial-branch=main"]);
            repo
        }

        fn git(&self, args: &[&str]) -> String {
            let mut full: Vec<String> = [
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "-c",
                "commit.gpgsign=false",
                "-c",
                "core.hooksPath=/dev/null",
            ]
            .iter()
            .map(ToString::to_string)
            .collect();
            full.extend(args.iter().map(ToString::to_string));
            let out = metrics::git_command(&self.0, &full).output().unwrap();
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).into_owned()
        }

        fn commit(&self, subject: &str) {
            self.git(&["commit", "--quiet", "--allow-empty", "-m", subject]);
        }

        fn run(&self, args: &Args, env: &[(&str, &str)]) -> Result<Vec<String>, String> {
            let env = |var: &str| {
                env.iter()
                    .find(|(k, _)| *k == var)
                    .map(|(_, v)| (*v).to_owned())
            };
            check(&self.0, args, &env)
        }
    }

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn range(r: &str) -> Args {
        Args {
            range: Some(r.to_owned()),
            ..Args::default()
        }
    }

    /// A repository with a good root commit on `main` and `topic` branched from it.
    fn repo_with_topic(name: &str) -> Repo {
        let repo = Repo::new(name);
        repo.commit("chore: root (#1)");
        repo.git(&["checkout", "--quiet", "-b", "topic"]);
        repo
    }

    #[test]
    fn a_bad_subject_on_a_branch_is_found_and_named() {
        let repo = repo_with_topic("bad");
        repo.commit("feat: good (#2)");
        repo.commit("update the thing");
        let problems = repo.run(&Args::default(), &[]).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("\"update the thing\""), "{problems:?}");
        assert!(problems[0].contains("no `<type>:`"), "{problems:?}");
    }

    #[test]
    fn every_offending_subject_is_reported() {
        let repo = repo_with_topic("many");
        repo.commit("one");
        repo.commit("feat: two");
        assert_eq!(repo.run(&range("main..HEAD"), &[]).unwrap().len(), 2);
    }

    #[test]
    fn a_merge_commit_with_a_bad_subject_is_skipped() {
        let repo = repo_with_topic("merge");
        repo.commit("fix: on topic (#2)");
        repo.git(&["checkout", "--quiet", "main"]);
        repo.commit("fix: on main (#3)");
        repo.git(&[
            "merge",
            "--quiet",
            "--no-ff",
            "-m",
            "Merge branch topic",
            "topic",
        ]);
        // The range holds the merge commit and the two commits it joins.
        let all = repo.run(&range("HEAD~2..HEAD"), &[]).unwrap();
        assert!(all.is_empty(), "{all:?}");
        let subjects = repo.git(&["log", "--format=%s", "HEAD~2..HEAD"]);
        assert!(subjects.contains("Merge branch topic"), "{subjects}");
    }

    #[test]
    fn an_empty_range_passes() {
        let repo = repo_with_topic("empty");
        assert_eq!(repo.run(&Args::default(), &[]).unwrap(), NONE);
        assert_eq!(repo.run(&range("HEAD..HEAD"), &[]).unwrap(), NONE);
    }

    #[test]
    fn the_default_range_uses_main_when_origin_main_is_missing() {
        let repo = repo_with_topic("default");
        repo.commit("bad");
        assert_eq!(repo.run(&Args::default(), &[]).unwrap().len(), 1);
    }

    #[test]
    fn no_main_and_no_range_fails() {
        let repo = Repo::new("nomain");
        repo.commit("chore: root (#1)");
        repo.git(&["branch", "--quiet", "-m", "trunk"]);
        let err = repo.run(&Args::default(), &[]).unwrap_err();
        assert!(err.contains("neither `origin/main` nor `main`"), "{err}");
    }

    #[test]
    fn an_unknown_range_base_fails_and_does_not_pass() {
        let repo = repo_with_topic("unknown");
        repo.commit("bad");
        let err = repo.run(&range("nosuchbase..HEAD"), &[]).unwrap_err();
        assert!(err.contains("failed"), "{err}");
    }

    #[test]
    fn a_range_that_looks_like_an_option_is_refused() {
        let repo = repo_with_topic("option");
        assert!(repo.run(&range("--all"), &[]).is_err());
        assert!(repo.run(&range(""), &[]).is_err());
    }

    fn title_args(optional: bool) -> Args {
        Args {
            range: Some("HEAD..HEAD".to_owned()),
            title_env: Some("T".to_owned()),
            number_optional: optional,
            message_file: None,
        }
    }

    #[test]
    fn an_unset_or_empty_title_variable_fails() {
        let repo = repo_with_topic("title-unset");
        let unset = repo.run(&title_args(false), &[]).unwrap_err();
        assert!(unset.contains("`T` is unset or empty"), "{unset}");
        assert!(repo.run(&title_args(false), &[("T", "")]).is_err());
    }

    #[test]
    fn a_title_is_checked() {
        let repo = repo_with_topic("title");
        assert_eq!(
            repo.run(&title_args(false), &[("T", "feat: a (#1)")])
                .unwrap(),
            NONE
        );
        let bad = repo
            .run(&title_args(false), &[("T", "update the thing")])
            .unwrap();
        assert_eq!(bad.len(), 1);
        assert!(bad[0].starts_with("title \"update the thing\""), "{bad:?}");
        // A revert title is allowed as a title.
        let revert = [("T", "Revert \"feat: a (#1)\"")];
        assert_eq!(repo.run(&title_args(false), &revert).unwrap(), NONE);
    }

    #[test]
    fn a_title_with_a_newline_fails() {
        let repo = repo_with_topic("title-newline");
        for title in ["feat: a (#1)\nsecond line", "feat: a (#1)\r"] {
            let bad = repo.run(&title_args(false), &[("T", title)]).unwrap();
            assert_eq!(bad.len(), 1, "{title:?}");
            assert!(bad[0].contains("one line"), "{bad:?}");
        }
    }

    #[test]
    fn number_optional_relaxes_only_the_number() {
        let repo = repo_with_topic("optional");
        repo.commit("chore(deps): Bump x");
        repo.commit("wip: Bump y");
        let strict = repo.run(&range("main..HEAD"), &[]).unwrap();
        assert_eq!(strict.len(), 2, "{strict:?}");
        let relaxed = Args {
            number_optional: true,
            ..range("main..HEAD")
        };
        let found = repo.run(&relaxed, &[]).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].contains("wip: Bump y") && found[0].contains("unknown type"));
        let title = repo
            .run(&title_args(true), &[("T", "chore(deps): Bump x")])
            .unwrap();
        assert_eq!(title, NONE);
        assert_eq!(
            repo.run(&title_args(true), &[("T", "wip: Bump x")])
                .unwrap()
                .len(),
            1
        );
        assert_eq!(
            repo.run(&title_args(false), &[("T", "chore(deps): Bump x")])
                .unwrap()
                .len(),
            1
        );
    }

    #[test]
    fn hostile_text_is_printed_quoted_and_escaped() {
        let repo = repo_with_topic("hostile");
        let subject = "::error::x\u{202e}y\u{200b}z";
        repo.commit(subject);
        let from_commit = repo.run(&range("main..HEAD"), &[]).unwrap();
        let from_title = repo.run(&title_args(false), &[("T", subject)]).unwrap();
        for line in from_commit.iter().chain(&from_title) {
            assert!(!line.starts_with("::"), "{line}");
            assert!(
                line.contains("\"::error::x\\u{202e}y\\u{200b}z\""),
                "{line}"
            );
            assert!(
                !line.contains('\u{202e}') && !line.contains('\u{200b}'),
                "{line}"
            );
        }
        assert_eq!((from_commit.len(), from_title.len()), (1, 1));
    }

    #[test]
    fn every_accepted_subject_survives_git_commit_and_log() {
        let accepted: Vec<(&str, bool, Subject)> = rows()
            .into_iter()
            .filter_map(|(input, optional, r)| r.ok().map(|s| (input, optional, s)))
            .collect();
        assert!(accepted.len() > 15);
        let repo = repo_with_topic("roundtrip");
        // Each accepted subject is committed, then read back by the reader
        // `check` uses, with the number rule the row was accepted under.
        for (input, optional, _) in &accepted {
            repo.commit(input);
            let args = Args {
                number_optional: *optional,
                ..range("HEAD~1..HEAD")
            };
            let problems = repo.run(&args, &[]).unwrap();
            assert_eq!(problems, NONE, "{input:?}");
        }
    }

    #[test]
    fn only_the_first_line_of_a_message_is_the_subject() {
        let repo = repo_with_topic("firstline");
        repo.commit("feat: good (#3)\nno blank line body");
        assert_eq!(repo.run(&range("main..HEAD"), &[]).unwrap(), NONE);
        repo.commit("feat: first line\ncontinued (#2)");
        let problems = repo.run(&range("main..HEAD"), &[]).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
        assert!(problems[0].contains("\"feat: first line\""), "{problems:?}");
    }

    #[test]
    fn a_body_that_looks_like_a_record_is_not_a_subject() {
        let repo = repo_with_topic("smuggle");
        repo.commit("feat: good (#3)\n\nabc1234\tbad subject\n");
        assert_eq!(repo.run(&range("main..HEAD"), &[]).unwrap(), NONE);
    }

    #[test]
    fn origin_main_is_preferred_over_main() {
        let repo = repo_with_topic("origin");
        repo.commit("bad one");
        repo.commit("feat: good (#2)");
        // `main` is at HEAD (main..HEAD is empty); origin/main is at the root, so
        // only origin/main..HEAD holds the bad commit.
        repo.git(&["update-ref", "refs/heads/main", "HEAD"]);
        repo.git(&["update-ref", "refs/remotes/origin/main", "HEAD~2"]);
        let problems = repo.run(&Args::default(), &[]).unwrap();
        assert_eq!(problems.len(), 1, "{problems:?}");
    }

    #[test]
    fn git_stderr_in_a_failure_is_escaped() {
        let repo = repo_with_topic("stderr");
        let err = repo
            .run(&range("::error::x\u{202e}..HEAD"), &[])
            .unwrap_err();
        assert!(!err.contains('\u{202e}'), "{err}");
    }

    // --- `--message-file` ---

    /// `(message, the text the one problem must hold, or `None` when accepted)`.
    #[test]
    fn message_table() {
        let cases: [(&str, Option<&str>); 23] = [
            ("feat: a (#1)\n", None),
            ("feat: a (#1) \t\n", None),
            ("feat: a (#1)\u{a0}\n", Some("must end the subject")),
            ("\u{a0}\nfeat: a (#1)\n", Some("no `<type>:`")),
            ("\n  \n# comment\nfeat: a (#1)\n\nbody\n", None),
            ("feat: a (#1)\nupdate stuff\n", None),
            ("update stuff\nfeat: a (#1)\n", Some("\"update stuff\"")),
            ("# feat: a (#1)\nupdate stuff\n", Some("\"update stuff\"")),
            ("feat: a (#1)\r\n\r\nbody\r\n", None),
            ("\r\n# c\r\nfeat: a (#1)\r\n", None),
            ("update stuff\r\n", Some("\"update stuff\"")),
            ("fixup! update stuff\n", None),
            ("squash! update stuff\n", None),
            ("amend! update stuff\n", None),
            ("Merge branch 'x'\n", None),
            ("Merged the branch\n", Some("no `<type>:`")),
            ("Revert \"x\"\n", Some("cannot be a Revert")),
            ("update stuff\n", Some("no `<type>:`")),
            ("feat: a\n", Some("no trailing")),
            ("  # indented\n", Some("\"  # indented\"")),
            ("", Some("no subject")),
            ("\n\n", Some("no subject")),
            ("# only\n# comments\n", Some("no subject")),
        ];
        let mut failures = Vec::new();
        for (message, expected) in cases {
            let got = check_message(message, false);
            let ok = match expected {
                None => got.is_empty(),
                Some(text) => got.len() == 1 && got[0].contains(text),
            };
            if !ok {
                failures.push(format!("{message:?}: {got:?}, wanted {expected:?}"));
            }
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn a_message_subject_is_printed_escaped() {
        let got = check_message("::error::x\u{202e}y\n", false);
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(!got[0].starts_with("::"), "{got:?}");
        assert!(!got[0].contains('\u{202e}'), "{got:?}");
    }

    fn message_args(path: &str) -> Args {
        Args {
            message_file: Some(path.to_owned()),
            ..Args::default()
        }
    }

    #[test]
    fn a_message_file_is_checked_and_no_range_is_read() {
        // Not a repository and no `main`: a range lookup would fail.
        let repo = Repo::new("message-file");
        let file = repo.0.join("MSG");
        std::fs::write(&file, "update stuff\n").unwrap();
        let args = message_args(file.to_str().unwrap());
        let got = repo.run(&args, &[]).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("\"update stuff\""), "{got:?}");
    }

    #[test]
    fn a_relative_message_file_is_taken_from_the_current_directory() {
        // The tests run in `xtask/`; the root passed to `check` holds no `Cargo.toml`.
        let repo = Repo::new("message-relative");
        let got = repo.run(&message_args("Cargo.toml"), &[]).unwrap();
        assert_eq!(got.len(), 1, "{got:?}");
        assert!(got[0].contains("\"[package]\""), "{got:?}");
    }

    #[test]
    fn an_unreadable_message_file_fails() {
        let repo = Repo::new("message-missing");
        let err = repo.run(&message_args("no-such-file"), &[]).unwrap_err();
        assert!(err.contains("no-such-file"), "{err}");
    }

    #[test]
    fn every_variable_git_lists_is_scrubbed() {
        let out = std::process::Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .unwrap();
        let listed = String::from_utf8_lossy(&out.stdout).into_owned();
        assert!(listed.contains("GIT_DIR"));
        for var in listed.split_whitespace() {
            assert!(
                include_str!("metrics.rs").contains(&format!("\"{var}\"")),
                "{var} is not removed by metrics::git_command"
            );
        }
    }
}
