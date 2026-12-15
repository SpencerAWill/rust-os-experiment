//! Tests of `cargo xtask deny` (spec 019, R6 and R7) on scratch copies of the workspace.
//!
//! Each test copies only what `cargo deny` reads into `$TMPDIR`, makes one mistake there,
//! regenerates the lock offline and runs the check. The tests are ignored because they need
//! `cargo-deny`; `cargo xtask test --include-ignored` runs them.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use crate::cmd::require_tool;

/// What `cargo deny` reads, relative to the repository root.
const COPIED: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "deny.toml",
    "deny-core.toml",
    "rust-toolchain.toml",
    "crates",
    "xtask",
];

/// Variables removed by name from every cargo command a test starts (xtask-9).
const REMOVED: &[&str] = &[
    "RUSTUP_TOOLCHAIN",
    "RUSTC",
    "RUSTC_WRAPPER",
    "RUSTC_WORKSPACE_WRAPPER",
    "RUSTDOC",
    "RUSTFLAGS",
    "CARGO_ENCODED_RUSTFLAGS",
    "CARGO",
];

fn copy_tree(from: &Path, to: &Path) {
    if from.is_dir() {
        fs::create_dir_all(to).unwrap();
        for entry in fs::read_dir(from).unwrap() {
            let entry = entry.unwrap();
            copy_tree(&entry.path(), &to.join(entry.file_name()));
        }
    } else {
        fs::copy(from, to).unwrap();
    }
}

/// A command run in `dir` with the cleaned environment of xtask-9.
fn cargo(dir: &Path, args: &[&str]) -> Command {
    let mut command = Command::new("cargo");
    command.args(args).current_dir(dir);
    for name in REMOVED {
        command.env_remove(name);
    }
    for (key, _) in std::env::vars_os() {
        let key = key.to_string_lossy().into_owned();
        if key.starts_with("CARGO_BUILD_") || key.starts_with("CARGO_TARGET_") {
            command.env_remove(&key);
        }
    }
    command.env("RUSTUP_AUTO_INSTALL", "0");
    command
}

/// A scratch copy: `base/ws` is the workspace, `base/` also holds anything outside it.
struct Scratch {
    base: PathBuf,
    ws: PathBuf,
}

impl Scratch {
    fn new(name: &str) -> Self {
        require_tool("cargo-deny", "cargo install --locked cargo-deny").unwrap();
        let base = std::env::temp_dir().join(format!("xtask-deny-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&base);
        let ws = base.join("ws");
        fs::create_dir_all(&ws).unwrap();
        let root = crate::repo_root().unwrap();
        for item in COPIED {
            copy_tree(&root.join(item), &ws.join(item));
        }
        Self { base, ws }
    }

    fn write(&self, relative: &str, text: &str) {
        let path = self.ws.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }

    fn edit(&self, relative: &str, from: &str, to: &str) {
        let path = self.ws.join(relative);
        let text = fs::read_to_string(&path).unwrap();
        assert!(text.contains(from), "{relative} has no `{from}`");
        fs::write(path, text.replacen(from, to, 1)).unwrap();
    }

    /// Adds `name` as a member crate with `dependencies` as its `[dependencies]` text.
    fn add_member(&self, name: &str, dependencies: &str) {
        self.edit(
            "Cargo.toml",
            "    \"crates/kernel-image\",\n",
            &format!("    \"crates/kernel-image\",\n    \"crates/{name}\",\n"),
        );
        self.write(
            &format!("crates/{name}/Cargo.toml"),
            &format!(
                "[package]\nname = \"{name}\"\nversion.workspace = true\nedition.workspace = true\n\
                 [dependencies]\n{dependencies}"
            ),
        );
        self.write(&format!("crates/{name}/src/lib.rs"), "");
    }

    /// Brings the lock up to date offline after the mistake (`cargo update --workspace` keeps the
    /// locked versions; `generate-lockfile` re-resolves and refuses the yanked `sha2` in the lock) and checks that this worked.
    fn relock(&self) {
        let out = cargo(&self.ws, &["update", "--offline", "--workspace"])
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "cargo update failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }

    /// `cargo deny --locked [--config deny-core.toml] check bans` in the copy.
    fn deny(&self, core: bool) -> (Output, String) {
        let mut args = vec!["deny", "--locked"];
        if core {
            args.extend(["--config", "deny-core.toml"]);
        }
        args.extend(["check", "bans"]);
        let out = cargo(&self.ws, &args).output().unwrap();
        let stderr = String::from_utf8_lossy(&out.stderr).into_owned();
        // Not a lockfile failure (R6): a stale lock would also exit non-zero.
        assert!(
            !stderr.contains("lock file") && !stderr.contains("lockfile"),
            "cargo deny failed on the lockfile:\n{stderr}"
        );
        (out, stderr)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.base);
    }
}

fn assert_fails_with(result: &(Output, String), needles: &[&str]) {
    let (out, stderr) = result;
    assert!(!out.status.success(), "cargo deny passed:\n{stderr}");
    for needle in needles {
        assert!(stderr.contains(needle), "no `{needle}` in:\n{stderr}");
    }
}

#[test]
#[ignore = "needs cargo-deny; run by `cargo xtask test --include-ignored`"]
fn the_unmodified_copy_passes_both_invocations() {
    let copy = Scratch::new("control");
    copy.relock();
    for core in [false, true] {
        let (out, stderr) = copy.deny(core);
        assert!(out.status.success(), "core={core}:\n{stderr}");
    }
}

#[test]
#[ignore = "needs cargo-deny; run by `cargo xtask test --include-ignored`"]
fn kernel_as_a_dependency_of_another_crate_fails_the_root_file() {
    let copy = Scratch::new("kernel-edge");
    copy.add_member("guest-x", "kernel.workspace = true\n");
    copy.relock();
    assert_fails_with(&copy.deny(false), &["banned", "kernel", "guest-x"]);
}

#[test]
#[ignore = "needs cargo-deny; run by `cargo xtask test --include-ignored`"]
fn hw_as_a_dependency_of_another_crate_fails_the_root_file() {
    let copy = Scratch::new("hw-edge");
    copy.add_member("guest-x", "hw.workspace = true\n");
    copy.relock();
    assert_fails_with(&copy.deny(false), &["banned", "hw", "guest-x"]);
}

#[test]
#[ignore = "needs cargo-deny; run by `cargo xtask test --include-ignored`"]
fn a_member_not_listed_in_the_core_file_fails() {
    let copy = Scratch::new("unlisted-member");
    copy.add_member("guest-x", "");
    copy.relock();
    assert_fails_with(&copy.deny(true), &["not-allowed", "guest-x"]);
}

#[test]
#[ignore = "needs cargo-deny; run by `cargo xtask test --include-ignored`"]
fn an_unlisted_external_crate_of_a_core_crate_fails() {
    let copy = Scratch::new("unlisted-external");
    let outside = copy.base.join("outside-crate");
    fs::create_dir_all(outside.join("src")).unwrap();
    fs::write(
        outside.join("Cargo.toml"),
        "[package]\nname = \"outside-crate\"\nversion = \"0.1.0\"\nedition = \"2024\"\n",
    )
    .unwrap();
    fs::write(outside.join("src/lib.rs"), "").unwrap();
    copy.edit(
        "crates/abi/Cargo.toml",
        "[lints]\nworkspace = true\n",
        "[lints]\nworkspace = true\n\n[dependencies]\noutside-crate = { path = \"../../../outside-crate\" }\n",
    );
    copy.relock();
    assert_fails_with(&copy.deny(true), &["not-allowed", "outside-crate"]);
}
