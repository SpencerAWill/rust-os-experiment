//! `mutants`: cargo-mutants in a capped, offline Docker container (spec 048 §4.3).
//!
//! The mutated code runs only in the container: the repository is mounted read-only and copied
//! inside, and the results are copied out of the stopped container. There is no host fallback.

use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::time::{Duration, Instant};

use crate::chunk_status::escape;
use crate::cmd::run as run_tool;
use crate::coverage::member_manifests;
use crate::hooks::shown;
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
--exclude 'crates/kernel-image/**' \
--exclude 'crates/hw/src/x86_64.rs' --exclude 'crates/hw/src/x86_64/**' \
--exclude 'crates/hw/src/aarch64.rs' --exclude 'crates/hw/src/aarch64/**' \
--exclude 'crates/hw/src/riscv64.rs' --exclude 'crates/hw/src/riscv64/**' \
--exclude 'crates/kernel/src/cap/kani.rs' --exclude 'crates/kernel/src/cap/kani/**' \
--exclude 'crates/kernel/src/mem/frame/kani.rs' \
--exclude 'crates/kernel/src/mem/frame/kani/**' \
--output /out \"$@\"
";

/// What the fetch container runs: cargo wants a target in every package, so each gets an empty
/// one beside its copied manifest.
const FETCH_SCRIPT: &str = "set -euo pipefail
cp -R /manifests /tmp/fetch
find /tmp/fetch -name Cargo.toml -execdir sh -c 'mkdir -p src && : > src/lib.rs' ';'
cd /tmp/fetch
cargo fetch --locked
";

/// What the run says before it starts. The test build in the container cfg's out these modules
/// of `hw` (it is Linux) and the Kani harnesses (`cfg(kani)`), so their mutants could only read
/// as missed; `SCRIPT` excludes them.
const NOT_MEASURED: &str = "not measured: crates/kernel-image, the bare-metal modules of \
crates/hw/src (x86_64, aarch64, riscv64) and the Kani harnesses (the `cfg(kani)` modules of \
crates/kernel)";

/// The most of `mutants.json`, which mutated code can write, that is read.
const LIST_LIMIT: u64 = 64 * 1024 * 1024;

/// How long `docker kill`, `inspect` and `rm` may take: a hung daemon never answers.
const DOCKER_DEADLINE: Duration = Duration::from_secs(10);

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

/// The closing line of a run that cargo-mutants passed without testing anything, which it does
/// for a selection that holds no mutant.
fn no_mutants(select: &Select) -> Result<String, String> {
    match select {
        Select::File(glob) => Err(format!(
            "no mutants: `--file {}` matches none; bare-metal modules, Kani harnesses and \
             kernel-image are not measured",
            escape(glob)
        )),
        Select::Diff(_) => Ok("no mutants in the changed lines that are measured".to_string()),
    }
}

/// Whether the `mutants.json` in `out` lists nothing. cargo-mutants writes `[]`, or no file when
/// the diff holds no mutant.
fn lists_no_mutants(out: &Path) -> Result<bool, String> {
    let path = out.join("mutants.json");
    let fail = |e: String| format!("cannot read {}: {e}", shown(&path));
    let file = match std::fs::File::open(&path) {
        Ok(file) => file,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(true),
        Err(e) => return Err(fail(e.to_string())),
    };
    let mut text = String::new();
    // One byte more than the limit tells a file at it from one past it.
    file.take(LIST_LIMIT + 1)
        .read_to_string(&mut text)
        .map_err(|e| fail(e.to_string()))?;
    if text.len() as u64 > LIST_LIMIT {
        return Err(fail(format!("it is over the limit of {LIST_LIMIT} bytes")));
    }
    let list: Vec<serde::de::IgnoredAny> =
        serde_json::from_str(&text).map_err(|e| fail(e.to_string()))?;
    Ok(list.is_empty())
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

/// The result of removing `path`, where one that was not there counts as removed.
fn removal(result: std::io::Result<()>, path: &Path) -> Result<(), String> {
    match result {
        Err(e) if e.kind() != ErrorKind::NotFound => {
            Err(format!("cannot remove {}: {e}", shown(path)))
        }
        _ => Ok(()),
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
        Ok(meta) if meta.is_dir() => {
            // For the permissions: a directory that cannot be read cannot be removed.
            prune_links(&old)?;
            std::fs::remove_dir_all(&old)
        }
        Ok(_) => std::fs::remove_file(&old),
        Err(e) => Err(e),
    };
    removal(removed, &old)?;
    Ok(dir)
}

/// Removes everything under `dir` that is neither a file nor a directory. The results were
/// written beside mutated code, which could plant a link to any host path. Each directory is
/// first made accessible to its owner, which that code could have undone.
///
/// The window between reading an entry's type and using its path is accepted: the container is
/// confirmed stopped, so only another process on the host writing `target/` could use it.
fn prune_links(dir: &Path) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("cannot clean {}: {e}", shown(dir));
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700)).map_err(fail)?;
    }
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

/// The copied results under `results`, with every link removed; `None` if there are none.
///
/// Mutated code can replace the whole results directory with a link, which `docker cp` copies as
/// a link. It is removed before anything follows it.
fn collect(results: &Path) -> Result<Option<PathBuf>, String> {
    let out = results.join("mutants.out");
    match std::fs::symlink_metadata(&out) {
        Ok(meta) if meta.is_dir() => {
            prune_links(&out)?;
            Ok(Some(out))
        }
        Ok(_) => {
            removal(std::fs::remove_file(&out), &out)?;
            Err(format!(
                "the copied {} was not a directory (a link or a file); removed",
                shown(&out)
            ))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot inspect {}: {e}", shown(&out))),
    }
}

/// Whether `{{.State.Running}}` says that the container has stopped.
fn require_stopped(running: &str) -> Result<(), String> {
    if running.trim() == "false" {
        Ok(())
    } else {
        Err("the container is not confirmed stopped, so nothing is copied out of it".to_string())
    }
}

/// The standard output of `command`, which is killed once `limit` has passed. Only for commands
/// that print little: the pipe is read after the exit.
fn output_within(command: &mut Command, limit: Duration) -> Result<String, String> {
    let mut child = command
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .map_err(|e| format!("cannot start the command: {e}"))?;
    let start = Instant::now();
    while child
        .try_wait()
        .map_err(|e| format!("cannot wait for the command: {e}"))?
        .is_none()
    {
        if start.elapsed() >= limit {
            let _ = child.kill();
            let _ = child.wait();
            return Err(format!("the command did not finish in {limit:?}"));
        }
        std::thread::sleep(Duration::from_millis(20));
    }
    let out = child
        .wait_with_output()
        .map_err(|e| format!("cannot read the command's output: {e}"))?;
    if !out.status.success() {
        return Err(format!("the command failed ({})", out.status));
    }
    Ok(String::from_utf8_lossy(&out.stdout).into_owned())
}

/// [`output_within`] for `docker` with `args`, within [`DOCKER_DEADLINE`].
fn docker_within(args: &[&str]) -> Result<String, String> {
    output_within(Command::new("docker").args(args), DOCKER_DEADLINE)
        .map_err(|e| format!("`docker {}`: {e}", args.join(" ")))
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
        // The fetch container has usually removed itself.
        if let Err(e) = docker_within(&["rm", "--force", &self.0]) {
            eprintln!("note: {e}");
        }
    }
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
        removal(std::fs::remove_file(&path), &path)?;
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

    println!("{NOT_MEASURED}");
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
            // A failed kill is tried again, then the client is killed.
            let _ = docker_within(&["kill", &name]);
        },
    )?;

    // Partial results are worth having after a failure too.
    let from = format!("{name}:/out/mutants.out");
    let to = results.display().to_string();
    let copied = docker_within(&["inspect", "--format", "{{.State.Running}}", &name])
        .and_then(|running| require_stopped(&running))
        .and_then(|()| run_tool("docker", &["cp", &from, &to], &[]));
    let out = collect(&results)?;
    if let Some(out) = &out {
        println!("results: {}", shown(out));
    }
    drop(container);
    let ran = outcome(status.code(), killed)?;
    copied?;
    // Status 0 is also what cargo-mutants gives when it found nothing to test.
    let line = if status.code() == Some(0) && lists_no_mutants(&results.join("mutants.out"))? {
        no_mutants(&args.select)?
    } else {
        ran
    };
    println!("{line}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::path::{Path, PathBuf};

    use syn::visit::Visit;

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

    #[cfg(unix)]
    #[test]
    fn results_that_are_a_link_are_removed_and_not_followed() {
        let t = Temp::new("root-link");
        t.write("victim/kept", "x");
        let inner = t.root().join("victim/link");
        std::os::unix::fs::symlink("/etc/hosts", &inner).unwrap();
        let results = t.root().join("results");
        std::fs::create_dir_all(&results).unwrap();
        let out = results.join("mutants.out");
        std::os::unix::fs::symlink(t.root().join("victim"), &out).unwrap();
        let err = collect(&results).unwrap_err();
        assert!(err.contains("not a directory"), "{err}");
        assert!(std::fs::symlink_metadata(&inner).is_ok(), "followed");
        assert!(std::fs::symlink_metadata(&out).is_err(), "left");
    }

    #[cfg(unix)]
    #[test]
    fn copied_results_are_pruned_and_absent_ones_are_none() {
        let t = Temp::new("collect");
        assert_eq!(collect(&t.root()), Ok(None));
        t.write("mutants.out/mutants.json", "[]");
        let link = t.root().join("mutants.out/link");
        std::os::unix::fs::symlink("/etc/hosts", &link).unwrap();
        assert_eq!(collect(&t.root()), Ok(Some(t.root().join("mutants.out"))));
        assert!(std::fs::symlink_metadata(link).is_err());
    }

    #[test]
    fn only_a_container_that_says_it_is_not_running_is_stopped() {
        assert!(require_stopped("false\n").is_ok());
        for state in ["true\n", "", "<no value>"] {
            assert!(require_stopped(state).is_err(), "{state:?}");
        }
    }

    #[cfg(unix)]
    #[test]
    fn a_command_past_its_deadline_is_given_up() {
        let start = Instant::now();
        let result = output_within(Command::new("sleep").arg("5"), Duration::from_millis(100));
        assert!(result.unwrap_err().contains("did not finish"));
        assert!(start.elapsed() < Duration::from_secs(4));
    }

    #[cfg(unix)]
    #[test]
    fn a_command_within_its_deadline_gives_its_output_or_its_failure() {
        let limit = Duration::from_secs(30);
        assert_eq!(
            output_within(Command::new("echo").arg("false"), limit),
            Ok("false\n".to_string())
        );
        assert!(output_within(&mut Command::new("false"), limit).is_err());
    }

    #[test]
    fn bare_metal_modules_are_excluded() {
        // The list comes from `hw` itself, so a new architecture cannot be left out.
        let lib = include_str!("../../crates/hw/src/lib.rs");
        let mut lines = lib.lines();
        let mut modules = Vec::new();
        while let Some(line) = lines.next() {
            if line.starts_with("#[cfg(all(target_os = \"none\"") {
                let item = lines.find(|l| l.starts_with("pub mod ")).unwrap();
                modules.push(&item["pub mod ".len()..item.len() - 1]);
            }
        }
        assert_eq!(modules.len(), 3, "{modules:?}");
        for m in modules {
            for glob in [
                format!("--exclude 'crates/hw/src/{m}.rs'"),
                format!("--exclude 'crates/hw/src/{m}/**'"),
            ] {
                assert!(SCRIPT.contains(&glob), "{glob}");
            }
            assert!(NOT_MEASURED.contains(m), "{m}");
        }
    }

    /// Records into `kani` and `test` which of the two the predicate of a `cfg` names.
    fn cfg_names(
        meta: &syn::meta::ParseNestedMeta<'_>,
        kani: &mut bool,
        test: &mut bool,
    ) -> syn::Result<()> {
        *kani |= meta.path.is_ident("kani");
        *test |= meta.path.is_ident("test");
        if meta.input.peek(syn::token::Paren) {
            meta.parse_nested_meta(|inner| cfg_names(&inner, kani, test))?;
        } else if meta.input.peek(syn::Token![=]) {
            meta.value()?.parse::<syn::LitStr>()?;
        }
        Ok(())
    }

    /// Whether `attr` is a `cfg` that names `kani` and not `test`, which the test build does not.
    fn is_kani_cfg(attr: &syn::Attribute) -> bool {
        if !attr.path().is_ident("cfg") {
            return false;
        }
        let (mut kani, mut test) = (false, false);
        // A predicate this cannot read, such as `cfg(true)`, names neither.
        let _ = attr.parse_nested_meta(|meta| cfg_names(&meta, &mut kani, &mut test));
        kani && !test
    }

    #[derive(Default)]
    struct KaniItems {
        modules: Vec<String>,
        refused: bool,
    }

    impl<'ast> Visit<'ast> for KaniItems {
        fn visit_item(&mut self, item: &'ast syn::Item) {
            match item {
                syn::Item::Mod(module) if module.content.is_none() => {
                    if module.attrs.iter().any(is_kani_cfg) {
                        self.modules.push(module.ident.to_string());
                    }
                }
                // These hold no code to mutate.
                syn::Item::Enum(_)
                | syn::Item::ExternCrate(_)
                | syn::Item::Struct(_)
                | syn::Item::Type(_)
                | syn::Item::Union(_)
                | syn::Item::Use(_) => {}
                _ => syn::visit::visit_item(self, item),
            }
        }

        // Reached for every `cfg` that is not on one of the items above.
        fn visit_attribute(&mut self, attr: &'ast syn::Attribute) {
            self.refused |= is_kani_cfg(attr);
        }
    }

    /// The names of the file modules `source` declares under a `cfg` for Kani alone, or an error
    /// if such a `cfg` is on code that `SCRIPT` cannot exclude.
    fn kani_items(source: &str) -> Result<Vec<String>, String> {
        let file = syn::parse_file(source).map_err(|e| e.to_string())?;
        let mut items = KaniItems::default();
        items.visit_file(&file);
        if items.refused {
            return Err("only a whole-file `cfg(kani)` module can be excluded".to_string());
        }
        Ok(items.modules)
    }

    /// The files and directories, from the repository root, of the modules declared under
    /// a `cfg` for Kani alone in the `.rs` files below `dir`.
    fn kani_modules(root: &Path, dir: &Path, found: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                kani_modules(root, &path, found);
                continue;
            }
            if path.extension().is_none_or(|e| e != "rs") {
                continue;
            }
            let text = std::fs::read_to_string(&path).unwrap();
            for name in kani_items(&text).unwrap_or_else(|e| panic!("{path:?}: {e}")) {
                let stem = path.file_stem().unwrap().to_str().unwrap();
                let parent = if ["mod", "lib", "main"].contains(&stem) {
                    path.parent().unwrap().to_path_buf()
                } else {
                    path.with_extension("")
                };
                let module = parent.strip_prefix(root).unwrap().join(name);
                found.push(module.to_str().unwrap().replace('\\', "/"));
            }
        }
    }

    #[test]
    fn a_kani_function_is_refused() {
        assert!(kani_items("#[cfg(kani)]\nfn proof() {}").is_err());
    }

    #[test]
    fn a_kani_impl_is_refused() {
        assert!(kani_items("#[cfg(kani)]\nimpl S { fn f() {} }").is_err());
    }

    #[test]
    fn a_kani_method_is_refused() {
        assert!(kani_items("impl S {\n#[cfg(kani)]\nfn f() {}\n}").is_err());
    }

    #[test]
    fn an_inline_kani_module_is_refused() {
        assert!(kani_items("#[cfg(kani)]\nmod proofs { }").is_err());
    }

    #[test]
    fn a_cfg_any_that_names_kani_is_matched() {
        let source = "#[cfg(any(kani, feature = \"x\"))]\nmod proofs;";
        assert_eq!(kani_items(source), Ok(vec!["proofs".to_string()]));
    }

    #[test]
    fn what_the_test_build_compiles_passes() {
        let source = "#[cfg(any(test, kani))]\nfn helper() {}";
        assert_eq!(kani_items(source), Ok(Vec::new()));
    }

    #[test]
    fn a_kani_item_without_mutants_passes() {
        let source = "#[cfg(kani)]\nuse a::b;\n#[cfg(kani)]\nstruct S;";
        assert_eq!(kani_items(source), Ok(Vec::new()));
    }

    #[test]
    fn kani_modules_are_excluded() {
        // nextest never compiles them, so their mutants could only read as missed.
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
        let mut modules = Vec::new();
        kani_modules(root, &root.join("crates"), &mut modules);
        kani_modules(root, &root.join("xtask/src"), &mut modules);
        assert_ne!(modules, Vec::<String>::new());
        for m in modules {
            for glob in [format!("--exclude '{m}.rs'"), format!("--exclude '{m}/**'")] {
                assert!(SCRIPT.contains(&glob), "{glob}");
            }
        }
        assert!(NOT_MEASURED.contains("Kani harnesses"), "{NOT_MEASURED}");
        let err = no_mutants(&Select::File("a".into())).unwrap_err();
        assert!(err.contains("Kani harnesses"), "{err}");
    }

    /// A directory holding a file, with no permissions, as mutated code can leave one.
    #[cfg(unix)]
    fn locked(t: &Temp, name: &str) -> PathBuf {
        use std::os::unix::fs::PermissionsExt;
        t.write(&format!("{name}/inner"), "x");
        let dir = t.root().join(name);
        std::fs::set_permissions(&dir, std::fs::Permissions::from_mode(0o000)).unwrap();
        dir
    }

    #[cfg(unix)]
    #[test]
    fn an_unreadable_directory_does_not_stop_the_pruning() {
        let t = Temp::new("locked");
        locked(&t, "out/a-locked");
        std::fs::create_dir_all(t.root().join("out/z")).unwrap();
        let link = t.root().join("out/z/link");
        std::os::unix::fs::symlink("/etc/hosts", &link).unwrap();
        prune_links(&t.root().join("out")).unwrap();
        assert!(std::fs::symlink_metadata(link).is_err());
    }

    #[cfg(unix)]
    #[test]
    fn old_results_with_an_unreadable_directory_are_removed() {
        let t = Temp::new("locked-old");
        locked(&t, "target/mutants/mutants.out/locked");
        let dir = results_dir(&t.root()).unwrap();
        assert!(!dir.join("mutants.out").exists());
    }

    #[test]
    fn a_mutant_list_past_the_limit_is_an_error() {
        let t = Temp::new("huge");
        t.write("mutants.json", "[]");
        std::fs::File::options()
            .write(true)
            .open(t.root().join("mutants.json"))
            .unwrap()
            .set_len(64 * 1024 * 1024 + 1)
            .unwrap();
        let err = lists_no_mutants(&t.root()).unwrap_err();
        assert!(err.contains("limit"), "{err}");
    }

    #[test]
    fn an_empty_or_absent_mutant_list_has_no_mutants() {
        let t = Temp::new("listed");
        assert_eq!(lists_no_mutants(&t.root()), Ok(true));
        t.write("mutants.json", "[]\n");
        assert_eq!(lists_no_mutants(&t.root()), Ok(true));
        t.write("mutants.json", "[{\"file\": \"a.rs\"}]");
        assert_eq!(lists_no_mutants(&t.root()), Ok(false));
        t.write("mutants.json", "[");
        assert!(lists_no_mutants(&t.root()).is_err());
    }

    #[test]
    fn a_file_glob_without_mutants_fails_and_a_diff_without_mutants_says_so() {
        let err = no_mutants(&Select::File("a/*.rs".into())).unwrap_err();
        assert!(
            err.contains("no mutants") && err.contains("a/*.rs"),
            "{err}"
        );
        assert!(err.contains("not measured"), "{err}");
        let line = no_mutants(&Select::Diff("main".into())).unwrap();
        assert!(
            line.contains("no mutants") && !line.contains("missed"),
            "{line}"
        );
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
