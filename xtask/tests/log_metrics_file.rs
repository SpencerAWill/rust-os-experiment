#![forbid(unsafe_code)]
//! 042-R2: `xtask log metrics ...` edits the chunk's `metrics.toml`, not `log.toml`, and writes
//! nothing when the file is missing or is a symlink.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};

const LOG: &str = "title = \"001 log: t\"\nstatus = \"Living (2026-12-18)\"\n\n[[entry]]\ntime = \"2026-12-18\"\ntag = \"done\"\ntext = \"first\"\n";
const METRICS: &str = include_str!("../fixtures/metrics-template.txt");

/// A git repository in a fresh temporary directory with `docs/chunks/001-t/log.toml`; git's
/// repository variables are cleared (xtask-11).
fn repo(name: &str) -> (PathBuf, PathBuf) {
    let dir =
        std::env::temp_dir().join(format!("xtask-metrics-file-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join("docs/chunks/001-t");
    std::fs::create_dir_all(&folder).expect("create the chunk folder");
    std::fs::write(folder.join("log.toml"), LOG).expect("write the log");
    let init = clean(Command::new("git"))
        .current_dir(&dir)
        .args(["init", "-q"])
        .status()
        .expect("git init");
    assert!(init.success());
    (dir, folder)
}

fn clean(mut cmd: Command) -> Command {
    let mut list = Command::new("git");
    list.args(["rev-parse", "--local-env-vars"]);
    for var in std::env::vars()
        .map(|(k, _)| k)
        .filter(|k| k.starts_with("GIT_"))
    {
        list.env_remove(var);
    }
    let out = list.output().expect("run git");
    for var in String::from_utf8_lossy(&out.stdout).lines() {
        cmd.env_remove(var);
    }
    cmd
}

fn xtask(dir: &Path, args: &[&str]) -> Output {
    clean(Command::new(env!("CARGO_BIN_EXE_xtask")))
        .current_dir(dir)
        .args(args)
        .output()
        .expect("run xtask")
}

#[test]
fn set_and_add_edit_metrics_toml_and_leave_the_log_alone() {
    let (dir, folder) = repo("edit");
    std::fs::write(folder.join("metrics.toml"), METRICS).expect("write");
    let out = xtask(
        &dir,
        &[
            "log",
            "metrics",
            "set",
            "rounds.code",
            "3",
            "--chunk",
            "001",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert!(String::from_utf8_lossy(&out.stdout).contains("metrics.toml"));
    let out = xtask(
        &dir,
        &[
            "log",
            "metrics",
            "add",
            "rounds.code",
            "2",
            "--chunk",
            "001",
        ],
    );
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(folder.join("metrics.toml")).expect("read");
    assert_eq!(text, METRICS.replacen("code = 0\n", "code = 5\n", 1));
    assert_eq!(
        std::fs::read_to_string(folder.join("log.toml")).expect("read"),
        LOG
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_missing_metrics_file_fails_and_nothing_is_written() {
    let (dir, folder) = repo("missing");
    let out = xtask(
        &dir,
        &[
            "log",
            "metrics",
            "set",
            "rounds.code",
            "3",
            "--chunk",
            "001",
        ],
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("metrics.toml"));
    assert!(!folder.join("metrics.toml").exists());
    assert_eq!(
        std::fs::read_to_string(folder.join("log.toml")).expect("read"),
        LOG
    );
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
#[cfg(unix)]
fn a_symlinked_metrics_file_fails_and_its_target_is_unchanged() {
    let (dir, folder) = repo("link");
    let target = dir.join("other.toml");
    std::fs::write(&target, METRICS).expect("write");
    std::os::unix::fs::symlink(&target, folder.join("metrics.toml")).expect("symlink");
    let out = xtask(
        &dir,
        &[
            "log",
            "metrics",
            "set",
            "rounds.code",
            "3",
            "--chunk",
            "001",
        ],
    );
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("symlink"));
    assert_eq!(std::fs::read_to_string(&target).expect("read"), METRICS);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_log_entry_goes_to_log_md_and_not_to_metrics_toml() {
    let (dir, folder) = repo("entry");
    std::fs::write(folder.join("metrics.toml"), METRICS).expect("write");
    let out = xtask(&dir, &["log", "done", "second", "--chunk", "001"]);
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let log = std::fs::read_to_string(folder.join("log.toml")).expect("read");
    assert!(
        log.starts_with(LOG) && log.ends_with("text = \"second\"\n"),
        "{log}"
    );
    assert_eq!(
        std::fs::read_to_string(folder.join("metrics.toml")).expect("read"),
        METRICS
    );
    let _ = std::fs::remove_dir_all(&dir);
}
