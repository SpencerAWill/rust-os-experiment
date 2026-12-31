//! Helpers for running cargo and external tool commands.

use std::path::Path;
use std::process::{Command, Stdio};

/// Runs `program` with `args` and extra environment variables, streaming its output.
///
/// Returns `Err` with the failing command line if the process cannot be started
/// or exits unsuccessfully.
pub(crate) fn run(program: &str, args: &[&str], env: &[(&str, &str)]) -> Result<(), String> {
    run_with(&mut command(None, program, args, env, &[]))
}

/// As `run`, for a command that is already built (see `command`): prints it, with its directory
/// when it has one, and starts it.
pub(crate) fn run_with(command: &mut Command) -> Result<(), String> {
    let mut line = format!("{} ", command.get_program().to_string_lossy());
    let args: Vec<_> = command.get_args().map(|a| a.to_string_lossy()).collect();
    line.push_str(&args.join(" "));
    match command.get_current_dir() {
        Some(dir) => println!("$ (in {}) {line}", dir.display()),
        None => println!("$ {line}"),
    }
    let status = command
        .status()
        .map_err(|e| format!("failed to start `{line}`: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("command failed ({status}): {line}"))
    }
}

/// A `Command` for `run_with`: `program` with `args`, in `dir` when one is given, with `env` set
/// and the variables named in `remove` taken out of the child's environment. `BOOT_SCENARIO` is
/// removed first, so a value in the maintainer's shell neither fails `ci` nor changes which
/// scenario it lints (spec 045 R5); an explicit entry of `env` still applies, also over a name in
/// `remove`.
pub(crate) fn command(
    dir: Option<&Path>,
    program: &str,
    args: &[&str],
    env: &[(&str, &str)],
    remove: &[&str],
) -> Command {
    let mut command = Command::new(program);
    command.args(args).env_remove("BOOT_SCENARIO");
    for name in remove {
        command.env_remove(name);
    }
    command.envs(env.iter().copied());
    if let Some(dir) = dir {
        command.current_dir(dir);
    }
    command
}

/// Checks that `binary` is installed, returning `install_hint` if it is not.
pub(crate) fn require_tool(binary: &str, install_hint: &str) -> Result<(), String> {
    let found = Command::new(binary)
        .arg("--version")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .is_ok_and(|s| s.success());
    if found {
        Ok(())
    } else {
        Err(format!("{binary} missing: run '{install_hint}'"))
    }
}

#[cfg(test)]
mod tests {
    use std::ffi::OsStr;
    use std::path::Path;

    #[test]
    fn a_command_that_exits_non_zero_is_an_error() {
        let mut command = super::command(None, "git", &["--no-such-flag"], &[], &[]);
        let err = super::run_with(&mut command).unwrap_err();
        assert!(err.starts_with("command failed"), "{err}");
        let err = super::run("git", &["--no-such-flag"], &[]).unwrap_err();
        assert!(err.ends_with("git --no-such-flag"), "{err}");
    }

    #[test]
    fn a_command_that_exits_zero_is_ok() {
        let mut command = super::command(None, "git", &["--version"], &[], &[]);
        assert_eq!(super::run_with(&mut command), Ok(()));
        assert_eq!(super::run("git", &["--version"], &[]), Ok(()));
    }

    #[test]
    fn a_tool_that_does_not_exist_is_missing() {
        let err = super::require_tool("xtask-no-such-tool", "install it").unwrap_err();
        assert_eq!(err, "xtask-no-such-tool missing: run 'install it'");
    }

    #[test]
    fn a_child_never_inherits_boot_scenario() {
        // Mutation: the `env_remove` dropped, so a value in the maintainer's shell reaches the
        // `ci` steps (spec 045 R5). `get_envs` reports a removed variable as `(key, None)`.
        let command = super::command(None, "cargo", &["build"], &[], &[]);
        let got: Vec<_> = command
            .get_envs()
            .filter(|(k, _)| *k == OsStr::new("BOOT_SCENARIO"))
            .collect();
        assert_eq!(got, [(OsStr::new("BOOT_SCENARIO"), None)]);
    }

    #[test]
    fn the_command_keeps_its_arguments_directory_and_other_variables() {
        let dir = Path::new("/d");
        let command = super::command(Some(dir), "cargo", &["a", "b"], &[("X", "1")], &["Y"]);
        assert_eq!(command.get_program(), "cargo");
        assert_eq!(command.get_args().collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(command.get_current_dir(), Some(dir));
        assert!(command.get_envs().any(|(k, v)| k == "Y" && v.is_none()));
        assert!(
            command
                .get_envs()
                .any(|(k, v)| k == "X" && v == Some(OsStr::new("1")))
        );
    }
}
