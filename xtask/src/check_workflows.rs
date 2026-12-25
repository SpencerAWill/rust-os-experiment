//! `check-workflows`: guard rails for `.github/workflows/*.yml` (supply-chain and token hygiene).
//!
//! The rules, which keep a public repository's CI from being a way in:
//!
//! 1. Every `uses:` of a third-party action is pinned to a full 40-character commit hash, so a
//!    moved or hijacked tag cannot change what runs. Local actions (`./...`) are exempt, and a
//!    `docker://` image must carry a `sha256` digest.
//! 2. The workflow declares top-level `permissions:`, so the token never falls back to the
//!    repository default.
//! 3. Every `actions/checkout` sets `persist-credentials: false`.
//! 4. No workflow uses the `pull_request_target` trigger, which runs with secrets on code from
//!    forks.
//! 5. A top-level `permissions:` block grants no `write` scope, and no block is `write-all`. A
//!    job may grant a `write` scope only if `(file name, job id, scope)` is in
//!    [`WRITE_ALLOWLIST`], with a reason.
//! 6. In `ci.yml` only, the job `ci-pass` has a job-level `if: always()`, no `name:`, and a
//!    `needs` listing every other job of the file and no name that is no job
//!    ([`aggregate_findings`]).
//!
//! 7. A `run:` step that pipes into `tee` sets `shell: bash`. GitHub's default shell, `bash -e {0}`,
//!    has no `pipefail`, so the pipeline's status is `tee`'s and a failure of the command before
//!    the pipe is lost ([`pipe_findings`]). The step's own `shell:` must be plain `bash`, or a
//!    `bash` command line made only of the allowed tokens, ending in `{0}`: `--noprofile`,
//!    `--norc`, a group of `-` and the letters `e`, `u`, `x` (`-e`, `-eu`), and at least one such
//!    group plus `o` (`-o`, `-eo`, `-xeo`) directly followed by `pipefail`. Anything else (a `+`
//!    group, `-n`, `-c`, another program, tokens after `{0}`) is flagged: use plain `shell: bash`.
//!    The pipe
//!    is matched on the raw line (`|tee`, `| tee`, `|& tee`, a tab, `| sudo tee`, `| sudo -E tee`,
//!    `| /usr/bin/tee`, and a `|` at a line's end with `tee` at the start of the next); the word
//!    after the pipe, cut at the first character that is not alphanumeric, `.`, `_`, `-` or `/`,
//!    must have the basename `tee` exactly (`./tee.sh` does not count; `tee>log` and `tee"` do), a `|` next
//!    to another is `||` and no pipe, the block marker on the `run:` line (`run: |`) is no pipe,
//!    and a line starting with `#` is a comment. Not caught (limits): a wrapper before `tee` such
//!    as `stdbuf -oL tee`, `sudo -u user tee`, and `tee` reached through a variable or a function.
//!    A workflow-level or job-level `defaults: run: shell: bash` does not count: the step must set
//!    `shell:` itself, and defaults are not interpreted.
//!
//! The check reads the text line by line (there is no YAML parser in `xtask`), which is enough
//! for the plain block-style workflows this repository uses.

use std::fs;
use std::path::{Path, PathBuf};

/// One violation, with the file and 1-based line it was found on.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Finding {
    pub(crate) file: String,
    pub(crate) line: usize,
    pub(crate) message: String,
}

/// Where workflows live.
const WORKFLOW_DIR: &str = ".github/workflows";

/// The `(workflow file name, job id, scope)` triples that may hold a `write` token scope.
///
/// Each entry is a job-level grant that needs a reason, written in a comment above it. A
/// top-level grant and `write-all` are never allowed, so they have no entry here.
const WRITE_ALLOWLIST: &[(&str, &str, &str)] = &[
    // Uploads the CodeQL results to code scanning.
    ("codeql.yml", "analyze", "security-events"),
    // Uploads the Scorecard results to code scanning.
    ("scorecard.yml", "analysis", "security-events"),
    // Opens, updates and closes the nightly's tracking issue.
    ("nightly.yml", "report", "issues"),
];

/// The part of `line` before a YAML comment (a `#` at the start or after whitespace).
fn strip_comment(line: &str) -> &str {
    let mut previous_is_space = true;
    for (index, c) in line.char_indices() {
        if c == '#' && previous_is_space {
            return &line[..index];
        }
        previous_is_space = c.is_whitespace();
    }
    line
}

/// The final path component of `file`, on either separator.
fn file_name_of(file: &str) -> &str {
    file.rsplit(['/', '\\']).next().unwrap_or(file)
}

fn indent(line: &str) -> usize {
    line.len() - line.trim_start().len()
}

/// The value of a step's `uses:` key, if this line is one (`- uses: x` or `uses: x`).
fn uses_value(trimmed: &str) -> Option<&str> {
    let body = trimmed.strip_prefix("- ").unwrap_or(trimmed).trim_start();
    let value = body.strip_prefix("uses:")?.trim();
    Some(value.trim_matches(|c| c == '"' || c == '\''))
}

fn is_lowercase_hex(text: &str, length: usize) -> bool {
    text.len() == length
        && text
            .chars()
            .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c))
}

/// Why `value` (a `uses:` reference) is not pinned, or `None` if it is.
fn pin_problem(value: &str) -> Option<String> {
    if value.starts_with("./") {
        return None; // a local action lives in this repository
    }
    if let Some(image) = value.strip_prefix("docker://") {
        let pinned = image
            .split_once("@sha256:")
            .is_some_and(|(_, digest)| is_lowercase_hex(digest, 64));
        return (!pinned)
            .then(|| format!("`{value}` is a container image without a `@sha256:` digest"));
    }
    let pinned = value
        .split_once('@')
        .is_some_and(|(_, reference)| is_lowercase_hex(reference, 40));
    (!pinned).then(|| {
        format!("`{value}` is not pinned to a full 40-character commit hash (use `owner/repo@<hash> # vX.Y.Z`)")
    })
}

/// Whether the step containing line `uses_index` sets `persist-credentials: false`.
fn disables_persisted_credentials(lines: &[&str], uses_index: usize) -> bool {
    let first = strip_comment(lines[uses_index]);
    let key_col = indent(first)
        + if first.trim_start().starts_with("- ") {
            2
        } else {
            0
        };
    let dash_col = key_col.saturating_sub(2);
    let mut start = uses_index;
    while !strip_comment(lines[start]).trim_start().starts_with("- ")
        || indent(strip_comment(lines[start])) != dash_col
    {
        if start == 0 {
            break;
        }
        start -= 1;
    }
    let mut end = uses_index + 1;
    while end < lines.len() {
        let code = strip_comment(lines[end]);
        if !code.trim().is_empty() && indent(code) < key_col {
            break;
        }
        end += 1;
    }
    lines[start..end].iter().any(|line| {
        strip_comment(line)
            .trim()
            .strip_prefix("persist-credentials:")
            .is_some_and(|value| value.trim() == "false")
    })
}

/// `text` without one pair of surrounding YAML quotes.
fn unquote(text: &str) -> &str {
    let text = text.trim();
    text.strip_prefix('"')
        .and_then(|t| t.strip_suffix('"'))
        .or_else(|| text.strip_prefix('\'').and_then(|t| t.strip_suffix('\'')))
        .unwrap_or(text)
}

/// The `scope: value` pairs of an inline `permissions:` value (`{ a: read, b: write }`).
fn inline_pairs(value: &str) -> Vec<(&str, &str)> {
    value
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}')
        .split(',')
        .filter_map(|pair| pair.split_once(':'))
        .map(|(scope, access)| (scope.trim(), access.trim()))
        .collect()
}

/// Where a `permissions:` block sits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Level {
    Top,
    Job,
}

/// Checks the text of one workflow file. `file` labels findings and is matched, by its final path
/// component, against `allowlist` (see [`WRITE_ALLOWLIST`]).
pub(crate) fn scan_workflow(
    file: &str,
    text: &str,
    allowlist: &[(&str, &str, &str)],
) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let file_name = file_name_of(file);
    let mut findings = Vec::new();
    let mut add = |line: usize, message: String| {
        findings.push(Finding {
            file: file.to_string(),
            line,
            message,
        });
    };
    let mut has_top_level_permissions = false;
    let mut in_jobs = false;
    let mut job = String::new();
    // The `permissions:` block being read: its level and the indent of its key.
    let mut block: Option<(Level, usize)> = None;
    for (index, raw) in lines.iter().enumerate() {
        let code = strip_comment(raw);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        let line = index + 1;
        let depth = indent(code);
        if block.is_some_and(|(_, key_indent)| depth <= key_indent) {
            block = None;
        }
        if depth == 0 {
            in_jobs = trimmed == "jobs:";
            job.clear();
        } else if in_jobs && depth == 2 {
            job = unquote(trimmed.split(':').next().unwrap_or("")).to_string();
        }
        let level = match depth {
            0 => Some(Level::Top),
            4 if in_jobs && !job.is_empty() => Some(Level::Job),
            _ => None,
        };
        if let (Some(level), Some(value)) = (level, trimmed.strip_prefix("permissions:")) {
            if level == Level::Top {
                has_top_level_permissions = true;
            }
            let value = value.trim();
            if value.is_empty() {
                block = Some((level, depth));
            } else if value == "write-all" {
                add(line, write_all_message(level, &job));
            } else if value.starts_with('{') {
                for (scope, access) in inline_pairs(value) {
                    if let Some(message) =
                        write_problem(level, &job, file_name, scope, access, allowlist)
                    {
                        add(line, message);
                    }
                }
            }
        } else if let Some((level, _)) = block
            && let Some((scope, access)) = trimmed.split_once(':')
            && let Some(message) = write_problem(
                level,
                &job,
                file_name,
                scope.trim(),
                access.trim(),
                allowlist,
            )
        {
            add(line, message);
        }
        if trimmed.contains("pull_request_target") {
            add(
                line,
                "the `pull_request_target` trigger runs with secrets on code from forks; use `pull_request`".to_string(),
            );
        }
        let Some(value) = uses_value(trimmed) else {
            continue;
        };
        if let Some(problem) = pin_problem(value) {
            add(line, problem);
        }
        if value.starts_with("actions/checkout@") && !disables_persisted_credentials(&lines, index)
        {
            add(
                line,
                "`actions/checkout` must set `persist-credentials: false` so the token is not left in git config".to_string(),
            );
        }
    }
    if !has_top_level_permissions {
        add(
            1,
            "no top-level `permissions:` block, so jobs get the repository's default token permissions (add `permissions: contents: read`)".to_string(),
        );
    }
    findings.sort_by_key(|f| f.line);
    findings
}

fn write_all_message(level: Level, job: &str) -> String {
    match level {
        Level::Top => "top-level `permissions: write-all` gives every job a write token; grant read scopes only".to_string(),
        Level::Job => format!("job `{job}` sets `permissions: write-all`, which is never allowed; list the scopes it needs"),
    }
}

/// Why granting `scope` the `access` level is not allowed here, or `None` if it is.
fn write_problem(
    level: Level,
    job: &str,
    file_name: &str,
    scope: &str,
    access: &str,
    allowlist: &[(&str, &str, &str)],
) -> Option<String> {
    if unquote(access) != "write" {
        return None;
    }
    match level {
        Level::Top => Some(format!(
            "top-level `permissions:` grants `{scope}: write` to every job; move it to the one job that needs it"
        )),
        Level::Job if allowlist.contains(&(file_name, job, scope)) => None,
        Level::Job => Some(format!(
            "job `{job}` grants `{scope}: write`; if that is intended, add (\"{file_name}\", \"{job}\", \"{scope}\") to `WRITE_ALLOWLIST` in xtask/src/check_workflows.rs with a reason"
        )),
    }
}

/// The workflow file whose jobs the aggregate job must cover, and that job's id.
const AGGREGATE_FILE: &str = "ci.yml";
const AGGREGATE_JOB: &str = "ci-pass";

/// What was read of the `needs` key of the aggregate job.
enum Needs {
    /// No `needs` key.
    Absent,
    /// A flow list spread over several lines, or an empty or odd value.
    Unreadable(usize),
    /// The names listed, with the line of the key.
    Names(usize, Vec<String>),
}

/// Reads the `needs` value starting on line `*index` (a block list consumes the lines after it).
fn read_needs(lines: &[&str], index: &mut usize, value: &str) -> Needs {
    let line = *index + 1;
    if value.is_empty() {
        let mut names = Vec::new();
        let mut item_indent = None;
        let mut ragged = false;
        while let Some(next) = lines.get(*index + 1) {
            let item = strip_comment(next);
            if item.trim().is_empty() {
                *index += 1;
            } else if indent(item) >= 4
                && let Some(name) = item.trim().strip_prefix("- ")
            {
                // YAML needs every item of one list at the same indent.
                if *item_indent.get_or_insert(indent(item)) != indent(item) {
                    ragged = true;
                }
                names.push(unquote(name).to_string());
                *index += 1;
            } else {
                break;
            }
        }
        if names.is_empty() || ragged {
            Needs::Unreadable(line)
        } else {
            Needs::Names(line, names)
        }
    } else if let Some(inner) = value.strip_prefix('[') {
        match inner.strip_suffix(']') {
            Some(inner) => Needs::Names(
                line,
                inner
                    .split(',')
                    .map(|n| unquote(n).to_string())
                    .filter(|n| !n.is_empty())
                    .collect(),
            ),
            None => Needs::Unreadable(line),
        }
    } else if value.starts_with('{') {
        Needs::Unreadable(line)
    } else {
        Needs::Names(line, vec![unquote(value).to_string()])
    }
}

/// The jobs of a workflow: `(id, index of its line)`, read from `jobs:` at depth 0.
fn read_jobs(lines: &[&str]) -> Vec<(String, usize)> {
    let mut jobs = Vec::new();
    let mut in_jobs = false;
    for (index, raw) in lines.iter().enumerate() {
        let code = strip_comment(raw);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            continue;
        }
        let depth = indent(code);
        if depth == 0 {
            in_jobs = trimmed == "jobs:";
        } else if in_jobs && depth == 2 {
            let id = unquote(trimmed.split(':').next().unwrap_or(""));
            jobs.push((id.to_string(), index));
        }
    }
    jobs
}

/// Cases 3 and 4 of the aggregate rule: the jobs against what `needs` lists.
fn needs_findings(
    file_name: &str,
    jobs: &[(String, usize)],
    job_line: usize,
    needs: &Needs,
    add: &mut impl FnMut(usize, String),
) {
    let others = jobs.iter().filter(|(id, _)| id != AGGREGATE_JOB);
    match needs {
        Needs::Absent => {
            add(
                job_line,
                format!("job `{AGGREGATE_JOB}` has no `needs:` key; it must list every other job"),
            );
            for (id, at) in others {
                add(
                    at + 1,
                    format!("job `{id}` is not in the `needs` of `{AGGREGATE_JOB}` (it has none)"),
                );
            }
        }
        Needs::Unreadable(line) => add(
            *line,
            format!(
                "cannot read the `needs` of job `{AGGREGATE_JOB}`; write it as one line `[a, b]`, a block list or a single name"
            ),
        ),
        Needs::Names(line, names) => {
            for (id, at) in others {
                if !names.contains(id) {
                    add(
                        at + 1,
                        format!(
                            "job `{id}` is not in the `needs` of `{AGGREGATE_JOB}`; a failure in it would not fail the required check"
                        ),
                    );
                }
            }
            for name in names {
                if !jobs.iter().any(|(id, _)| id == name) {
                    add(
                        *line,
                        format!(
                            "`needs` of job `{AGGREGATE_JOB}` names `{name}`, which is no job of `{file_name}`"
                        ),
                    );
                }
            }
        }
    }
}

/// The aggregate rules (rule 6) for one workflow file: for `ci.yml` only, the job `ci-pass`
/// exists, has a job-level `if: always()` and no `name:`, and its `needs` is exactly the other
/// jobs of the file. Reads the text line by line, as the other rules do.
pub(crate) fn aggregate_findings(file: &str, text: &str) -> Vec<Finding> {
    let file_name = file_name_of(file);
    if file_name != AGGREGATE_FILE {
        return Vec::new();
    }
    let lines: Vec<&str> = text.lines().collect();
    let jobs = read_jobs(&lines);
    let mut findings = Vec::new();
    let mut add = |line: usize, message: String| {
        findings.push(Finding {
            file: file.to_string(),
            line,
            message,
        });
    };
    let Some(&(_, start)) = jobs.iter().find(|(id, _)| id == AGGREGATE_JOB) else {
        add(
            1,
            format!(
                "`{file_name}` has no job `{AGGREGATE_JOB}`, the one required check that aggregates its jobs"
            ),
        );
        return findings;
    };
    let job_line = start + 1;
    let mut has_always = false;
    let mut needs = Needs::Absent;
    let mut index = start + 1;
    while index < lines.len() {
        let code = strip_comment(lines[index]);
        let trimmed = code.trim();
        if trimmed.is_empty() {
            index += 1;
            continue;
        }
        let depth = indent(code);
        if depth <= 2 {
            break;
        }
        if depth == 4 {
            if let Some(value) = trimmed.strip_prefix("if:") {
                has_always |= value.trim() == "always()";
            } else if trimmed.starts_with("name:") {
                add(
                    index + 1,
                    format!(
                        "job `{AGGREGATE_JOB}` has a `name:` key; the required check is its displayed name, so renaming it leaves the required check never reporting"
                    ),
                );
            } else if let Some(value) = trimmed.strip_prefix("needs:") {
                needs = read_needs(&lines, &mut index, value.trim());
            }
        }
        index += 1;
    }
    if !has_always {
        add(
            job_line,
            format!(
                "job `{AGGREGATE_JOB}` has no job-level `if: always()`; without it the job is skipped when a needed job fails, and a skipped required check counts as passing"
            ),
        );
    }
    needs_findings(file_name, &jobs, job_line, &needs, &mut add);
    findings.sort_by_key(|f| f.line);
    findings
}

/// Whether `line` has a `|` or `|&` followed by `tee`, `sudo tee`, `sudo -E tee` (dash options) or
/// `tee` by a path such as `/usr/bin/tee` (any spacing, a tab too).
fn pipes_into_tee(line: &str) -> bool {
    let bytes = line.as_bytes();
    line.match_indices('|').any(|(at, _)| {
        // A `|` next to another is `||`, not a pipe.
        if at > 0 && bytes[at - 1] == b'|' || bytes.get(at + 1) == Some(&b'|') {
            return false;
        }
        let rest = line[at + 1..].strip_prefix('&').unwrap_or(&line[at + 1..]);
        let mut rest = rest.trim_start();
        if let Some(after) = rest.strip_prefix("sudo")
            && after.starts_with(char::is_whitespace)
        {
            rest = after.trim_start();
            while rest.starts_with('-') {
                rest = rest
                    .split_once(char::is_whitespace)
                    .map_or("", |(_, r)| r.trim_start());
            }
        }
        // The word ends at the first character that is no name or path character.
        let end = rest
            .find(|c: char| !(c.is_ascii_alphanumeric() || matches!(c, '.' | '_' | '-' | '/')))
            .unwrap_or(rest.len());
        rest[..end].rsplit('/').next() == Some("tee")
    })
}

/// Whether `line` ends in a pipe (`|` or `|&`, with an optional `\` after it), so the next line
/// continues the pipeline. `||` does not count.
fn ends_with_pipe(line: &str) -> bool {
    let line = line.trim_end();
    let line = line.strip_suffix('\\').unwrap_or(line).trim_end();
    let line = line.strip_suffix('&').unwrap_or(line);
    line.ends_with('|') && !line.ends_with("||")
}

/// Whether a `run:` value is only a YAML block marker (`|`, `>`, with `-`, `+` or a digit).
fn is_block_marker(value: &str) -> bool {
    let mut chars = value.trim().chars();
    matches!(chars.next(), Some('|' | '>'))
        && chars.all(|c| c == '-' || c == '+' || c.is_ascii_digit())
}

/// Whether a `shell:` value gives the step `pipefail`, by a closed allowlist: exactly `bash`, or
/// `bash`, then only `--noprofile`, `--norc`, a `-` group of `e`, `u`, `x` letters, or such a
/// group plus `o` followed by `pipefail`, then `{0}` last, with at least one `o pipefail` pair.
fn shell_has_pipefail(value: &str) -> bool {
    if value == "bash" {
        return true;
    }
    let tokens: Vec<&str> = value.split_whitespace().collect();
    let [first, middle @ .., last] = tokens.as_slice() else {
        return false;
    };
    if *first != "bash" || *last != "{0}" {
        return false;
    }
    let letters = |l: &str| l.chars().all(|c| matches!(c, 'e' | 'u' | 'x'));
    let mut on = false;
    let mut index = 0;
    while index < middle.len() {
        let token = middle[index];
        index += 1;
        if token == "--noprofile" || token == "--norc" {
            continue;
        }
        let Some(rest) = token.strip_prefix('-') else {
            return false;
        };
        if let Some(l) = rest.strip_suffix('o') {
            if !letters(l) || middle.get(index) != Some(&"pipefail") {
                return false;
            }
            index += 1;
            on = true;
        } else if rest.is_empty() || !letters(rest) {
            return false;
        }
    }
    on
}

/// Rule 7: a `run:` step that pipes into `tee` must set `shell: bash`, which adds `pipefail`.
pub(crate) fn pipe_findings(file: &str, text: &str) -> Vec<Finding> {
    let lines: Vec<&str> = text.lines().collect();
    let mut findings = Vec::new();
    let mut index = 0;
    while index < lines.len() {
        let code = strip_comment(lines[index]);
        let Some(first) = code.trim().strip_prefix("- ") else {
            index += 1;
            continue;
        };
        let dash = indent(code);
        let mut end = index + 1;
        while end < lines.len() {
            let next = strip_comment(lines[end]);
            if !next.trim().is_empty() && indent(next) <= dash {
                break;
            }
            end += 1;
        }
        let mut run_line = None;
        let mut has_shell = false;
        let mut pipes = false;
        let mut pending = false;
        for (at, raw) in lines.iter().enumerate().take(end).skip(index) {
            let code = strip_comment(raw);
            let key = if at == index { first } else { code.trim() };
            let is_key = at == index || indent(code) == dash + 2;
            if is_key && key.starts_with("run:") {
                run_line = Some(at + 1);
            }
            if let Some(value) = key.strip_prefix("shell:").filter(|_| is_key) {
                let value = unquote(value.trim());
                has_shell = shell_has_pipefail(value);
            }
            // Run values are read raw: a `#` inside them may sit in a quoted string.
            let raw_trimmed = raw.trim_start();
            let marker_only =
                run_line == Some(at + 1) && key.strip_prefix("run:").is_some_and(is_block_marker);
            if run_line.is_some_and(|r| at + 1 >= r)
                && !marker_only
                && !raw_trimmed.starts_with('#')
            {
                pipes |= pipes_into_tee(raw_trimmed)
                    || (pending && pipes_into_tee(&format!("| {raw_trimmed}")));
                if !raw_trimmed.is_empty() {
                    pending = ends_with_pipe(raw_trimmed);
                }
            }
        }
        if let (Some(line), true, false) = (run_line, pipes, has_shell) {
            findings.push(Finding {
                file: file.to_string(),
                line,
                message: "a `run:` step that pipes into `tee` needs `shell: bash`; the default shell has no `pipefail`, so a failure before the pipe is lost".to_string(),
            });
        }
        index = end.max(index + 1);
    }
    findings
}

/// Checks every workflow in `.github/workflows` and prints the findings.
pub(crate) fn run() -> Result<(), String> {
    run_in(&crate::metrics::repository_root()?)
}

/// Checks the workflows under `root`; findings name each file as `.github/workflows/<name>`.
fn run_in(root: &Path) -> Result<(), String> {
    let entries =
        fs::read_dir(root.join(WORKFLOW_DIR)).map_err(|e| format!("{WORKFLOW_DIR}: {e}"))?;
    let mut files: Vec<PathBuf> = entries
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "yml" || e == "yaml"))
        .collect();
    files.sort();
    let mut failures = Vec::new();
    for path in &files {
        let text = fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let shown = path
            .strip_prefix(root)
            .unwrap_or(path)
            .display()
            .to_string();
        let found = scan_workflow(&shown, &text, WRITE_ALLOWLIST)
            .into_iter()
            .chain(aggregate_findings(&shown, &text))
            .chain(pipe_findings(&shown, &text));
        for f in found {
            failures.push(format!("{}:{}: {}", f.file, f.line, f.message));
        }
    }
    if failures.is_empty() {
        println!("check-workflows: ok ({} files)", files.len());
        Ok(())
    } else {
        Err(failures.join("\n"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pipe_lines(text: &str) -> Vec<usize> {
        pipe_findings("w.yml", text)
            .into_iter()
            .map(|f| f.line)
            .collect()
    }

    #[test]
    fn a_pipe_into_tee_without_shell_bash_is_flagged() {
        let text = "jobs:\n  a:\n    steps:\n      - run: |\n          status=0\n          make | tee out || status=$?\n";
        assert_eq!(pipe_lines(text), vec![4]);
        let inline = "jobs:\n  a:\n    steps:\n      - run: make | tee out\n";
        assert_eq!(pipe_lines(inline), vec![4]);
    }

    #[test]
    fn a_pipe_into_tee_with_shell_bash_passes() {
        let text = "jobs:\n  a:\n    steps:\n      - shell: bash\n        run: |\n          make | tee out\n";
        assert_eq!(pipe_lines(text), Vec::<usize>::new());
        let after = "jobs:\n  a:\n    steps:\n      - run: make | tee out\n        shell: bash\n";
        assert_eq!(pipe_lines(after), Vec::<usize>::new());
    }

    #[test]
    fn the_shell_of_another_step_does_not_count() {
        let text = "jobs:\n  a:\n    steps:\n      - run: x\n        shell: bash\n      - run: make | tee out\n";
        assert_eq!(pipe_lines(text), vec![6]);
    }

    #[test]
    fn a_shell_without_pipefail_does_not_count() {
        for shell in ["sh", "bash -e {0}", "pwsh"] {
            let text = format!(
                "jobs:\n  a:\n    steps:\n      - shell: {shell}\n        run: make | tee out\n"
            );
            assert_eq!(pipe_lines(&text), vec![5], "shell {shell}");
        }
        for shell in [
            "bash",
            "'bash'",
            "\"bash\" # c",
            "bash --noprofile -o pipefail {0}",
        ] {
            let text = format!(
                "jobs:\n  a:\n    steps:\n      - shell: {shell}\n        run: make | tee out\n"
            );
            assert_eq!(pipe_lines(&text), Vec::<usize>::new(), "shell {shell}");
        }
    }

    #[test]
    fn every_form_of_a_pipe_into_tee_is_flagged() {
        for pipe in [
            "make |tee out",
            "make | tee out",
            "make |& tee out",
            "make |\ttee out",
            "make | sudo tee out",
            "make | tee",
        ] {
            let text = format!("jobs:\n  a:\n    steps:\n      - run: |\n          {pipe}\n");
            assert_eq!(pipe_lines(&text), vec![4], "pipe {pipe:?}");
        }
    }

    #[test]
    fn a_shell_that_turns_pipefail_off_does_not_count() {
        let off = "jobs:\n  a:\n    steps:\n      - shell: bash +o pipefail {0}\n        run: make | tee out\n";
        assert_eq!(pipe_lines(off), vec![5]);
        let on = "jobs:\n  a:\n    steps:\n      - shell: bash -eo pipefail {0}\n        run: make | tee out\n";
        assert_eq!(pipe_lines(on), Vec::<usize>::new());
    }

    #[test]
    fn a_tee_by_path_or_with_sudo_options_or_on_the_next_line_is_flagged() {
        for body in [
            "make | /usr/bin/tee out",
            "make | sudo -E tee out",
            "make |\n          tee out",
            "make | \\\n          tee out",
        ] {
            let text = format!("jobs:\n  a:\n    steps:\n      - run: |\n          {body}\n");
            assert_eq!(pipe_lines(&text), vec![4], "body {body:?}");
        }
    }

    #[test]
    fn a_wrapper_before_tee_is_a_known_limit() {
        // Pins the limit in the module doc: `stdbuf -oL tee` is not caught.
        let text = "jobs:\n  a:\n    steps:\n      - run: make | stdbuf -oL tee out\n";
        assert_eq!(pipe_lines(text), Vec::<usize>::new());
    }

    #[test]
    fn a_quoted_hash_before_the_pipe_does_not_hide_it() {
        let text =
            "jobs:\n  a:\n    steps:\n      - run: |\n          echo \"build #1\" | tee out\n";
        assert_eq!(pipe_lines(text), vec![4]);
        let inline = "jobs:\n  a:\n    steps:\n      - run: echo \"build #1\" | tee out\n";
        assert_eq!(pipe_lines(inline), vec![4]);
    }

    #[test]
    fn a_shell_comment_line_in_a_run_block_is_not_flagged() {
        let text =
            "jobs:\n  a:\n    steps:\n      - run: |\n          # make | tee out\n          make\n";
        assert_eq!(pipe_lines(text), Vec::<usize>::new());
    }

    #[test]
    fn defaults_run_shell_does_not_count() {
        let text = "defaults:\n  run:\n    shell: bash\njobs:\n  a:\n    steps:\n      - run: make | tee out\n";
        assert_eq!(pipe_lines(text), vec![7]);
    }

    #[test]
    fn a_step_without_a_pipe_into_tee_passes() {
        let text = "jobs:\n  a:\n    steps:\n      - run: make | grep x\n      # make | tee out\n";
        assert_eq!(pipe_lines(text), Vec::<usize>::new());
    }

    #[test]
    fn a_grouped_short_option_before_o_pipefail_counts() {
        for shell in ["bash -euo pipefail {0}", "bash -xeo pipefail {0}"] {
            let text = format!(
                "jobs:\n  a:\n    steps:\n      - shell: {shell}\n        run: make | tee out\n"
            );
            assert_eq!(pipe_lines(&text), Vec::<usize>::new(), "shell {shell}");
        }
        let off = "jobs:\n  a:\n    steps:\n      - shell: bash -eo pipefail +o pipefail {0}\n        run: make | tee out\n";
        assert_eq!(pipe_lines(off), vec![5]);
    }

    #[test]
    fn a_block_marker_on_the_run_line_is_not_a_pipe() {
        for marker in ["|", ">"] {
            let text = format!(
                "jobs:\n  a:\n    steps:\n      - run: {marker}\n          tee -a \"$F\" <<EOF\n"
            );
            assert_eq!(pipe_lines(&text), Vec::<usize>::new(), "marker {marker}");
        }
        let inline = "jobs:\n  a:\n    steps:\n      - run: make |\n          tee out\n";
        assert_eq!(pipe_lines(inline), vec![4]);
    }

    #[test]
    fn a_tee_followed_by_a_shell_character_is_flagged() {
        for body in [
            "make | tee>log",
            "make |tee|grep x",
            "make | tee&&echo ok",
            "make | tee\\",
        ] {
            let text = format!("jobs:\n  a:\n    steps:\n      - run: |\n          {body}\n");
            assert_eq!(pipe_lines(&text), vec![4], "body {body:?}");
        }
        for run in ["\"make | tee\"", "'make | tee'"] {
            let text = format!("jobs:\n  a:\n    steps:\n      - run: {run}\n");
            assert_eq!(pipe_lines(&text), vec![4], "run {run}");
        }
    }

    #[test]
    fn only_options_before_the_pipefail_token_count() {
        for shell in [
            "bash {0} -o pipefail",
            "bash --foo pipefail {0}",
            "bash -no pipefail {0}",
            "bash -o pipefail +no pipefail {0}",
            "bash -eo pipefail +eno pipefail {0}",
            "bash -n -o pipefail {0}",
            "bash -o pipefail -n {0}",
            "bash -o pipefail -o noexec {0}",
            "bash -so pipefail {0}",
            "bash -Do pipefail {0}",
            "true -o pipefail {0}",
            "bash +o pipefail -o pipefail {0}",
            "bash -o pipefail {0} extra",
            "bash -o pipefail",
            "bash -o pipefail --foo {0}",
        ] {
            let text = format!(
                "jobs:\n  a:\n    steps:\n      - shell: {shell}\n        run: make | tee out\n"
            );
            assert_eq!(pipe_lines(&text), vec![5], "shell {shell}");
        }
        for shell in [
            "bash -o pipefail {0}",
            "bash -eo pipefail {0}",
            "bash -euo pipefail {0}",
            "bash -xeo pipefail {0}",
            "bash --noprofile --norc -eo pipefail {0}",
            "bash -x -eo pipefail {0}",
        ] {
            assert!(shell_has_pipefail(shell), "shell {shell}");
        }
    }

    #[test]
    fn a_script_named_like_tee_or_an_or_is_not_a_pipe_into_tee() {
        for body in [
            "make | ./tee.sh",
            "make | scripts/tee.py",
            "a || tee x",
            "a ||tee x",
        ] {
            let text = format!("jobs:\n  a:\n    steps:\n      - run: |\n          {body}\n");
            assert_eq!(pipe_lines(&text), Vec::<usize>::new(), "body {body:?}");
        }
    }

    #[test]
    fn run_finds_the_workflows_from_the_test_directory() {
        // xtask-1. nextest runs from `xtask/`. Mutation: `run_in(Path::new("."))`.
        run().expect("the repository's workflows pass from any directory");
    }

    const SHA: &str = "11d5960a326750d5838078e36cf38b85af677262";

    /// A workflow that follows every rule.
    fn good() -> String {
        format!(
            "name: CI\non:\n  push:\npermissions:\n  contents: read\njobs:\n  build:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@{SHA} # v4\n        with:\n          persist-credentials: false\n      - uses: Swatinem/rust-cache@{SHA} # v2\n      - run: cargo build\n"
        )
    }

    /// The `(line, message)` pairs of `findings`.
    fn pairs(findings: Vec<Finding>) -> Vec<(usize, String)> {
        findings.into_iter().map(|f| (f.line, f.message)).collect()
    }

    fn messages(text: &str) -> Vec<(usize, String)> {
        pairs(scan_workflow("w.yml", text, &[]))
    }

    #[test]
    fn a_compliant_workflow_has_no_findings() {
        assert_eq!(scan_workflow("w.yml", &good(), &[]), Vec::new());
    }

    #[test]
    fn a_tag_or_branch_reference_is_flagged_with_its_line() {
        let text = good().replace(
            &format!("Swatinem/rust-cache@{SHA} # v2"),
            "Swatinem/rust-cache@v2",
        );
        let found = messages(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, 13);
        assert!(
            found[0].1.contains("Swatinem/rust-cache@v2"),
            "{}",
            found[0].1
        );
        assert!(found[0].1.contains("40-character"), "{}", found[0].1);
    }

    #[test]
    fn a_short_or_uppercase_hash_is_not_a_pin() {
        for bad in [&SHA[..39], &SHA.to_uppercase()] {
            let text = good().replace(
                &format!("Swatinem/rust-cache@{SHA}"),
                &format!("Swatinem/rust-cache@{bad}"),
            );
            assert_eq!(messages(&text).len(), 1, "{bad}");
        }
    }

    #[test]
    fn a_reference_without_any_ref_is_flagged() {
        let text = good().replace(
            &format!("Swatinem/rust-cache@{SHA} # v2"),
            "Swatinem/rust-cache",
        );
        assert_eq!(messages(&text).len(), 1);
    }

    #[test]
    fn local_actions_are_exempt_and_docker_images_need_a_digest() {
        let local = good().replace("- run: cargo build", "- uses: ./.github/actions/setup");
        assert_eq!(scan_workflow("w.yml", &local, &[]), Vec::new());
        let docker_tag = good().replace("- run: cargo build", "- uses: docker://alpine:3.20");
        assert_eq!(messages(&docker_tag).len(), 1);
        let docker_digest = good().replace(
            "- run: cargo build",
            &format!("- uses: docker://alpine@sha256:{}", "a".repeat(64)),
        );
        assert_eq!(scan_workflow("w.yml", &docker_digest, &[]), Vec::new());
    }

    #[test]
    fn commented_out_lines_are_ignored() {
        let text = format!(
            "{}# - uses: actions/checkout@v4\n# pull_request_target:\n",
            good()
        );
        assert_eq!(scan_workflow("w.yml", &text, &[]), Vec::new());
    }

    #[test]
    fn missing_top_level_permissions_is_flagged_even_if_a_job_sets_them() {
        let top_removed = good().replace("permissions:\n  contents: read\n", "");
        assert_eq!(messages(&top_removed).len(), 1);
        let job_level = good()
            .replace(
                "    runs-on: ubuntu-latest\n",
                "    runs-on: ubuntu-latest\n    permissions:\n      contents: read\n",
            )
            .replace("permissions:\n  contents: read\njobs:", "jobs:");
        let found = messages(&job_level);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("top-level"), "{}", found[0].1);
    }

    #[test]
    fn checkout_must_disable_persisted_credentials() {
        let missing = good().replace("        with:\n          persist-credentials: false\n", "");
        let found = messages(&missing);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, 10);
        assert!(found[0].1.contains("persist-credentials"));
        let enabled = good().replace("persist-credentials: false", "persist-credentials: true");
        assert_eq!(messages(&enabled).len(), 1);
    }

    #[test]
    fn a_later_steps_setting_does_not_satisfy_an_earlier_checkout() {
        let text = good().replace(
            "        with:\n          persist-credentials: false\n      - uses: Swatinem",
            &format!("      - uses: Swatinem/rust-cache@{SHA}\n        with:\n          persist-credentials: false\n      - uses: Swatinem"),
        );
        let found = messages(&text);
        assert!(
            found.iter().any(|(_, m)| m.contains("persist-credentials")),
            "{found:?}"
        );
    }

    #[test]
    fn the_pull_request_target_trigger_is_flagged() {
        let text = good().replace("  push:\n", "  pull_request_target:\n");
        let found = messages(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("pull_request_target"));
    }

    const ALLOW: &[(&str, &str, &str)] = &[("w.yml", "build", "security-events")];

    fn write_findings(file: &str, text: &str) -> Vec<(usize, String)> {
        pairs(scan_workflow(file, text, ALLOW))
    }

    /// `good()` with `block` inserted as the job `build`'s first key.
    fn with_job_permissions(block: &str) -> String {
        good().replace(
            "    runs-on: ubuntu-latest\n",
            &format!("    runs-on: ubuntu-latest\n{block}"),
        )
    }

    #[test]
    fn top_level_write_scope_is_flagged() {
        let text = good().replace("contents: read", "contents: write");
        let found = write_findings("w.yml", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, 5);
        assert!(found[0].1.contains("contents"), "{}", found[0].1);
        assert!(found[0].1.contains("top-level"), "{}", found[0].1);
    }

    #[test]
    fn top_level_write_all_is_flagged() {
        let text = good().replace("permissions:\n  contents: read", "permissions: write-all");
        let found = write_findings("w.yml", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("write-all"), "{}", found[0].1);
    }

    #[test]
    fn job_write_scope_outside_allowlist_is_flagged() {
        let text = with_job_permissions("    permissions:\n      pull-requests: write\n");
        let found = write_findings("w.yml", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert_eq!(found[0].0, 10);
        assert!(found[0].1.contains("`build`"), "{}", found[0].1);
        assert!(found[0].1.contains("pull-requests"), "{}", found[0].1);
        assert!(found[0].1.contains("WRITE_ALLOWLIST"), "{}", found[0].1);
    }

    #[test]
    fn allowlisted_job_write_scope_passes() {
        let text = with_job_permissions("    permissions:\n      security-events: write\n");
        assert_eq!(write_findings("w.yml", &text), Vec::new());
    }

    #[test]
    fn allowlist_is_per_file() {
        let text = with_job_permissions("    permissions:\n      security-events: write\n");
        let found = write_findings("other.yml", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("security-events"), "{}", found[0].1);
        let in_dir = write_findings(".github/workflows/w.yml", &text);
        assert_eq!(in_dir, Vec::new(), "a path is matched by its file name");
    }

    #[test]
    fn allowlist_is_per_job_and_per_scope() {
        let other_job = good().replace("  build:", "  other:").replace(
            "    runs-on: ubuntu-latest\n",
            "    runs-on: ubuntu-latest\n    permissions:\n      security-events: write\n",
        );
        assert_eq!(write_findings("w.yml", &other_job).len(), 1);
        let other_scope = with_job_permissions("    permissions:\n      contents: write\n");
        assert_eq!(write_findings("w.yml", &other_scope).len(), 1);
    }

    #[test]
    fn nightly_report_job_may_write_issues_only() {
        let nightly = |job: &str, scope: &str| {
            let text = good().replace("  build:", &format!("  {job}:")).replace(
                "    runs-on: ubuntu-latest\n",
                &format!("    runs-on: ubuntu-latest\n    permissions:\n      {scope}: write\n"),
            );
            pairs(scan_workflow("nightly.yml", &text, WRITE_ALLOWLIST))
        };
        assert_eq!(nightly("report", "issues"), Vec::new());
        assert_eq!(nightly("drift", "issues").len(), 1);
        assert_eq!(nightly("report", "contents").len(), 1);
    }

    #[test]
    fn job_write_all_is_flagged_even_when_allowlisted() {
        let text = with_job_permissions("    permissions: write-all\n");
        let found = write_findings("w.yml", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("write-all"), "{}", found[0].1);
    }

    #[test]
    fn inline_permissions_mapping_with_write_is_flagged() {
        let text = with_job_permissions("    permissions: { contents: read, issues: write }\n");
        let found = write_findings("w.yml", &text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("issues"), "{}", found[0].1);
        let top = good().replace(
            "permissions:\n  contents: read",
            "permissions: {contents: write}",
        );
        assert_eq!(write_findings("w.yml", &top).len(), 1);
    }

    #[test]
    fn permissions_text_inside_a_run_block_is_not_a_key() {
        let text = good().replace(
            "      - run: cargo build\n",
            "      - run: |\n          echo hi\n          permissions: write-all\n          contents: write\n",
        );
        assert_eq!(write_findings("w.yml", &text), Vec::new());
    }

    #[test]
    fn a_job_block_does_not_leak_into_the_next_job() {
        let text = format!(
            "{}  second:\n    runs-on: ubuntu-latest\n    steps:\n      - run: true\n    env:\n      contents: write\n",
            with_job_permissions("    permissions:\n      contents: read\n")
        );
        assert_eq!(write_findings("w.yml", &text), Vec::new());
    }

    #[test]
    fn read_scopes_pass() {
        let text = with_job_permissions(
            "    permissions:\n      contents: read\n      security-events: none\n",
        );
        assert_eq!(write_findings("w.yml", &text), Vec::new());
        let inline = with_job_permissions("    permissions: { contents: read }\n");
        assert_eq!(write_findings("w.yml", &inline), Vec::new());
        let read_all = with_job_permissions("    permissions: read-all\n");
        assert_eq!(write_findings("w.yml", &read_all), Vec::new());
    }

    #[test]
    fn quoted_write_values_and_quoted_job_ids_are_understood() {
        let quoted = with_job_permissions("    permissions:\n      contents: \"write\"\n");
        assert_eq!(write_findings("w.yml", &quoted).len(), 1);
        let single = with_job_permissions("    permissions: { contents: 'write' }\n");
        assert_eq!(write_findings("w.yml", &single).len(), 1);
        let top = good().replace("contents: read", "contents: 'write'");
        assert_eq!(write_findings("w.yml", &top).len(), 1);
        let id = good().replace("  build:", "  \"build\":").replace(
            "    runs-on: ubuntu-latest\n",
            "    runs-on: ubuntu-latest\n    permissions:\n      security-events: write\n",
        );
        assert_eq!(
            write_findings("w.yml", &id),
            Vec::new(),
            "allowlisted by its unquoted id"
        );
    }

    #[test]
    fn every_finding_names_its_file() {
        let found = scan_workflow(
            "ci.yml",
            &good().replace("rust-cache@", "rust-cache@x"),
            &[],
        );
        assert_eq!(found[0].file, "ci.yml");
    }

    /// The passing `ci.yml` shape: two jobs and the aggregate.
    fn ci_good() -> String {
        "name: CI\non:\n  push:\npermissions:\n  contents: read\njobs:\n  fmt:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo fmt\n  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo test\n  # the aggregate\n  ci-pass:\n    needs: [fmt, test]\n    if: always()\n    runs-on: ubuntu-latest\n    steps:\n      - if: contains(needs.*.result, 'failure')\n        run: exit 1\n".to_string()
    }

    fn agg(file: &str, text: &str) -> Vec<(usize, String)> {
        pairs(aggregate_findings(file, text))
    }

    fn agg_ci(text: &str) -> Vec<(usize, String)> {
        agg("ci.yml", text)
    }

    #[test]
    fn the_passing_aggregate_shape_reports_nothing() {
        assert_eq!(agg_ci(&ci_good()), Vec::new());
    }

    #[test]
    fn a_missing_ci_pass_job_is_reported() {
        let text = ci_good()
            .split("  # the aggregate")
            .next()
            .unwrap()
            .to_string();
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("ci-pass"), "{}", found[0].1);
    }

    #[test]
    fn a_ci_pass_without_a_job_level_always_is_reported() {
        let text = ci_good().replace("    if: always()\n", "");
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("always()"), "{}", found[0].1);
        assert_eq!(found[0].0, 16);
    }

    fn without_job_level_always(job_if: &str) -> usize {
        agg_ci(&ci_good().replace("    if: always()\n", job_if)).len()
    }

    #[test]
    fn a_quoted_always_does_not_count() {
        assert_eq!(without_job_level_always("    if: \"always()\"\n"), 1);
        assert_eq!(without_job_level_always("    if: 'always()'\n"), 1);
    }

    #[test]
    fn a_template_always_does_not_count() {
        assert_eq!(without_job_level_always("    if: ${{ always() }}\n"), 1);
    }

    #[test]
    fn a_step_level_always_alone_does_not_count() {
        let step_only = ci_good().replace("    if: always()\n", "").replace(
            "      - if: contains(needs.*.result, 'failure')\n",
            "      - if: always()\n",
        );
        let found = agg_ci(&step_only);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("always()"), "{}", found[0].1);
        assert_eq!(without_job_level_always("    # if: always()\n"), 1);
    }

    #[test]
    fn a_job_missing_from_needs_is_reported_by_name() {
        let text = ci_good().replace("[fmt, test]", "[fmt]");
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("`test`"), "{}", found[0].1);
    }

    #[test]
    fn an_absent_needs_reports_every_job_and_itself() {
        let text = ci_good().replace("    needs: [fmt, test]\n", "");
        let found = agg_ci(&text);
        assert_eq!(found.len(), 3, "{found:?}");
        assert!(found.iter().any(|(_, m)| m.contains("`fmt`")), "{found:?}");
        assert!(found.iter().any(|(_, m)| m.contains("`test`")), "{found:?}");
        assert!(found.iter().any(|(_, m)| m.contains("needs")), "{found:?}");
    }

    #[test]
    fn a_needs_name_that_is_no_job_is_reported() {
        let text = ci_good().replace("[fmt, test]", "[fmt, test, ghost]");
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("`ghost`"), "{}", found[0].1);
        assert_eq!(found[0].0, 17);
    }

    #[test]
    fn a_name_key_on_ci_pass_is_reported() {
        let text = ci_good().replace("  ci-pass:\n", "  ci-pass:\n    name: Everything\n");
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("name"), "{}", found[0].1);
        assert_eq!(found[0].0, 17);
    }

    #[test]
    fn an_always_on_a_deeper_step_line_is_not_the_job_level_one() {
        let text = ci_good().replace(
            "    if: always()\n    runs-on: ubuntu-latest\n    steps:\n      - if:",
            "    runs-on: ubuntu-latest\n    steps:\n      - name: s\n        if: always()\n      - if:",
        );
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("always()"), "{}", found[0].1);
    }

    #[test]
    fn keys_of_a_job_after_ci_pass_are_not_its_own() {
        let text = "name: CI\non:\n  push:\npermissions:\n  contents: read\njobs:\n  fmt:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo fmt\n  ci-pass:\n    needs: [fmt, later]\n    runs-on: ubuntu-latest\n    steps:\n      - run: exit 1\n  later:\n    name: Later\n    if: always()\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo test\n";
        let found = agg_ci(text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("always()"), "{}", found[0].1);
    }

    #[test]
    fn a_block_list_with_dashes_at_the_key_indent_is_read() {
        let text = ci_good().replace("[fmt, test]", "\n    - fmt\n    - test");
        assert_eq!(agg_ci(&text), Vec::new());
    }

    #[test]
    fn needs_is_read_as_a_flow_list_a_block_list_or_a_scalar() {
        let block = ci_good().replace("[fmt, test]", "\n      - fmt\n      - 'test' # why");
        assert_eq!(agg_ci(&block), Vec::new(), "block list");
        let one_job = ci_good().replace(
            "  test:\n    runs-on: ubuntu-latest\n    steps:\n      - run: cargo test\n",
            "",
        );
        let scalar = one_job.replace("[fmt, test]", "fmt");
        assert_eq!(agg_ci(&scalar), Vec::new(), "scalar");
        let quoted = one_job.replace("[fmt, test]", "\"fmt\"");
        assert_eq!(agg_ci(&quoted), Vec::new(), "quoted scalar");
        let tight = ci_good().replace("[fmt, test]", "[fmt,\"test\"]");
        assert_eq!(agg_ci(&tight), Vec::new(), "flow list without spaces");
    }

    #[test]
    fn a_multi_line_flow_list_is_reported_as_unreadable() {
        let text = ci_good().replace("[fmt, test]", "[fmt,\n      test]");
        let found = agg_ci(&text);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].1.contains("needs"), "{}", found[0].1);
        assert!(found[0].1.contains("read"), "{}", found[0].1);
    }

    fn assert_needs_unreadable(text: &str, what: &str) {
        // Items at indent 2 also end the job's own keys, so other findings may accompany it.
        let found = agg_ci(text);
        assert!(
            found
                .iter()
                .any(|(_, m)| m.contains("cannot read the `needs`")),
            "{what}: {found:?}"
        );
    }

    #[test]
    fn block_items_shallower_than_the_key_are_unreadable() {
        let text = ci_good().replace("[fmt, test]", "\n  - fmt\n  - test");
        assert_needs_unreadable(&text, "items at indent 2");
    }

    #[test]
    fn block_items_at_a_deeper_indent_than_the_first_are_unreadable() {
        let text = ci_good().replace("[fmt, test]", "\n    - fmt\n      - test");
        assert_needs_unreadable(&text, "deeper later item");
    }

    #[test]
    fn block_items_at_a_shallower_indent_than_the_first_are_unreadable() {
        let text = ci_good().replace("[fmt, test]", "\n      - fmt\n    - test");
        assert_needs_unreadable(&text, "shallower later item");
    }

    #[test]
    fn crlf_line_endings_report_nothing() {
        let text = ci_good().replace('\n', "\r\n");
        assert_eq!(agg_ci(&text), Vec::new());
    }

    #[test]
    fn only_ci_yml_is_checked() {
        let text = good();
        assert_eq!(agg("other.yml", &text), Vec::new());
        assert_eq!(agg(".github/workflows/other.yml", &text), Vec::new());
        assert_eq!(agg(".github/workflows/ci.yml", &text).len(), 1);
    }

    #[test]
    fn job_ids_with_a_comment_or_quotes_are_read() {
        let text = ci_good()
            .replace("  fmt:\n", "  'fmt': # first\n")
            .replace("  test:\n", "  \"test\":\n");
        assert_eq!(agg_ci(&text), Vec::new());
    }

    #[test]
    fn run_in_reads_the_given_root_not_the_current_directory() {
        let root = std::env::temp_dir().join(format!("xtask-cw-root-{}", std::process::id()));
        let dir = root.join(WORKFLOW_DIR);
        fs::create_dir_all(&dir).unwrap();
        fs::write(
            dir.join("w.yml"),
            "name: W\non:\n  push:\npermissions:\n  contents: read\njobs:\n  b:\n    runs-on: ubuntu-latest\n    steps:\n      - uses: actions/checkout@v4\n",
        )
        .unwrap();
        let result = run_in(&root);
        fs::remove_dir_all(&root).unwrap();
        let err = result.expect_err("the unpinned action must be found");
        assert!(
            err.starts_with(".github/workflows/w.yml:10: `actions/checkout@v4` is not pinned"),
            "{err}"
        );
    }
}
