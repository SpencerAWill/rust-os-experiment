#![forbid(unsafe_code)]
//! 027-R3: simultaneous `xtask log` processes at one log all land, each once.

use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

const LOG: &str = "title = \"001 log: t\"\nstatus = \"Living (2026-12-18)\"\n\n[[entry]]\ntime = \"2026-12-18\"\ntag = \"done\"\ntext = \"first\"\n";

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
    std::fs::write(folder.join("log.toml"), LOG).expect("write the log");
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

    let text = std::fs::read_to_string(folder.join("log.toml")).expect("read the log");
    // The file parses as TOML and holds the first entry and each new one once (R2).
    let parsed: toml::Table = text.parse().expect("the log is TOML");
    let entries = parsed["entry"].as_array().expect("entries");
    assert_eq!(entries.len(), 9, "{text}");
    for n in 0..8 {
        let needle = format!("text = \"entry number {n}\"\n");
        assert_eq!(text.matches(&needle).count(), 1, "entry {n} in:\n{text}");
    }
    assert!(text.starts_with("title = \"001 log: t\"\nstatus = \"Living (2026-12-18)\"\n"));
    let _ = std::fs::remove_dir_all(&dir);
}

/// 027-R3, deterministic: while another process holds the lock on `log.toml`, `xtask log` waits and
/// writes nothing; once the lock is released it writes its entry.
#[test]
fn a_held_lock_blocks_the_writer_until_it_is_released() {
    let dir = std::env::temp_dir().join(format!("xtask-log-held-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    let folder = dir.join("docs/chunks/001-t");
    std::fs::create_dir_all(&folder).expect("create the chunk folder");
    let path = folder.join("log.toml");
    std::fs::write(&path, LOG).expect("write the log");
    assert!(
        git(&dir, &["init", "-q"])
            .status()
            .expect("git init")
            .success()
    );

    let held = std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(&path)
        .expect("open the log");
    held.lock().expect("take the lock");

    let list = git(&dir, &["rev-parse", "--local-env-vars"])
        .output()
        .expect("git");
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_xtask"));
    cmd.current_dir(&dir)
        .args(["log", "done", "waited for the lock", "--chunk", "001"])
        .stdout(Stdio::null())
        .stderr(Stdio::piped());
    for var in String::from_utf8_lossy(&list.stdout).lines() {
        cmd.env_remove(var);
    }
    let mut child = cmd.spawn().expect("spawn xtask log");

    std::thread::sleep(Duration::from_millis(1000));
    let early = child.try_wait().expect("poll the child");
    let during = std::fs::read_to_string(&path).expect("read the log");
    if early.is_some() || during != LOG {
        // Do not leave a stray lock holder or child behind.
        let _ = child.kill();
    }
    assert!(
        early.is_none(),
        "the child finished ({early:?}) while the lock was held"
    );
    assert_eq!(during, LOG, "the log changed while the lock was held");

    held.unlock().expect("release the lock");
    let out = child.wait_with_output().expect("wait");
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = std::fs::read_to_string(&path).expect("read the log");
    assert_eq!(
        text.matches("text = \"waited for the lock\"\n").count(),
        1,
        "{text}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
