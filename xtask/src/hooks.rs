//! `install-hooks`: copies the `commit-msg` hook into the repository's hooks directory
//! (spec 048 §4.4).

use std::io::Write;
use std::path::{Path, PathBuf};

use crate::chunk_status::escape;
use crate::metrics;

const SCRIPT: &str = include_str!("../hooks/commit-msg.sh");

/// The line that says a hook is ours, so that it may be replaced.
const MARKER: &str = "# xtask-commit-msg-hook";

/// Runs git in `root`: the exit status, and standard output without its last line ending.
fn git(root: &Path, env: &[(&str, &str)], args: &[&str]) -> Result<(Option<i32>, String), String> {
    let line = format!("git {}", args.join(" "));
    let args: Vec<String> = args.iter().map(ToString::to_string).collect();
    let out = metrics::git_command(root, &args)
        .envs(env.iter().copied())
        .output()
        .map_err(|e| format!("cannot run git: {e}"))?;
    let code = out.status.code();
    // `git config --get` exits 1 for a key that is not set.
    if !matches!(code, Some(0 | 1)) {
        return Err(format!(
            "`{line}` failed: {}",
            escape(String::from_utf8_lossy(&out.stderr).trim())
        ));
    }
    let text = String::from_utf8(out.stdout).map_err(|e| format!("output of `{line}`: {e}"))?;
    let text = text.strip_suffix('\n').unwrap_or(&text);
    Ok((code, text.strip_suffix('\r').unwrap_or(text).to_string()))
}

pub(crate) fn shown(path: &Path) -> String {
    escape(&path.display().to_string())
}

/// The value of `core.hooksPath`, when it is set.
pub(crate) fn hooks_path(root: &Path, env: &[(&str, &str)]) -> Result<Option<String>, String> {
    let (set, value) = git(root, env, &["config", "--get", "core.hooksPath"])?;
    Ok((set == Some(0)).then_some(value))
}

/// Where the `commit-msg` hook goes: `hooks/` of the repository's common git directory.
pub(crate) fn hook_target(root: &Path, env: &[(&str, &str)]) -> Result<PathBuf, String> {
    let (code, common) = git(root, env, &["rev-parse", "--git-common-dir"])?;
    if code != Some(0) || common.is_empty() {
        return Err("cannot find the git directory".to_string());
    }
    Ok(root.join(common).join("hooks").join("commit-msg"))
}

/// Whether the file at `path` holds our marker line.
pub(crate) fn is_ours(path: &Path) -> Result<bool, String> {
    Ok(std::fs::read(path)
        .map_err(|e| format!("cannot read {}: {e}", shown(path)))?
        .split(|&b| b == b'\n')
        .any(|line| line == MARKER.as_bytes()))
}

/// What is at `path`, not following a symlink, which is refused (xtask-18).
fn inspect(path: &Path) -> Result<Option<std::fs::Metadata>, String> {
    match std::fs::symlink_metadata(path) {
        Ok(meta) if meta.is_symlink() => Err(format!(
            "{} is a symlink: nothing was installed",
            shown(path)
        )),
        Ok(meta) => Ok(Some(meta)),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("cannot inspect {}: {e}", shown(path))),
    }
}

/// Writes the script to a new file beside `target` and renames it over `target`, so a symlink
/// put there after the checks is replaced, not followed.
fn write_hook(target: &Path) -> std::io::Result<()> {
    let temp = target.with_extension(format!("tmp-{}", std::process::id()));
    let mut file = std::fs::File::create_new(&temp)?;
    let written = file.write_all(SCRIPT.as_bytes()).and_then(|()| {
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            file.set_permissions(std::fs::Permissions::from_mode(0o755))?;
        }
        drop(file);
        std::fs::rename(&temp, target)
    });
    if written.is_err() {
        let _ = std::fs::remove_file(&temp);
    }
    written
}

/// Installs the hook in the repository at `root`, with `env` added to each git call. Returns
/// what to tell the user.
fn install(root: &Path, env: &[(&str, &str)]) -> Result<String, String> {
    if let Some(value) = hooks_path(root, env)? {
        return Err(format!(
            "core.hooksPath is set to \"{}\", so git would not run a hook installed here: unset \
             it first; nothing was installed",
            escape(&value)
        ));
    }
    let target = hook_target(root, env)?;
    let hooks = target.parent().ok_or("the hook path has no directory")?;
    inspect(hooks)?;
    let replaced = match inspect(&target)? {
        None => false,
        Some(meta) => {
            let ours = meta.is_file() && is_ours(&target)?;
            if !ours {
                return Err(format!(
                    "another hook is already at {}: nothing was installed",
                    shown(&target)
                ));
            }
            true
        }
    };
    std::fs::create_dir_all(hooks).map_err(|e| format!("cannot make {}: {e}", shown(hooks)))?;
    write_hook(&target).map_err(|e| format!("cannot write {}: {e}", shown(&target)))?;
    Ok(if replaced {
        format!(
            "replaced {} (an earlier copy of this hook; any edits to it are gone)",
            shown(&target)
        )
    } else {
        format!("installed {}", shown(&target))
    })
}

pub(crate) fn run() -> Result<(), String> {
    println!("{}", install(&metrics::repository_root()?, &[])?);
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::process::{Command, Output};

    use super::*;

    /// Keeps the developer's own git configuration (a `core.hooksPath`, signing) out.
    const ISOLATED: [(&str, &str); 2] = [
        ("GIT_CONFIG_GLOBAL", "/dev/null"),
        ("GIT_CONFIG_NOSYSTEM", "1"),
    ];

    struct Repo(PathBuf);

    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    impl Repo {
        fn new(name: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("xtask-hooks-{}-{name}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("repo")).unwrap();
            let repo = Repo(dir);
            repo.ok(&["init", "-q"]);
            repo
        }

        fn root(&self) -> PathBuf {
            self.0.join("repo")
        }

        fn hooks(&self) -> PathBuf {
            self.root().join(".git/hooks")
        }

        fn hook(&self) -> PathBuf {
            self.hooks().join("commit-msg")
        }

        /// git in the repository, without the caller's repository variables (xtask-11).
        fn git(&self, args: &[&str]) -> Command {
            let args: Vec<String> = args.iter().map(ToString::to_string).collect();
            let mut cmd = crate::metrics::git_command(&self.root(), &args);
            cmd.envs(ISOLATED);
            cmd
        }

        fn ok(&self, args: &[&str]) {
            let out = self.git(args).output().unwrap();
            assert!(out.status.success(), "{args:?}: {out:?}");
        }

        fn install(&self) -> Result<String, String> {
            install(&self.root(), &ISOLATED)
        }

        fn entries(&self) -> Vec<String> {
            let mut names: Vec<String> = std::fs::read_dir(self.hooks())
                .unwrap()
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            names
        }
    }

    #[test]
    fn installs_commit_msg_and_nothing_else() {
        let repo = Repo::new("plain");
        let before = repo.entries();
        let config = std::fs::read(repo.root().join(".git/config")).unwrap();
        let said = repo.install().unwrap();
        assert!(said.starts_with("installed "), "{said}");
        let mut expected = before;
        expected.push("commit-msg".to_string());
        expected.sort();
        assert_eq!(repo.entries(), expected);
        assert_eq!(std::fs::read_to_string(repo.hook()).unwrap(), SCRIPT);
        assert_eq!(
            std::fs::read(repo.root().join(".git/config")).unwrap(),
            config
        );
    }

    #[test]
    fn a_missing_hooks_directory_is_made() {
        let repo = Repo::new("no-hooks-dir");
        std::fs::remove_dir_all(repo.hooks()).unwrap();
        repo.install().unwrap();
        assert_eq!(repo.entries(), ["commit-msg"]);
    }

    #[test]
    fn a_linked_worktree_installs_into_the_common_directory() {
        let repo = Repo::new("worktree");
        repo.ok(&[
            "-c",
            "user.name=t",
            "-c",
            "user.email=t@example.com",
            "commit",
            "-q",
            "--allow-empty",
            "-m",
            "first",
        ]);
        repo.ok(&["worktree", "add", "-q", "../linked"]);
        install(&repo.0.join("linked"), &ISOLATED).unwrap();
        assert_eq!(std::fs::read_to_string(repo.hook()).unwrap(), SCRIPT);
    }

    fn refuses_hooks_path(name: &str, value: &str) {
        let repo = Repo::new(name);
        repo.ok(&["config", "core.hooksPath", value]);
        let before = repo.entries();
        let err = repo.install().unwrap_err();
        assert!(err.contains("core.hooksPath"), "{err}");
        assert_eq!(repo.entries(), before);
        assert!(!repo.root().join(".husky").exists());
    }

    #[test]
    fn a_set_hooks_path_is_refused() {
        refuses_hooks_path("hooks-path", ".husky");
    }

    #[test]
    fn an_empty_hooks_path_is_refused() {
        refuses_hooks_path("hooks-path-empty", "");
    }

    #[test]
    fn a_foreign_hook_is_refused_and_kept() {
        let repo = Repo::new("foreign");
        // It names the marker without having it as a line.
        let theirs = format!("#!/bin/sh\necho '{MARKER}'\n");
        std::fs::write(repo.hook(), &theirs).unwrap();
        let err = repo.install().unwrap_err();
        assert!(err.contains("another hook"), "{err}");
        assert_eq!(std::fs::read_to_string(repo.hook()).unwrap(), theirs);
    }

    #[test]
    fn a_marked_hook_is_replaced_and_the_command_says_so() {
        let repo = Repo::new("marked");
        std::fs::write(repo.hook(), format!("#!/bin/sh\n{MARKER}\necho edited\n")).unwrap();
        let said = repo.install().unwrap();
        assert!(said.starts_with("replaced "), "{said}");
        assert_eq!(std::fs::read_to_string(repo.hook()).unwrap(), SCRIPT);
    }

    #[test]
    fn the_marker_is_a_line_of_the_script() {
        assert!(SCRIPT.lines().any(|l| l == MARKER));
    }

    #[cfg(unix)]
    mod unix {
        use std::os::unix::fs::{PermissionsExt, symlink};

        use super::*;

        fn mode(path: &Path) -> u32 {
            std::fs::metadata(path).unwrap().permissions().mode() & 0o777
        }

        fn set_mode(path: &Path, mode: u32) {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        }

        #[test]
        fn the_hook_is_executable() {
            let repo = Repo::new("mode");
            repo.install().unwrap();
            assert_eq!(mode(&repo.hook()), 0o755);
        }

        #[test]
        fn a_replaced_hook_becomes_executable() {
            let repo = Repo::new("mode-replaced");
            std::fs::write(repo.hook(), format!("{MARKER}\n")).unwrap();
            set_mode(&repo.hook(), 0o600);
            repo.install().unwrap();
            assert_eq!(mode(&repo.hook()), 0o755);
        }

        fn refuses_symlinked_target(name: &str, contents: Option<&str>) {
            let repo = Repo::new(name);
            let target = repo.0.join("elsewhere");
            if let Some(contents) = contents {
                std::fs::write(&target, contents).unwrap();
            }
            symlink(&target, repo.hook()).unwrap();
            let err = repo.install().unwrap_err();
            assert!(err.contains("symlink"), "{err}");
            assert_eq!(std::fs::read_link(repo.hook()).unwrap(), target);
            assert_eq!(std::fs::read_to_string(&target).ok().as_deref(), contents);
        }

        #[test]
        fn a_symlink_to_a_marked_hook_is_refused() {
            let marked = format!("{MARKER}\n");
            refuses_symlinked_target("link-marked", Some(&marked));
        }

        #[test]
        fn a_dangling_symlink_is_refused() {
            refuses_symlinked_target("link-dangling", None);
        }

        #[test]
        fn a_symlinked_hooks_directory_is_refused() {
            let repo = Repo::new("link-dir");
            let elsewhere = repo.0.join("elsewhere");
            std::fs::create_dir(&elsewhere).unwrap();
            std::fs::remove_dir_all(repo.hooks()).unwrap();
            symlink(&elsewhere, repo.hooks()).unwrap();
            let err = repo.install().unwrap_err();
            assert!(err.contains("symlink"), "{err}");
            assert_eq!(std::fs::read_dir(&elsewhere).unwrap().count(), 0);
        }

        /// Installs the hook, and puts a `cargo` that records its arguments, one a line, and
        /// exits with `$STUB_STATUS` in a directory of its own. Returns that directory.
        fn stubbed(repo: &Repo) -> PathBuf {
            repo.install().unwrap();
            let bin = repo.0.join("bin");
            std::fs::create_dir(&bin).unwrap();
            let stub = bin.join("cargo");
            std::fs::write(
                &stub,
                "#!/bin/sh\nprintf '%s\\n' \"$@\" > \"$STUB_ARGS\"\nexit \"$STUB_STATUS\"\n",
            )
            .unwrap();
            set_mode(&stub, 0o755);
            bin
        }

        fn with_stub(cmd: &mut Command, repo: &Repo, bin: &Path, status: &str) -> Output {
            let path = std::env::var_os("PATH").unwrap();
            let dirs = std::iter::once(bin.to_path_buf()).chain(std::env::split_paths(&path));
            cmd.env("PATH", std::env::join_paths(dirs).unwrap())
                .env("STUB_ARGS", repo.0.join("args"))
                .env("STUB_STATUS", status)
                .output()
                .unwrap()
        }

        fn recorded(repo: &Repo) -> Vec<String> {
            std::fs::read_to_string(repo.0.join("args"))
                .unwrap()
                .lines()
                .map(str::to_string)
                .collect()
        }

        fn commit(repo: &Repo, status: &str) -> Output {
            let bin = stubbed(repo);
            let mut cmd = repo.git(&[
                "-c",
                "user.name=t",
                "-c",
                "user.email=t@example.com",
                "commit",
                "--allow-empty",
                "-m",
                "update stuff",
            ]);
            with_stub(&mut cmd, repo, &bin, status)
        }

        #[test]
        fn git_commit_runs_the_check_on_the_absolute_message_file() {
            let repo = Repo::new("commit");
            let out = commit(&repo, "0");
            assert!(out.status.success(), "{out:?}");
            let args = recorded(&repo);
            assert_eq!(args[..3], ["xtask", "check-commits", "--message-file"]);
            assert_eq!(args.len(), 4, "{args:?}");
            let file = Path::new(&args[3]);
            assert!(file.is_absolute(), "{args:?}");
            assert_eq!(std::fs::read_to_string(file).unwrap(), "update stuff\n");
        }

        #[test]
        fn a_failing_check_stops_the_commit() {
            let repo = Repo::new("commit-fails");
            let out = commit(&repo, "1");
            assert!(!out.status.success(), "{out:?}");
            let head = repo
                .git(&["rev-parse", "--verify", "HEAD"])
                .output()
                .unwrap();
            assert!(!head.status.success(), "a commit was made");
        }

        /// Runs the installed script itself from the repository, as `git` would with `arg`.
        fn script(name: &str, arg: &str, status: &str) -> (Repo, Output) {
            let repo = Repo::new(name);
            let bin = stubbed(&repo);
            let mut cmd = Command::new(repo.hook());
            cmd.arg(arg).current_dir(repo.root());
            let out = with_stub(&mut cmd, &repo, &bin, status);
            (repo, out)
        }

        #[test]
        fn the_script_passes_the_exit_status_through() {
            let (_repo, out) = script("status", "MSG", "7");
            assert_eq!(out.status.code(), Some(7), "{out:?}");
        }

        #[test]
        fn a_relative_path_with_a_space_is_made_absolute() {
            let (repo, _) = script("relative", "a b", "0");
            let got = PathBuf::from(&recorded(&repo)[3]);
            assert_eq!(got, std::fs::canonicalize(repo.root()).unwrap().join("a b"));
        }

        #[test]
        fn an_absolute_path_is_kept() {
            let (repo, _) = script("absolute", "/x/MSG", "0");
            assert_eq!(recorded(&repo)[3], "/x/MSG");
        }

        #[test]
        fn a_drive_letter_path_is_kept() {
            let (repo, _) = script("drive", "C:/x/MSG", "0");
            assert_eq!(recorded(&repo)[3], "C:/x/MSG");
        }
    }
}
