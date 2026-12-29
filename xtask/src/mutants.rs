//! `mutants`: cargo-mutants in a capped, offline Docker container (spec 048 §4.3).
//!
//! The mutated code runs only in the container: the repository is mounted read-only and copied
//! inside, and the results are copied out of the stopped container. There is no host fallback.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::chunk_status::escape;
use crate::cmd::run as run_tool;
use crate::metrics;

/// The wall-clock limit when `--minutes` is not given.
pub(crate) const DEFAULT_MINUTES: u32 = 30;

/// The tag `docker build` gives the image.
const IMAGE: &str = "xtask-mutants-image";

/// The label of every container this command starts, by which leftovers are found.
const LABEL: &str = "xtask-mutants";

/// The volume of downloaded dependencies.
const VOLUME: &str = "xtask-mutants-registry";

/// What `bash` runs in the run container; its arguments are passed to cargo-mutants.
///
/// `--in-place` cannot be used with `-j`, so cargo-mutants copies `/work` again, with `.git`
/// for the tests that ask git for the repository root.
const SCRIPT: &str = "set -euo pipefail
tar -C /repo --exclude=./target --exclude=./node_modules --exclude='./spikes/*/target' \
--exclude=./reference/files --exclude=./reference/text --exclude=./.claude/worktrees \
-cf - . | tar -C /work -xf -
cp -R /deps/. \"$CARGO_HOME/registry/\"
mkdir -p /out/mutants.out
cd /work
exec cargo mutants --test-tool nextest -j 1 --copy-vcs=true --all-features \
--exclude 'crates/kernel-image/**' --output /out \"$@\"
";

/// What the fetch container runs: cargo wants a target in every package, so each gets an empty
/// one beside its copied manifest.
const FETCH_SCRIPT: &str = "set -euo pipefail
cp -R /manifests /tmp/fetch
find /tmp/fetch -name Cargo.toml -execdir sh -c 'mkdir -p src && : > src/lib.rs' ';'
cd /tmp/fetch
cargo fetch --locked
";

/// Where `--diff` writes its diff, under the repository root.
const DIFF_FILE: &str = "target/mutants/in.diff";

/// How many polls ask Docker to kill the container before the `docker` client is killed.
const KILL_ATTEMPTS: u32 = 20;

/// Which mutants to test.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Select {
    /// Those in the files matching a glob.
    File(String),
    /// Those on the lines changed since the merge base with a revision.
    Diff(String),
}

/// The arguments of `mutants`.
#[derive(Debug, PartialEq, Eq)]
pub(crate) struct Args {
    pub(crate) select: Select,
    pub(crate) minutes: u32,
}

fn strings(args: &[&str]) -> Vec<String> {
    args.iter().map(ToString::to_string).collect()
}

fn shown(path: &Path) -> String {
    escape(&path.display().to_string())
}

/// The cargo-mutants arguments for `select`.
fn selection(select: &Select) -> Vec<String> {
    match select {
        Select::File(glob) => vec![format!("--file={glob}")],
        Select::Diff(_) => vec![format!("--in-diff=/repo/{DIFF_FILE}")],
    }
}

/// `path` as the source of a `--mount`, which Docker splits at commas and reads quotes in.
fn mount_source(path: &Path) -> Result<&str, String> {
    path.to_str()
        .filter(|s| !s.contains([',', '"', '\n', '\r']))
        .ok_or_else(|| {
            format!(
                "cannot mount {}: the path has a comma, a quote, a line break or is not UTF-8",
                shown(path)
            )
        })
}

/// The `docker` arguments that start every container.
fn container_args(name: &str) -> Vec<String> {
    strings(&[
        "run",
        "--name",
        name,
        "--label",
        LABEL,
        "--init",
        "--cap-drop",
        "ALL",
        "--security-opt",
        "no-new-privileges",
    ])
}

/// The `docker` arguments that fetch the dependencies, with network access, seeing only the
/// workspace manifest, the lockfile and the members' manifests.
fn fetch_args(root: &Path, name: &str, members: &[PathBuf]) -> Result<Vec<String>, String> {
    let mut args = container_args(name);
    args.push("--rm".to_string());
    let top = [root.join("Cargo.toml"), root.join("Cargo.lock")];
    let real_root =
        std::fs::canonicalize(root).map_err(|e| format!("cannot resolve {}: {e}", shown(root)))?;
    for file in top.iter().chain(members) {
        let relative = file
            .strip_prefix(root)
            .map_err(|_| format!("{} is outside the repository", shown(file)))?;
        // A symlink would show the networked container whatever it points to.
        let real = std::fs::canonicalize(file)
            .map_err(|e| format!("cannot resolve {}: {e}", shown(file)))?;
        if real != real_root.join(relative) {
            return Err(format!("{} is or is under a symlink", shown(file)));
        }
        let relative = mount_source(relative)?;
        args.push("--mount".to_string());
        args.push(format!(
            "type=bind,source={},target=/manifests/{relative},readonly",
            mount_source(file)?
        ));
    }
    args.extend(strings(&[
        "--mount",
        &format!("type=volume,source={VOLUME},target=/usr/local/cargo/registry"),
        IMAGE,
        "bash",
        "-c",
        FETCH_SCRIPT,
    ]));
    Ok(args)
}

/// The `docker` arguments of the capped, offline mutation run.
fn run_args(root: &str, name: &str, minutes: u32, selection: &[String]) -> Vec<String> {
    let mut args = container_args(name);
    args.extend(strings(&[
        "--memory",
        "4g",
        "--memory-swap",
        "4g",
        "--pids-limit",
        "4096",
        "--network",
        "none",
        "--env",
        "CARGO_NET_OFFLINE=true",
        // `hw` has no host tests, which would otherwise fail its baseline.
        "--env",
        "NEXTEST_NO_TESTS=pass",
        "--mount",
        &format!("type=bind,source={root},target=/repo,readonly"),
        "--mount",
        &format!("type=volume,source={VOLUME},target=/deps,readonly"),
        IMAGE,
        // The same limit inside, for when `xtask` itself is killed.
        "timeout",
        "--kill-after=30s",
        &format!("{}s", u64::from(minutes) * 60),
        "bash",
        "-c",
        SCRIPT,
        "xtask-mutants",
    ]));
    args.extend_from_slice(selection);
    args
}

/// What the exit status of the run container means: cargo-mutants' own (0, 2 missed, 3 mutant
/// timeouts, 4 baseline failed), or that of `timeout` and `docker`. `Ok` is the closing line.
fn outcome(code: Option<i32>, watchdog_killed: bool) -> Result<String, String> {
    if watchdog_killed {
        return Err("the watchdog killed the container at the time limit".to_string());
    }
    match code {
        Some(0) => Ok("no mutant was missed".to_string()),
        Some(2) => Ok("there are missed mutants, listed above".to_string()),
        Some(3) => Ok("some mutants timed out; any missed mutants are listed above".to_string()),
        Some(4) => Err("the unmutated baseline failed, so no mutant was tested".to_string()),
        Some(124 | 137) => Err(
            "the container was killed: it reached the time limit or the memory limit".to_string(),
        ),
        Some(code) => Err(format!("the run failed with exit status {code}")),
        None => Err("`docker run` was ended by a signal".to_string()),
    }
}

/// Waits for `child`. Once `limit` has passed, calls `kill` at each `poll` until the child ends,
/// and after [`KILL_ATTEMPTS`] calls kills the child itself. The second value says whether the
/// limit was reached.
fn watch(
    child: &mut Child,
    limit: Duration,
    poll: Duration,
    kill: &mut dyn FnMut(),
) -> Result<(ExitStatus, bool), String> {
    let fail = |e: std::io::Error| format!("cannot wait for docker: {e}");
    let start = Instant::now();
    let mut attempts = 0;
    loop {
        if let Some(status) = child.try_wait().map_err(fail)? {
            return Ok((status, attempts > 0));
        }
        if start.elapsed() >= limit {
            if attempts == KILL_ATTEMPTS {
                let _ = child.kill();
                return Ok((child.wait().map_err(fail)?, true));
            }
            attempts += 1;
            kill();
        }
        std::thread::sleep(poll);
    }
}

/// Refuses a symlink at `path`.
fn refuse_link(path: &Path) -> Result<(), String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_symlink() => Err(format!("{} is a symlink", shown(path))),
        Ok(_) => Ok(()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(()),
        Err(e) => Err(format!("cannot inspect {}: {e}", shown(path))),
    }
}

/// `target/mutants` under `root`, made, without the results of an earlier run.
fn results_dir(root: &Path) -> Result<PathBuf, String> {
    let dir = root.join("target/mutants");
    refuse_link(&root.join("target"))?;
    refuse_link(&dir)?;
    std::fs::create_dir_all(&dir).map_err(|e| format!("cannot make {}: {e}", shown(&dir)))?;
    let old = dir.join("mutants.out");
    // A symlink here is removed itself; its target is left alone.
    let removed = match std::fs::symlink_metadata(&old) {
        Ok(meta) if meta.is_dir() => std::fs::remove_dir_all(&old),
        Ok(_) => std::fs::remove_file(&old),
        Err(e) => Err(e),
    };
    match removed {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(format!("cannot remove {}: {e}", shown(&old)))
        }
        _ => Ok(dir),
    }
}

/// Removes everything under `dir` that is neither a file nor a directory. The results were
/// written beside mutated code, which could plant a link to any host path.
fn prune_links(dir: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("cannot clean {}: {e}", shown(dir));
    for entry in std::fs::read_dir(dir).map_err(fail)? {
        let entry = entry.map_err(fail)?;
        let kind = entry.file_type().map_err(fail)?;
        if kind.is_dir() {
            prune_links(&entry.path())?;
        } else if !kind.is_file() {
            std::fs::remove_file(entry.path()).map_err(fail)?;
        }
    }
    Ok(())
}

/// The standard output of git in `root`, whose exit status must be `expect`.
fn git(root: &Path, env: &[(&str, &str)], args: &[&str], expect: i32) -> Result<Vec<u8>, String> {
    let out = metrics::git_command(root, &strings(args))
        .envs(env.iter().copied())
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    if out.status.code() == Some(expect) {
        Ok(out.stdout)
    } else {
        Err(format!(
            "`git {}` failed: {}",
            escape(&args.join(" ")),
            escape(String::from_utf8_lossy(&out.stderr).trim())
        ))
    }
}

/// The diff of the Rust files between the merge base of `base` and `HEAD` and the working tree,
/// untracked files included: leaving a new file out would report that it has no mutants.
fn diff(root: &Path, base: &str, env: &[(&str, &str)]) -> Result<Vec<u8>, String> {
    let merge_base = git(root, env, &["merge-base", base, "HEAD"], 0)?;
    let merge_base = String::from_utf8_lossy(&merge_base);
    // The user's configuration must not change the shape cargo-mutants reads.
    let shape = [
        "-c",
        "core.quotePath=false",
        "diff",
        "--no-ext-diff",
        "--no-textconv",
        "--no-color",
        "--no-renames",
        "--src-prefix=a/",
        "--dst-prefix=b/",
    ];
    let mut tracked = shape.to_vec();
    tracked.extend([merge_base.trim(), "--", "*.rs"]);
    let mut out = git(root, env, &tracked, 0)?;
    let untracked = git(
        root,
        env,
        &[
            "ls-files",
            "--others",
            "--exclude-standard",
            "-z",
            "--",
            "*.rs",
        ],
        0,
    )?;
    for name in untracked.split(|&b| b == 0).filter(|n| !n.is_empty()) {
        let name = std::str::from_utf8(name).map_err(|_| "a file name is not UTF-8")?;
        let mut new = shape.to_vec();
        new.extend(["--no-index", "--", "/dev/null", name]);
        // `--no-index` exits 1 when the files differ.
        out.extend(git(root, env, &new, 1)?);
    }
    Ok(out)
}

/// The standard output of `docker` with `args`.
fn docker_output(args: &[&str]) -> Result<String, String> {
    let line = format!("docker {}", args.join(" "));
    let out = Command::new("docker")
        .args(args)
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("failed to start `{line}` (is Docker installed?): {e}"))?;
    if !out.status.success() {
        return Err(format!("command failed ({}): {line}", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// Removes the containers an interrupted run left.
fn remove_leftovers() -> Result<(), String> {
    let filter = format!("label={LABEL}");
    let ids = docker_output(&["ps", "--all", "--quiet", "--filter", &filter])?;
    for id in ids.split_whitespace() {
        docker_output(&["rm", "--force", id])?;
    }
    Ok(())
}

/// A container that is removed when this is dropped, on every path out.
struct Container(String);

impl Drop for Container {
    fn drop(&mut self) {
        let removed = Command::new("docker")
            .args(["rm", "--force", &self.0])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .is_ok_and(|s| s.success());
        // The fetch container has usually removed itself.
        if !removed {
            eprintln!("note: `docker rm --force {}` did not succeed", self.0);
        }
    }
}

/// The members' manifests, from `cargo metadata`.
fn member_manifests(root: &Path) -> Result<Vec<PathBuf>, String> {
    let shape = || "unexpected `cargo metadata` output".to_string();
    let out = Command::new("cargo")
        .args(["metadata", "--no-deps", "--format-version", "1"])
        .arg("--manifest-path")
        .arg(root.join("Cargo.toml"))
        .stderr(Stdio::inherit())
        .output()
        .map_err(|e| format!("failed to run cargo metadata: {e}"))?;
    if !out.status.success() {
        return Err("cargo metadata failed".to_string());
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout).map_err(|_| shape())?;
    meta["packages"]
        .as_array()
        .ok_or_else(shape)?
        .iter()
        .map(|p| {
            p["manifest_path"]
                .as_str()
                .map(PathBuf::from)
                .ok_or_else(shape)
        })
        .collect()
}

pub(crate) fn run(args: &Args) -> Result<(), String> {
    let root = metrics::repository_root()?;
    let source = mount_source(&root)?;
    let results = results_dir(&root)?;
    if let Select::Diff(base) = &args.select {
        let text = diff(&root, base, &[])?;
        if text.is_empty() {
            println!(
                "no Rust file differs from the merge base with {}: no mutants",
                escape(base)
            );
            return Ok(());
        }
        let path = root.join(DIFF_FILE);
        match std::fs::remove_file(&path) {
            Err(e) if e.kind() != ErrorKind::NotFound => {
                return Err(format!("cannot remove {}: {e}", shown(&path)));
            }
            _ => {}
        }
        std::fs::File::create_new(&path)
            .and_then(|mut f| std::io::Write::write_all(&mut f, &text))
            .map_err(|e| format!("cannot write {}: {e}", shown(&path)))?;
    }

    docker_output(&["version", "--format", "{{.Server.Version}}"])
        .map_err(|e| format!("Docker is missing or not running: {e}"))?;
    remove_leftovers()?;
    let context = root.join("xtask/mutants").display().to_string();
    run_tool("docker", &["build", "--tag", IMAGE, &context], &[])?;

    let pid = std::process::id();
    {
        let name = format!("{LABEL}-fetch-{pid}");
        let fetch = fetch_args(&root, &name, &member_manifests(&root)?)?;
        let _container = Container(name);
        println!("fetching the dependencies");
        let fetch: Vec<&str> = fetch.iter().map(String::as_str).collect();
        run_tool("docker", &fetch, &[])?;
    }

    let name = format!("{LABEL}-{pid}");
    let run = run_args(source, &name, args.minutes, &selection(&args.select));
    let container = Container(name.clone());
    println!(
        "running cargo-mutants in {name} (limit: {} minutes)",
        args.minutes
    );
    let mut child = Command::new("docker")
        .args(&run)
        .stdin(Stdio::null())
        .spawn()
        .map_err(|e| format!("failed to start `docker run`: {e}"))?;
    let (status, killed) = watch(
        &mut child,
        Duration::from_secs(u64::from(args.minutes) * 60),
        Duration::from_millis(500),
        &mut || {
            let _ = Command::new("docker")
                .args(["kill", &name])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        },
    )?;
    let outcome = outcome(status.code(), killed);

    // Partial results are worth having after a failure too.
    let from = format!("{name}:/out/mutants.out");
    let to = results.display().to_string();
    let copied = run_tool("docker", &["cp", &from, &to], &[]);
    let out = results.join("mutants.out");
    if out.is_dir() {
        prune_links(&out)?;
        println!("results: {}", shown(&out));
    }
    drop(container);
    let line = outcome?;
    copied?;
    println!("{line}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use super::*;

    const DOCKERFILE: &str = include_str!("../mutants/Dockerfile");
    const TOOLCHAIN: &str = include_str!("../../rust-toolchain.toml");

    fn run_vector() -> Vec<String> {
        run_args(
            "/r",
            "xtask-mutants-1",
            30,
            &selection(&Select::File("-".into())),
        )
    }

    fn values<'a>(args: &'a [String], flag: &str) -> Vec<&'a str> {
        args.windows(2)
            .filter(|w| w[0] == flag)
            .map(|w| w[1].as_str())
            .collect()
    }

    #[test]
    fn the_run_is_capped_offline_named_and_labelled() {
        let args = run_vector();
        assert_eq!(args[0], "run");
        assert_eq!(values(&args, "--memory"), ["4g"]);
        assert_eq!(values(&args, "--memory-swap"), ["4g"]);
        assert_eq!(values(&args, "--pids-limit"), ["4096"]);
        assert_eq!(values(&args, "--network"), ["none"]);
        assert_eq!(values(&args, "--name"), ["xtask-mutants-1"]);
        assert_eq!(values(&args, "--label"), ["xtask-mutants"]);
    }

    #[test]
    fn the_repository_is_the_only_bind_and_is_read_only() {
        let args = run_vector();
        let binds: Vec<&str> = values(&args, "--mount")
            .into_iter()
            .filter(|m| m.split(',').any(|p| p == "type=bind"))
            .collect();
        assert_eq!(binds, ["type=bind,source=/r,target=/repo,readonly"]);
        for m in values(&args, "--mount") {
            assert!(m.ends_with(",readonly"), "{m}");
        }
        for bad in ["--privileged", "--rm", "-v", "--volume", "--volumes-from"] {
            assert!(
                !args
                    .iter()
                    .any(|a| a == bad || a.starts_with(&format!("{bad}="))),
                "{bad}: {args:?}"
            );
        }
    }

    #[test]
    fn the_container_command_starts_with_timeout_and_the_limit() {
        let args = run_vector();
        let at = args.iter().position(|a| a == IMAGE).unwrap();
        assert_eq!(
            args[at + 1..at + 6],
            ["timeout", "--kill-after=30s", "1800s", "bash", "-c"]
        );
        assert_eq!(args[at + 7..], ["xtask-mutants", "--file=-"]);
    }

    #[test]
    fn the_script_runs_one_job_with_nextest_in_a_copy() {
        for part in [
            "cargo mutants --test-tool nextest -j 1 ",
            " --copy-vcs=true ",
            " --output /out ",
            "tar -C /repo ",
            "--exclude=./target ",
            "\"$@\"",
        ] {
            assert!(SCRIPT.contains(part), "{part}");
        }
        assert!(!SCRIPT.contains("--in-place"));
    }

    #[test]
    fn a_selection_becomes_its_cargo_mutants_argument() {
        assert_eq!(selection(&Select::File("a/*.rs".into())), ["--file=a/*.rs"]);
        assert_eq!(
            selection(&Select::Diff("origin/main".into())),
            ["--in-diff=/repo/target/mutants/in.diff"]
        );
    }

    #[test]
    fn missed_mutants_succeed() {
        assert!(outcome(Some(2), false).unwrap().contains("missed"));
    }

    #[test]
    fn no_mutants_and_all_caught_succeed() {
        assert!(outcome(Some(0), false).is_ok());
    }

    #[test]
    fn mutant_timeouts_succeed_and_are_named() {
        assert!(outcome(Some(3), false).unwrap().contains("timed out"));
    }

    #[test]
    fn a_failed_baseline_fails() {
        assert!(outcome(Some(4), false).unwrap_err().contains("baseline"));
    }

    #[test]
    fn the_inner_timeout_fails() {
        assert!(
            outcome(Some(124), false)
                .unwrap_err()
                .contains("time limit")
        );
        assert!(
            outcome(Some(137), false)
                .unwrap_err()
                .contains("time limit")
        );
    }

    #[test]
    fn a_watchdog_kill_fails_whatever_the_status() {
        assert!(outcome(Some(0), true).unwrap_err().contains("watchdog"));
    }

    #[test]
    fn other_statuses_and_a_signal_fail() {
        for code in [Some(1), Some(5), Some(70), Some(125), None] {
            assert!(outcome(code, false).is_err(), "{code:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn the_watchdog_kills_a_child_that_outlives_the_limit() {
        use std::time::Duration;
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let pid = child.id().to_string();
        let start = std::time::Instant::now();
        let (status, killed) = watch(
            &mut child,
            Duration::from_millis(100),
            Duration::from_millis(10),
            &mut || {
                let _ = std::process::Command::new("kill").arg(&pid).status();
            },
        )
        .unwrap();
        assert!(killed && !status.success());
        assert!(start.elapsed() < Duration::from_secs(30));
    }

    #[cfg(unix)]
    #[test]
    fn the_watchdog_kills_the_client_when_the_kill_does_nothing() {
        use std::time::Duration;
        let mut child = std::process::Command::new("sleep")
            .arg("60")
            .spawn()
            .unwrap();
        let mut calls = 0;
        let (_, killed) = watch(
            &mut child,
            Duration::from_millis(10),
            Duration::from_millis(5),
            &mut || calls += 1,
        )
        .unwrap();
        assert!(killed);
        assert_eq!(calls, KILL_ATTEMPTS);
    }

    #[cfg(unix)]
    #[test]
    fn a_child_that_ends_in_time_is_not_killed() {
        use std::time::Duration;
        let mut child = std::process::Command::new("sh")
            .args(["-c", "exit 3"])
            .spawn()
            .unwrap();
        let (status, killed) = watch(
            &mut child,
            Duration::from_secs(60),
            Duration::from_millis(10),
            &mut || panic!("killed"),
        )
        .unwrap();
        assert!(!killed);
        assert_eq!(status.code(), Some(3));
    }

    struct Temp(PathBuf);

    impl Temp {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("xtask-mutants-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("repo")).unwrap();
            Temp(std::fs::canonicalize(dir).unwrap())
        }

        fn root(&self) -> PathBuf {
            self.0.join("repo")
        }

        fn write(&self, name: &str, text: &str) {
            let path = self.root().join(name);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
    }

    impl Drop for Temp {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn the_results_directory_is_made_and_old_results_are_removed() {
        let t = Temp::new("results");
        t.write("target/mutants/mutants.out/missed.txt", "old");
        let dir = results_dir(&t.root()).unwrap();
        assert_eq!(dir, t.root().join("target/mutants"));
        assert!(dir.is_dir() && !dir.join("mutants.out").exists());
    }

    #[cfg(unix)]
    fn refuses_link(name: &str, link: &str) {
        let t = Temp::new(name);
        let elsewhere = t.0.join("elsewhere");
        std::fs::create_dir_all(elsewhere.join("mutants/mutants.out")).unwrap();
        std::fs::create_dir_all(elsewhere.join("mutants.out")).unwrap();
        std::fs::create_dir_all(t.root().join(link).parent().unwrap()).unwrap();
        std::os::unix::fs::symlink(&elsewhere, t.root().join(link)).unwrap();
        let err = results_dir(&t.root()).unwrap_err();
        assert!(err.contains("symlink"), "{err}");
        assert!(elsewhere.join("mutants/mutants.out").is_dir());
        assert!(elsewhere.join("mutants.out").is_dir());
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_target_is_refused() {
        refuses_link("link-target", "target");
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_target_mutants_is_refused() {
        refuses_link("link-mutants", "target/mutants");
    }

    #[cfg(unix)]
    #[test]
    fn links_planted_in_the_results_are_removed() {
        let t = Temp::new("prune");
        t.write("out/sub/kept", "x");
        std::os::unix::fs::symlink("/etc/hosts", t.root().join("out/sub/link")).unwrap();
        prune_links(&t.root().join("out")).unwrap();
        assert!(t.root().join("out/sub/kept").exists());
        assert!(std::fs::symlink_metadata(t.root().join("out/sub/link")).is_err());
    }

    #[test]
    fn the_fetch_container_sees_only_the_manifests_and_the_lockfile() {
        let t = Temp::new("fetch");
        for f in ["Cargo.toml", "Cargo.lock", "a/Cargo.toml", "a/src/lib.rs"] {
            t.write(f, "");
        }
        let root = t.root();
        let args = fetch_args(&root, "n", &[root.join("a/Cargo.toml")]).unwrap();
        let r = root.display();
        let binds: Vec<&str> = values(&args, "--mount")
            .into_iter()
            .filter(|m| m.starts_with("type=bind"))
            .collect();
        assert_eq!(
            binds,
            ["Cargo.toml", "Cargo.lock", "a/Cargo.toml"]
                .map(|f| format!("type=bind,source={r}/{f},target=/manifests/{f},readonly"))
        );
        assert!(args.contains(&"--rm".to_string()));
        assert_eq!(values(&args, "--label"), ["xtask-mutants"]);
        assert_eq!(values(&args, "--network"), [] as [&str; 0]);
    }

    #[cfg(unix)]
    #[test]
    fn a_symlinked_manifest_is_not_mounted() {
        let t = Temp::new("fetch-link");
        t.write("Cargo.toml", "");
        std::os::unix::fs::symlink("/etc/hosts", t.root().join("Cargo.lock")).unwrap();
        let err = fetch_args(&t.root(), "n", &[]).unwrap_err();
        assert!(err.contains("symlink"), "{err}");
    }

    #[test]
    fn a_path_that_docker_would_split_is_refused() {
        assert!(mount_source(Path::new("/a,b")).is_err());
        assert!(mount_source(Path::new("/a\"b")).is_err());
        assert_eq!(mount_source(Path::new("/a b")).unwrap(), "/a b");
    }

    /// Keeps the developer's own git configuration out.
    const ISOLATED: [(&str, &str); 2] = [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ];

    fn git(root: &Path, args: &[&str]) {
        let args: Vec<String> = args.iter().map(ToString::to_string).collect();
        let out = crate::metrics::git_command(root, &args)
            .envs(ISOLATED)
            .output()
            .unwrap();
        assert!(out.status.success(), "{args:?}: {out:?}");
    }

    fn commit(root: &Path, message: &str) {
        git(root, &["add", "-A"]);
        git(
            root,
            &[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "-qm",
                message,
            ],
        );
    }

    #[test]
    fn the_diff_is_from_the_merge_base_to_the_working_tree() {
        let t = Temp::new("diff");
        let root = t.root();
        git(&root, &["init", "-q", "-b", "main"]);
        t.write("a.rs", "one\n");
        t.write("base.rs", "one\n");
        commit(&root, "first");
        git(&root, &["switch", "-qc", "topic"]);
        t.write("committed.rs", "in a commit\n");
        commit(&root, "second");
        git(&root, &["switch", "-q", "main"]);
        t.write("base.rs", "changed on main\n");
        commit(&root, "third");
        git(&root, &["switch", "-q", "topic"]);
        t.write("a.rs", "uncommitted\n");
        t.write("new dir/untracked.rs", "untracked\n");
        t.write("notes.md", "not rust\n");
        let diff = String::from_utf8(diff(&root, "main", &ISOLATED).unwrap()).unwrap();
        for part in [
            "+++ b/committed.rs",
            "+uncommitted",
            "+++ b/new dir/untracked.rs",
            "+untracked",
        ] {
            assert!(diff.contains(part), "{part}: {diff}");
        }
        assert!(
            !diff.contains("base.rs") && !diff.contains("notes.md"),
            "{diff}"
        );
    }

    #[test]
    fn an_unknown_base_is_an_error() {
        let t = Temp::new("diff-unknown");
        git(&t.root(), &["init", "-q"]);
        assert!(diff(&t.root(), "nope", &ISOLATED).is_err());
    }

    #[test]
    fn the_base_image_is_pinned_and_matches_the_toolchain() {
        let toolchain: toml::Table = TOOLCHAIN.parse().unwrap();
        let channel = toolchain["toolchain"]["channel"].as_str().unwrap();
        let from: Vec<&str> = DOCKERFILE
            .lines()
            .filter(|l| l.starts_with("FROM "))
            .collect();
        assert_eq!(from.len(), 1);
        let prefix = format!("FROM rust:{channel}-slim-bookworm@sha256:");
        let digest = from[0].strip_prefix(&prefix).unwrap();
        assert_eq!(digest.len(), 64);
        assert!(digest.bytes().all(|b| b.is_ascii_hexdigit()));
    }

    #[test]
    fn the_image_has_the_toolchain_files_components_and_targets() {
        // The run has no network, so rustup cannot add what `rust-toolchain.toml` lists.
        let toolchain: toml::Table = TOOLCHAIN.parse().unwrap();
        for key in ["components", "targets"] {
            for item in toolchain["toolchain"][key].as_array().unwrap() {
                let item = item.as_str().unwrap();
                assert!(
                    DOCKERFILE.split_whitespace().any(|w| w == item),
                    "{item} is not in the Dockerfile"
                );
            }
        }
    }

    #[test]
    fn the_image_pins_cargo_mutants_and_does_not_run_as_root() {
        assert!(DOCKERFILE.contains("--version 27.1.0 cargo-mutants"));
        assert!(DOCKERFILE.lines().any(|l| l == "USER mutants"));
    }
}
