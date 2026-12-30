//! `zizmor`: run the pinned zizmor over the workflows, and refuse a comment that silences it.
//!
//! zizmor runs offline, with no configuration file and the default persona, and any finding fails.
//! It collects everything (`--collect=all`), because by default it skips files a `.gitignore`
//! matches, while GitHub still runs a tracked one.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::check_workflows::Finding;
use crate::chunk_status::escape;

/// The pinned zizmor version.
pub(crate) const ZIZMOR_PIN: &str = "1.31.1";

/// Where workflows live.
const WORKFLOW_DIR: &str = ".github/workflows";

/// The command that installs the pinned version.
pub(crate) fn install_line() -> String {
    format!("cargo install --locked --version {ZIZMOR_PIN} zizmor")
}

/// Whether the output of `zizmor --version` is the pinned version.
pub(crate) fn is_pinned(version_output: &str) -> bool {
    version_output.trim().strip_prefix("zizmor ") == Some(ZIZMOR_PIN)
}

/// The zizmor arguments for the repository at `root`.
fn args(root: &Path) -> Vec<String> {
    let mut args: Vec<String> = [
        "--offline",
        "--no-config",
        "--strict-collection",
        "--collect=all",
    ]
    .map(String::from)
    .into();
    args.push(root.join(WORKFLOW_DIR).display().to_string());
    args
}

/// A finding for each line of `text` that holds a `zizmor: ignore` comment.
fn ignore_findings(file: &str, text: &str) -> Vec<Finding> {
    text.lines()
        .enumerate()
        .filter(|(_, line)| line.contains("zizmor: ignore"))
        .map(|(index, _)| Finding {
            file: file.to_string(),
            line: index + 1,
            message: "a `zizmor: ignore` comment is not allowed: fix the finding".to_string(),
        })
        .collect()
}

/// Every file under `dir`, recursively.
pub(crate) fn files_under(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let fail = |e: std::io::Error| format!("cannot read {}: {e}", dir.display());
    for entry in std::fs::read_dir(dir).map_err(fail)? {
        let entry = entry.map_err(fail)?;
        if entry.file_type().map_err(fail)?.is_dir() {
            files_under(&entry.path(), out)?;
        } else {
            out.push(entry.path());
        }
    }
    Ok(())
}

/// The ignore comments in every file under the workflow directory of `root`.
fn scan(root: &Path) -> Result<Vec<Finding>, String> {
    let mut files = Vec::new();
    files_under(&root.join(WORKFLOW_DIR), &mut files)?;
    files.sort();
    let mut findings = Vec::new();
    for path in files {
        let bytes = std::fs::read(&path)
            .map_err(|e| format!("cannot read {}: {e}", escape(&path.display().to_string())))?;
        let name = path.strip_prefix(root).unwrap_or(&path);
        findings.extend(ignore_findings(
            &name.display().to_string(),
            &String::from_utf8_lossy(&bytes),
        ));
    }
    Ok(findings)
}

/// Checks that the zizmor on `PATH` is the pinned version, whatever installed it.
fn require_pin() -> Result<(), String> {
    let pinned = Command::new("zizmor")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success() && is_pinned(&String::from_utf8_lossy(&o.stdout)));
    if pinned {
        Ok(())
    } else {
        Err(format!(
            "zizmor {ZIZMOR_PIN} missing: run '{}'",
            install_line()
        ))
    }
}

pub(crate) fn run() -> Result<(), String> {
    let root = crate::metrics::repository_root()?;
    require_pin()?;
    let ignored = scan(&root)?;
    for finding in &ignored {
        println!(
            "{}:{}: {}",
            escape(&finding.file),
            finding.line,
            finding.message
        );
    }
    if !ignored.is_empty() {
        return Err(format!("{} zizmor ignore comment(s)", ignored.len()));
    }
    let args = args(&root);
    let args: Vec<&str> = args.iter().map(String::as_str).collect();
    crate::cmd::run("zizmor", &args, &[])
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn an_ignore_comment_is_a_finding_with_its_line() {
        let found = ignore_findings(
            "ci.yml",
            "a: 1\n      - run: x # zizmor: ignore[template-injection]\n",
        );
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].file.as_str(), found[0].line), ("ci.yml", 2));
    }

    #[test]
    fn an_ignore_comment_on_a_crlf_line_is_a_finding() {
        let found = ignore_findings("a.yml", "a: 1 # zizmor: ignore[x]\r\n");
        assert_eq!(found.len(), 1);
    }

    #[test]
    fn a_comment_that_only_names_zizmor_is_not_a_finding() {
        assert_eq!(
            ignore_findings("a.yml", "# zizmor: run by xtask\nrun: cargo xtask zizmor\n"),
            []
        );
    }

    #[test]
    fn every_file_under_the_workflow_directory_is_scanned() {
        // Mutation: the walk limited to `*.yml`, or to the top level.
        let root = std::env::temp_dir().join(format!("xtask-zizmor-scan-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let dir = root.join(".github/workflows");
        std::fs::create_dir_all(dir.join("sub")).unwrap();
        std::fs::write(dir.join("a.yaml"), "# zizmor: ignore[x]\n").unwrap();
        std::fs::write(dir.join("sub/action.txt"), "# zizmor: ignore[x]\n").unwrap();
        std::fs::write(dir.join("b.yml"), b"\xff\n# zizmor: ignore[x]\n").unwrap();
        let found = scan(&root);
        std::fs::remove_dir_all(&root).unwrap();
        let files: Vec<String> = found.unwrap().into_iter().map(|f| f.file).collect();
        assert_eq!(
            files,
            [
                ".github/workflows/a.yaml",
                ".github/workflows/b.yml",
                ".github/workflows/sub/action.txt"
            ]
        );
    }

    #[test]
    fn a_missing_workflow_directory_is_an_error() {
        assert!(scan(Path::new("/nonexistent-xtask-root")).is_err());
    }

    #[test]
    fn the_pinned_version_is_accepted() {
        assert!(is_pinned("zizmor 1.31.1\n"));
    }

    #[test]
    fn an_older_version_is_rejected() {
        assert!(!is_pinned("zizmor 1.31.0\n"));
    }

    #[test]
    fn a_version_with_the_pin_as_prefix_is_rejected() {
        assert!(!is_pinned("zizmor 1.31.10\n"));
    }

    #[test]
    fn the_install_line_names_the_pin() {
        assert_eq!(
            install_line(),
            "cargo install --locked --version 1.31.1 zizmor"
        );
    }

    #[test]
    fn the_arguments_are_offline_without_config_and_collect_everything() {
        assert_eq!(
            args(Path::new("/r")),
            [
                "--offline",
                "--no-config",
                "--strict-collection",
                "--collect=all",
                "/r/.github/workflows"
            ]
        );
    }
}
