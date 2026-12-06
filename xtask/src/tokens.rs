//! `cargo xtask tokens`: sums Claude Code session-log tokens of one chunk by
//! role and model (spec 011). This file holds the pure aggregation core; it
//! reads strings, never files.

// Step 2 of the plan wires the command in; until then only tests call these.
#![cfg_attr(not(test), allow(dead_code))]

use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;

/// The four token counts of one (role, model) pair, or of one message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) struct Counts {
    pub(crate) input: u64,
    pub(crate) output: u64,
    pub(crate) cache_read: u64,
    pub(crate) cache_create: u64,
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
            let overflow = || format!("{at}: token sum overflows u64");
            sum.input = sum.input.checked_add(counts.input).ok_or_else(overflow)?;
            sum.output = sum.output.checked_add(counts.output).ok_or_else(overflow)?;
            sum.cache_read = sum
                .cache_read
                .checked_add(counts.cache_read)
                .ok_or_else(overflow)?;
            sum.cache_create = sum
                .cache_create
                .checked_add(counts.cache_create)
                .ok_or_else(overflow)?;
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
}
