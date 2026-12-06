//! `cargo xtask tokens`: sums Claude Code session-log tokens of one chunk by
//! role and model (spec 011). The aggregation core reads strings; `collect`
//! and `run` do the file and git reads. Read-only, no network (011-R5).

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};

/// The four token counts of one (role, model) pair, or of one message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Counts {
    pub(crate) input: u64,
    pub(crate) output: u64,
    pub(crate) cache_read: u64,
    pub(crate) cache_create: u64,
}

impl Counts {
    /// Field-wise sum; `None` when any field overflows.
    fn checked_add(self, other: Counts) -> Option<Counts> {
        Some(Counts {
            input: self.input.checked_add(other.input)?,
            output: self.output.checked_add(other.output)?,
            cache_read: self.cache_read.checked_add(other.cache_read)?,
            cache_create: self.cache_create.checked_add(other.cache_create)?,
        })
    }
}

/// Which `gitBranch` values belong to the chunk.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Branch {
    /// Starts `chunk/<issue>-`; holds the issue digits.
    Prefix(String),
    /// Exactly this name.
    Exact(String),
}

impl Branch {
    fn matches(&self, name: &str) -> bool {
        match self {
            Branch::Prefix(issue) => name
                .strip_prefix("chunk/")
                .and_then(|rest| rest.strip_prefix(issue.as_str()))
                .is_some_and(|rest| rest.starts_with('-')),
            Branch::Exact(exact) => name == exact,
        }
    }
}

/// Sums per (role, model), sorted by role then model.
pub(crate) type Totals = BTreeMap<(String, String), Counts>;

/// Running sums plus the message ids seen so far.
#[derive(Debug, Default)]
pub(crate) struct Acc {
    seen: HashMap<String, Counts>,
    totals: Totals,
}

fn valid_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b':' | b'-'))
}

impl Acc {
    /// Adds every matching `assistant` line of one file. `source` names the
    /// file in errors; lines count from 1.
    pub(crate) fn add_text(
        &mut self,
        role: &str,
        source: &str,
        text: &str,
        branch: &Branch,
    ) -> Result<(), String> {
        for (index, raw) in text.lines().enumerate() {
            if raw.trim().is_empty() {
                continue;
            }
            let at = format!("{source}:{}", index + 1);
            let value: serde_json::Value =
                serde_json::from_str(raw).map_err(|e| format!("{at}: not JSON: {e}"))?;
            if value.get("type").and_then(|v| v.as_str()) != Some("assistant") {
                continue;
            }
            let on_branch = value
                .get("gitBranch")
                .and_then(|v| v.as_str())
                .is_some_and(|name| branch.matches(name));
            if !on_branch {
                continue;
            }
            let message = value
                .get("message")
                .ok_or_else(|| format!("{at}: assistant line without `message`"))?;
            let model = message
                .get("model")
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("{at}: `message.model` missing or not a string"))?;
            if model == "<synthetic>" {
                continue;
            }
            let id = message
                .get("id")
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("{at}: `message.id` missing or not a string"))?;
            if !valid_name(role) {
                return Err(format!("{at}: role name {role:?} is not [A-Za-z0-9._:-]+"));
            }
            if !valid_name(model) {
                return Err(format!(
                    "{at}: model name {model:?} is not [A-Za-z0-9._:-]+"
                ));
            }
            let usage = message
                .get("usage")
                .ok_or_else(|| format!("{at}: `message.usage` missing"))?;
            let count = |key: &str| {
                usage
                    .get(key)
                    .and_then(serde_json::Value::as_u64)
                    .ok_or_else(|| {
                        format!("{at}: `usage.{key}` missing or not a non-negative integer")
                    })
            };
            let counts = Counts {
                input: count("input_tokens")?,
                output: count("output_tokens")?,
                cache_read: count("cache_read_input_tokens")?,
                cache_create: count("cache_creation_input_tokens")?,
            };
            if let Some(first) = self.seen.get(id) {
                if *first != counts {
                    return Err(format!(
                        "{at}: message id {id} was seen with different counts"
                    ));
                }
                continue;
            }
            self.seen.insert(id.to_string(), counts);
            let sum = self
                .totals
                .entry((role.to_string(), model.to_string()))
                .or_default();
            *sum = sum
                .checked_add(counts)
                .ok_or_else(|| format!("{at}: token sum overflows u64"))?;
        }
        Ok(())
    }

    /// Ends the run; no matching line at all is an error.
    pub(crate) fn finish(self) -> Result<Totals, String> {
        if self.totals.is_empty() {
            return Err("no matching assistant line found (wrong chunk or log directory?)".into());
        }
        Ok(self.totals)
    }
}

/// The TOML fragment of spec §4.3.
pub(crate) fn render(totals: &Totals) -> String {
    let mut out = String::new();
    for (n, ((role, model), c)) in totals.iter().enumerate() {
        if n > 0 {
            out.push('\n');
        }
        let _ = write!(
            out,
            "[tokens.\"{role}\".\"{model}\"]\ninput = {}\noutput = {}\ncache_read = {}\ncache_create = {}\n",
            c.input, c.output, c.cache_read, c.cache_create
        );
    }
    out
}

/// The issue number of a chunk: the digits of the first `#<digits>` on the
/// `**Issue:**` line of its `spec.md` (spec 4.1).
pub(crate) fn parse_issue(spec: &str) -> Result<String, String> {
    let line = spec
        .lines()
        .find(|l| l.starts_with("- **Issue:**"))
        .ok_or("spec.md has no `- **Issue:**` line; use --branch")?;
    for (i, _) in line.match_indices('#') {
        let digits: String = line[i + 1..]
            .chars()
            .take_while(char::is_ascii_digit)
            .collect();
        if !digits.is_empty() {
            return Ok(digits);
        }
    }
    Err(format!(
        "the Issue line has no `#<digits>` (`{}`); use --branch",
        line.trim()
    ))
}

/// The default log directory: `<home>/.claude/projects/` plus the root of the
/// main checkout (the parent of the git common directory) with `/` as `-`.
pub(crate) fn logs_dir(common_git_dir: &Path, home: &Path) -> PathBuf {
    let root = common_git_dir.parent().unwrap_or(common_git_dir);
    let mangled = root.to_string_lossy().replace('/', "-");
    home.join(".claude").join("projects").join(mangled)
}

fn common_dir_args() -> Vec<String> {
    ["rev-parse", "--path-format=absolute", "--git-common-dir"]
        .map(String::from)
        .to_vec()
}

/// `logs_dir`, required to exist; the error names `--logs`.
fn default_logs_dir(common_git_dir: &Path, home: &Path) -> Result<PathBuf, String> {
    let dir = logs_dir(common_git_dir, home);
    if dir.is_dir() {
        Ok(dir)
    } else {
        Err(format!(
            "{}: the default log directory is missing or not a directory; name it with --logs",
            dir.display()
        ))
    }
}

fn read_text(path: &Path) -> Result<String, String> {
    std::fs::read_to_string(path).map_err(|e| format!("{}: cannot read: {e}", path.display()))
}

/// The entries of `dir` that are files named `*<suffix>`, sorted by name.
fn files_ending(dir: &Path, suffix: &str) -> Result<Vec<PathBuf>, String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("{}: cannot list: {e}", dir.display()))?;
    let mut found = Vec::new();
    for entry in entries {
        let entry = entry.map_err(|e| format!("{}: cannot list: {e}", dir.display()))?;
        let path = entry.path();
        let named = path
            .file_name()
            .and_then(|n| n.to_str())
            .is_some_and(|n| n.ends_with(suffix));
        // `DirEntry::file_type` does not follow symlinks: a link is not read.
        let is_file = entry.file_type().is_ok_and(|t| t.is_file());
        if named && is_file {
            found.push(path);
        }
    }
    found.sort();
    Ok(found)
}

/// The `agentType` of a subagent's `.meta.json` (spec 4.2).
fn agent_type(meta: &Path) -> Result<String, String> {
    let text = read_text(meta)?;
    let value: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| format!("{}: not JSON: {e}", meta.display()))?;
    value
        .get("agentType")
        .and_then(|v| v.as_str())
        .map(String::from)
        .ok_or_else(|| format!("{}: `agentType` missing or not a string", meta.display()))
}

/// Sums every session of `dir` (and its subagents) for `branch`.
pub(crate) fn collect(dir: &Path, branch: &Branch) -> Result<Totals, String> {
    let mut acc = Acc::default();
    for session in files_ending(dir, ".jsonl")? {
        let text = read_text(&session)?;
        acc.add_text("main", &session.display().to_string(), &text, branch)?;
        let Some(stem) = session.file_stem() else {
            continue;
        };
        let subagents = dir.join(stem).join("subagents");
        if !subagents.is_dir() {
            continue;
        }
        for sub in files_ending(&subagents, ".jsonl")? {
            let is_agent = sub
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("agent-"));
            if !is_agent {
                continue;
            }
            let meta = sub.with_extension("meta.json");
            let role = agent_type(&meta)?;
            let text = read_text(&sub)?;
            acc.add_text(&role, &sub.display().to_string(), &text, branch)?;
        }
    }
    acc.finish()
}

/// The one folder `docs/chunks/<number>-*` of the checkout at `root`.
fn chunk_folder(root: &Path, number: &str) -> Result<PathBuf, String> {
    let chunks = root.join("docs").join("chunks");
    let prefix = format!("{number}-");
    let mut found: Vec<PathBuf> = std::fs::read_dir(&chunks)
        .map_err(|e| format!("{}: cannot list: {e}", chunks.display()))?
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter(|p| {
            p.is_dir()
                && p.file_name()
                    .and_then(|n| n.to_str())
                    .is_some_and(|n| n.starts_with(&prefix))
        })
        .collect();
    found.sort();
    match found.len() {
        1 => Ok(found.remove(0)),
        0 => Err(format!("no folder docs/chunks/{prefix}* found")),
        _ => Err(format!("more than one folder docs/chunks/{prefix}*")),
    }
}

/// `cargo xtask tokens <number> [--branch <name>] [--logs <dir>]`.
pub(crate) fn run(number: &str, branch: Option<&str>, logs: Option<&str>) -> Result<(), String> {
    let root = crate::metrics::repository_root()?;
    let folder = chunk_folder(&root, number)?;
    let branch = if let Some(name) = branch {
        Branch::Exact(name.to_string())
    } else {
        let spec = folder.join("spec.md");
        Branch::Prefix(parse_issue(&read_text(&spec)?)?)
    };
    let dir = if let Some(dir) = logs {
        PathBuf::from(dir)
    } else {
        let home = std::env::var_os("HOME")
            .ok_or("HOME is not set; name the log directory with --logs")?;
        let out = crate::metrics::git_command(&root, &common_dir_args())
            .output()
            .map_err(|e| format!("cannot run git: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "`git rev-parse --git-common-dir` failed: {}",
                String::from_utf8_lossy(&out.stderr).trim()
            ));
        }
        let common = String::from_utf8_lossy(&out.stdout);
        default_logs_dir(Path::new(common.trim_end()), Path::new(&home))?
    };
    let totals = collect(&dir, &branch)?;
    print!("{}", render(&totals));
    eprintln!("totals are a snapshot of the logs when this ran; sessions still open can add more");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const B: &str = "chunk/41-token-usage";

    fn line(id: &str, model: &str, branch: &str, c: [u64; 4]) -> String {
        format!(
            r#"{{"type":"assistant","gitBranch":"{branch}","extra":{{"k":1}},"message":{{"id":"{id}","model":"{model}","content":[],"usage":{{"input_tokens":{},"output_tokens":{},"cache_read_input_tokens":{},"cache_creation_input_tokens":{},"service_tier":"x"}}}}}}"#,
            c[0], c[1], c[2], c[3]
        )
    }

    fn prefix() -> Branch {
        Branch::Prefix("41".into())
    }

    /// Runs `f` on the LF text and on its CRLF copy (xtask-2).
    fn both(text: &str, f: impl Fn(&str)) {
        f(text);
        f(&text.replace('\n', "\r\n"));
    }

    fn counts(i: u64, o: u64, r: u64, c: u64) -> Counts {
        Counts {
            input: i,
            output: o,
            cache_read: r,
            cache_create: c,
        }
    }

    fn run(role: &str, text: &str, branch: &Branch) -> Result<Totals, String> {
        let mut acc = Acc::default();
        acc.add_text(role, "f.jsonl", text, branch)?;
        acc.finish()
    }

    fn err(text: &str, branch: &Branch) -> String {
        run("main", text, branch).expect_err("must fail")
    }

    #[test]
    fn duplicate_lines_of_one_id_count_once() {
        let l = line("m1", "mod-a", B, [1, 2, 3, 4]);
        both(&format!("{l}\n{l}\n{l}\n"), |t| {
            let totals = run("main", t, &prefix()).unwrap();
            assert_eq!(totals.len(), 1);
            assert_eq!(totals[&("main".into(), "mod-a".into())], counts(1, 2, 3, 4));
        });
    }

    #[test]
    fn duplicate_id_across_files_counts_once() {
        let l = line("m1", "mod-a", B, [1, 2, 3, 4]);
        let mut acc = Acc::default();
        acc.add_text("main", "a.jsonl", &l, &prefix()).unwrap();
        acc.add_text("main", "b.jsonl", &l, &prefix()).unwrap();
        let totals = acc.finish().unwrap();
        assert_eq!(totals[&("main".into(), "mod-a".into())], counts(1, 2, 3, 4));
    }

    #[test]
    fn models_and_roles_are_kept_apart() {
        let text = format!(
            "{}\n{}\n{}\n",
            line("m1", "mod-a", B, [1, 0, 0, 0]),
            line("m2", "mod-b", B, [10, 0, 0, 0]),
            line("m3", "mod-a", B, [100, 0, 0, 0]),
        );
        both(&text, |t| {
            let mut acc = Acc::default();
            acc.add_text("main", "a", t, &prefix()).unwrap();
            let other = line("m4", "mod-a", B, [1000, 0, 0, 0]);
            acc.add_text("builder", "b", &other, &prefix()).unwrap();
            let totals = acc.finish().unwrap();
            assert_eq!(totals.len(), 3);
            assert_eq!(totals[&("main".into(), "mod-a".into())].input, 101);
            assert_eq!(totals[&("main".into(), "mod-b".into())].input, 10);
            assert_eq!(totals[&("builder".into(), "mod-a".into())].input, 1000);
        });
    }

    #[test]
    fn a_line_of_another_branch_is_ignored() {
        let text = format!(
            "{}\n{}\n",
            line("m1", "mod-a", "main", [5, 5, 5, 5]),
            line("m2", "mod-a", B, [1, 2, 3, 4]),
        );
        both(&text, |t| {
            let totals = run("main", t, &prefix()).unwrap();
            assert_eq!(totals[&("main".into(), "mod-a".into())], counts(1, 2, 3, 4));
        });
    }

    #[test]
    fn a_line_without_branch_is_ignored() {
        let text = format!(
            "{}\n{}\n",
            r#"{"type":"assistant","message":{"id":"x"}}"#,
            line("m2", "mod-a", B, [1, 2, 3, 4]),
        );
        both(&text, |t| {
            assert!(run("main", t, &prefix()).is_ok());
        });
    }

    #[test]
    fn branch_prefix_needs_the_issue_and_a_dash() {
        let p = prefix();
        assert!(p.matches("chunk/41-x"));
        assert!(!p.matches("chunk/410-x"));
        assert!(!p.matches("chunk/4-x"));
        assert!(!p.matches("chunk/41"));
        assert!(!p.matches("xchunk/41-x"));
        let text = line("m1", "mod-a", "chunk/410-x", [1, 1, 1, 1]);
        both(&text, |t| {
            assert!(err(t, &p).contains("no matching"));
        });
    }

    #[test]
    fn branch_exact_matches_only_the_whole_name() {
        let e = Branch::Exact("chunk/40-xtask-metrics-table".into());
        assert!(e.matches("chunk/40-xtask-metrics-table"));
        assert!(!e.matches("chunk/40-xtask-metrics-table2"));
        assert!(!e.matches("chunk/40-"));
        let text = format!(
            "{}\n{}\n",
            line("m1", "mod-a", "chunk/40-xtask-metrics-table", [1, 2, 3, 4]),
            line("m2", "mod-a", "chunk/40-xtask-metrics-table2", [9, 9, 9, 9]),
        );
        both(&text, |t| {
            let totals = run("main", t, &e).unwrap();
            assert_eq!(totals[&("main".into(), "mod-a".into())], counts(1, 2, 3, 4));
        });
    }

    #[test]
    fn unknown_line_types_and_keys_are_ignored() {
        let text = format!(
            "{}\n{}\n\n{}\n{}\n",
            r#"{"type":"cost-state","gitBranch":"chunk/41-x","modelUsage":{}}"#,
            r#"{"type":"user","gitBranch":"chunk/41-x","message":"not an object"}"#,
            r#"{"gitBranch":"chunk/41-x"}"#,
            line("m1", "mod-a", B, [1, 2, 3, 4]),
        );
        both(&text, |t| {
            let totals = run("main", t, &prefix()).unwrap();
            assert_eq!(totals[&("main".into(), "mod-a".into())], counts(1, 2, 3, 4));
        });
    }

    #[test]
    fn synthetic_lines_are_skipped_even_without_other_fields() {
        let synth = format!(
            r#"{{"type":"assistant","gitBranch":"{B}","message":{{"id":"s","model":"<synthetic>","usage":{{}}}}}}"#
        );
        let text = format!("{synth}\n{}\n", line("m1", "mod-a", B, [1, 2, 3, 4]));
        both(&text, |t| {
            let totals = run("main", t, &prefix()).unwrap();
            assert_eq!(totals.len(), 1);
            assert!(!totals.keys().any(|(_, m)| m.contains("synthetic")));
        });
        // Only synthetic lines: still no match.
        both(&synth, |t| {
            assert!(err(t, &prefix()).contains("no matching"));
        });
    }

    #[test]
    fn bad_json_names_source_and_line() {
        let text = format!("{}\nnot json\n", line("m1", "mod-a", B, [1, 2, 3, 4]));
        both(&text, |t| {
            let e = err(t, &prefix());
            assert!(e.contains("f.jsonl"), "{e}");
            assert!(e.contains(":2:"), "{e}");
        });
    }

    #[test]
    fn missing_fields_are_errors_with_location() {
        let base =
            |msg: &str| format!(r#"{{"type":"assistant","gitBranch":"{B}","message":{msg}}}"#);
        let usage = r#""usage":{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":1,"cache_creation_input_tokens":1}"#;
        let cases = [
            ("no id", format!(r#"{{"model":"m",{usage}}}"#)),
            ("no model", format!(r#"{{"id":"i",{usage}}}"#)),
            ("no message", String::new()),
            ("no usage", r#"{"id":"i","model":"m"}"#.to_string()),
            (
                "no input",
                r#"{"id":"i","model":"m","usage":{"output_tokens":1,"cache_read_input_tokens":1,"cache_creation_input_tokens":1}}"#.to_string(),
            ),
            (
                "no output",
                r#"{"id":"i","model":"m","usage":{"input_tokens":1,"cache_read_input_tokens":1,"cache_creation_input_tokens":1}}"#.to_string(),
            ),
            (
                "no cache read",
                r#"{"id":"i","model":"m","usage":{"input_tokens":1,"output_tokens":1,"cache_creation_input_tokens":1}}"#.to_string(),
            ),
            (
                "no cache create",
                r#"{"id":"i","model":"m","usage":{"input_tokens":1,"output_tokens":1,"cache_read_input_tokens":1}}"#.to_string(),
            ),
            ("id not a string", format!(r#"{{"id":5,"model":"m",{usage}}}"#)),
        ];
        for (name, msg) in cases {
            let l = if msg.is_empty() {
                format!(r#"{{"type":"assistant","gitBranch":"{B}"}}"#)
            } else {
                base(&msg)
            };
            let text = format!("{}\n{l}\n", line("ok", "mod-a", B, [1, 1, 1, 1]));
            both(&text, |t| {
                let e = err(t, &prefix());
                assert!(e.contains("f.jsonl:2:"), "{name}: {e}");
            });
        }
    }

    #[test]
    fn negative_and_non_integer_counts_are_errors() {
        for bad in ["-1", "1.5", "\"7\"", "null", "1e3"] {
            let l = format!(
                r#"{{"type":"assistant","gitBranch":"{B}","message":{{"id":"i","model":"m","usage":{{"input_tokens":{bad},"output_tokens":1,"cache_read_input_tokens":1,"cache_creation_input_tokens":1}}}}}}"#
            );
            both(&l, |t| {
                let e = err(t, &prefix());
                assert!(e.contains("f.jsonl:1:"), "{bad}: {e}");
            });
        }
    }

    #[test]
    fn names_outside_the_set_are_errors() {
        for bad in ["a b", "a\"b", "a/b", "", "é", "a]b"] {
            let l = line("i", bad, B, [1, 1, 1, 1]);
            both(&l, |t| {
                let e = err(t, &prefix());
                assert!(e.contains("f.jsonl:1:"), "{bad:?}: {e}");
            });
            let ok = line("i", "mod-a", B, [1, 1, 1, 1]);
            let mut acc = Acc::default();
            let e = acc
                .add_text(bad, "r.jsonl", &ok, &prefix())
                .expect_err("role must fail");
            assert!(e.contains("r.jsonl:1:"), "{bad:?}: {e}");
        }
        let ok = line("i", "claude-opus-4.5_x:y", B, [1, 1, 1, 1]);
        assert!(run("sub-agent_1.x:y", &ok, &prefix()).is_ok());
    }

    #[test]
    fn duplicate_id_with_other_counts_is_an_error() {
        let text = format!(
            "{}\n{}\n",
            line("m1", "mod-a", B, [1, 2, 3, 4]),
            line("m1", "mod-a", B, [1, 2, 3, 5]),
        );
        both(&text, |t| {
            let e = err(t, &prefix());
            assert!(e.contains("f.jsonl:2:"), "{e}");
            assert!(e.contains("m1"), "{e}");
        });
    }

    #[test]
    fn no_matching_line_is_an_error() {
        both("", |t| assert!(err(t, &prefix()).contains("no matching")));
        let other = line("m1", "mod-a", "main", [1, 1, 1, 1]);
        both(&other, |t| {
            assert!(err(t, &prefix()).contains("no matching"));
        });
    }

    #[test]
    fn counts_above_u32_sum_in_u64() {
        let big = u64::from(u32::MAX) + 7;
        let text = format!(
            "{}\n{}\n",
            line("m1", "mod-a", B, [big, 0, 0, 0]),
            line("m2", "mod-a", B, [big, 0, 0, 0]),
        );
        let totals = run("main", &text, &prefix()).unwrap();
        assert_eq!(totals[&("main".into(), "mod-a".into())].input, big * 2);
    }

    #[test]
    fn sum_overflow_is_an_error() {
        let text = format!(
            "{}\n{}\n",
            line("m1", "mod-a", B, [u64::MAX, 0, 0, 0]),
            line("m2", "mod-a", B, [1, 0, 0, 0]),
        );
        assert!(err(&text, &prefix()).contains("f.jsonl:2:"));
    }

    #[test]
    fn render_is_sorted_toml_that_parses_back() {
        let mut totals = Totals::new();
        totals.insert(("main".into(), "mod-b".into()), counts(1, 2, 3, 4));
        totals.insert(("builder".into(), "mod-a".into()), counts(5, 6, 7, 8));
        totals.insert(("main".into(), "mod-a".into()), counts(9, 10, 11, 12));
        let out = render(&totals);
        let expected = "[tokens.\"builder\".\"mod-a\"]\ninput = 5\noutput = 6\ncache_read = 7\ncache_create = 8\n\n[tokens.\"main\".\"mod-a\"]\ninput = 9\noutput = 10\ncache_read = 11\ncache_create = 12\n\n[tokens.\"main\".\"mod-b\"]\ninput = 1\noutput = 2\ncache_read = 3\ncache_create = 4\n";
        assert_eq!(out, expected);
        let v: toml::Value = toml::from_str(&out).unwrap();
        assert_eq!(
            v["tokens"]["main"]["mod-a"]["output"].as_integer(),
            Some(10)
        );
    }

    // ---- step 2: the command ----

    /// A fixture directory, deleted when dropped, also on a failed test.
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

    fn tmp(name: &str) -> Fixture {
        let dir = std::env::temp_dir().join(format!("xtask-tokens-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Fixture(dir)
    }

    fn write(path: &Path, text: &str) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    }

    #[test]
    fn parse_issue_takes_the_first_number_on_the_issue_line() {
        let spec = "# t\n\n- **Status:** x #7\n- **Issue:** #13, the chunk issue (see #2)\n- **Other:** #99\n";
        both(spec, |t| assert_eq!(parse_issue(t), Ok("13".to_string())));
        for bad in [
            "- **Issue:** none\n",
            "- **Issue:** # 5 and #x\n",
            "- **Status:** #5\n",
            "",
        ] {
            both(bad, |t| assert!(parse_issue(t).is_err(), "{bad:?}"));
        }
    }

    #[test]
    fn logs_dir_mangles_the_main_checkout_root() {
        assert_eq!(
            logs_dir(Path::new("/a/b/.git"), Path::new("/h")),
            PathBuf::from("/h/.claude/projects/-a-b")
        );
    }

    #[test]
    fn collect_reads_main_sessions_and_subagents() {
        let dir = tmp("collect");
        let main_line = |id: &str, n: u64| line(id, "mod-a", B, [n, 0, 0, 0]);
        write(
            &dir.join("s1.jsonl"),
            &format!("{}\r\n{}\r\n", main_line("m1", 1), main_line("m2", 2)),
        );
        write(&dir.join("s2.jsonl"), &format!("{}\n", main_line("m3", 4)));
        write(
            &dir.join("s1/subagents/agent-x.jsonl"),
            &format!("{}\n", line("a1", "mod-b", B, [100, 0, 0, 0])),
        );
        write(
            &dir.join("s1/subagents/agent-x.meta.json"),
            r#"{"agentType":"builder","model":"mod-b"}"#,
        );
        write(
            &dir.join("s1/subagents/other.jsonl"),
            &format!("{}\n", line("o1", "mod-c", B, [1000, 0, 0, 0])),
        );
        write(&dir.join("notes.json"), "not json at all");
        write(&dir.join("s1/other.txt"), "x");
        write(&dir.join("s1/subagents/stray.json"), "{");
        std::fs::create_dir_all(dir.join("emptydir")).unwrap();
        let totals = collect(&dir, &prefix()).unwrap();
        assert_eq!(totals.len(), 2);
        assert_eq!(totals[&("main".into(), "mod-a".into())].input, 7);
        assert_eq!(totals[&("builder".into(), "mod-b".into())].input, 100);
    }

    #[cfg(unix)]
    #[test]
    fn collect_does_not_follow_symlinks() {
        let outside = tmp("symlink-outside");
        write(
            &outside.join("evil.jsonl"),
            &format!("{}\n", line("e1", "mod-e", B, [5000, 0, 0, 0])),
        );
        write(&outside.join("evil.meta.json"), r#"{"agentType":"evil"}"#);
        let dir = tmp("symlink");
        write(
            &dir.join("s1.jsonl"),
            &format!("{}\n", line("m1", "mod-a", B, [1, 0, 0, 0])),
        );
        std::fs::create_dir_all(dir.join("s1/subagents")).unwrap();
        std::os::unix::fs::symlink(outside.join("evil.jsonl"), dir.join("link.jsonl")).unwrap();
        std::os::unix::fs::symlink(
            outside.join("evil.jsonl"),
            dir.join("s1/subagents/agent-y.jsonl"),
        )
        .unwrap();
        std::os::unix::fs::symlink(
            outside.join("evil.meta.json"),
            dir.join("s1/subagents/agent-y.meta.json"),
        )
        .unwrap();
        let totals = collect(&dir, &prefix()).unwrap();
        assert_eq!(totals.len(), 1, "{totals:?}");
        assert_eq!(totals[&("main".into(), "mod-a".into())].input, 1);
    }

    #[test]
    fn default_logs_dir_missing_names_the_logs_option() {
        let home = tmp("nohome");
        let e = default_logs_dir(Path::new("/a/b/.git"), &home).unwrap_err();
        assert!(e.contains("--logs"), "{e}");
        assert!(e.contains("-a-b"), "{e}");
        let ok = home.join(".claude/projects/-a-b");
        std::fs::create_dir_all(&ok).unwrap();
        assert_eq!(default_logs_dir(Path::new("/a/b/.git"), &home), Ok(ok));
    }

    #[test]
    fn common_dir_args_are_exact() {
        assert_eq!(
            common_dir_args(),
            ["rev-parse", "--path-format=absolute", "--git-common-dir"]
        );
    }

    #[test]
    fn collect_needs_an_agent_type_for_every_subagent() {
        for (name, meta) in [
            ("nometa", None),
            ("notype", Some(r#"{"model":"m"}"#)),
            ("badtype", Some(r#"{"agentType":5}"#)),
            ("badjson", Some("{")),
        ] {
            let dir = tmp(name);
            write(
                &dir.join("s1.jsonl"),
                &format!("{}\n", line("m1", "mod-a", B, [1, 0, 0, 0])),
            );
            write(
                &dir.join("s1/subagents/agent-x.jsonl"),
                &format!("{}\n", line("a1", "mod-b", B, [1, 0, 0, 0])),
            );
            if let Some(meta) = meta {
                write(&dir.join("s1/subagents/agent-x.meta.json"), meta);
            }
            let e = collect(&dir, &prefix()).expect_err(name);
            assert!(e.contains("agent-x"), "{name}: {e}");
        }
    }

    #[test]
    fn collect_of_an_empty_or_missing_directory_is_the_no_match_error() {
        let dir = tmp("empty");
        assert!(
            collect(&dir, &prefix())
                .unwrap_err()
                .contains("no matching")
        );
        let missing = dir.join("nope");
        assert!(collect(&missing, &prefix()).is_err());
    }

    #[test]
    fn a_line_error_names_the_file() {
        let dir = tmp("badline");
        write(&dir.join("s1.jsonl"), "x\n");
        let e = collect(&dir, &prefix()).unwrap_err();
        assert!(e.contains("s1.jsonl:1:"), "{e}");
    }
}
