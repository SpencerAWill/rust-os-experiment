#![forbid(unsafe_code)]
// developer tool
#![allow(clippy::print_stdout)]

//! `cargo xtask <command>`: the single entry point that CI and humans both run.

mod book;
mod changed;
mod check_commits;
mod check_docs;
mod check_settings;
mod check_unsafe;
mod check_workflows;
mod chunk_status;
#[cfg(test)]
mod ci_sync;
mod close_out;
mod cmd;
mod coverage;
#[cfg(test)]
mod deny_tests;
mod doctor;
mod guard_push;
mod hooks;
mod image;
mod limine;
mod log;
mod logfile;
mod metrics;
mod mutants;
mod pr_body;
mod qemu;
mod refs;
mod select;
mod spike;
mod targets;
mod tokens;
mod zizmor;

use std::path::{Path, PathBuf};
use std::process::ExitCode;

use cmd::{require_tool, run, run_with};

/// A parsed `cargo xtask` subcommand.
#[derive(Debug, PartialEq, Eq)]
enum Command {
    Fmt {
        check: bool,
    },
    Clippy,
    Test {
        release: bool,
        include_ignored: bool,
    },
    Doc,
    Book,
    Deny,
    Typos,
    CheckWorkflows,
    Zizmor,
    CheckSettings,
    CheckDocs,
    CheckUnsafe,
    Coverage,
    Mutants(mutants::Args),
    InstallHooks,
    CheckCommits(check_commits::Args),
    Changed(changed::Args),
    Lessons {
        paths: Vec<String>,
    },
    Trials {
        paths: Vec<String>,
    },
    Doctor,
    FetchLimine,
    Refs {
        fetch: bool,
    },
    Metrics {
        fetch: bool,
    },
    Tokens {
        number: String,
        branch: Option<String>,
        logs: Option<String>,
    },
    Log(log::Args),
    Chunk(chunk_status::Args),
    CloseOut(close_out::Args),
    PrBody(pr_body::Args),
    GuardPush,
    Build {
        arch: targets::Arch,
        release: bool,
    },
    Run {
        arch: targets::Arch,
        mode: image::Mode,
        repeat: Option<u32>,
        release: bool,
    },
    Spike(SpikeCommand),
    Ci {
        quick: bool,
    },
}

/// A parsed `cargo xtask spike` subcommand.
#[derive(Debug, PartialEq, Eq)]
enum SpikeCommand {
    Run {
        topic: String,
        arch: Option<spike::Arch>,
    },
    Check,
}

/// Parses what follows `spike`: `run <topic> [--arch aarch64|riscv64]` or `check`.
fn parse_spike(args: &[&str]) -> Result<SpikeCommand, String> {
    match args.split_first() {
        Some((&"check", [])) => Ok(SpikeCommand::Check),
        Some((&"check", [extra, ..])) => {
            Err(format!("`spike check` takes no arguments, got `{extra}`"))
        }
        Some((&"run", rest)) => {
            let mut topic = None;
            let mut arch = None;
            let mut rest = rest.iter();
            while let Some(&arg) = rest.next() {
                if arg == "--arch" {
                    if arch.is_some() {
                        return Err("`--arch` given twice".to_string());
                    }
                    arch = Some(match rest.next() {
                        Some(&"aarch64") => spike::Arch::Aarch64,
                        Some(&"riscv64") => spike::Arch::Riscv64,
                        Some(other) => {
                            return Err(format!(
                                "unknown architecture `{other}` (aarch64 or riscv64)"
                            ));
                        }
                        None => return Err("`--arch` needs aarch64 or riscv64".to_string()),
                    });
                } else if arg.starts_with('-') {
                    return Err(format!("unknown flag `{arg}` for `spike run`"));
                } else if topic.is_some() {
                    return Err(format!("`spike run` takes one topic, got `{arg}` too"));
                } else {
                    topic = Some(arg.to_string());
                }
            }
            let topic =
                topic.ok_or("`spike run` needs a topic: spike run <topic> [--arch <arch>]")?;
            Ok(SpikeCommand::Run { topic, arch })
        }
        Some((other, _)) => Err(format!("unknown spike command `{other}` (run, check)")),
        None => Err("missing spike command (run <topic> [--arch <arch>], check)".to_string()),
    }
}

/// The value that follows the flag `arg`: not empty, and not itself a flag.
fn flag_value(arg: &str, next: Option<&&str>) -> Result<String, String> {
    match next {
        Some(&value) if !value.starts_with('-') && !value.is_empty() => Ok(value.to_string()),
        _ => Err(format!("`{arg}` needs a value")),
    }
}

/// Parses what follows `check-commits`: `[--range <r>] [--title-env <VAR>] [--number-optional]`,
/// or `--message-file <path> [--number-optional]`.
fn parse_check_commits(args: &[&str]) -> Result<Command, String> {
    let mut parsed = check_commits::Args::default();
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        let slot = match arg {
            "--range" => &mut parsed.range,
            "--title-env" => &mut parsed.title_env,
            "--message-file" => &mut parsed.message_file,
            "--number-optional" => {
                if parsed.number_optional {
                    return Err("`--number-optional` given twice".to_string());
                }
                parsed.number_optional = true;
                continue;
            }
            _ => return Err(format!("unknown argument `{arg}` for `check-commits`")),
        };
        if slot.is_some() {
            return Err(format!("`{arg}` given twice"));
        }
        *slot = Some(flag_value(arg, rest.next())?);
    }
    if parsed.message_file.is_some() && (parsed.range.is_some() || parsed.title_env.is_some()) {
        return Err("`--message-file` cannot be used with `--range` or `--title-env`".to_string());
    }
    Ok(Command::CheckCommits(parsed))
}

/// Parses what follows `mutants`: `(--file <glob> | --diff <base>) [--minutes <n>]`.
fn parse_mutants(args: &[&str]) -> Result<Command, String> {
    let (mut file, mut diff, mut minutes) = (None, None, None);
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        let slot = match arg {
            "--file" => &mut file,
            "--diff" => &mut diff,
            "--minutes" => &mut minutes,
            _ => return Err(format!("unknown argument `{arg}` for `mutants`")),
        };
        if slot.is_some() {
            return Err(format!("`{arg}` given twice"));
        }
        *slot = Some(flag_value(arg, rest.next())?);
    }
    let minutes = match minutes {
        None => mutants::DEFAULT_MINUTES,
        Some(text) => text
            .parse()
            .ok()
            .filter(|&n| n > 0)
            .ok_or("`--minutes` needs a whole number above 0")?,
    };
    let select = match (file, diff) {
        (Some(glob), None) => mutants::Select::File(glob),
        (None, Some(base)) => mutants::Select::Diff(base),
        (None, None) => return Err("`mutants` needs --file <glob> or --diff <base>".to_string()),
        (Some(_), Some(_)) => return Err("`mutants` takes --file or --diff, not both".to_string()),
    };
    Ok(Command::Mutants(mutants::Args { select, minutes }))
}

/// Parses what follows `changed`: `[--base <rev>]`.
fn parse_changed(args: &[&str]) -> Result<Command, String> {
    let mut parsed = changed::Args::default();
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        if arg != "--base" {
            return Err(format!("unknown argument `{arg}` for `changed`"));
        }
        if parsed.base.is_some() {
            return Err("`--base` given twice".to_string());
        }
        parsed.base = Some(flag_value(arg, rest.next())?);
    }
    Ok(Command::Changed(parsed))
}

/// Parses what follows `tokens`: `<NNN> [--branch <name>] [--logs <dir>]`.
fn parse_tokens(args: &[&str]) -> Result<Command, String> {
    let mut number = None;
    let mut branch = None;
    let mut logs = None;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        let slot = match arg {
            "--branch" => Some(&mut branch),
            "--logs" => Some(&mut logs),
            _ => None,
        };
        if let Some(slot) = slot {
            if slot.is_some() {
                return Err(format!("`{arg}` given twice"));
            }
            match rest.next() {
                Some(&value) if !value.starts_with('-') => *slot = Some(value.to_string()),
                _ => return Err(format!("`{arg}` needs a value")),
            }
        } else if arg.starts_with('-') {
            return Err(format!("unknown flag `{arg}` for `tokens`"));
        } else if number.is_some() {
            return Err(format!("`tokens` takes one chunk number, got `{arg}` too"));
        } else if arg.bytes().all(|b| b.is_ascii_digit()) {
            number = Some(arg.to_string());
        } else {
            return Err(format!("`{arg}` is not a chunk number (digits only)"));
        }
    }
    let number = number
        .ok_or("`tokens` needs a chunk number: tokens <NNN> [--branch <name>] [--logs <dir>]")?;
    Ok(Command::Tokens {
        number,
        branch,
        logs,
    })
}

/// Parses command-line arguments (without the program name).
fn parse(args: &[&str]) -> Result<Command, String> {
    let (name, flags) = args.split_first().ok_or_else(|| {
        "missing command (try: ci [--quick], fmt [--check], clippy, test, doc, book, deny, typos, check-workflows, zizmor, check-settings, check-docs, check-unsafe, coverage, mutants (--file <glob> | --diff <base>) [--minutes <n>], check-commits [--range <r>] [--title-env <VAR>] [--number-optional], check-commits --message-file <path> [--number-optional], install-hooks, changed [--base <rev>], lessons <paths...>, trials [<paths...>], doctor, fetch-limine, refs [--fetch], metrics [--fetch], tokens <NNN> [--branch <name>] [--logs <dir>], log <tag> \"<text>\" [--attach <file>] [--chunk <NNN>], log show [--tag a,b] [--tail n] [--full] [--chunk <NNN>], log metrics set <key> <n> [--chunk <NNN>], log metrics add <key> <n> [--chunk <NNN>], log metrics ids add <lesson-id> [--chunk <NNN>], log metrics tokens [--chunk <NNN>] (reads standard input), log status \"<text>\" [--chunk <NNN>], log review <agent> <b>/<s>/<n> [\"<text>\"] [--chunk <NNN>], chunk status [--chunk <NNN>], close-out <NNN> --pr <n>, pr-body <NNN>, spike run <topic> [--arch <arch>], spike check, build --arch <arch> [--release], run --arch <arch> [--release] [--panic|--fault|--paging|--entry|--hext [--no-h]|--repeat <N>])"
            .to_string()
    })?;
    let has = |flag: &str| flags.contains(&flag);
    let only = |allowed: &[&str]| -> Result<(), String> {
        match flags.iter().find(|f| !allowed.contains(f)) {
            Some(bad) => Err(format!("unknown flag `{bad}` for `{name}`")),
            None => Ok(()),
        }
    };
    match *name {
        "fmt" => only(&["--check"]).map(|()| Command::Fmt {
            check: has("--check"),
        }),
        "clippy" => only(&[]).map(|()| Command::Clippy),
        "test" => only(&["--release", "--include-ignored"]).map(|()| Command::Test {
            release: has("--release"),
            include_ignored: has("--include-ignored"),
        }),
        "doc" => only(&[]).map(|()| Command::Doc),
        "book" => only(&[]).map(|()| Command::Book),
        "deny" => only(&[]).map(|()| Command::Deny),
        "typos" => only(&[]).map(|()| Command::Typos),
        "check-workflows" => only(&[]).map(|()| Command::CheckWorkflows),
        "zizmor" => only(&[]).map(|()| Command::Zizmor),
        "check-settings" => only(&[]).map(|()| Command::CheckSettings),
        "check-docs" => only(&[]).map(|()| Command::CheckDocs),
        "check-unsafe" => only(&[]).map(|()| Command::CheckUnsafe),
        "coverage" => only(&[]).map(|()| Command::Coverage),
        "install-hooks" => only(&[]).map(|()| Command::InstallHooks),
        "mutants" => parse_mutants(flags),
        "check-commits" => parse_check_commits(flags),
        "changed" => parse_changed(flags),
        "lessons" => Ok(Command::Lessons {
            paths: flags.iter().map(ToString::to_string).collect(),
        }),
        "trials" => Ok(Command::Trials {
            paths: flags.iter().map(ToString::to_string).collect(),
        }),
        "doctor" => only(&[]).map(|()| Command::Doctor),
        "fetch-limine" => only(&[]).map(|()| Command::FetchLimine),
        "refs" => only(&["--fetch"]).map(|()| Command::Refs {
            fetch: has("--fetch"),
        }),
        "metrics" => only(&["--fetch"]).map(|()| Command::Metrics {
            fetch: has("--fetch"),
        }),
        "tokens" => parse_tokens(flags),
        "log" => log::parse(flags).map(Command::Log),
        "chunk" => chunk_status::parse(flags).map(Command::Chunk),
        "close-out" => close_out::parse(flags).map(Command::CloseOut),
        "pr-body" => pr_body::parse(flags).map(Command::PrBody),
        "guard-push" => only(&[]).map(|()| Command::GuardPush),
        "build" | "run" => {
            let (arch, mode, repeat, release) = image::parse_flags(name, flags)?;
            Ok(if *name == "build" {
                Command::Build { arch, release }
            } else {
                Command::Run {
                    arch,
                    mode,
                    repeat,
                    release,
                }
            })
        }
        "spike" => parse_spike(flags).map(Command::Spike),
        "ci" => only(&["--quick"]).map(|()| Command::Ci {
            quick: has("--quick"),
        }),
        other => Err(format!("unknown command `{other}`")),
    }
}

/// The repository root: the parent of this crate's directory (for the tests, which run from a
/// built copy).
#[cfg(test)]
fn repo_root() -> Result<PathBuf, String> {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .map(Path::to_path_buf)
        .ok_or_else(|| "cannot find the repository root".to_string())
}

/// The `cargo deny` runs of `cargo xtask deny` at the repository `root`: the root file over
/// everything, then the core allowlist file over the bans only. Both use `--locked`, so a stale
/// lockfile fails, and both name the manifest and the config by absolute path, so the current
/// directory does not change what is checked.
fn deny_invocations(root: &Path) -> Vec<Vec<String>> {
    let path = |name: &str| root.join(name).display().to_string();
    let manifest = path("Cargo.toml");
    vec![
        to_strings(&[
            "deny",
            "--locked",
            "--manifest-path",
            &manifest,
            "--config",
            &path("deny.toml"),
            "check",
        ]),
        to_strings(&[
            "deny",
            "--locked",
            "--manifest-path",
            &manifest,
            "--config",
            &path("deny-core.toml"),
            "check",
            "bans",
        ]),
    ]
}

/// The host clippy run: everything but the `no_main` crates.
fn host_clippy_args() -> Vec<String> {
    let mut args: Vec<String> = ["clippy", "--workspace", "--all-targets", "--all-features"]
        .map(String::from)
        .into();
    args.extend(targets::host_excludes(targets::CORE_CRATES));
    args.extend(["--", "-D", "warnings"].map(String::from));
    args
}

/// The host nextest run: everything but the `no_main` crates.
fn host_nextest_args(release: bool, include_ignored: bool) -> Vec<String> {
    let mut args: Vec<String> = ["nextest", "run", "--workspace", "--all-features"]
        .map(String::from)
        .into();
    if release {
        args.push("--release".to_string());
    }
    if include_ignored {
        args.extend(["--run-ignored", "all"].map(String::from));
    }
    args.extend(targets::host_excludes(targets::CORE_CRATES));
    args
}

/// The host doctest run: everything but the `no_main` crates.
fn host_doctest_args(release: bool) -> Vec<String> {
    let mut args: Vec<String> = ["test", "--doc", "--workspace", "--all-features"]
        .map(String::from)
        .into();
    if release {
        args.push("--release".to_string());
    }
    args.extend(targets::host_excludes(targets::CORE_CRATES));
    args
}

fn to_strings(args: &[&str]) -> Vec<String> {
    args.iter().map(ToString::to_string).collect()
}

fn as_strs(args: &[String]) -> Vec<&str> {
    args.iter().map(String::as_str).collect()
}

/// The `RUSTFLAGS` of CI (`ci.yml`), set for every cargo run of `tool_runs` (spec 052 §4.2).
const CI_RUSTFLAGS: &str = "-D warnings";

/// One external program that a command starts.
#[derive(Debug, PartialEq, Eq)]
struct ToolRun {
    program: &'static str,
    args: Vec<String>,
    env: Vec<(&'static str, &'static str)>,
    remove: Vec<&'static str>,
    dir: PathBuf,
}

/// The programs that `fmt`, `clippy`, `test`, `doc` and `typos` start, all at the repository
/// `root`; empty for any other command. Each cargo run takes CI's warning flags and drops the
/// encoded variables, which would take precedence over them.
fn tool_runs(command: &Command, root: &Path) -> Vec<ToolRun> {
    let run = |program, args: Vec<String>| ToolRun {
        program,
        args,
        env: Vec::new(),
        remove: Vec::new(),
        dir: root.to_path_buf(),
    };
    let cargo = |args| ToolRun {
        env: vec![("RUSTFLAGS", CI_RUSTFLAGS)],
        remove: vec!["CARGO_ENCODED_RUSTFLAGS"],
        ..run("cargo", args)
    };
    match command {
        Command::Fmt { check } => {
            let mut args = to_strings(&["fmt", "--all"]);
            if *check {
                args.extend(to_strings(&["--", "--check"]));
            }
            vec![cargo(args)]
        }
        Command::Clippy => std::iter::once(host_clippy_args())
            .chain(
                targets::triple_clippy_args(targets::CORE_CRATES)
                    .into_iter()
                    .map(|(_, args)| args),
            )
            .map(cargo)
            .collect(),
        Command::Test {
            release,
            include_ignored,
        } => vec![
            cargo(host_nextest_args(*release, *include_ignored)),
            cargo(host_doctest_args(*release)),
        ],
        Command::Doc => {
            let mut doc = cargo(to_strings(&[
                "doc",
                "--workspace",
                "--no-deps",
                "--all-features",
            ]));
            doc.env.push(("RUSTDOCFLAGS", "-D warnings"));
            doc.remove.push("CARGO_ENCODED_RUSTDOCFLAGS");
            vec![doc]
        }
        Command::Typos => vec![run("typos", Vec::new())],
        _ => Vec::new(),
    }
}

/// The process that `tool` describes, as `run_tools` starts it.
fn tool_command(tool: &ToolRun) -> std::process::Command {
    cmd::command(
        Some(&tool.dir),
        tool.program,
        &as_strs(&tool.args),
        &tool.env,
        &tool.remove,
    )
}

/// Starts what `tool_runs` says for `command`, from the repository root.
fn run_tools(command: &Command) -> Result<(), String> {
    run_all(&tool_runs(command, &metrics::repository_root()?))
}

/// Starts each of `tools` in order and stops at the first that fails.
fn run_all(tools: &[ToolRun]) -> Result<(), String> {
    for tool in tools {
        if let Some([_, triple]) = tool.args.windows(2).find(|w| w[0] == "--target") {
            println!("clippy for {triple}");
        }
        run_with(&mut tool_command(tool))?;
    }
    Ok(())
}

/// The steps of `cargo xtask ci`, in order.
fn ci_steps(quick: bool) -> Vec<Command> {
    let mut steps = vec![
        Command::Fmt { check: true },
        Command::Clippy,
        Command::Test {
            release: false,
            include_ignored: false,
        },
    ];
    if !quick {
        steps.extend([
            Command::Test {
                release: true,
                include_ignored: true,
            },
            Command::Doc,
            Command::Book,
            Command::CheckWorkflows,
            Command::Zizmor,
            Command::CheckSettings,
            Command::CheckDocs,
            Command::CheckUnsafe,
            Command::CheckCommits(check_commits::Args::default()),
            Command::Typos,
            Command::Deny,
            Command::Spike(SpikeCommand::Check),
        ]);
    }
    steps
}

fn execute(command: &Command) -> Result<(), String> {
    match command {
        Command::Fmt { .. } | Command::Clippy | Command::Doc => run_tools(command),
        Command::Test { .. } => {
            require_tool("cargo-nextest", "cargo install --locked cargo-nextest")?;
            run_tools(command)
        }
        Command::Book => book::run(),
        Command::Deny => {
            require_tool("cargo-deny", "cargo install --locked cargo-deny")?;
            for args in deny_invocations(&metrics::repository_root()?) {
                run("cargo", &as_strs(&args), &[])?;
            }
            Ok(())
        }
        Command::Typos => {
            require_tool("typos", "cargo install --locked typos-cli")?;
            run_tools(command)
        }
        Command::CheckWorkflows => check_workflows::run(),
        Command::Zizmor => zizmor::run(),
        Command::CheckSettings => check_settings::run(),
        Command::CheckDocs => check_docs::run(),
        Command::CheckUnsafe => check_unsafe::run(),
        Command::Coverage => coverage::run(),
        Command::Mutants(args) => mutants::run(args),
        Command::InstallHooks => hooks::run(),
        Command::CheckCommits(args) => check_commits::run(args),
        Command::Changed(args) => changed::run(args),
        Command::Lessons { paths } => select::run(paths),
        Command::Trials { paths } => select::run_trials(paths),
        Command::Doctor => doctor::run(),
        Command::FetchLimine => limine::run(),
        Command::Refs { fetch } => refs::run(*fetch),
        Command::Metrics { fetch } => metrics::run(*fetch),
        Command::Tokens {
            number,
            branch,
            logs,
        } => tokens::run(number, branch.as_deref(), logs.as_deref()),
        Command::Log(args) => log::run(args),
        Command::Chunk(args) => chunk_status::run(args),
        Command::CloseOut(args) => close_out::run(args),
        Command::PrBody(args) => pr_body::run(args),
        // `main` runs this one directly, since it exits with a code other than 1.
        Command::GuardPush => Err("guard-push is run by `main`".to_string()),
        Command::Build { arch, release } => image::build(*arch, *release),
        Command::Run {
            arch,
            mode,
            repeat,
            release,
        } => image::run(*arch, *mode, *repeat, *release),
        Command::Spike(SpikeCommand::Run { topic, arch }) => spike::run(topic, *arch),
        Command::Spike(SpikeCommand::Check) => {
            require_tool("cargo-deny", "cargo install --locked cargo-deny")?;
            spike::check()
        }
        Command::Ci { quick } => ci_steps(*quick).iter().try_for_each(execute),
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    // The push guard exits 2 to block, which Claude Code treats as "refuse", so it bypasses the
    // `Result` path below (which exits 1).
    if args.first() == Some(&"guard-push") && parse(&args) == Ok(Command::GuardPush) {
        return guard_push::run();
    }
    match parse(&args).and_then(|c| execute(&c)) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => {
            eprintln!("xtask: {msg}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ffi::OsStr;

    #[test]
    fn deny_runs_two_locked_invocations() {
        // xtask-1: the manifest and the config are absolute, so the current directory is moot.
        let root = std::path::Path::new("/r");
        assert_eq!(
            deny_invocations(root),
            vec![
                vec![
                    "deny",
                    "--locked",
                    "--manifest-path",
                    "/r/Cargo.toml",
                    "--config",
                    "/r/deny.toml",
                    "check"
                ],
                vec![
                    "deny",
                    "--locked",
                    "--manifest-path",
                    "/r/Cargo.toml",
                    "--config",
                    "/r/deny-core.toml",
                    "check",
                    "bans"
                ],
            ]
        );
    }

    #[test]
    fn doctest_run_is_release_only_under_release() {
        let release = "--release".to_string();
        assert!(host_doctest_args(true).contains(&release));
        assert!(!host_doctest_args(false).contains(&release));
    }

    #[test]
    fn tool_commands_run_at_the_root_with_cis_warning_flags() {
        // 052-R1, 052-R2. The count of runs is fixed, so an empty list cannot pass (xtask-6).
        let root = Path::new("/r");
        let test = |release| Command::Test {
            release,
            include_ignored: release,
        };
        let cases = [
            (Command::Fmt { check: false }, 1),
            (Command::Fmt { check: true }, 1),
            (Command::Clippy, 1 + targets::TRIPLES.len()),
            (test(false), 2),
            (test(true), 2),
            (Command::Doc, 1),
            (Command::Typos, 1),
        ];
        for (command, count) in cases {
            let runs = tool_runs(&command, root);
            assert_eq!(runs.len(), count, "{command:?}");
            for run in &runs {
                assert_eq!(run.dir, root, "{command:?}: {run:?}");
                if command == Command::Typos {
                    assert_eq!(run.program, "typos");
                    continue;
                }
                assert_eq!(run.program, "cargo", "{command:?}");
                assert!(run.env.contains(&("RUSTFLAGS", "-D warnings")), "{run:?}");
                assert!(run.remove.contains(&"CARGO_ENCODED_RUSTFLAGS"), "{run:?}");
                if command == Command::Doc {
                    assert!(run.env.contains(&("RUSTDOCFLAGS", "-D warnings")));
                    assert!(run.remove.contains(&"CARGO_ENCODED_RUSTDOCFLAGS"));
                }
            }
        }
        let clippy = tool_runs(&Command::Clippy, root);
        for (triple, run) in targets::TRIPLES.iter().zip(&clippy[1..]) {
            assert!(run.args.iter().any(|a| a == triple), "{run:?}");
        }
    }

    #[test]
    fn a_tool_run_reaches_the_command_it_starts() {
        let tool = ToolRun {
            program: "cargo",
            args: to_strings(&["a", "b"]),
            env: vec![("X", "1")],
            remove: vec!["Y"],
            dir: PathBuf::from("/d"),
        };
        let command = tool_command(&tool);
        assert_eq!(command.get_program(), "cargo");
        assert_eq!(command.get_args().collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(command.get_current_dir(), Some(Path::new("/d")));
        // `get_envs` is sorted by name, and a removed variable is `(name, None)`.
        let envs: Vec<_> = command.get_envs().collect();
        let want: [(&OsStr, Option<&OsStr>); 3] = [
            ("BOOT_SCENARIO".as_ref(), None),
            ("X".as_ref(), Some("1".as_ref())),
            ("Y".as_ref(), None),
        ];
        assert_eq!(envs, want);
    }

    #[test]
    fn a_failing_tool_run_is_an_error() {
        // xtask-6. Mutation: the result of `run_with` discarded.
        let tool = ToolRun {
            program: "git",
            args: to_strings(&["--no-such-flag"]),
            env: Vec::new(),
            remove: Vec::new(),
            dir: std::env::temp_dir(),
        };
        let err = run_all(&[tool]).unwrap_err();
        assert!(err.starts_with("command failed"), "{err}");
    }

    #[test]
    fn host_runs_exclude_the_no_main_crate() {
        // xtask-6. Mutation: dropping the excludes from any one of the three.
        let has = |args: &[String]| {
            args.windows(2)
                .any(|w| w == ["--exclude".to_string(), "kernel-image".to_string()])
        };
        assert!(has(&host_clippy_args()));
        assert!(has(&host_nextest_args(false, false)));
        assert!(has(&host_nextest_args(true, true)));
        assert!(has(&host_doctest_args(false)));
        assert!(host_nextest_args(true, true).contains(&"--release".to_string()));
        assert!(host_nextest_args(true, true).contains(&"all".to_string()));
        assert_eq!(
            host_clippy_args().last().map(String::as_str),
            Some("warnings")
        );
    }

    #[test]
    fn repository_root_is_the_repository_root() {
        assert_eq!(metrics::repository_root().unwrap(), repo_root().unwrap());
    }

    #[test]
    fn parses_known_commands() {
        assert_eq!(parse(&["fmt", "--check"]), Ok(Command::Fmt { check: true }));
        assert_eq!(parse(&["ci", "--quick"]), Ok(Command::Ci { quick: true }));
        assert_eq!(parse(&["check-docs"]), Ok(Command::CheckDocs));
        assert_eq!(parse(&["check-settings"]), Ok(Command::CheckSettings));
        assert_eq!(parse(&["check-unsafe"]), Ok(Command::CheckUnsafe));
        assert_eq!(parse(&["install-hooks"]), Ok(Command::InstallHooks));
        assert!(parse(&["install-hooks", "--x"]).is_err());
        assert!(parse(&["check-unsafe", "--x"]).is_err());
        assert!(parse(&["check-settings", "--x"]).is_err());
        assert_eq!(parse(&["guard-push"]), Ok(Command::GuardPush));
        assert!(parse(&["test", "--bogus"]).is_err());
    }

    #[test]
    fn lessons_takes_its_arguments_as_paths() {
        assert_eq!(
            parse(&["lessons", "a/b.rs", "docs/**"]),
            Ok(Command::Lessons {
                paths: vec!["a/b.rs".to_string(), "docs/**".to_string()]
            })
        );
        // The usage error for no argument comes from `select::lessons`, which tests it.
        assert_eq!(
            parse(&["lessons"]),
            Ok(Command::Lessons { paths: Vec::new() })
        );
    }

    #[test]
    fn trials_takes_optional_paths() {
        assert_eq!(
            parse(&["trials", "a/b.rs"]),
            Ok(Command::Trials {
                paths: vec!["a/b.rs".to_string()]
            })
        );
        // With no path, `select::run_trials` diffs against `main`.
        assert_eq!(
            parse(&["trials"]),
            Ok(Command::Trials { paths: Vec::new() })
        );
    }

    #[test]
    fn spike_run_and_check_parse() {
        use spike::Arch;
        let run = |topic: &str, arch| {
            Ok(Command::Spike(SpikeCommand::Run {
                topic: topic.to_string(),
                arch,
            }))
        };
        assert_eq!(parse(&["spike", "run", "x"]), run("x", None));
        assert_eq!(
            parse(&["spike", "run", "x", "--arch", "riscv64"]),
            run("x", Some(Arch::Riscv64))
        );
        assert_eq!(
            parse(&["spike", "run", "x", "--arch", "aarch64"]),
            run("x", Some(Arch::Aarch64))
        );
        assert_eq!(
            parse(&["spike", "check"]),
            Ok(Command::Spike(SpikeCommand::Check))
        );
        for bad in [
            &["spike"][..],
            &["spike", "run"],
            &["spike", "run", "x", "y"],
            &["spike", "run", "x", "--arch", "x86_64"],
            &["spike", "run", "x", "--arch"],
            &["spike", "run", "x", "--bogus"],
            &["spike", "run", "--bogus", "x"],
            &[
                "spike", "run", "x", "--arch", "riscv64", "--arch", "aarch64",
            ],
            &["spike", "check", "--x"],
            &["spike", "check", "x"],
            &["spike", "frob"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn doctor_takes_no_flags() {
        assert_eq!(parse(&["book"]), Ok(Command::Book));
        let help = parse(&[]).unwrap_err();
        assert!(help.contains("doc, book, deny"), "{help}");
        assert!(parse(&["book", "--open"]).is_err());
        assert_eq!(parse(&["doctor"]), Ok(Command::Doctor));
        assert!(parse(&["doctor", "--x"]).is_err());
    }

    #[test]
    fn fetch_limine_takes_no_flags() {
        assert_eq!(parse(&["fetch-limine"]), Ok(Command::FetchLimine));
        assert!(parse(&["fetch-limine", "--force"]).is_err());
        assert!(parse(&["fetch-limine", "--fetch"]).is_err());
    }

    /// The one `limine` import `image.rs` may have: the pinned name and digest, no download.
    const EXEMPT_IMPORT: &str = "use crate::limine::{ARCHIVE, LIMINE_SHA256};";

    /// The exempt lines of `main.rs`: the module declaration and the `fetch-limine` arm, plus the
    /// three that name the dispatcher variant: the enum variant, the `parse` line and the arm.
    const EXEMPT_MOD: &str = "mod limine;";
    const EXEMPT_ARM: &str = "Command::FetchLimine => limine::run(),";
    const EXEMPT_VARIANT: &str = "FetchLimine,";
    const EXEMPT_PARSE: &str = "\"fetch-limine\" => only(&[]).map(|()| Command::FetchLimine),";

    /// The text after `rest`, without leading white space.
    fn line_tail(rest: &[char]) -> String {
        rest.iter().collect::<String>().trim_start().to_string()
    }

    /// Whether the code of `line` (strings and `//` comments removed) uses `target` as a whole
    /// word. For `limine` that means the module: by path, `use`, rename or `self as`. A word next
    /// to `-`, `.`, `/` or `"` is a file or command name, and a local variable named `limine`
    /// (not on a `use` or `mod` line, not by path, not first on its line) is not the module.
    /// For any other `target` (the `FetchLimine` variant) every whole-word use counts.
    ///
    /// Limits, all because the scan is line based: no raw strings, no block comments, no `'"'`
    /// char literals; the cut at `mod tests` covers only the first `#[cfg(test)]\nmod tests`; a
    /// `use` list with several names on a line and `limine` mid-line is missed, but using it
    /// needs a `limine::` or `limine as`, which is caught.
    fn code_mentions(line: &str, target: &str) -> bool {
        let chars: Vec<char> = line.chars().collect();
        let is_word = |c: char| c.is_alphanumeric() || c == '_';
        let (mut i, mut in_str) = (0, false);
        while i < chars.len() {
            let c = chars[i];
            if in_str {
                match c {
                    '\\' => i += 1,
                    '"' => in_str = false,
                    _ => {}
                }
                i += 1;
            } else if c == '"' {
                in_str = true;
                i += 1;
            } else if c == '/' && chars.get(i + 1) == Some(&'/') {
                return false;
            } else if is_word(c) {
                let start = i;
                while i < chars.len() && is_word(chars[i]) {
                    i += 1;
                }
                let word: String = chars[start..i].iter().collect();
                if word != target {
                    continue;
                }
                if target != "limine" {
                    return true;
                }
                let glued = |c: Option<&char>| matches!(c, Some('-' | '.' | '/' | '"'));
                let prefix: String = chars[..start].iter().collect();
                let (prefix, suffix) = (prefix.trim_end(), line_tail(&chars[i..]));
                let t = line.trim_start();
                let module_use = prefix.ends_with("::")
                    || suffix.starts_with("::")
                    || suffix.starts_with("as ")
                    || prefix.is_empty()
                    || ["use ", "pub use ", "mod ", "pub mod ", "pub(crate) use "]
                        .iter()
                        .any(|k| t.starts_with(k));
                if module_use
                    && !glued(start.checked_sub(1).and_then(|k| chars.get(k)))
                    && !glued(chars.get(i))
                {
                    return true;
                }
            } else {
                i += 1;
            }
        }
        false
    }

    /// Whether the code of `line` has a string literal whose whole content is `fetch-limine`
    /// (the subcommand name); longer hint strings and comments do not count. Same line-based
    /// limits as `code_mentions`.
    fn has_fetch_limine_literal(line: &str) -> bool {
        let chars: Vec<char> = line.chars().collect();
        let (mut i, mut content, mut in_str) = (0, String::new(), false);
        while i < chars.len() {
            let c = chars[i];
            if in_str {
                match c {
                    '\\' => {
                        content.push(c);
                        i += 1;
                        content.extend(chars.get(i));
                    }
                    '"' => {
                        if content == "fetch-limine" {
                            return true;
                        }
                        in_str = false;
                    }
                    _ => content.push(c),
                }
            } else if c == '"' {
                in_str = true;
                content.clear();
            } else if c == '/' && chars.get(i + 1) == Some(&'/') {
                return false;
            }
            i += 1;
        }
        false
    }

    /// The lines of non-test source `name` (a path under `src/`) that mention `limine` as code,
    /// so a brace import, a rename or `self as l` cannot slip past, or name the `FetchLimine`
    /// variant, so `crate::execute(&Command::FetchLimine)` cannot either. Only the exempt lines
    /// of `main.rs` and `image.rs` pass.
    fn limine_mentions<'a>(name: &str, production: &'a str) -> Vec<&'a str> {
        production
            .lines()
            .filter(|l| {
                code_mentions(l, "limine")
                    || code_mentions(l, "FetchLimine")
                    || has_fetch_limine_literal(l)
            })
            .filter(|l| {
                let t = l.trim();
                !(name == "image.rs" && t == EXEMPT_IMPORT
                    || name == "main.rs"
                        && [EXEMPT_MOD, EXEMPT_ARM, EXEMPT_VARIANT, EXEMPT_PARSE].contains(&t))
            })
            .collect()
    }

    /// Every `*.rs` under `dir`, recursively, as paths relative to `base`.
    fn rust_files(
        base: &std::path::Path,
        dir: &std::path::Path,
        out: &mut Vec<std::path::PathBuf>,
    ) {
        let mut entries: Vec<_> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect();
        entries.sort();
        for path in entries {
            if path.is_dir() {
                rust_files(base, &path, out);
            } else if path.extension().is_some_and(|e| e == "rs") {
                out.push(path.strip_prefix(base).unwrap().to_path_buf());
            }
        }
    }

    #[test]
    fn the_limine_filter_catches_imports_and_exempts_only_the_exempt_lines() {
        // Mutation: the filter narrowed back to `limine::`, or an exemption widened.
        let bad = [
            "use crate::limine::{ARCHIVE, LIMINE_SHA256, run as fetch_limine};",
            "use crate::limine::{self as l};",
            "    crate::limine::run()?;",
            "use crate::limine as net;",
            "use crate::{limine as net, refs};",
            "use super::limine;",
            "    limine,",
            "use crate::{limine, refs};",
            "    crate::execute(&crate::Command::FetchLimine)?;",
            "Command::FetchLimine => run(),",
            "\"fetch-limine\"",
            "    crate::execute(&crate::parse(&[\"fetch-limine\"])?)?;",
            "    run(\"cargo\", &[\"xtask\", \"fetch-limine\"], &[])",
        ];
        for line in bad {
            assert_eq!(limine_mentions("image.rs", line), [line], "{line}");
        }
        // The literal in `main.rs` is exempt only on the `parse` line.
        assert_eq!(
            limine_mentions(
                "main.rs",
                "    crate::execute(&crate::parse(&[\"fetch-limine\"])?)?;"
            )
            .len(),
            1
        );
        let fine = [
            "// limine::run is the download",
            "/// The `limine.conf` and `fetch-limine` of Limine",
            "    \"missing: run `! cargo xtask fetch-limine` first\",",
            "root.join(\"target\").join(\"limine\")",
            "let p = \"target/limine\"; // limine::run",
            "if let Some((limine, _)) = &uefi_inputs {",
        ];
        let none: [&str; 0] = [];
        for line in fine {
            assert_eq!(limine_mentions("qemu.rs", line), none, "{line}");
        }
        assert_eq!(limine_mentions("image.rs", EXEMPT_IMPORT), none);
        assert_eq!(limine_mentions("main.rs", EXEMPT_MOD), none);
        for exempt in [EXEMPT_ARM, EXEMPT_VARIANT, EXEMPT_PARSE] {
            assert_eq!(limine_mentions("main.rs", exempt), none, "{exempt}");
        }
        assert_eq!(
            limine_mentions("main.rs", "    crate::execute(&Command::FetchLimine)?;").len(),
            1
        );
        // The exemption belongs to the named file only.
        for name in ["qemu.rs", "main.rs"] {
            assert_eq!(limine_mentions(name, EXEMPT_IMPORT), [EXEMPT_IMPORT]);
        }
        for name in ["qemu.rs", "image.rs"] {
            for exempt in [EXEMPT_VARIANT, EXEMPT_PARSE] {
                assert_eq!(limine_mentions(name, exempt), [exempt], "{name}");
            }
            assert_eq!(limine_mentions(name, EXEMPT_ARM), [EXEMPT_ARM]);
            assert_eq!(limine_mentions(name, EXEMPT_MOD), [EXEMPT_MOD]);
        }
    }

    /// R4: the network command is reached only through its own subcommand. `ci` runs no such
    /// step, and no non-test source of the command code (but `limine.rs`) has, as code, the
    /// `limine` identifier, `FetchLimine`, or the string literal `"fetch-limine"`. Exempt are
    /// four lines of `main.rs` (`mod limine;`, the `FetchLimine,` variant, the `parse` line and
    /// the `Command::FetchLimine` arm, each exactly once) and the one import in `image.rs`.
    #[test]
    fn no_other_command_reaches_fetch_limine() {
        assert!(!ci_steps(true).contains(&Command::FetchLimine));
        assert!(!ci_steps(false).contains(&Command::FetchLimine));
        for arch in targets::Arch::ALL {
            for command in [
                parse(&["build", "--arch", arch.name()]),
                parse(&["run", "--arch", arch.name()]),
                parse(&["run", "--arch", arch.name(), "--panic"]),
                parse(&["run", "--arch", arch.name(), "--fault"]),
            ] {
                assert_ne!(command, Ok(Command::FetchLimine));
            }
        }
        let src = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
        let mut files = Vec::new();
        rust_files(&src, &src, &mut files);
        assert!(files.len() > 10, "{files:?}");
        for file in files {
            let name = file.to_str().unwrap();
            if name == "limine.rs" {
                continue;
            }
            let source = std::fs::read_to_string(src.join(&file)).unwrap();
            let production = source.split("#[cfg(test)]\nmod tests").next().unwrap();
            if name == "main.rs" {
                for exempt in [EXEMPT_MOD, EXEMPT_ARM, EXEMPT_VARIANT, EXEMPT_PARSE] {
                    let n = production.lines().filter(|l| l.trim() == exempt).count();
                    assert_eq!(n, 1, "{exempt}");
                }
            }
            let calls = limine_mentions(name, production);
            assert!(calls.is_empty(), "{name}: {calls:?}");
        }
    }

    #[test]
    fn refs_takes_only_fetch() {
        assert_eq!(parse(&["refs"]), Ok(Command::Refs { fetch: false }));
        assert_eq!(
            parse(&["refs", "--fetch"]),
            Ok(Command::Refs { fetch: true })
        );
        assert!(parse(&["refs", "--x"]).is_err());
    }

    #[test]
    fn metrics_takes_only_fetch() {
        assert_eq!(parse(&["metrics"]), Ok(Command::Metrics { fetch: false }));
        assert_eq!(
            parse(&["metrics", "--fetch"]),
            Ok(Command::Metrics { fetch: true })
        );
        assert!(parse(&["metrics", "--other"]).is_err());
        assert!(parse(&["metrics", "--fetch", "x"]).is_err());
    }

    #[test]
    fn tokens_parses_number_and_value_flags() {
        let tok = |number: &str, branch: Option<&str>, logs: Option<&str>| {
            Ok(Command::Tokens {
                number: number.to_string(),
                branch: branch.map(String::from),
                logs: logs.map(String::from),
            })
        };
        assert_eq!(parse(&["tokens", "011"]), tok("011", None, None));
        assert_eq!(
            parse(&["tokens", "011", "--branch", "b", "--logs", "d"]),
            tok("011", Some("b"), Some("d"))
        );
        assert_eq!(
            parse(&["tokens", "--logs", "d", "011"]),
            tok("011", None, Some("d"))
        );
        for bad in [
            &["tokens"][..],
            &["tokens", "01x"],
            &["tokens", "--branch", "b"],
            &["tokens", "011", "--bogus"],
            &["tokens", "011", "--branch"],
            &["tokens", "011", "--logs"],
            &["tokens", "011", "--branch", "a", "--branch", "b"],
            &["tokens", "011", "--logs", "a", "--logs", "b"],
            &["tokens", "011", "012"],
            &["tokens", "011", "--branch", "--logs", "d"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn dropped_commands_are_unknown() {
        for name in ["bench", "no-std", "fuzz"] {
            assert!(parse(&[name]).is_err(), "{name} should be unknown");
        }
    }

    fn mutants(select: mutants::Select, minutes: u32) -> Command {
        Command::Mutants(mutants::Args { select, minutes })
    }

    #[test]
    fn mutants_takes_a_file_or_a_diff_base() {
        assert_eq!(
            parse(&["mutants", "--file", "a/*.rs"]),
            Ok(mutants(mutants::Select::File("a/*.rs".to_string()), 30))
        );
        assert_eq!(
            parse(&["mutants", "--minutes", "5", "--diff", "origin/main"]),
            Ok(mutants(mutants::Select::Diff("origin/main".to_string()), 5))
        );
    }

    fn mutants_refuses(args: &[&str], part: &str) {
        let args: Vec<&str> = std::iter::once("mutants")
            .chain(args.iter().copied())
            .collect();
        let err = parse(&args).unwrap_err();
        assert!(err.contains(part), "{args:?}: {err}");
    }

    #[test]
    fn mutants_with_neither_file_nor_diff_is_refused() {
        mutants_refuses(&[], "--file <glob> or --diff <base>");
        mutants_refuses(&["--minutes", "5"], "--file <glob> or --diff <base>");
    }

    #[test]
    fn mutants_with_both_file_and_diff_is_refused() {
        mutants_refuses(&["--file", "a", "--diff", "main"], "not both");
    }

    #[test]
    fn mutants_values_that_look_like_flags_are_refused() {
        mutants_refuses(&["--file", "-x"], "needs a value");
        mutants_refuses(&["--diff", "--output=/x"], "needs a value");
        mutants_refuses(&["--file", ""], "needs a value");
    }

    #[test]
    fn mutants_zero_or_bad_minutes_are_refused() {
        mutants_refuses(&["--file", "a", "--minutes", "0"], "whole number above 0");
        mutants_refuses(&["--file", "a", "--minutes", "1.5"], "whole number above 0");
        mutants_refuses(&["--file", "a", "--minutes"], "needs a value");
    }

    #[test]
    fn mutants_repeated_or_unknown_arguments_are_refused() {
        mutants_refuses(&["--file", "a", "--file", "b"], "given twice");
        mutants_refuses(&["--file", "a", "--in-place"], "unknown argument");
    }

    #[test]
    fn ci_steps_are_the_ported_set() {
        let quick = vec![
            Command::Fmt { check: true },
            Command::Clippy,
            Command::Test {
                release: false,
                include_ignored: false,
            },
        ];
        assert_eq!(ci_steps(true), quick);
        let mut full = quick;
        full.extend([
            Command::Test {
                release: true,
                include_ignored: true,
            },
            Command::Doc,
            Command::Book,
            Command::CheckWorkflows,
            Command::Zizmor,
            Command::CheckSettings,
            Command::CheckDocs,
            Command::CheckUnsafe,
            Command::CheckCommits(check_commits::Args::default()),
            Command::Typos,
            Command::Deny,
            Command::Spike(SpikeCommand::Check),
        ]);
        assert_eq!(ci_steps(false), full);
    }

    #[test]
    fn check_unsafe_follows_check_docs_in_the_full_run_only() {
        let full = ci_steps(false);
        let docs = full.iter().position(|c| *c == Command::CheckDocs).unwrap();
        assert_eq!(full.get(docs + 1), Some(&Command::CheckUnsafe));
        assert!(!ci_steps(true).contains(&Command::CheckUnsafe));
    }

    #[test]
    fn zizmor_follows_check_workflows_in_the_full_run_only() {
        let full = ci_steps(false);
        let at = full
            .iter()
            .position(|c| *c == Command::CheckWorkflows)
            .unwrap();
        assert_eq!(full.get(at + 1), Some(&Command::Zizmor));
        assert!(!ci_steps(true).contains(&Command::Zizmor));
    }

    #[test]
    fn zizmor_takes_no_flags() {
        assert_eq!(parse(&["zizmor"]), Ok(Command::Zizmor));
        assert!(parse(&["zizmor", "--x"]).is_err());
    }

    #[test]
    fn coverage_takes_no_flags() {
        assert_eq!(parse(&["coverage"]), Ok(Command::Coverage));
        assert!(parse(&["coverage", "--x"]).is_err());
    }

    #[test]
    fn check_commits_follows_check_unsafe_in_the_full_run_only() {
        let full = ci_steps(false);
        let unsafe_at = full
            .iter()
            .position(|c| *c == Command::CheckUnsafe)
            .unwrap();
        assert_eq!(
            full.get(unsafe_at + 1),
            Some(&Command::CheckCommits(check_commits::Args::default()))
        );
        assert!(
            !ci_steps(true)
                .iter()
                .any(|c| matches!(c, Command::CheckCommits(_)))
        );
    }

    #[test]
    fn changed_flags_parse() {
        assert_eq!(
            parse(&["changed"]),
            Ok(Command::Changed(changed::Args::default()))
        );
        assert_eq!(
            parse(&["changed", "--base", "origin/main"]),
            Ok(Command::Changed(changed::Args {
                base: Some("origin/main".into())
            }))
        );
        for bad in [
            &["changed", "--base"][..],
            &["changed", "--base", "-x"],
            &["changed", "--base", ""],
            &["changed", "--base", "a", "--base", "b"],
            &["changed", "extra"],
            &["changed", "--nope"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn check_commits_flags_parse() {
        use check_commits::Args;
        assert_eq!(
            parse(&["check-commits"]),
            Ok(Command::CheckCommits(Args::default()))
        );
        assert_eq!(
            parse(&[
                "check-commits",
                "--range",
                "a..b",
                "--title-env",
                "T",
                "--number-optional"
            ]),
            Ok(Command::CheckCommits(Args {
                range: Some("a..b".into()),
                title_env: Some("T".into()),
                number_optional: true,
                message_file: None,
            }))
        );
        assert_eq!(
            parse(&["check-commits", "--message-file", "M"]),
            Ok(Command::CheckCommits(Args {
                message_file: Some("M".into()),
                ..Args::default()
            }))
        );
        for bad in [
            &["check-commits", "--range"][..],
            &["check-commits", "--range", "--title-env"],
            &["check-commits", "--range", "a", "--range", "b"],
            &["check-commits", "--title-env", ""],
            &["check-commits", "--number-optional", "--number-optional"],
            &["check-commits", "extra"],
            &["check-commits", "--nope"],
            &["check-commits", "--message-file"],
            &[
                "check-commits",
                "--message-file",
                "a",
                "--message-file",
                "b",
            ],
            &["check-commits", "--message-file", "a", "--range", "b"],
            &["check-commits", "--range", "b", "--message-file", "a"],
            &["check-commits", "--message-file", "a", "--title-env", "T"],
            &["check-commits", "--title-env", "T", "--message-file", "a"],
        ] {
            assert!(parse(bad).is_err(), "{bad:?}");
        }
    }
}
