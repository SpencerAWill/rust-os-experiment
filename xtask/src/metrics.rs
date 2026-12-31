//! `cargo xtask metrics`: review counts and stage times per chunk.
//!
//! This part reads a chunk's `metrics.toml` (010 spec section 4.2; the file
//! replaced the `## Metrics` block of `log.md` in chunk 042). Everything here is a pure function over a string.

use std::path::{Path, PathBuf};

use toml::{Table, Value};

use crate::log::LOG_FILE;

/// What one chunk's `metrics.toml` says. `None` prints as `-`: it was not
/// recorded or could not be read, and is never guessed.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct LogMetrics {
    pub(crate) rounds: Option<u32>,
    pub(crate) blocker: Option<u32>,
    pub(crate) should_fix: Option<u32>,
    pub(crate) nit: Option<u32>,
    pub(crate) lesson_covered: Option<u32>,
    pub(crate) simplify_lines: Option<u32>,
    /// Input + output + cache-create tokens of the `main` role (011-R6).
    pub(crate) tok_main: Option<u64>,
    /// The same sum over every other role and model.
    pub(crate) tok_agents: Option<u64>,
    pub(crate) backfilled: bool,
    pub(crate) notes: Vec<String>,
}

fn count(value: &Value) -> Option<u32> {
    value.as_integer().and_then(|n| u32::try_from(n).ok())
}

fn count64(value: &Value) -> Option<u64> {
    value.as_integer().and_then(|n| u64::try_from(n).ok())
}

/// `(main, others)` from `[tokens.<role>.<model>]`: `None` when the table is
/// absent, `Some(Err)` when any part of it is unreadable. Cache reads are not
/// counted (011-R6).
fn token_totals(root: &Table) -> Option<Result<(u64, u64), ()>> {
    let tokens = match root.get("tokens")? {
        Value::Table(t) if t.is_empty() => return None,
        Value::Table(t) => t,
        _ => return Some(Err(())),
    };
    let sum = || -> Option<(u64, u64)> {
        let (mut main, mut agents) = (0u64, 0u64);
        for (role, models) in tokens {
            for entry in models.as_table()?.values() {
                let entry = entry.as_table()?;
                let mut total = 0u64;
                for key in ["input", "output", "cache_create"] {
                    total = total.checked_add(count64(entry.get(key)?)?)?;
                }
                let slot = if role == "main" {
                    &mut main
                } else {
                    &mut agents
                };
                *slot = slot.checked_add(total)?;
            }
        }
        Some((main, agents))
    };
    Some(sum().ok_or(()))
}

fn table<'a>(parent: &'a Table, key: &str) -> Option<&'a Table> {
    parent.get(key).and_then(Value::as_table)
}

/// Read the review counts from a chunk's `metrics.toml` text.
pub(crate) fn parse_metrics(text: &str) -> LogMetrics {
    let mut out = LogMetrics::default();
    let root: Table = match text.parse() {
        Ok(root) => root,
        Err(e) => {
            out.notes
                .push(format!("the metrics file does not parse: {}", e.message()));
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
    // Kinds to sum: the fixed kinds, every `[findings.<kind>]` present and
    // every kind in `[rounds]`. A kind with no findings table counts 0 only
    // when its rounds are 0 (010-R2a); otherwise (rounds above 0, or not
    // recorded) the findings columns are unknown.
    let kind_names: Vec<String> = KINDS.iter().map(|k| (*k).to_string()).collect();
    let mut kinds: Vec<&String> = kind_names.iter().collect();
    let extra = findings
        .into_iter()
        .flat_map(Table::keys)
        .chain(rounds.into_iter().flat_map(Table::keys));
    for kind in extra {
        if !kinds.contains(&kind) {
            kinds.push(kind);
        }
    }
    kinds.sort();

    let mut totals = [Some(0u32), Some(0u32), Some(0u32)];
    let mut unknown_kinds = Vec::new();
    for kind in kinds {
        let kind_table = findings.and_then(|f| table(f, kind));
        let Some(kind_table) = kind_table else {
            let zero = rounds.and_then(|r| r.get(kind)).and_then(count) == Some(0);
            if !zero {
                unknown_kinds.push(kind.clone());
            }
            continue;
        };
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
    match token_totals(&root) {
        None => {}
        Some(Ok((main, agents))) => {
            out.tok_main = Some(main);
            out.tok_agents = Some(agents);
        }
        Some(Err(())) => out
            .notes
            .push("a token count is missing or unreadable".to_string()),
    }
    out
}

/// The kinds of review a chunk can record (010-R2a).
const KINDS: [&str; 7] = [
    "code",
    "security",
    "docs",
    "spec",
    "conditional",
    "sources",
    "trial_replay",
];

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

/// Time of the close-out commit, for the go-ahead wait.
fn close_time(commits: &[Commit]) -> Option<i64> {
    last_match(commits, CLOSE).map(|i| commits[i].time)
}

// ---- the git layer (010 spec 4.3, 4.1) ----

/// Where a chunk's commits come from.
#[derive(Debug, PartialEq, Eq)]
enum Source {
    /// The pull request named by `Historical: PR #<n>`.
    Pr(u32),
    /// A `Living` log: the checkout's `HEAD`.
    Open,
}

/// The source named by the log's `status`.
fn status_source(status: &str) -> Option<Source> {
    if status.starts_with("Living") {
        return Some(Source::Open);
    }
    let rest = status.strip_prefix("Historical: PR #")?;
    let end = rest.bytes().position(|b| !b.is_ascii_digit())?;
    rest[..end].parse().ok().map(Source::Pr)
}

/// The local ref of a pull request head; `n` is a parsed number, never log text.
fn pr_ref(n: u32) -> String {
    format!("refs/pull/{n}/head")
}

fn log_args(rev: &str) -> Vec<String> {
    [
        "log",
        "--first-parent",
        "--reverse",
        "--format=%ct%x09%s",
        rev,
        "--",
    ]
    .map(String::from)
    .to_vec()
}

const ORIGIN_MAIN: &str = "refs/remotes/origin/main";

fn merge_base_args(rev: &str) -> Vec<String> {
    ["merge-base", ORIGIN_MAIN, rev].map(String::from).to_vec()
}

/// The log of a merge-committed head: main limited to its first parents is
/// subtracted, which leaves the branch's own commits.
fn fallback_log_args(head: &str) -> Vec<String> {
    let mut args = log_args(head);
    args.splice(2..2, ["--exclude-first-parent-only".to_string()]);
    args.splice(args.len() - 1..args.len() - 1, [format!("^{ORIGIN_MAIN}")]);
    args
}

fn verify_args(rev: &str) -> Vec<String> {
    ["rev-parse", "--verify", "--quiet", rev]
        .map(String::from)
        .to_vec()
}

fn fetch_main_args() -> Vec<String> {
    [
        "fetch",
        "--no-write-fetch-head",
        "--no-tags",
        "--no-auto-maintenance",
        "--",
        "origin",
        "main",
    ]
    .map(String::from)
    .to_vec()
}

/// Variables that would point git at another repository than `-C` names.
pub(crate) fn scrub_git_env(cmd: &mut std::process::Command) {
    // `git rev-parse --local-env-vars`; GIT_CONFIG_COUNT also disables
    // GIT_CONFIG_KEY_<n> and GIT_CONFIG_VALUE_<n>.
    // GIT_INTERNAL_SUPER_PREFIX: git 2.39 lists it; newer gits may not.
    for var in [
        "GIT_ALTERNATE_OBJECT_DIRECTORIES",
        "GIT_CONFIG",
        "GIT_CONFIG_PARAMETERS",
        "GIT_CONFIG_COUNT",
        "GIT_OBJECT_DIRECTORY",
        "GIT_DIR",
        "GIT_WORK_TREE",
        "GIT_IMPLICIT_WORK_TREE",
        "GIT_GRAFT_FILE",
        "GIT_INDEX_FILE",
        "GIT_NO_REPLACE_OBJECTS",
        "GIT_REPLACE_REF_BASE",
        "GIT_PREFIX",
        "GIT_SHALLOW_FILE",
        "GIT_COMMON_DIR",
        "GIT_INTERNAL_SUPER_PREFIX",
    ] {
        cmd.env_remove(var);
    }
}

/// The warning for a failed fetch, with the first line of git's complaint.
fn fetch_warning(args: &[String], stderr: &str) -> String {
    format!(
        "xtask: `git {}` failed{}; continuing without it",
        args.join(" "),
        stderr_reason(stderr)
    )
}

/// ` (first line of stderr)`, or nothing when stderr is empty.
fn stderr_reason(stderr: &str) -> String {
    let why = stderr.lines().next().map_or("", str::trim);
    if why.is_empty() {
        String::new()
    } else {
        format!(" ({why})")
    }
}

/// The note for a failed merge-commit fallback call.
fn fallback_note(args: &[String], stderr: &str) -> String {
    format!(
        "`git {}` failed{}; git 2.38 or newer is needed for a merge-committed PR; stage times are `-`",
        args.join(" "),
        stderr_reason(stderr)
    )
}

/// The commits and the note for the outcome of the fallback git call.
fn fallback_result(args: &[String], out: Result<String, String>) -> (Vec<Commit>, Option<String>) {
    match out {
        Ok(text) => (parse_commits(&text), None),
        Err(stderr) => (Vec::new(), Some(fallback_note(args, &stderr))),
    }
}

fn fetch_pr_args(n: u32) -> Vec<String> {
    [
        "fetch",
        "--no-write-fetch-head",
        "--no-tags",
        "--no-auto-maintenance",
        "--",
        "origin",
    ]
    .into_iter()
    .map(String::from)
    .chain([format!("pull/{n}/head:{}", pr_ref(n))])
    .collect()
}

/// The git command for `args` in `root`, without the caller's repository
/// variables.
pub(crate) fn git_command(root: &Path, args: &[String]) -> std::process::Command {
    let mut cmd = std::process::Command::new("git");
    cmd.arg("-C").arg(root).args(args);
    scrub_git_env(&mut cmd);
    cmd
}

/// Runs git in `root`. `Err` only when git cannot be run; `Ok(Err(stderr))`
/// when it exits non-zero (an unknown ref, say), which callers treat as "not
/// there".
fn git_output(root: &Path, args: &[String]) -> Result<Result<String, String>, String> {
    let out = git_command(root, args)
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Ok(Err(String::from_utf8_lossy(&out.stderr).into_owned()));
    }
    Ok(Ok(String::from_utf8_lossy(&out.stdout).into_owned()))
}

/// Like `git_output`, without the error text: `Ok(None)` for a failed run.
fn git(root: &Path, args: &[String]) -> Result<Option<String>, String> {
    Ok(git_output(root, args)?.ok())
}

fn parse_commits(text: &str) -> Vec<Commit> {
    text.lines()
        .filter_map(|line| {
            let (time, subject) = line.split_once('\t')?;
            Some(Commit {
                time: time.parse().ok()?,
                subject: subject.to_string(),
            })
        })
        .collect()
}

/// First-parent commits reachable from `rev`, oldest first; `None` if `rev`
/// does not exist.
fn log_commits(root: &Path, rev: &str) -> Result<Option<Vec<Commit>>, String> {
    Ok(git(root, &log_args(rev))?.map(|text| parse_commits(&text)))
}

/// The commits of pull request `n` that are not on `origin/main`: first-parent
/// from its head back to the merge base (010 spec 4.3 (a)). A head merged with
/// a merge commit is reachable from `origin/main`, so the merge base is the
/// head itself and the range is empty; then the main history is limited to
/// its first parents, which leaves the branch's own commits.
///
/// The second value is a note when the fallback git call failed (git before
/// 2.38 lacks `--exclude-first-parent-only`).
fn pr_commits(root: &Path, n: u32) -> Result<(Vec<Commit>, Option<String>), String> {
    let head = pr_ref(n);
    let Some(base) = git(root, &merge_base_args(&head))? else {
        return Ok((Vec::new(), None));
    };
    let range = format!("{}..{head}", base.trim());
    let commits = log_commits(root, &range)?.unwrap_or_default();
    if !commits.is_empty() {
        return Ok((commits, None));
    }
    let args = fallback_log_args(&head);
    Ok(fallback_result(&args, git_output(root, &args)?))
}

/// Time of the commit that merged pull request `n` (oldest match): a subject
/// ending ` (#n)` or `Merge pull request #n from ...`.
fn merge_time(main: &[Commit], n: u32) -> Option<i64> {
    let suffix = format!(" (#{n})");
    let merge = format!("Merge pull request #{n} from ");
    main.iter()
        .find(|c| {
            let s = c.subject.trim_end();
            s.ends_with(&suffix) || s.starts_with(&merge)
        })
        .map(|c| c.time)
}

fn repository_root_args() -> Vec<String> {
    ["rev-parse", "--show-toplevel"].map(String::from).to_vec()
}

/// The command that asks git for the root, without the caller's repository variables.
fn repository_root_command() -> std::process::Command {
    let mut cmd = std::process::Command::new("git");
    cmd.args(repository_root_args());
    scrub_git_env(&mut cmd);
    cmd
}

/// The path in the root command's output: one trailing `\n`, then one `\r`, are
/// removed, so a path ending in a space or another blank survives.
fn parse_repository_root(stdout: &[u8]) -> PathBuf {
    let text = String::from_utf8_lossy(stdout);
    let text = text.strip_suffix('\n').unwrap_or(&text);
    let text = text.strip_suffix('\r').unwrap_or(text);
    PathBuf::from(text)
}

pub(crate) fn repository_root() -> Result<PathBuf, String> {
    let out = repository_root_command()
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if !out.status.success() {
        return Err(format!(
            "`git {}` failed: {}",
            repository_root_args().join(" "),
            String::from_utf8_lossy(&out.stderr).trim()
        ));
    }
    Ok(parse_repository_root(&out.stdout))
}

// ---- chunks, rows and the table ----

struct Chunk {
    /// Folder name, `NNN-slug`.
    id: String,
    /// The `NNN` part, as written.
    number: String,
    dir: PathBuf,
}

/// The `docs/chunks/<NNN>-*` folders, in number order (010-R1).
fn list_chunks(root: &Path) -> Result<Vec<Chunk>, String> {
    let dir = root.join("docs/chunks");
    let entries =
        std::fs::read_dir(&dir).map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
    let mut chunks = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot read {}: {e}", dir.display()))?;
        let path = entry.path();
        let id = entry.file_name().to_string_lossy().into_owned();
        let Some((number, _)) = id.split_once('-') else {
            continue;
        };
        if path.is_dir() && !number.is_empty() && number.bytes().all(|b| b.is_ascii_digit()) {
            chunks.push(Chunk {
                number: number.to_string(),
                id,
                dir: path,
            });
        }
    }
    chunks.sort_by(|a, b| {
        let key = |c: &Chunk| (c.number.parse::<u64>().unwrap_or(u64::MAX), c.id.clone());
        key(a).cmp(&key(b))
    });
    Ok(chunks)
}

const HEADER: [&str; 18] = [
    "chunk",
    "rounds",
    "blocker",
    "should_fix",
    "nit",
    "lessons",
    "simplify",
    "tok-main",
    "tok-agents",
    "spec",
    "plan",
    "work",
    "review",
    "compound",
    "close-out",
    "work+review",
    "plan-pause",
    "go-ahead",
];

const FOOTER: &str = "\
`-`: not recorded or not found, never estimated. `*`: counts reconstructed (backfilled).
Times are differences of commit committer dates.
work+review runs from the plan commit to the commit before the lessons commit.
The plan pause (plan commit to the first step commit) is part of work, not extra time.
The spec-approval wait is inside spec; the pause before review is inside review.
go-ahead runs from the close-out commit to the merge on origin/main.
tok-main and tok-agents are input + output + cache create tokens; cache reads are in metrics.toml only.";

fn count_cell<T: ToString>(n: Option<T>) -> String {
    n.map_or_else(|| "-".to_string(), |n| n.to_string())
}

/// One row (without the id) plus notes for `chunk`.
fn chunk_row(
    root: &Path,
    main: &[Commit],
    have_main: bool,
    chunk: &Chunk,
    notes: &mut Vec<String>,
) -> Result<(String, Vec<String>), String> {
    let mut note = |text: String| notes.push(format!("{}: {text}", chunk.id));
    let log = std::fs::read_to_string(chunk.dir.join(LOG_FILE));
    let source = match &log {
        Ok(text) => match crate::logfile::parse(text) {
            Ok(parsed) => status_source(&parsed.status),
            Err(e) => {
                note(format!("the log does not parse ({e})"));
                None
            }
        },
        Err(e) => {
            note(format!("no {LOG_FILE} ({e})"));
            None
        }
    };
    let metrics = match std::fs::read_to_string(chunk.dir.join("metrics.toml")) {
        Ok(text) => parse_metrics(&text),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => LogMetrics {
            notes: vec!["no metrics.toml".to_string()],
            ..LogMetrics::default()
        },
        Err(e) => LogMetrics {
            notes: vec![format!("cannot read metrics.toml ({e})")],
            ..LogMetrics::default()
        },
    };
    for n in &metrics.notes {
        note(n.clone());
    }

    let mut commits = Vec::new();
    let mut merged = None;
    let no_main = "origin/main is not available: stage times are `-`";
    match source {
        Some(Source::Pr(n)) => {
            if git(root, &verify_args(&pr_ref(n)))?.is_none() {
                note(format!("{} is not local (run with --fetch)", pr_ref(n)));
            } else if !have_main {
                note(no_main.to_string());
            } else {
                let (found, why) = pr_commits(root, n)?;
                commits = found;
                why.into_iter().for_each(&mut note);
            }
            merged = merge_time(main, n);
        }
        Some(Source::Open) if have_main => {
            commits = log_commits(root, &format!("{ORIGIN_MAIN}..HEAD"))?.unwrap_or_default();
        }
        Some(Source::Open) => note(no_main.to_string()),
        None if log.is_ok() => note("the status line names no PR and is not Living".to_string()),
        None => {}
    }

    let t = stage_times(&commits);
    let go_ahead = merged.and_then(|m| close_time(&commits).map(|c| m - c));
    let d = format_duration;
    let mut cells: Vec<String> = [
        metrics.rounds,
        metrics.blocker,
        metrics.should_fix,
        metrics.nit,
        metrics.lesson_covered,
        metrics.simplify_lines,
    ]
    .map(count_cell)
    .to_vec();
    cells.extend([metrics.tok_main, metrics.tok_agents].map(count_cell));
    cells.extend(
        [
            t.spec,
            t.plan,
            t.work,
            t.review,
            t.compound,
            t.close_out,
            t.work_review,
            t.plan_pause,
            go_ahead,
        ]
        .map(d),
    );
    let id = if metrics.backfilled {
        format!("{}*", chunk.id)
    } else {
        chunk.id.clone()
    };
    Ok((id, cells))
}

/// The whole table, notes and footer, as text (010-R1, R8).
pub(crate) fn report(root: &Path) -> Result<String, String> {
    let chunks = list_chunks(root)?;
    let main = log_commits(root, ORIGIN_MAIN)?.unwrap_or_default();
    let have_main = git(root, &verify_args(ORIGIN_MAIN))?.is_some();
    let mut notes = Vec::new();
    let mut table = vec![HEADER.map(String::from).to_vec()];
    for chunk in &chunks {
        let (id, cells) = chunk_row(root, &main, have_main, chunk, &mut notes)?;
        table.push(std::iter::once(id).chain(cells).collect());
    }
    let widths: Vec<usize> = (0..HEADER.len())
        .map(|i| table.iter().map(|r| r[i].len()).max().unwrap_or(0))
        .collect();
    let mut out = String::new();
    for row in &table {
        let line: Vec<String> = row
            .iter()
            .zip(&widths)
            .enumerate()
            .map(|(i, (cell, &w))| {
                if i == 0 {
                    format!("{cell:<w$}")
                } else {
                    format!("{cell:>w$}")
                }
            })
            .collect();
        out.push_str(line.join("  ").trim_end());
        out.push('\n');
    }
    if !notes.is_empty() {
        out.push_str("\nnotes:\n");
        for n in &notes {
            out.push_str("  ");
            out.push_str(n);
            out.push('\n');
        }
    }
    out.push('\n');
    out.push_str(FOOTER);
    out.push('\n');
    Ok(out)
}

/// `--fetch`: `origin main`, then each merged chunk's PR head not yet local.
/// A failed fetch is a warning, not a failure (010-R8).
fn fetch(root: &Path) -> Result<(), String> {
    let run = |args: Vec<String>| -> Result<(), String> {
        if let Err(stderr) = git_output(root, &args)? {
            eprintln!("{}", fetch_warning(&args, &stderr));
        }
        Ok(())
    };
    run(fetch_main_args())?;
    for chunk in list_chunks(root)? {
        let Ok(text) = std::fs::read_to_string(chunk.dir.join(LOG_FILE)) else {
            continue;
        };
        if let Ok(parsed) = crate::logfile::parse(&text)
            && let Some(Source::Pr(n)) = status_source(&parsed.status)
            && git(root, &verify_args(&pr_ref(n)))?.is_none()
        {
            run(fetch_pr_args(n))?;
        }
    }
    Ok(())
}

/// `cargo xtask metrics [--fetch]`.
pub(crate) fn run(fetch_first: bool) -> Result<(), String> {
    let root = repository_root()?;
    if fetch_first {
        fetch(&root)?;
    }
    print!("{}", report(&root)?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Run `check` on the LF text and on a CRLF copy (xtask-2).
    fn both(text: &str, check: impl Fn(LogMetrics)) {
        check(parse_metrics(text));
        check(parse_metrics(&text.replace('\n', "\r\n")));
    }

    /// `kind = 0` lines for every fixed kind not in `except` (010-R2a).
    fn zeros(except: &[&str]) -> String {
        KINDS
            .iter()
            .filter(|k| !except.contains(k))
            .fold(String::new(), |out, k| out + k + " = 0\n")
    }

    fn full() -> String {
        format!(
            "# comment\n\n\
[rounds]\ncode = 2\nsecurity = 1\n{}\n\
[findings.code]\nblocker = 1\nshould_fix = 3\nnit = 5\n\n\
[findings.security]\nblocker = 0\nshould_fix = 2\nnit = 7\n\n\
[lesson_covered]\ncount = 4\nids = [\"xtask-1\"]\n\n\
[simplify]\nfiles = 2\nlines = 31\n",
            zeros(&["code", "security"])
        )
    }
    #[test]
    fn full_block_gives_the_sums() {
        both(&full(), |m| {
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

    fn with_tokens(tokens: &str) -> String {
        format!("[simplify]\nlines = 1\n\n{tokens}")
    }

    const TOKENS: &str = "\
[tokens.main.\"m1\"]\ninput = 1\noutput = 20\ncache_read = 900000\ncache_create = 300\n\n\
[tokens.builder.\"m1\"]\ninput = 4000\noutput = 50000\ncache_read = 7000000\ncache_create = 600000\n\n\
[tokens.builder.\"m2\"]\ninput = 7\noutput = 80\ncache_read = 5000000\ncache_create = 900\n";

    #[test]
    fn tokens_sum_main_and_the_other_roles_without_cache_reads() {
        both(&with_tokens(TOKENS), |m| {
            assert_eq!(m.tok_main, Some(1 + 20 + 300));
            assert_eq!(m.tok_agents, Some(4000 + 50_000 + 600_000 + 7 + 80 + 900));
            assert!(
                !m.notes.iter().any(|n| n.contains("token")),
                "{:?}",
                m.notes
            );
        });
    }

    #[test]
    fn tokens_with_only_main_give_zero_agents() {
        let text = with_tokens(
            "[tokens.main.\"m1\"]\ninput = 1\noutput = 2\ncache_read = 3\ncache_create = 4\n",
        );
        both(&text, |m| {
            assert_eq!(m.tok_main, Some(7));
            assert_eq!(m.tok_agents, Some(0));
        });
    }

    #[test]
    fn no_tokens_table_gives_none_and_no_note() {
        for tokens in ["", "[tokens]\n"] {
            both(&with_tokens(tokens), |m| {
                assert_eq!(m.tok_main, None, "{tokens:?}");
                assert_eq!(m.tok_agents, None, "{tokens:?}");
                assert!(
                    !m.notes.iter().any(|n| n.contains("token")),
                    "{:?}",
                    m.notes
                );
            });
        }
    }

    #[test]
    fn unreadable_token_counts_give_none_and_a_note() {
        for bad in ["\"5\"", "-1"] {
            let text = with_tokens(&format!(
                "[tokens.main.\"m1\"]\ninput = {bad}\noutput = 2\ncache_read = 3\ncache_create = 4\n"
            ));
            both(&text, |m| {
                assert_eq!(m.tok_main, None, "{bad}");
                assert_eq!(m.tok_agents, None, "{bad}");
                let n = m.notes.iter().filter(|n| n.contains("token")).count();
                assert_eq!(n, 1, "{:?}", m.notes);
            });
        }
    }

    #[test]
    fn a_tokens_key_that_is_not_a_table_is_unreadable() {
        let text = "tokens = 5\n";
        both(text, |m| {
            assert_eq!(m.tok_main, None);
            assert_eq!(m.tok_agents, None);
            let n = m.notes.iter().filter(|n| n.contains("token")).count();
            assert_eq!(n, 1, "{:?}", m.notes);
        });
    }

    #[test]
    fn token_counts_above_u32_max_still_sum() {
        let big = u64::from(u32::MAX) + 10;
        let text = with_tokens(&format!(
            "[tokens.main.\"m1\"]\ninput = {big}\noutput = {big}\ncache_read = 0\ncache_create = 1\n\n\
[tokens.b.\"m1\"]\ninput = {big}\noutput = 0\ncache_read = 0\ncache_create = 0\n"
        ));
        both(&text, |m| {
            assert_eq!(m.tok_main, Some(2 * big + 1));
            assert_eq!(m.tok_agents, Some(big));
        });
    }

    #[test]
    fn an_empty_file_gives_dashes_and_the_rounds_note() {
        both("", |m| {
            assert_eq!(m.notes[0], "rounds are missing or unreadable");
            assert_eq!(
                LogMetrics {
                    notes: Vec::new(),
                    ..m
                },
                LogMetrics::default()
            );
        });
    }

    #[test]
    fn a_log_with_a_stale_block_is_not_read_as_metrics() {
        // 042-R4: the reader takes the metrics file, not a log; a block in a log is not toml.
        let text = "# log\n\n## Metrics\n\n```toml\n[rounds]\ncode = 1\n```\n";
        both(text, |m| {
            assert_eq!(m.rounds, None);
            assert_eq!(m.notes.len(), 1);
            assert!(m.notes[0].starts_with("the metrics file does not parse"));
        });
    }

    #[test]
    fn a_table_with_a_wrong_type_gives_dashes_and_a_note() {
        both("[rounds]\ncode = \"x\"\n", |m| {
            assert_eq!(m.rounds, None);
            assert_eq!(m.notes[0], "rounds are missing or unreadable");
        });
    }

    #[test]
    fn syntax_error_gives_dashes_and_a_note() {
        both("[rounds\ncode = 1\n", |m| {
            assert_eq!(m.rounds, None);
            assert_eq!(m.blocker, None);
            assert_eq!(m.lesson_covered, None);
            assert_eq!(m.simplify_lines, None);
            assert_eq!(m.notes.len(), 1);
            assert!(m.notes[0].starts_with("the metrics file does not parse"));
        });
    }

    #[test]
    fn missing_findings_table_with_zero_rounds_counts_zero() {
        let text = format!(
            "[rounds]\ncode = 0\nsecurity = 1\n{}\n\
[findings.security]\nblocker = 1\nshould_fix = 2\nnit = 3\n",
            zeros(&["code", "security"])
        );
        both(&text, |m| {
            assert_eq!(m.rounds, Some(1));
            assert_eq!(m.blocker, Some(1));
            assert_eq!(m.should_fix, Some(2));
            assert_eq!(m.nit, Some(3));
            assert!(m.notes.is_empty(), "{:?}", m.notes);
        });
    }

    #[test]
    fn missing_findings_table_with_rounds_makes_findings_dashes() {
        let text = format!(
            "[rounds]\ncode = 2\nsecurity = 1\n{}\n\
[findings.security]\nblocker = 1\nshould_fix = 2\nnit = 3\n\n\
[simplify]\nlines = 9\n",
            zeros(&["code", "security"])
        );
        both(&text, |m| {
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
        let text = format!(
            "[rounds]\ncode = 1\n{}\n\
[findings.code]\nblocker = 1\nshould_fix = 0\nnit = 0\n\n\
[findings.docs]\nblocker = 0\nshould_fix = 4\nnit = 0\n",
            zeros(&["code"])
        );
        both(&text, |m| {
            assert_eq!(m.blocker, Some(1));
            assert_eq!(m.should_fix, Some(4));
        });
    }

    #[test]
    fn missing_count_key_makes_that_column_a_dash() {
        let text = format!(
            "[rounds]\ncode = 1\n{}\n\
[findings.code]\nblocker = 2\nnit = 6\n",
            zeros(&["code"])
        );
        both(&text, |m| {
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
        let text = format!("backfilled = true\n\n[rounds]\n{}", zeros(&[]));
        both(&text, |m| {
            assert!(m.backfilled);
            assert_eq!(m.rounds, Some(0));
            assert_eq!(m.blocker, Some(0));
        });
        let text = format!("backfilled = false\n[rounds]\n{}", zeros(&[]));
        both(&text, |m| assert!(!m.backfilled));
    }

    #[test]
    fn fixed_kind_absent_everywhere_makes_findings_dashes_and_is_named() {
        // Like chunk 002's block: no rounds.spec and no findings.spec.
        let rounds = zeros(&["spec"]);
        let text =
            format!("[rounds]\n{rounds}\n[findings.code]\nblocker = 1\nshould_fix = 1\nnit = 1\n");
        both(&text, |m| {
            assert_eq!((m.blocker, m.should_fix, m.nit), (None, None, None));
            assert_eq!(m.notes, vec!["no findings table for: spec"]);
        });
    }

    #[test]
    fn extra_findings_kind_outside_the_fixed_list_still_counts() {
        let text = format!(
            "[rounds]\n{}\n[findings.extra]\nblocker = 0\nshould_fix = 0\nnit = 3\n",
            zeros(&[])
        );
        both(&text, |m| assert_eq!(m.nit, Some(3)));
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
            (3_000, "feat(xtask): read a chunk's metrics (#40)"),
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

    #[test]
    fn status_line_names_the_pr_or_an_open_chunk() {
        let pr = |t: &str| status_source(t);
        assert_eq!(pr("Historical: PR #73 (2026-12-06)"), Some(Source::Pr(73)));
        assert_eq!(pr("Historical: PR #1 (2026-11-17)."), Some(Source::Pr(1)));
        assert_eq!(pr("Living (2026-12-06)"), Some(Source::Open));
        assert_eq!(pr("Historical: PR # (x)"), None);
        assert_eq!(pr("Template (2026-12-05)"), None);
    }

    #[test]
    fn a_log_that_does_not_parse_is_a_note_and_has_no_source() {
        let root = fixture("badlog");
        write(&root, "docs/chunks/003-gone/log.toml", "title = \n");
        let text = report(&root).unwrap();
        assert!(text.contains("003-gone: the log does not parse"), "{text}");
    }

    #[test]
    fn commit_lines_parse_and_a_bad_line_is_skipped() {
        let list = parse_commits("100\tdocs: a (#1)\nbad line\n200\tb\tc\r\n");
        assert_eq!(list, commits(&[(100, "docs: a (#1)"), (200, "b\tc")]));
    }

    #[test]
    fn merge_is_found_by_pr_number_not_by_prefix() {
        let main = commits(&[
            (5, "docs: mention the old (#4) fix"),
            (10, "Merge pull request #4 from a/b"),
            (20, "feat: x (#40)"),
            (30, "feat: y (#40) (#4)"),
            (40, "feat: z (#7)"),
        ]);
        assert_eq!(merge_time(&main, 4), Some(10));
        assert_eq!(merge_time(&main, 40), Some(20));
        assert_eq!(merge_time(&main, 7), Some(40));
        assert_eq!(merge_time(&main, 1), None);
    }

    /// Lesson xtask-11: every command gets the root from `repository_root`, which clears
    /// git's local environment. Nothing else may ask git for the top level.
    #[test]
    fn only_metrics_asks_git_for_the_repository_root() {
        // Built in two parts so this file's test does not match itself.
        let needle = concat!("show-", "toplevel");
        let mut files = Vec::new();
        let mut dirs = vec![Path::new(env!("CARGO_MANIFEST_DIR")).join("src")];
        while let Some(dir) = dirs.pop() {
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.is_dir() {
                    dirs.push(path);
                } else if path.extension().is_some_and(|e| e == "rs") {
                    files.push(path);
                }
            }
        }
        assert!(files.len() > 10, "found only {} source files", files.len());
        let mut offenders = Vec::new();
        for path in &files {
            let text = std::fs::read_to_string(path).unwrap();
            let count = text.matches(needle).count();
            let allowed = usize::from(path.file_name().is_some_and(|n| n == "metrics.rs"));
            if count > allowed {
                offenders.push(format!("{} ({count})", path.display()));
            }
        }
        assert!(
            offenders.is_empty(),
            "ask git for the root only in metrics::repository_root_args: {offenders:?}"
        );
        let own =
            std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("src/metrics.rs"))
                .unwrap();
        let args_fn = own.split("fn repository_root_args").nth(1).unwrap();
        let body = args_fn.split("\n}\n").next().unwrap();
        assert!(
            body.contains(needle),
            "the one use is not in repository_root_args"
        );
    }

    #[test]
    fn git_commands_are_reads_or_fetches_of_digit_refs() {
        let fetches = [fetch_main_args(), fetch_pr_args(12)];
        let reads = [
            repository_root_args(),
            log_args(ORIGIN_MAIN),
            log_args(&format!("abc123..{}", pr_ref(12))),
            log_args(&format!("{ORIGIN_MAIN}..HEAD")),
            fallback_log_args(&pr_ref(12)),
            merge_base_args(&pr_ref(12)),
            verify_args(&pr_ref(12)),
            verify_args(ORIGIN_MAIN),
        ];
        for args in &reads {
            assert!(
                ["log", "rev-parse", "merge-base"].contains(&args[0].as_str()),
                "{args:?}"
            );
        }
        for args in &fetches {
            assert_eq!(args[0], "fetch");
            for flag in [
                "--no-write-fetch-head",
                "--no-tags",
                "--no-auto-maintenance",
            ] {
                assert!(args.iter().any(|a| a == flag), "{flag} missing: {args:?}");
            }
        }
        assert_eq!(pr_ref(12), "refs/pull/12/head");
        assert_eq!(
            fetch_pr_args(12),
            [
                "fetch",
                "--no-write-fetch-head",
                "--no-tags",
                "--no-auto-maintenance",
                "--",
                "origin",
                "pull/12/head:refs/pull/12/head"
            ]
        );
        assert_eq!(
            fetch_main_args(),
            [
                "fetch",
                "--no-write-fetch-head",
                "--no-tags",
                "--no-auto-maintenance",
                "--",
                "origin",
                "main"
            ]
        );
    }

    #[test]
    fn git_runs_without_the_callers_repository_variables() {
        // Ask git which variables it treats as local to a repository.
        let out = std::process::Command::new("git")
            .args(["rev-parse", "--local-env-vars"])
            .output()
            .expect("run git");
        assert!(out.status.success());
        let local: Vec<String> = String::from_utf8_lossy(&out.stdout)
            .lines()
            .map(str::to_string)
            .filter(|l| !l.is_empty())
            .collect();
        assert!(local.iter().any(|v| v == "GIT_DIR"), "{local:?}");
        // The command `git_output` runs, not just the helper.
        // Mutation: removing the `scrub_git_env` call from either command fails here.
        for cmd in [
            git_command(Path::new("."), &log_args(ORIGIN_MAIN)),
            repository_root_command(),
        ] {
            let removed: Vec<_> = cmd
                .get_envs()
                .filter(|(_, v)| v.is_none())
                .map(|(k, _)| k.to_string_lossy().into_owned())
                .collect();
            for var in &local {
                assert!(removed.iter().any(|k| k == var), "{var} not removed");
            }
        }
    }

    #[test]
    fn scrub_removes_internal_super_prefix() {
        // A literal name: the host's git may not list it, so the test above
        // cannot see it missing.
        let cmd = git_command(Path::new("."), &log_args(ORIGIN_MAIN));
        assert!(
            cmd.get_envs()
                .any(|(k, v)| k == "GIT_INTERNAL_SUPER_PREFIX" && v.is_none()),
            "GIT_INTERNAL_SUPER_PREFIX not removed"
        );
    }

    #[test]
    fn the_root_keeps_trailing_blanks_and_loses_one_line_ending() {
        let root = |s: &str| parse_repository_root(s.as_bytes());
        assert_eq!(root("/a/b\n"), PathBuf::from("/a/b"));
        assert_eq!(root("/a/b \n"), PathBuf::from("/a/b "));
        assert_eq!(root("/a/b\r\n"), PathBuf::from("/a/b"));
        assert_eq!(root("/a/b\n\n"), PathBuf::from("/a/b\n"));
    }

    #[test]
    fn a_failed_fetch_warning_carries_the_first_stderr_line() {
        let w = fetch_warning(&fetch_main_args(), " fatal: no remote \nhint: more\n");
        assert_eq!(
            w,
            "xtask: `git fetch --no-write-fetch-head --no-tags --no-auto-maintenance -- origin main` failed (fatal: no remote); continuing without it"
        );
        assert!(fetch_warning(&fetch_main_args(), "").ends_with("failed; continuing without it"));
    }

    #[test]
    fn a_failed_fallback_note_names_the_call_and_the_git_version() {
        let args = fallback_log_args("refs/pull/3/head");
        let note = fallback_note(&args, "fatal: bad option\nmore\n");
        assert!(note.starts_with("`git log "), "{note}");
        assert!(
            note.contains("failed (fatal: bad option); git 2.38"),
            "{note}"
        );
        assert!(!note.contains("more"), "{note}");
        let bare = fallback_note(&args, "");
        assert!(bare.contains("failed; git 2.38 or newer"), "{bare}");
        assert!(!bare.contains("()"), "{bare}");
    }

    #[test]
    fn a_failed_fallback_call_yields_a_note_and_a_good_one_does_not() {
        let args = fallback_log_args("refs/pull/3/head");
        let (c, note) = fallback_result(&args, Err("fatal: x".to_string()));
        assert_eq!(c.len(), 0);
        assert!(note.is_some_and(|n| n.contains("fatal: x")));
        let (c, note) = fallback_result(&args, Ok("5\tfix: a\n".to_string()));
        assert_eq!(c.len(), 1);
        assert_eq!(note, None);
    }

    // ---- a fixture repository ----

    use std::process::Command as P;

    fn git(root: &Path, args: &[&str], time: Option<i64>) -> String {
        let mut cmd = P::new("git");
        cmd.current_dir(root)
            .args(["-c", "commit.gpgsign=false", "-c", "user.name=t"])
            .args(["-c", "user.email=t@example.invalid"])
            .args(args)
            .env("GIT_CONFIG_GLOBAL", "/dev/null")
            .env("GIT_CONFIG_NOSYSTEM", "1");
        scrub_git_env(&mut cmd);
        if let Some(t) = time {
            let date = format!("@{t} +0000");
            cmd.env("GIT_COMMITTER_DATE", &date)
                .env("GIT_AUTHOR_DATE", &date);
        }
        let out = cmd.output().unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8(out.stdout).unwrap().trim().to_string()
    }

    fn commit(root: &Path, subject: &str, time: i64) {
        git(
            root,
            &["commit", "--allow-empty", "-q", "-m", subject],
            Some(time),
        );
    }

    fn write(root: &Path, rel: &str, text: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    fn ok_block() -> String {
        format!(
            "[rounds]\ncode = 1\n{}\n\
[findings.code]\nblocker = 1\nshould_fix = 2\nnit = 3\n\n\
[lesson_covered]\ncount = 4\n\n[simplify]\nlines = 5\n",
            zeros(&["code"])
        )
    }

    /// A fixture repository root, deleted when dropped, also on a failed test.
    struct Fixture(PathBuf);

    impl std::ops::Deref for Fixture {
        type Target = PathBuf;
        fn deref(&self) -> &PathBuf {
            &self.0
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn empty_root(name: &str) -> Fixture {
        let root =
            std::env::temp_dir().join(format!("xtask-metrics-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).unwrap();
        Fixture(root)
    }

    /// Chunk 000 (research shape, merge commit), 001 (build shape, squash
    /// merge), 002 (open, unreadable block), 003 (no log.toml).
    fn fixture(name: &str) -> Fixture {
        let root = empty_root(name);
        git(&root, &["init", "-q", "-b", "main"], None);

        // Folders created out of order on purpose.
        write(&root, "docs/chunks/003-gone/spec.md", "x\n");
        write(&root, "docs/chunks/README.md", "x\n");
        write(&root, "docs/chunks/_template/log.toml", "x\n");
        write(
            &root,
            "docs/chunks/001-build/log.toml",
            "title = \"x\"\nstatus = \"Historical: PR #2 (d)\"\n",
        );
        write(&root, "docs/chunks/001-build/metrics.toml", &ok_block());
        write(
            &root,
            "docs/chunks/000-research/log.toml",
            "title = \"x\"\nstatus = \"Historical: PR #1 (d)\"\n",
        );
        write(
            &root,
            "docs/chunks/000-research/metrics.toml",
            &ok_block().replace("[rounds]", "backfilled = true\n\n[rounds]"),
        );
        write(
            &root,
            "docs/chunks/002-open/log.toml",
            "title = \"x\"\nstatus = \"Living (d)\"\n",
        );
        write(&root, "docs/chunks/002-open/metrics.toml", "[rounds\n");

        let b = 100_000;
        commit(&root, "init", b - 1);
        // Old history before every branch: a walk that ignores the merge base
        // would wrongly take it as the start of a chunk without one.
        commit(&root, "docs: start chunk 099 (#0)", b - 1);
        git(&root, &["checkout", "-q", "-b", "pr1"], None);
        commit(&root, "docs: start chunk 000 (#1)", b);
        commit(&root, "docs: accept the r spec (#1)", b + 300);
        commit(&root, "docs: add the r plan (#1)", b + 900);
        commit(&root, "docs: write the findings (#1)", b + 1_800);
        commit(
            &root,
            "docs: record the lessons of chunk 000 (#1)",
            b + 3_600,
        );
        commit(&root, "docs: close out chunk 000 (#1)", b + 4_500);
        git(&root, &["update-ref", "refs/pull/1/head", "HEAD"], None);
        git(&root, &["checkout", "-q", "main"], None);
        git(
            &root,
            &[
                "merge",
                "--no-ff",
                "-q",
                "-m",
                "Merge pull request #1 from x/y",
                "pr1",
            ],
            Some(b + 4_500 + 90_000),
        );

        let c = 1_000_000;
        git(&root, &["checkout", "-q", "-b", "pr2"], None);
        commit(&root, "docs: start chunk 001 (#2)", c + 1_000);
        commit(&root, "docs: accept the b spec (#2)", c + 1_600);
        commit(&root, "docs: add the b plan (#2)", c + 2_200);
        commit(&root, "feat: one (#2)", c + 5_800);
        commit(&root, "feat: two (#2)", c + 9_400);
        commit(&root, "refactor: simplify (#2)", c + 10_000);
        commit(&root, "fix: review (#2)", c + 13_000);
        commit(
            &root,
            "docs: record the lessons of chunk 001 (#2)",
            c + 14_400,
        );
        commit(&root, "docs: close out chunk 001 (#2)", c + 18_000);
        git(&root, &["update-ref", "refs/pull/2/head", "HEAD"], None);
        // A squash merge: the branch's commits are not in main's history.
        git(&root, &["checkout", "-q", "main"], None);
        commit(&root, "feat: build thing (#2)", c + 25_200);
        // A stage subject on main before the work branch: the open-chunk walk
        // must stop at origin/main and not count it.
        commit(&root, "docs: add the z plan (#9)", 2_000_900);
        git(
            &root,
            &["update-ref", "refs/remotes/origin/main", "HEAD"],
            None,
        );

        git(&root, &["checkout", "-q", "-b", "work"], None);
        commit(&root, "docs: start chunk 002 (#3)", 2_000_000);
        commit(&root, "docs: accept the o spec (#3)", 2_000_600);
        root
    }

    /// Chunk 004: a PR whose history has no `docs: start chunk` commit.
    fn add_chunk_without_start(root: &Path) {
        write(
            root,
            "docs/chunks/004-nostart/log.toml",
            "title = \"x\"\nstatus = \"Historical: PR #3 (d)\"\n",
        );
        write(root, "docs/chunks/004-nostart/metrics.toml", &ok_block());
        let d = 3_000_000;
        git(root, &["checkout", "-q", "main"], None);
        git(root, &["checkout", "-q", "-b", "pr3"], None);
        commit(root, "docs: accept the n spec (#4)", d + 600);
        commit(root, "docs: add the n plan (#4)", d + 1_200);
        commit(root, "feat: n (#4)", d + 2_400);
        commit(
            root,
            "docs: record the lessons of chunk 004 (#4)",
            d + 3_600,
        );
        commit(root, "docs: close out chunk 004 (#4)", d + 4_200);
        git(root, &["update-ref", "refs/pull/3/head", "HEAD"], None);
        git(root, &["checkout", "-q", "work"], None);
    }

    fn rows(report: &str) -> Vec<Vec<String>> {
        report
            .lines()
            .map(|l| l.split_whitespace().map(str::to_string).collect::<Vec<_>>())
            .filter(|r| !r.is_empty())
            .collect()
    }

    fn row<'a>(rows: &'a [Vec<String>], id: &str) -> &'a [String] {
        rows.iter()
            .find(|r| r[0] == id)
            .unwrap_or_else(|| panic!("no row {id}"))
    }

    #[test]
    fn report_has_one_exact_row_per_chunk_in_number_order() {
        let root = fixture("report");
        let text = report(&root).unwrap();
        let rows = rows(&text);
        let ids: Vec<&str> = rows
            .iter()
            .map(|r| r[0].as_str())
            .filter(|id| id.starts_with("00") && !id.ends_with(':'))
            .collect();
        assert_eq!(ids, ["000-research*", "001-build", "002-open", "003-gone"]);

        let head: Vec<&str> = rows[0].iter().map(String::as_str).collect();
        assert_eq!(
            head,
            [
                "chunk",
                "rounds",
                "blocker",
                "should_fix",
                "nit",
                "lessons",
                "simplify",
                "tok-main",
                "tok-agents",
                "spec",
                "plan",
                "work",
                "review",
                "compound",
                "close-out",
                "work+review",
                "plan-pause",
                "go-ahead"
            ]
        );
        for r in &rows[1..] {
            if r[0].starts_with("00") && !r[0].ends_with(':') {
                assert_eq!(r.len(), head.len(), "{r:?}");
            }
        }
        assert_eq!(
            row(&rows, "000-research*")[1..],
            [
                "1", "1", "2", "3", "4", "5", "-", "-", "5m", "10m", "-", "-", "30m", "15m", "15m",
                "15m", "1d01h"
            ]
        );
        assert_eq!(
            row(&rows, "001-build")[1..],
            [
                "1", "1", "2", "3", "4", "5", "-", "-", "10m", "10m", "2h00m", "1h00m", "23m",
                "1h00m", "3h00m", "1h00m", "2h00m"
            ]
        );
        assert_eq!(
            row(&rows, "002-open")[1..],
            [
                "-", "-", "-", "-", "-", "-", "-", "-", "10m", "-", "-", "-", "-", "-", "-", "-",
                "-"
            ]
        );
        assert_eq!(row(&rows, "003-gone")[1..], ["-"; 17]);
    }

    #[test]
    fn a_chunk_without_metrics_toml_prints_dashes_even_with_a_stale_block_in_its_log() {
        let root = fixture("stale");
        write(
            &root,
            "docs/chunks/003-gone/log.toml",
            "title = \"x\"\nstatus = \"Living (d)\"\n\n## Metrics\n\n```toml\n[rounds]\ncode = 1\n```\n",
        );
        let text = report(&root).unwrap();
        let rows = rows(&text);
        assert_eq!(row(&rows, "003-gone")[1..9], ["-"; 8]);
        assert!(text.contains("003-gone: no metrics.toml"), "{text}");
    }

    #[test]
    fn report_notes_unreadable_data_and_explains_the_waits() {
        let root = fixture("notes");
        let text = report(&root).unwrap();
        assert!(
            text.contains("002-open: the metrics file does not parse"),
            "{text}"
        );
        assert!(text.contains("003-gone: no log.toml"), "{text}");
        assert!(text.contains("003-gone: no metrics.toml"), "{text}");
        assert!(text.contains("spec-approval wait is inside spec"), "{text}");
        assert!(
            text.contains("pause before review is inside review"),
            "{text}"
        );
        assert!(
            text.contains("plan pause (plan commit to the first step commit) is part of work"),
            "{text}"
        );
    }

    #[test]
    fn report_does_not_change_the_repository() {
        let root = fixture("readonly");
        let before =
            git(&root, &["for-each-ref"], None) + &git(&root, &["status", "--short"], None);
        report(&root).unwrap();
        let after = git(&root, &["for-each-ref"], None) + &git(&root, &["status", "--short"], None);
        assert_eq!(before, after);
    }

    #[test]
    fn a_missing_pr_ref_and_origin_main_give_dashes_and_a_note() {
        let root = fixture("noref");
        git(&root, &["update-ref", "-d", "refs/pull/2/head"], None);
        git(
            &root,
            &["update-ref", "-d", "refs/remotes/origin/main"],
            None,
        );
        let text = report(&root).unwrap();
        let rows = rows(&text);
        assert_eq!(row(&rows, "001-build")[9..], ["-"; 9]);
        assert!(
            text.contains("001-build: refs/pull/2/head is not local"),
            "{text}"
        );
        assert!(!text.contains("start chunk"), "{text}");
    }

    #[test]
    fn open_chunk_walk_excludes_origin_main() {
        let root = fixture("openrange");
        let text = report(&root).unwrap();
        let rows = rows(&text);
        // spec 10m from start to accept; plan "-": the plan commit on main
        // is not in the chunk's commits.
        assert_eq!(row(&rows, "002-open")[9], "10m", "{text}");
        assert_eq!(row(&rows, "002-open")[10], "-", "{text}");
    }

    #[test]
    fn missing_origin_main_alone_gives_a_note_for_pr_and_open_chunks() {
        let root = fixture("nomain");
        git(
            &root,
            &["update-ref", "-d", "refs/remotes/origin/main"],
            None,
        );
        let text = report(&root).unwrap();
        let rows = rows(&text);
        assert_eq!(row(&rows, "001-build")[9..], ["-"; 9], "{text}");
        assert_eq!(row(&rows, "002-open")[9..], ["-"; 9], "{text}");
        for id in ["001-build", "002-open"] {
            assert!(
                text.contains(&format!(
                    "{id}: origin/main is not available: stage times are `-`"
                )),
                "{text}"
            );
        }
    }

    #[test]
    fn a_chunk_without_a_start_commit_keeps_its_other_stage_times() {
        let root = fixture("nostart");
        add_chunk_without_start(&root);
        let text = report(&root).unwrap();
        let rows = rows(&text);
        // spec "-" (no start commit), plan 10m, work and review "-" (no
        // simplify commit), compound 20m, close-out 10m, work+review 20m,
        // plan pause 20m, go-ahead "-" (no merge).
        assert_eq!(
            row(&rows, "004-nostart")[9..],
            ["-", "10m", "-", "-", "20m", "10m", "20m", "20m", "-"],
            "{text}"
        );
    }

    #[test]
    fn report_fails_without_a_chunks_folder() {
        let root = empty_root("empty");
        assert!(report(&root).is_err());
    }
}
