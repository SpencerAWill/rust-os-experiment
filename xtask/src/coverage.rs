//! `coverage`: a per-file coverage table of the host tests, then the source files it cannot
//! measure.

use std::path::{Path, PathBuf};
use std::process::Command;

use crate::chunk_status::escape;
use crate::cmd::{require_tool, run as run_tool};
use crate::targets;
use crate::zizmor::files_under;

/// The `type` of the JSON that `llvm-cov export` writes.
const REPORT_TYPE: &str = "llvm.coverage.json.export";

/// The files of `src_files` that the `cargo llvm-cov` JSON report does not list.
fn not_measured(report_json: &str, src_files: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let shape = || "unexpected `cargo llvm-cov` JSON report".to_string();
    let report: serde_json::Value =
        serde_json::from_str(report_json).map_err(|e| format!("{}: {e}", shape()))?;
    if report["type"] != REPORT_TYPE {
        return Err(shape());
    }
    let data = report["data"].as_array().filter(|d| !d.is_empty());
    let mut measured = std::collections::HashSet::new();
    for export in data.ok_or_else(shape)? {
        for file in export["files"].as_array().ok_or_else(shape)? {
            measured.insert(Path::new(file["filename"].as_str().ok_or_else(shape)?));
        }
    }
    Ok(src_files
        .iter()
        .filter(|f| !measured.contains(f.as_path()))
        .cloned()
        .collect())
}

/// The manifest of each workspace member in `cargo metadata --no-deps` output.
fn manifest_paths(metadata_json: &str) -> Result<Vec<PathBuf>, String> {
    let shape = || "unexpected `cargo metadata` output".to_string();
    let meta: serde_json::Value =
        serde_json::from_str(metadata_json).map_err(|e| format!("{}: {e}", shape()))?;
    meta["packages"]
        .as_array()
        .ok_or_else(shape)?
        .iter()
        .map(|package| {
            package["manifest_path"]
                .as_str()
                .map(PathBuf::from)
                .ok_or_else(shape)
        })
        .collect()
}

/// The `src` directory of each workspace member in `cargo metadata --no-deps` output.
fn src_dirs(metadata_json: &str) -> Result<Vec<PathBuf>, String> {
    Ok(manifest_paths(metadata_json)?
        .iter()
        .map(|m| m.with_file_name("src"))
        .collect())
}

/// The `cargo metadata --no-deps` output for the workspace at `root`.
fn metadata(root: &Path) -> Result<String, String> {
    cargo_output(&[
        "metadata",
        "--no-deps",
        "--format-version",
        "1",
        "--manifest-path",
        &manifest(root),
    ])
}

/// The manifests of the members of the workspace at `root`.
pub(crate) fn member_manifests(root: &Path) -> Result<Vec<PathBuf>, String> {
    manifest_paths(&metadata(root)?)
}

/// Every `.rs` file under `dirs`, recursively, sorted. A directory that does not exist has none.
fn source_files(dirs: &[PathBuf]) -> Result<Vec<PathBuf>, String> {
    let mut files = Vec::new();
    for dir in dirs.iter().filter(|d| d.exists()) {
        files_under(dir, &mut files)?;
    }
    files.retain(|f| f.extension().is_some_and(|e| e == "rs"));
    files.sort();
    Ok(files)
}

/// The `--manifest-path` of the workspace at `root`, so the current directory does not matter.
fn manifest(root: &Path) -> String {
    root.join("Cargo.toml").display().to_string()
}

/// The `cargo` runs that clean old profile data, run the tests and print the table, in order.
///
/// `--no-report` adds to the profile data of earlier runs, hence the clean. The tests are those
/// of `cargo xtask test`: a `no_main` crate cannot be linked for the host.
fn invocations(root: &Path) -> Vec<Vec<String>> {
    let manifest = manifest(root);
    let strings = |args: &[&str]| -> Vec<String> { args.iter().map(ToString::to_string).collect() };
    let mut tests = strings(&[
        "llvm-cov",
        "nextest",
        "--no-report",
        "--manifest-path",
        &manifest,
        "--workspace",
        "--all-features",
    ]);
    tests.extend(targets::host_excludes(targets::CORE_CRATES));
    vec![
        strings(&[
            "llvm-cov",
            "clean",
            "--workspace",
            "--manifest-path",
            &manifest,
        ]),
        tests,
        strings(&[
            "llvm-cov",
            "report",
            "--summary-only",
            "--manifest-path",
            &manifest,
        ]),
    ]
}

/// The standard output of `cargo` with `args`.
fn cargo_output(args: &[&str]) -> Result<String, String> {
    let line = format!("cargo {}", args.join(" "));
    let out = Command::new("cargo")
        .args(args)
        .stderr(std::process::Stdio::inherit())
        .output()
        .map_err(|e| format!("failed to start `{line}`: {e}"))?;
    if !out.status.success() {
        return Err(format!("command failed ({}): {line}", out.status));
    }
    String::from_utf8(out.stdout).map_err(|e| format!("output of `{line}`: {e}"))
}

pub(crate) fn run() -> Result<(), String> {
    require_tool("cargo-nextest", "cargo install --locked cargo-nextest")?;
    // `cargo-llvm-cov --version` alone is an error: the binary wants its subcommand name.
    cargo_output(&["llvm-cov", "--version"]).map_err(|_| {
        "cargo-llvm-cov missing: run 'cargo install --locked cargo-llvm-cov'".to_string()
    })?;
    let root = crate::metrics::repository_root()?;
    for args in invocations(&root) {
        let args: Vec<&str> = args.iter().map(String::as_str).collect();
        run_tool("cargo", &args, &[])?;
    }
    let manifest = manifest(&root);
    let report = cargo_output(&[
        "llvm-cov",
        "report",
        "--summary-only",
        "--json",
        "--manifest-path",
        &manifest,
    ])?;
    let files = source_files(&src_dirs(&metadata(&root)?)?)?;
    let missing = not_measured(&report, &files)?;
    println!("\nnot measured ({} files):", missing.len());
    for file in &missing {
        let name = file.strip_prefix(&root).unwrap_or(file);
        println!("  {}", escape(&name.display().to_string()));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The whole output of `cargo llvm-cov report --summary-only --json` (cargo-llvm-cov 0.9.1)
    /// for a scratch crate with `src/lib.rs` (one tested function) and `src/unbuilt.rs` (no `mod`
    /// names it).
    const REPORT: &str = r#"{"data":[{"files":[{"filename":"/private/tmp/claude-501/s/907476635679/scratchpad/covfix/src/lib.rs","summary":{"branches":{"count":0,"covered":0,"notcovered":0,"percent":0.0},"mcdc":{"count":0,"covered":0,"notcovered":0,"percent":0.0},"functions":{"count":2,"covered":2,"percent":100.0},"instantiations":{"count":2,"covered":2,"percent":100.0},"lines":{"count":6,"covered":6,"percent":100.0},"regions":{"count":8,"covered":8,"notcovered":0,"percent":100.0}}}],"totals":{"branches":{"count":0,"covered":0,"notcovered":0,"percent":0},"functions":{"count":2,"covered":2,"percent":100},"instantiations":{"count":2,"covered":2,"percent":100},"lines":{"count":6,"covered":6,"percent":100},"mcdc":{"count":0,"covered":0,"notcovered":0,"percent":0},"regions":{"count":8,"covered":8,"notcovered":0,"percent":100}}}],"type":"llvm.coverage.json.export","version":"3.1.0","cargo_llvm_cov":{"version":"0.9.1","manifest_path":"/private/tmp/claude-501/s/907476635679/scratchpad/covfix/Cargo.toml"}}"#;

    const SRC: &str = "/private/tmp/claude-501/s/907476635679/scratchpad/covfix/src";

    #[test]
    fn the_source_file_absent_from_the_report_is_not_measured() {
        let src = [
            PathBuf::from(format!("{SRC}/lib.rs")),
            PathBuf::from(format!("{SRC}/unbuilt.rs")),
        ];
        assert_eq!(not_measured(REPORT, &src).unwrap(), [src[1].clone()]);
    }

    fn rejects(json: &str) {
        assert!(not_measured(json, &[]).is_err(), "{json}");
    }

    #[test]
    fn text_that_is_not_json_is_an_error() {
        rejects("error: no profraw files");
    }

    #[test]
    fn another_report_type_is_an_error() {
        rejects(r#"{"type":"other","data":[{"files":[]}]}"#);
    }

    #[test]
    fn a_report_without_data_is_an_error() {
        rejects(r#"{"type":"llvm.coverage.json.export","data":[]}"#);
    }

    #[test]
    fn a_data_entry_without_files_is_an_error() {
        rejects(r#"{"type":"llvm.coverage.json.export","data":[{}]}"#);
    }

    #[test]
    fn a_file_without_a_name_is_an_error() {
        rejects(r#"{"type":"llvm.coverage.json.export","data":[{"files":[{}]}]}"#);
    }

    #[test]
    fn the_source_directories_are_those_of_the_members() {
        let meta = r#"{"packages":[{"manifest_path":"/r/xtask/Cargo.toml"},{"manifest_path":"/r/crates/hw/Cargo.toml"}]}"#;
        assert_eq!(
            src_dirs(meta).unwrap(),
            [
                PathBuf::from("/r/xtask/src"),
                PathBuf::from("/r/crates/hw/src")
            ]
        );
    }

    #[test]
    fn metadata_of_another_shape_is_an_error() {
        assert!(src_dirs(r#"{"packages":[{}]}"#).is_err());
        assert!(src_dirs("{}").is_err());
    }

    #[test]
    fn source_files_are_the_nested_rust_files() {
        let root = std::env::temp_dir().join(format!("xtask-coverage-src-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(root.join("src/sub")).unwrap();
        for name in ["src/sub/b.rs", "src/a.rs", "src/c.ld", "src/README.md"] {
            std::fs::write(root.join(name), "").unwrap();
        }
        let found = source_files(&[root.join("src"), root.join("absent/src")]);
        std::fs::remove_dir_all(&root).unwrap();
        assert_eq!(
            found.unwrap(),
            [root.join("src/a.rs"), root.join("src/sub/b.rs")]
        );
    }

    #[test]
    fn old_profiles_are_cleaned_then_the_host_tests_run_once_then_the_table() {
        assert_eq!(
            invocations(Path::new("/r")),
            [
                vec![
                    "llvm-cov",
                    "clean",
                    "--workspace",
                    "--manifest-path",
                    "/r/Cargo.toml"
                ],
                vec![
                    "llvm-cov",
                    "nextest",
                    "--no-report",
                    "--manifest-path",
                    "/r/Cargo.toml",
                    "--workspace",
                    "--all-features",
                    "--exclude",
                    "kernel-image"
                ],
                vec![
                    "llvm-cov",
                    "report",
                    "--summary-only",
                    "--manifest-path",
                    "/r/Cargo.toml"
                ],
            ]
        );
    }
}
