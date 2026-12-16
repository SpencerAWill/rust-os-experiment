//! Skill trials (chunk 008 spec §4.4): every skill has a trial, and every trial file has the
//! format of `.claude/README.md`, "Skill trials".
//!
//! A skill is a directory `.claude/skills/<skill>/` with a tracked `SKILL.md`; its trials are
//! `.claude/skills/<skill>/trials/<name>.md`. The check reads only the tracked files and texts,
//! so it does not look up the commits a trial names.

use std::collections::{BTreeMap, BTreeSet};

use super::{Problem, glob, markdown};

/// Where skills live: `<SKILLS><skill>/SKILL.md` and `<SKILLS><skill>/trials/<name>.md`.
const SKILLS: &str = ".claude/skills/";

/// Where the format is described, for the fix in a message.
const FORMAT: &str = "the format of .claude/README.md \"Skill trials\"";

/// The level-2 headings a trial has, in order.
const SECTIONS: [&str; 3] = ["Brief", "Fixture", "Gaps"];

/// Every problem with the skills' trials in the tree `files`, whose Markdown contents are `texts`.
pub(super) fn check(files: &BTreeSet<String>, texts: &BTreeMap<String, String>) -> Vec<Problem> {
    let skills: BTreeSet<&str> = files
        .iter()
        .filter_map(|f| f.strip_prefix(SKILLS)?.strip_suffix("/SKILL.md"))
        .filter(|skill| !skill.contains('/'))
        .collect();
    let mut with_trial = BTreeSet::new();
    let mut problems = Vec::new();
    for path in files {
        let Some((skill, name)) = trial_parts(path) else {
            continue;
        };
        if !skills.contains(skill) {
            problems.push(Problem::new(
                path,
                None,
                &format!(
                    "`trials/` is in `{SKILLS}{skill}/`, which has no `SKILL.md`; move the trial to its skill's `trials/`"
                ),
            ));
            continue;
        }
        let Some(stem) = name.strip_suffix(".md") else {
            problems.push(Problem::new(
                path,
                None,
                "not a `.md` file; a skill's `trials/` holds only trial files `<name>.md`, so rename it or move it out",
            ));
            continue;
        };
        if !is_kebab(stem) {
            problems.push(Problem::new(
                path,
                None,
                &format!(
                    "trial name `{stem}` is not kebab case; rename the file to lowercase words joined by `-`, directly in `trials/`"
                ),
            ));
        }
        if stem.contains('/') {
            continue;
        }
        with_trial.insert(skill);
        if let Some(text) = texts.get(path) {
            problems.extend(check_trial(path, skill, stem, text, files));
        }
    }
    for skill in skills.difference(&with_trial) {
        problems.push(Problem::new(
            &format!("{SKILLS}{skill}/SKILL.md"),
            None,
            &format!(
                "skill `{skill}` has no trial; add `{SKILLS}{skill}/trials/<name>.md` in {FORMAT}"
            ),
        ));
    }
    problems
}

/// The skill and the path inside its `trials/` directory, when `path` is under
/// `.claude/skills/<skill>/trials/`.
fn trial_parts(path: &str) -> Option<(&str, &str)> {
    let (skill, rest) = path.strip_prefix(SKILLS)?.split_once('/')?;
    Some((skill, rest.strip_prefix("trials/")?))
}

/// Lowercase ASCII letters and digits in words joined by single `-`.
fn is_kebab(name: &str) -> bool {
    name.split('-').all(|word| {
        !word.is_empty()
            && word
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
    })
}

/// 7 to 40 lowercase hexadecimal digits.
fn is_commit(value: &str) -> bool {
    (7..=40).contains(&value.len())
        && value
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// `YYYY-MM-DD` with a month from 01 to 12 and a day from 01 to 31.
fn is_date(value: &str) -> bool {
    let parts: Vec<&str> = value.split('-').collect();
    let number = |s: &str, len: usize, range: std::ops::RangeInclusive<u32>| {
        s.len() == len
            && s.bytes().all(|b| b.is_ascii_digit())
            && s.parse().is_ok_and(|n| range.contains(&n))
    };
    matches!(parts.as_slice(), [y, m, d]
        if number(y, 4, 0..=9999) && number(m, 2, 1..=12) && number(d, 2, 1..=31))
}

/// The text inside one code span that holds no whitespace, such as `` `pull/14/head` ``.
fn code_span(value: &str) -> Option<&str> {
    value
        .strip_prefix('`')?
        .strip_suffix('`')
        .filter(|inner| !inner.is_empty() && !inner.contains(['`', ' ', '\t']))
}

/// `YYYY-MM-DD, against <commit>`, optionally followed by `, from` and one backticked ref.
fn is_recorded(value: &str) -> bool {
    let Some((date, rest)) = value.split_once(", against ") else {
        return false;
    };
    let (commit, from) = match rest.split_once(", from ") {
        Some((commit, from)) => (commit, Some(from)),
        None => (rest, None),
    };
    is_date(date) && is_commit(commit) && from.is_none_or(|f| code_span(f).is_some())
}

/// The backticked `from` ref of a `**Recorded:**` value that `is_recorded` accepts, if any.
fn recorded_ref(value: &str) -> Option<&str> {
    value
        .split_once(", from ")
        .and_then(|(_, from)| code_span(from))
}

/// A ref the main session can pass to `git fetch origin <ref>` as is: ASCII letters, digits,
/// `.`, `_`, `/` and `-`, not starting with `-` (which `git` would read as an option).
pub(crate) fn is_safe_ref(value: &str) -> bool {
    !value.starts_with('-')
        && value
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'/' | b'-'))
}

/// The header fields of the trial `text`: those before its first level-2 heading.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "used by the lessons and trials commands, chunk 025 steps 2 and 3"
    )
)]
fn trial_header(text: &str) -> BTreeMap<&str, Field<'_>> {
    let lines: Vec<&str> = text.lines().collect();
    let doc = markdown::parse(text);
    let end = doc
        .headings
        .iter()
        .find(|h| h.level == 2)
        .map_or(lines.len(), |h| h.line - 1);
    header_fields(&lines, end)
}

/// The globs of the `**Reads:**` field of the trial `text`, unquoted; empty without the field.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "used by the lessons and trials commands, chunk 025 steps 2 and 3"
    )
)]
pub(crate) fn reads(text: &str) -> Vec<String> {
    trial_header(text).get("Reads").map_or_default(|f| {
        f.value
            .split(", ")
            .filter_map(|entry| code_span(entry.trim()))
            .map(str::to_string)
            .collect()
    })
}

/// The `from` ref of the `**Recorded:**` field of the trial `text`, as written (check it with
/// [`is_safe_ref`] before use).
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "used by the lessons and trials commands, chunk 025 steps 2 and 3"
    )
)]
pub(crate) fn recorded_from(text: &str) -> Option<String> {
    let header = trial_header(text);
    recorded_ref(header.get("Recorded")?.value).map(str::to_string)
}

/// One header field: its 1-based line and its trimmed value.
struct Field<'a> {
    line: usize,
    value: &'a str,
}

/// The header fields (`**Name:** value`, separated by ` · ` on `- ` lines) of `lines[1..end]`,
/// the first of each name.
fn header_fields<'a>(lines: &[&'a str], end: usize) -> BTreeMap<&'a str, Field<'a>> {
    let mut fields = BTreeMap::new();
    for (index, line) in lines.iter().enumerate().take(end).skip(1) {
        let Some(rest) = line.strip_prefix("- ") else {
            continue;
        };
        for part in rest.split(" · ") {
            let Some((name, value)) = part
                .trim()
                .strip_prefix("**")
                .and_then(|p| p.split_once(":**"))
            else {
                continue;
            };
            fields.entry(name).or_insert(Field {
                line: index + 1,
                value: value.trim(),
            });
        }
    }
    fields
}

/// The header fields' problems (spec cases 4 to 6): `lines[1..header_end]` of the trial at `path`.
fn check_header(
    path: &str,
    skill: &str,
    lines: &[&str],
    header_end: usize,
    files: &BTreeSet<String>,
) -> Vec<Problem> {
    let mut problems = Vec::new();
    let mut push = |line: Option<usize>, message: String| {
        problems.push(Problem::new(path, line, &message));
    };
    let fields = header_fields(lines, header_end);
    match fields.get("Skill") {
        None => push(
            None,
            format!(
                "no `**Skill:**` field; add `- **Skill:** {skill} · **Entry:** <entry point>` in {FORMAT}"
            ),
        ),
        Some(f) if f.value != skill => push(
            Some(f.line),
            format!(
                "`**Skill:**` is `{}`, not `{skill}`, the skill's directory; correct it",
                f.value
            ),
        ),
        Some(_) => {}
    }
    match fields.get("Entry") {
        None => push(
            None,
            format!("no `**Entry:**` field; add the entry point the trial runs, in {FORMAT}"),
        ),
        Some(f) if f.value.is_empty() => push(
            Some(f.line),
            "`**Entry:**` is empty; name the entry point the trial runs".to_string(),
        ),
        Some(_) => {}
    }
    if let Some(f) = fields.get("Reads") {
        if f.value.is_empty() {
            push(
                Some(f.line),
                "`**Reads:**` is empty; list backticked paths or globs separated by `, `, or remove the field".to_string(),
            );
        }
        for entry in f.value.split(", ").filter(|e| !e.trim().is_empty()) {
            let entry = entry.trim();
            let Some(glob) = code_span(entry) else {
                push(
                    Some(f.line),
                    format!(
                        "`**Reads:**` entry {entry} is not one backticked path or glob; write each in its own code span, separated by `, `"
                    ),
                );
                continue;
            };
            if let Err(reason) = glob::validate(glob) {
                push(
                    Some(f.line),
                    format!("`**Reads:**` glob `{glob}`: {reason}"),
                );
            } else if !files.iter().any(|file| glob::matches(glob, file)) {
                push(
                    Some(f.line),
                    format!(
                        "`**Reads:**` entry `{glob}` matches no tracked file; fix the path or remove it"
                    ),
                );
            }
        }
    }
    match fields.get("Recorded") {
        None => push(
            None,
            format!(
                "no `**Recorded:**` field; add `- **Recorded:** <YYYY-MM-DD>, against <commit>` in {FORMAT}"
            ),
        ),
        Some(f) if !is_recorded(f.value) => push(
            Some(f.line),
            format!(
                "`**Recorded:**` is `{}`, not `<YYYY-MM-DD>, against <commit>` (7 to 40 lowercase hex), optionally followed by `, from` and one backticked ref; correct it",
                f.value
            ),
        ),
        Some(f) => {
            if let Some(r) = recorded_ref(f.value).filter(|r| !is_safe_ref(r)) {
                push(
                    Some(f.line),
                    format!(
                        "`**Recorded:**` `from` ref `{r}` is not a plain ref (ASCII letters, digits, `.`, `_`, `/` and `-`, not starting with `-`); the main session passes it to `git fetch origin`, so correct it"
                    ),
                );
            }
        }
    }
    problems
}

/// The problems of one trial file at `path`, named `stem`, in the skill `skill`.
fn check_trial(
    path: &str,
    skill: &str,
    stem: &str,
    text: &str,
    files: &BTreeSet<String>,
) -> Vec<Problem> {
    let lines: Vec<&str> = text.lines().collect();
    let mut problems = Vec::new();
    let title = format!("# Trial: {stem}");
    if lines.first() != Some(&title.as_str()) {
        problems.push(Problem::new(
            path,
            Some(1),
            &format!(
                "the first line must be `{title}`, matching the file name; fix the heading or rename the file"
            ),
        ));
    }
    let doc = markdown::parse(text);
    let sections: Vec<&markdown::Heading> = doc.headings.iter().filter(|h| h.level == 2).collect();
    let header_end = sections.first().map_or(lines.len(), |h| h.line - 1);
    problems.extend(check_header(path, skill, &lines, header_end, files));

    let names: Vec<&str> = sections.iter().map(|h| h.text.trim()).collect();
    if names != SECTIONS {
        let found = if names.is_empty() {
            "none".to_string()
        } else {
            names
                .iter()
                .map(|n| format!("`{n}`"))
                .collect::<Vec<_>>()
                .join(", ")
        };
        problems.push(Problem::new(
            path,
            None,
            &format!(
                "the level-2 headings are {found}; they must be exactly `Brief`, `Fixture`, `Gaps`, in that order"
            ),
        ));
        return problems;
    }
    let (brief, fixture, gaps) = (sections[0].line, sections[1].line, sections[2].line);
    for (name, start, end) in [("Brief", brief, fixture), ("Fixture", fixture, gaps)] {
        // Lines `start + 1` to `end - 1`, 1-based, are the indices `start..end - 1`.
        if lines[start..end - 1].iter().all(|l| l.trim().is_empty()) {
            problems.push(Problem::new(
                path,
                Some(start),
                &format!("`## {name}` is empty; write it as in {FORMAT}"),
            ));
        }
    }
    problems.extend(check_gaps(path, gaps, &lines));
    problems
}

/// One gap bullet being read: its line, its ID as written, and its text with continuation lines
/// joined by a space.
struct Gap {
    line: usize,
    id: String,
    text: String,
}

/// What the last line of `## Gaps` that was not a continuation line was.
#[derive(PartialEq, Eq)]
enum Last {
    /// No line yet, or `None.`.
    Start,
    /// A gap bullet.
    Gap,
    /// A line that is neither.
    Bad,
}

/// Appends the continuation line `source` to the last of `gaps`.
fn append(gaps: &mut [Gap], source: &str) {
    if let Some(gap) = gaps.last_mut() {
        gap.text.push(' ');
        gap.text.push_str(source.trim());
    }
}

/// The problems of the `## Gaps` section, whose heading is on the 1-based line `heading`.
fn check_gaps(path: &str, heading: usize, lines: &[&str]) -> Vec<Problem> {
    let content: Vec<(usize, &str)> = lines
        .iter()
        .enumerate()
        .skip(heading)
        .filter(|(_, l)| !l.trim().is_empty())
        .map(|(i, l)| (i + 1, *l))
        .collect();
    let mut problems = Vec::new();
    if content.is_empty() {
        problems.push(Problem::new(
            path,
            Some(heading),
            "`## Gaps` is empty; write `None.`, or one `- **G1.**` bullet per gap",
        ));
        return problems;
    }
    if content.len() == 1 && content[0].1 == "None." {
        return problems;
    }
    let bad_line = "this line is not a `- **G<k>.**` bullet or a continuation indented two or more spaces; fix the bullet or its indentation";
    let mut seen: BTreeMap<&str, usize> = BTreeMap::new();
    let mut gaps: Vec<Gap> = Vec::new();
    // What the last line that is not a continuation was: a gap bullet takes continuation lines,
    // a line that is not a bullet absorbs its own without reporting them again.
    let mut last = Last::Start;
    for (line, source) in content {
        if source == "None." {
            problems.push(Problem::new(
                path,
                Some(line),
                "`None.` must be the only line of `## Gaps`; remove it, or remove the gaps",
            ));
            last = Last::Start;
            continue;
        }
        if let Some((id, rest)) = gap_id(source) {
            if id.starts_with('0') {
                problems.push(Problem::new(
                    path,
                    Some(line),
                    &format!(
                        "gap ID `G{id}` is zero or has a leading zero; number gaps from `G1`, without leading zeros"
                    ),
                ));
            } else if let Some(first) = seen.get(id) {
                problems.push(Problem::new(
                    path,
                    Some(line),
                    &format!(
                        "gap ID `G{id}` is used again (first on line {first}); give this gap the next unused number"
                    ),
                ));
            } else {
                seen.insert(id, line);
            }
            gaps.push(Gap {
                line,
                id: format!("G{id}"),
                text: rest.trim().to_string(),
            });
            last = Last::Gap;
            continue;
        }
        if source.starts_with("  ") && last != Last::Start {
            if last == Last::Gap {
                append(&mut gaps, source);
            }
            continue;
        }
        problems.push(Problem::new(path, Some(line), bad_line));
        // A continuation indented too little still belongs to its gap, so its fields are read.
        if last == Last::Gap && source.starts_with([' ', '\t']) {
            append(&mut gaps, source);
        } else {
            last = Last::Bad;
        }
    }
    for gap in &gaps {
        problems.extend(check_gap_fields(path, gap));
    }
    problems
}

/// The digits of `- **G<digits>.**` at the start of `source`, and the text after it.
fn gap_id(source: &str) -> Option<(&str, &str)> {
    let rest = source.strip_prefix("- **G")?;
    let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
    let (id, rest) = rest.split_at(digits);
    let rest = rest.strip_prefix(".**")?;
    (!id.is_empty()).then_some((id, rest))
}

/// The value of the last `marker` in `text`: the text after it up to the next ` · `, trimmed.
fn gap_field<'a>(text: &'a str, marker: &str) -> Option<&'a str> {
    let after = &text[text.rfind(marker)? + marker.len()..];
    let value = after.split_once(" · ").map_or(after, |(value, _)| value);
    Some(value.trim())
}

/// A gap's `*Found:*` and `*Closed:*` fields.
fn check_gap_fields(path: &str, gap: &Gap) -> Vec<Problem> {
    let mut problems = Vec::new();
    let id = &gap.id;
    if gap_field(&gap.text, "*Found:*").is_none_or(str::is_empty) {
        problems.push(Problem::new(
            path,
            Some(gap.line),
            &format!(
                "gap `{id}` has no `*Found:*` value; add `*Found:* <commit or chunk>` in {FORMAT}"
            ),
        ));
    }
    match gap_field(&gap.text, "*Closed:*") {
        None => problems.push(Problem::new(
            path,
            Some(gap.line),
            &format!("gap `{id}` has no `*Closed:*`; add `*Closed:* open`, or the fixing commit"),
        )),
        Some(value) if value != "open" && !is_commit(value) => problems.push(Problem::new(
            path,
            Some(gap.line),
            &format!(
                "gap `{id}`: `*Closed:*` is `{value}`, not `open` or a commit of 7 to 40 lowercase hex; correct it"
            ),
        )),
        Some(_) => {}
    }
    problems
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::check_docs::fixture;

    const ALPHA_PATH: &str = ".claude/skills/alpha/trials/first-run.md";
    const BETA_PATH: &str = ".claude/skills/beta/trials/quiet.md";

    /// Reads a list, a `from` ref, a fenced block whose lines look like a heading and a gap, a
    /// gap wrapped onto a continuation line, a quoted marker and a 40-character commit.
    const ALPHA: &str = "# Trial: first-run

- **Skill:** alpha · **Entry:** `next`, and `resume`
- **Recorded:** 2026-12-05, against 2224d28, from `pull/14/head`
- **Reads:** `docs/guide.md`, `docs/notes/*.md`

## Brief

Run `next` read-only.

## Fixture

```text
## not a heading
- **G1.** not a gap either
```

## Gaps

- **G1.** The skill guesses. *Found:* M0.2 review round 1
  · *Closed:* d54e8dd
- **G2.** Another guess, with `*Closed:*` quoted. *Found:* chunk 008 · *Closed:* open
- **G10.** A third. *Found:* chunk 008 · *Closed:* 0123456789abcdef0123456789abcdef01234567
";

    /// No `**Reads:**`, no `from`, and no gaps.
    const BETA: &str = "# Trial: quiet

- **Skill:** beta · **Entry:** `/beta`
- **Recorded:** 2026-11-27, against 5544987

## Brief

Run it.

## Fixture

State.

## Gaps

None.
";

    /// The accepting tree: two skills, each with one trial, and the files `ALPHA` reads.
    fn tree() -> Vec<(String, String)> {
        [
            (".claude/skills/alpha/SKILL.md", "# alpha\n"),
            (ALPHA_PATH, ALPHA),
            (".claude/skills/beta/SKILL.md", "# beta\n"),
            (BETA_PATH, BETA),
            ("docs/guide.md", "x\n"),
            ("docs/notes/a.md", "x\n"),
        ]
        .iter()
        .map(|(p, t)| ((*p).to_string(), (*t).to_string()))
        .collect()
    }

    /// `tree()` with `from` replaced by `to` in the file at `path`; `from` must occur there
    /// exactly once.
    fn tree_with(path: &str, from: &str, to: &str) -> Vec<(String, String)> {
        let mut entries = tree();
        let entry = entries.iter_mut().find(|(p, _)| p == path).expect(path);
        assert_eq!(entry.1.matches(from).count(), 1, "{from:?} in {path}");
        entry.1 = entry.1.replacen(from, to, 1);
        entries
    }

    fn run(entries: &[(String, String)]) -> Vec<String> {
        let borrowed: Vec<(&str, &str)> = entries
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        let (files, texts) = fixture(&borrowed);
        check(&files, &texts)
            .iter()
            .map(ToString::to_string)
            .collect()
    }

    /// `entries` with every text's line endings made CRLF (lesson xtask-2).
    fn crlf(entries: &[(String, String)]) -> Vec<(String, String)> {
        entries
            .iter()
            .map(|(p, t)| (p.clone(), t.replace('\n', "\r\n")))
            .collect()
    }

    /// Exactly one problem, starting with `at` and containing `fragment`, for `entries` and for
    /// their CRLF copy.
    fn expect_one(entries: &[(String, String)], at: &str, fragment: &str) {
        for entries in [entries.to_vec(), crlf(entries)] {
            let problems = run(&entries);
            assert_eq!(problems.len(), 1, "{problems:#?}");
            let p = &problems[0];
            assert!(p.starts_with(at), "{p:?} does not start with {at:?}");
            assert!(p.contains(fragment), "{p:?} does not contain {fragment:?}");
        }
    }

    #[test]
    fn a_well_formed_tree_reports_nothing() {
        assert_eq!(run(&tree()), Vec::<String>::new());
        assert_eq!(run(&crlf(&tree())), Vec::<String>::new());
    }

    #[test]
    fn files_outside_skill_trials_are_not_read() {
        let mut entries = tree();
        entries.push(("docs/trials/Not_A_Trial.txt".into(), String::new()));
        entries.push((".claude/agents/trials.md".into(), "# x\n".into()));
        assert_eq!(run(&entries), Vec::<String>::new());
    }

    // Case 1: a skill with no trial.

    #[test]
    fn a_skill_with_no_trial_is_reported() {
        let entries: Vec<_> = tree().into_iter().filter(|(p, _)| p != BETA_PATH).collect();
        expect_one(
            &entries,
            ".claude/skills/beta/SKILL.md: ",
            "skill `beta` has no trial",
        );
    }

    #[test]
    fn a_trial_in_a_subdirectory_does_not_count_for_its_skill() {
        let mut entries: Vec<_> = tree().into_iter().filter(|(p, _)| p != BETA_PATH).collect();
        entries.push((".claude/skills/beta/notes/quiet.md".into(), BETA.into()));
        expect_one(
            &entries,
            ".claude/skills/beta/SKILL.md: ",
            "skill `beta` has no trial",
        );
    }

    #[test]
    fn a_trial_in_a_subdirectory_of_trials_is_reported_and_does_not_count() {
        let mut entries: Vec<_> = tree().into_iter().filter(|(p, _)| p != BETA_PATH).collect();
        entries.push((
            ".claude/skills/beta/trials/sub/quiet.md".into(),
            BETA.into(),
        ));
        for entries in [entries.clone(), crlf(&entries)] {
            let problems = run(&entries);
            assert_eq!(problems.len(), 2, "{problems:#?}");
            assert!(
                problems.iter().any(|p| {
                    p.starts_with(".claude/skills/beta/trials/sub/quiet.md: ")
                        && p.contains("`sub/quiet` is not kebab case")
                }),
                "{problems:#?}"
            );
            assert!(
                problems.iter().any(|p| {
                    p.starts_with(".claude/skills/beta/SKILL.md: ")
                        && p.contains("skill `beta` has no trial")
                }),
                "{problems:#?}"
            );
        }
    }

    // Case 2: a file in `trials/` that is not a kebab-case `.md`, or not in a skill.

    #[test]
    fn a_trial_file_that_is_not_markdown_is_reported() {
        let mut entries = tree();
        entries.push((
            ".claude/skills/alpha/trials/notes.txt".into(),
            String::new(),
        ));
        expect_one(
            &entries,
            ".claude/skills/alpha/trials/notes.txt: ",
            "not a `.md` file",
        );
    }

    #[test]
    fn a_trial_name_that_is_not_kebab_case_is_reported() {
        let mut entries = tree_with(BETA_PATH, "# Trial: quiet", "# Trial: Quiet_Run");
        entries.iter_mut().find(|(p, _)| p == BETA_PATH).unwrap().0 =
            ".claude/skills/beta/trials/Quiet_Run.md".into();
        expect_one(
            &entries,
            ".claude/skills/beta/trials/Quiet_Run.md: ",
            "`Quiet_Run` is not kebab case",
        );
    }

    #[test]
    fn a_trials_directory_outside_a_skill_is_reported() {
        let mut entries = tree();
        entries.push((
            ".claude/skills/gamma/trials/orphan.md".into(),
            BETA.replace("quiet", "orphan").replace("beta", "gamma"),
        ));
        expect_one(
            &entries,
            ".claude/skills/gamma/trials/orphan.md: ",
            "has no `SKILL.md`",
        );
    }

    // Case 3: the first line.

    #[test]
    fn a_first_line_that_does_not_name_the_file_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "# Trial: quiet", "# Trial: quiet-run"),
            &format!("{BETA_PATH}:1: "),
            "`# Trial: quiet`",
        );
    }

    #[test]
    fn a_first_line_that_is_not_a_trial_heading_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "# Trial: quiet\n", "Trial: quiet\n"),
            &format!("{BETA_PATH}:1: "),
            "`# Trial: quiet`",
        );
    }

    // Case 4: `**Skill:**` and `**Entry:**`.

    #[test]
    fn a_missing_skill_field_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "**Skill:** beta · ", ""),
            &format!("{BETA_PATH}: "),
            "no `**Skill:**` field",
        );
    }

    #[test]
    fn a_skill_field_naming_another_skill_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "**Skill:** alpha", "**Skill:** alphas"),
            &format!("{ALPHA_PATH}:3: "),
            "`**Skill:**` is `alphas`",
        );
    }

    #[test]
    fn a_missing_entry_field_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, " · **Entry:** `/beta`", ""),
            &format!("{BETA_PATH}: "),
            "`**Entry:**`",
        );
    }

    #[test]
    fn an_empty_entry_field_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "**Entry:** `/beta`", "**Entry:**  "),
            &format!("{BETA_PATH}:3: "),
            "`**Entry:**`",
        );
    }

    // Case 5: `**Reads:**`.

    #[test]
    fn an_empty_reads_field_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "`docs/guide.md`, `docs/notes/*.md`", ""),
            &format!("{ALPHA_PATH}:5: "),
            "`**Reads:**` is empty",
        );
    }

    #[test]
    fn a_reads_entry_without_backticks_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "`docs/guide.md`,", "docs/guide.md,"),
            &format!("{ALPHA_PATH}:5: "),
            "not one backticked path or glob",
        );
    }

    #[test]
    fn a_reads_entry_with_two_paths_in_one_span_is_reported() {
        expect_one(
            &tree_with(
                ALPHA_PATH,
                "`docs/guide.md`, `docs/notes/*.md`",
                "`docs/guide.md docs/notes/*.md`",
            ),
            &format!("{ALPHA_PATH}:5: "),
            "not one backticked path or glob",
        );
    }

    #[test]
    fn a_reads_glob_that_matches_nothing_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "`docs/notes/*.md`", "`docs/missing/*.md`"),
            &format!("{ALPHA_PATH}:5: "),
            "`docs/missing/*.md` matches no tracked file",
        );
    }

    #[test]
    fn a_reads_glob_outside_the_supported_subset_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "`docs/notes/*.md`", "`docs/{guide,notes}.md`"),
            &format!("{ALPHA_PATH}:5: "),
            "braces are not supported",
        );
    }

    // Case 6: `**Recorded:**`.

    #[test]
    fn a_missing_recorded_field_is_reported() {
        expect_one(
            &tree_with(
                BETA_PATH,
                "- **Recorded:** 2026-11-27, against 5544987\n",
                "",
            ),
            &format!("{BETA_PATH}: "),
            "no `**Recorded:**` field",
        );
    }

    #[test]
    fn a_six_character_commit_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "against 5544987", "against 554498"),
            &format!("{BETA_PATH}:4: "),
            "`**Recorded:**` is `2026-11-27, against 554498`",
        );
    }

    #[test]
    fn an_uppercase_commit_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "against 5544987", "against 5544ABC"),
            &format!("{BETA_PATH}:4: "),
            "`**Recorded:**` is",
        );
    }

    #[test]
    fn a_recorded_date_that_is_not_iso_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "2026-11-27, against", "27-11-2026, against"),
            &format!("{BETA_PATH}:4: "),
            "`**Recorded:**` is",
        );
    }

    #[test]
    fn a_from_ref_without_backticks_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "from `pull/14/head`", "from pull/14/head"),
            &format!("{ALPHA_PATH}:4: "),
            "`**Recorded:**` is",
        );
    }

    // The main session runs `git fetch origin <ref>` with the `from` ref, so a ref the code-span
    // parse accepts but a shell or `git` would read as more than a ref is reported.

    #[test]
    fn a_from_ref_with_a_semicolon_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "from `pull/14/head`", "from `pull/14/head;id`"),
            &format!("{ALPHA_PATH}:4: "),
            "`from` ref `pull/14/head;id`",
        );
    }

    #[test]
    fn a_from_ref_starting_with_a_dash_is_reported() {
        expect_one(
            // Every character is allowed, so only the leading `-` is wrong.
            &tree_with(ALPHA_PATH, "from `pull/14/head`", "from `--all`"),
            &format!("{ALPHA_PATH}:4: "),
            "`from` ref `--all`",
        );
    }

    #[test]
    fn a_from_ref_with_a_dollar_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "from `pull/14/head`", "from `a${IFS}b`"),
            &format!("{ALPHA_PATH}:4: "),
            "`from` ref `a${IFS}b`",
        );
    }

    #[test]
    fn from_refs_of_letters_digits_dots_slashes_and_dashes_pass() {
        for to in [
            "from `pull/14/head`",
            "from `refs/heads/x`",
            "from `chunk/39-foo_bar.v2`",
        ] {
            let entries = tree_with(ALPHA_PATH, "from `pull/14/head`", to);
            assert_eq!(run(&entries), Vec::<String>::new(), "{to}");
            assert_eq!(run(&crlf(&entries)), Vec::<String>::new(), "{to}");
        }
    }

    // Case 7: the level-2 headings and the Brief and Fixture sections.

    #[test]
    fn headings_out_of_order_are_reported() {
        expect_one(
            &tree_with(
                BETA_PATH,
                "## Brief\n\nRun it.\n\n## Fixture\n\nState.\n",
                "## Fixture\n\nState.\n\n## Brief\n\nRun it.\n",
            ),
            &format!("{BETA_PATH}: "),
            "`Fixture`, `Brief`, `Gaps`",
        );
    }

    #[test]
    fn an_extra_level_two_heading_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "## Gaps", "## Notes\n\nx\n\n## Gaps"),
            &format!("{BETA_PATH}: "),
            "`Brief`, `Fixture`, `Notes`, `Gaps`",
        );
    }

    #[test]
    fn an_empty_brief_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "Run it.\n", "\n"),
            &format!("{BETA_PATH}:6: "),
            "`## Brief` is empty",
        );
    }

    #[test]
    fn an_empty_fixture_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "State.\n", ""),
            &format!("{BETA_PATH}:10: "),
            "`## Fixture` is empty",
        );
    }

    // Case 8: the Gaps section.

    #[test]
    fn an_empty_gaps_section_is_reported() {
        expect_one(
            &tree_with(BETA_PATH, "None.\n", ""),
            &format!("{BETA_PATH}:14: "),
            "`## Gaps` is empty",
        );
    }

    #[test]
    fn none_beside_a_gap_is_reported() {
        expect_one(
            &tree_with(
                BETA_PATH,
                "None.\n",
                "None.\n- **G1.** x. *Found:* y · *Closed:* open\n",
            ),
            &format!("{BETA_PATH}:16: "),
            "`None.` must be the only line",
        );
    }

    #[test]
    fn a_gap_id_with_a_leading_zero_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "- **G10.**", "- **G01.**"),
            &format!("{ALPHA_PATH}:23: "),
            "`G01`",
        );
    }

    #[test]
    fn a_gap_id_of_zero_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "- **G10.**", "- **G0.**"),
            &format!("{ALPHA_PATH}:23: "),
            "`G0`",
        );
    }

    #[test]
    fn a_bullet_that_is_not_a_gap_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "- **G10.**", "- **Gap 10.**"),
            &format!("{ALPHA_PATH}:23: "),
            "not a `- **G<k>.**` bullet",
        );
    }

    #[test]
    fn a_continuation_indented_one_space_is_reported() {
        expect_one(
            &tree_with(
                ALPHA_PATH,
                "\n  · *Closed:* d54e8dd",
                "\n · *Closed:* d54e8dd",
            ),
            &format!("{ALPHA_PATH}:21: "),
            "not a `- **G<k>.**` bullet",
        );
    }

    #[test]
    fn a_closed_value_that_is_not_open_or_a_commit_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "*Closed:* d54e8dd", "*Closed:* fixed"),
            &format!("{ALPHA_PATH}:20: "),
            "`*Closed:*` is `fixed`",
        );
    }

    #[test]
    fn a_six_character_closing_commit_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "*Closed:* d54e8dd", "*Closed:* d54e8d"),
            &format!("{ALPHA_PATH}:20: "),
            "`*Closed:*` is `d54e8d`",
        );
    }

    #[test]
    fn a_missing_closed_marker_is_reported() {
        expect_one(
            &tree_with(
                ALPHA_PATH,
                " · *Closed:* 0123456789abcdef0123456789abcdef01234567",
                "",
            ),
            &format!("{ALPHA_PATH}:23: "),
            "`*Closed:*`",
        );
    }

    #[test]
    fn an_empty_found_value_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "*Found:* M0.2 review round 1", "*Found:*"),
            &format!("{ALPHA_PATH}:20: "),
            "no `*Found:*` value",
        );
    }

    #[test]
    fn a_repeated_gap_id_is_reported() {
        expect_one(
            &tree_with(ALPHA_PATH, "- **G10.**", "- **G2.**"),
            &format!("{ALPHA_PATH}:23: "),
            "`G2` is used again",
        );
    }

    #[test]
    fn reads_lists_the_globs_of_the_reads_field() {
        assert_eq!(reads(ALPHA), ["docs/guide.md", "docs/notes/*.md"]);
    }

    #[test]
    fn reads_is_empty_without_the_field_and_ignores_the_body() {
        assert_eq!(reads(BETA), Vec::<String>::new());
        let text = "# Trial: x\n\n- **Skill:** a · **Entry:** e\n\n## Brief\n\n- **Reads:** `docs/late.md`\n";
        assert_eq!(reads(text), Vec::<String>::new());
    }

    #[test]
    fn recorded_from_gives_the_ref_when_present() {
        assert_eq!(recorded_from(ALPHA).as_deref(), Some("pull/14/head"));
        assert_eq!(recorded_from(BETA), None);
    }

    #[test]
    fn is_safe_ref_is_reachable_and_rejects_options() {
        assert!(is_safe_ref("pull/14/head"));
        assert!(!is_safe_ref("-x"));
        assert!(!is_safe_ref("a b"));
    }
}
