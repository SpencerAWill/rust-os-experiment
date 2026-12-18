#![forbid(unsafe_code)]
//! 027-R3: simultaneous `xtask log` processes at one log all land, each once.

use std::path::Path;
use std::process::{Command, Stdio};

const LOG: &str = "# 001 log: t\n\n- **Status:** Living (2026-12-18)\n\n- 2026-12-18 done first\n\n## Metrics\n\n```toml\n[rounds]\ncode = 0\n```\n";

/// A command that runs git in `dir` without the caller's repository variables (xtask-11): the
/// list is asked of git.
fn git(dir: &Path, args: &[&str]) -> Command {
    let mut list = Command::new("git");
    list.args(["rev-parse", "--local-env-vars"]);
    for var in std::env::vars()
        .map(|(k, _)| k)
        .filter(|k| k.starts_with("GIT_"))
    {
        list.env_remove(var);
    }
    let out = list.output().expect("run git");
    let mut cmd = Command::new("git");
    cmd.current_dir(dir).args(args);
    for var in String::from_utf8_lossy(&out.stdout).lines() {
        cmd.env_remove(var);
    }
    cmd
}

#[test]
fn eight_processes_append_eight_entries() {
    let dir = std::env::temp_dir().join(format!("xtask-log-concurrent-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join("docs/chunks/001-t");
    std::fs::create_dir_all(&folder).expect("create the chunk folder");
    std::fs::write(folder.join("log.md"), LOG).expect("write the log");
    let init = git(&dir, &["init", "-q"]).status().expect("git init");
    assert!(init.success());

    let list = git(&dir, &["rev-parse", "--local-env-vars"])
        .output()
        .expect("git");
    let vars = String::from_utf8_lossy(&list.stdout).into_owned();
    let children: Vec<_> = (0..8)
        .map(|n| {
            let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
            cmd.current_dir(&dir)
                .args([
                    "log",
                    "done",
                    &format!("entry number {n}"),
                    "--chunk",
                    "001",
                ])
                .stdout(Stdio::null())
                .stderr(Stdio::piped());
            for var in vars.lines() {
                cmd.env_remove(var);
            }
            cmd.spawn().expect("spawn xtask log")
        })
        .collect();
    for child in children {
        let out = child.wait_with_output().expect("wait");
        assert!(
            out.status.success(),
            "{}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    let text = std::fs::read_to_string(folder.join("log.md")).expect("read the log");
    for n in 0..8 {
        let needle = format!(" done entry number {n}\n");
        assert_eq!(text.matches(&needle).count(), 1, "entry {n} in:\n{text}");
    }
    let (before, after) = text.split_once("## Metrics").expect("heading kept");
    assert_eq!(before.matches(" done entry number ").count(), 8);
    assert!(after.contains("code = 0"));
    assert!(text.starts_with("# 001 log: t\n\n- **Status:**"));
    let _ = std::fs::remove_dir_all(&dir);
}
