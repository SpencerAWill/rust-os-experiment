//! `cargo xtask ci` and the workflows run the same things (spec 052 §4.3). Test-only: a line
//! scanner over `ci.yml` and `commits.yml`, not a YAML parser.
//! Everything is inside `mod tests`, which the guard on `limine` mentions reads as test code.

#[cfg(test)]
mod tests {
    use crate::{CI_RUSTFLAGS, Command, ci_steps, parse};

    /// The whole line that assigns the output of `changed`, the one form that is not a plain command.
    const CHANGED: &str = r#"result=$(cargo xtask changed --base "$BASE")"#;

    /// What a line of a workflow says about `cargo xtask`.
    enum Line {
        /// A recognised form that parses.
        Runs(Command),
        /// Names `cargo xtask` in some other way.
        Unrecognised,
    }

    /// A line that runs, or seems to run, `cargo xtask`, with the job it is in.
    struct Found<'a> {
        job: &'a str,
        text: &'a str,
        line: Line,
    }

    /// Whether the line has the words `cargo` and `xtask`, cut at shell metacharacters, so that
    /// `cargo +nightly xtask` and `$(cargo xtask` are seen too.
    fn names_xtask(text: &str) -> bool {
        let has = |word: &str| {
            text.split(|c: char| c.is_whitespace() || ";&|()<>\"'`=$".contains(c))
                .any(|w| w == word)
        };
        has("cargo") && has("xtask")
    }

    /// The command of a line in one of the recognised forms; `in_block` says that the line belongs
    /// to a `run: |` block.
    fn command(text: &str, in_block: bool) -> Option<Command> {
        let words = if in_block && text == CHANGED {
            r#"changed --base "$BASE""#
        } else if in_block {
            text.strip_prefix("cargo xtask ")?
        } else {
            text.strip_prefix("- ")
                .unwrap_or(text)
                .strip_prefix("run: cargo xtask ")?
        };
        let words: Vec<&str> = words
            .split_whitespace()
            .map(|word| match word {
                "$ARCH" | r#""$ARCH""# => "riscv64",
                r#""$BASE""# => "main",
                other => other,
            })
            .collect();
        parse(&words).ok()
    }

    /// The lines of a workflow that name `cargo xtask`, comments excepted.
    fn scan(workflow: &str) -> Vec<Found<'_>> {
        let mut found = Vec::new();
        let (mut in_jobs, mut job) = (false, "");
        // The column of the `run` key of the block that is open.
        let mut block = None;
        for raw in workflow.lines() {
            let text = raw.trim();
            if text.is_empty() {
                continue;
            }
            let indent = raw.len() - raw.trim_start().len();
            if block.is_some_and(|column| indent <= column) {
                block = None;
            }
            if text.starts_with('#') {
                continue;
            }
            if indent == 0 {
                in_jobs = text == "jobs:";
            } else if in_jobs && indent == 2 {
                job = text.strip_suffix(':').unwrap_or(text);
            }
            if block.is_none() && matches!(text, "run: |" | "- run: |") {
                block = raw.find("run:");
                continue;
            }
            if names_xtask(text) {
                let line = command(text, block.is_some()).map_or(Line::Unrecognised, Line::Runs);
                found.push(Found { job, text, line });
            }
        }
        found
    }

    /// The value of `RUSTFLAGS` in the workflow-level `env:`.
    fn workflow_rustflags(workflow: &str) -> Option<&str> {
        workflow
            .lines()
            .skip_while(|line| line.trim_end() != "env:")
            .skip(1)
            .take_while(|line| line.starts_with(' ') || line.is_empty())
            .find_map(|line| line.strip_prefix("  RUSTFLAGS: "))
            .map(str::trim_end)
    }

    /// What differs between the workflows and `cargo xtask ci`; empty when they agree.
    fn problems(ci_yml: &str, commits_yml: &str) -> Vec<String> {
        let mut problems = Vec::new();
        let steps = ci_steps(false);
        let mut linux = Vec::new();
        for Found { job, text, line } in scan(ci_yml) {
            let Line::Runs(command) = line else {
                problems.push(format!("ci.yml, job `{job}`: unrecognised line `{text}`"));
                continue;
            };
            if job == "macos" {
                if !steps.contains(&command) {
                    problems.push(format!(
                        "{command:?} is in the `macos` job of ci.yml but not in `ci`"
                    ));
                }
                continue;
            }
            // The boot job and the job filter, which `ci` does not do.
            let exempt = matches!(
                command,
                Command::Run { .. } | Command::FetchLimine | Command::Changed(_)
            );
            if !exempt && !steps.contains(&command) {
                problems.push(format!("{command:?} is in ci.yml but not in `ci`"));
            }
            linux.push(command);
        }
        for step in &steps {
            // `commits.yml` runs this one.
            if !matches!(step, Command::CheckCommits(_)) && !linux.contains(step) {
                problems.push(format!(
                    "{step:?} is in `ci` but no Linux job of ci.yml runs it"
                ));
            }
        }
        let checks_commits =
            |found: &Found<'_>| matches!(found.line, Line::Runs(Command::CheckCommits(_)));
        if !scan(commits_yml).iter().any(checks_commits) {
            problems.push("commits.yml does not run check-commits".to_string());
        }
        let flags = workflow_rustflags(ci_yml);
        if flags != Some(CI_RUSTFLAGS) {
            problems.push(format!(
                "ci.yml's workflow-level RUSTFLAGS is {flags:?}, xtask sets {CI_RUSTFLAGS:?}"
            ));
        }
        problems
    }

    const CI: &str = r#"name: CI
env:
  RUSTFLAGS: -D warnings
jobs:
  changes:
    runs-on: ubuntu-latest
    steps:
      - id: classify
        run: |
          if true; then
            result=$(cargo xtask changed --base "$BASE")
          fi
          git diff --quiet -- xtask .github
  linux:
    steps:
      # A comment may name cargo xtask coverage in any form.
      - run: cargo xtask fmt --check
      - run: cargo xtask clippy
      - run: cargo xtask test
      - run: cargo xtask test --release --include-ignored
      - run: cargo xtask doc
      - run: cargo xtask book
      - run: cargo xtask check-workflows
      - run: cargo xtask zizmor
      - run: cargo xtask check-settings
      - run: cargo xtask check-docs
      - run: cargo xtask check-unsafe
      - run: cargo xtask typos
      - run: cargo xtask deny
      - run: cargo xtask spike check
  boot:
    steps:
      - if: matrix.arch == 'x86_64'
        run: cargo xtask fetch-limine
      - run: |
          rm -f "target/run/$ARCH.log"
          cargo xtask run --arch "$ARCH"
      - run: |
          cargo xtask run --arch $ARCH --panic
  macos:
    steps:
      - run: cargo xtask clippy
      - run: cargo xtask test
"#;

    const COMMITS: &str = r#"jobs:
  commits:
    steps:
      - run: cargo xtask check-commits --range "$RANGE" --title-env PR_TITLE
"#;

    /// `CI` with `from`, which must be in it, replaced once by `to`.
    fn edited(from: &str, to: &str) -> String {
        assert!(CI.contains(from), "the fixture has no `{from}`");
        CI.replacen(from, to, 1)
    }

    /// Asserts that there is exactly one problem and that it holds every one of `parts`.
    fn one_problem(ci: &str, commits: &str, parts: &[&str]) {
        let found = problems(ci, commits);
        assert_eq!(found.len(), 1, "{found:?}");
        for part in parts {
            assert!(found[0].contains(part), "no `{part}` in {found:?}");
        }
    }

    #[test]
    fn the_fixtures_agree() {
        assert_eq!(problems(CI, COMMITS), Vec::<String>::new());
    }

    #[test]
    fn a_command_only_in_ci_steps() {
        let ci = edited("      - run: cargo xtask doc\n", "");
        one_problem(&ci, COMMITS, &["Doc", "no Linux job"]);
    }

    #[test]
    fn a_command_only_in_ci_yml() {
        let ci = edited(
            "cargo xtask doc\n",
            "cargo xtask doc\n      - run: cargo xtask coverage\n",
        );
        one_problem(&ci, COMMITS, &["Coverage", "not in `ci`"]);
    }

    #[test]
    fn a_command_only_in_macos_and_not_in_ci_steps() {
        let ci = format!("{CI}      - run: cargo xtask coverage\n");
        one_problem(&ci, COMMITS, &["Coverage", "macos"]);
    }

    #[test]
    fn a_step_dropped_from_linux_but_still_in_macos() {
        let ci = edited("      - run: cargo xtask clippy\n", "");
        one_problem(&ci, COMMITS, &["Clippy", "no Linux job"]);
    }

    #[test]
    fn different_rustflags() {
        let ci = edited("RUSTFLAGS: -D warnings", "RUSTFLAGS: -D unused");
        one_problem(&ci, COMMITS, &["RUSTFLAGS"]);
    }

    #[test]
    fn rustflags_only_on_a_job() {
        let ci = edited("env:\n  RUSTFLAGS: -D warnings\n", "").replacen(
            "  linux:\n",
            "  linux:\n    env:\n      RUSTFLAGS: -D warnings\n",
            1,
        );
        one_problem(&ci, COMMITS, &["RUSTFLAGS"]);
    }

    #[test]
    fn rustflags_under_another_top_level_key() {
        let ci = edited(
            "env:\n  RUSTFLAGS: -D warnings\n",
            "env:\n  A: b\ndefaults:\n  RUSTFLAGS: -D warnings\n",
        );
        one_problem(&ci, COMMITS, &["RUSTFLAGS"]);
    }

    /// An added line, which names `cargo xtask` in a form that is not recognised.
    fn unrecognised(line: &str) {
        let ci = edited("  boot:\n", &format!("{line}\n  boot:\n"));
        one_problem(&ci, COMMITS, &["unrecognised", line.trim()]);
    }

    #[test]
    fn unrecognised_variable_before_cargo() {
        unrecognised("      - run: X=1 cargo xtask doc");
    }

    #[test]
    fn unrecognised_toolchain_between_cargo_and_xtask() {
        unrecognised("      - run: cargo +nightly xtask doc");
    }

    #[test]
    fn unrecognised_command_substitution() {
        unrecognised("      - run: echo $(cargo xtask doc)");
    }

    #[test]
    fn unrecognised_shell_operator_after_the_command() {
        unrecognised("      - run: cargo xtask doc || true");
    }

    #[test]
    fn unrecognised_block_line_outside_a_run_block() {
        unrecognised("          cargo xtask doc");
    }

    #[test]
    fn unrecognised_line_of_a_block_that_is_not_run() {
        let ci = edited(
            "  boot:\n",
            "        with: |\n          cargo xtask doc\n  boot:\n",
        );
        one_problem(&ci, COMMITS, &["unrecognised", "cargo xtask doc"]);
    }

    #[test]
    fn a_bad_flag_on_an_exempt_command() {
        let ci = edited("--panic", "--pancake");
        one_problem(&ci, COMMITS, &["unrecognised", "--pancake"]);
    }

    #[test]
    fn commits_yml_without_check_commits() {
        let commits = COMMITS.replace("cargo xtask check-commits", "cargo xtask typos");
        one_problem(CI, &commits, &["commits.yml", "check-commits"]);
    }

    #[test]
    fn the_real_workflows_agree_with_ci() {
        let dir = crate::repo_root().unwrap().join(".github/workflows");
        let read = |name: &str| std::fs::read_to_string(dir.join(name)).unwrap();
        assert_eq!(
            problems(&read("ci.yml"), &read("commits.yml")),
            Vec::<String>::new()
        );
    }
}
