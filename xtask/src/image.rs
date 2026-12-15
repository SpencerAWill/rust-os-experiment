//! `cargo xtask build --arch <a>` and `cargo xtask run --arch <a> [--panic]`: build the kernel
//! image and boot it under QEMU.

use std::ffi::OsString;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::time::Duration;

use crate::doctor::{SystemRunner, repository_root};
use crate::qemu::{COMMON, run_one};
use crate::spike::compile::{elf_from_messages, is_removed};
use crate::targets::{Arch, RunFacts};

/// Fails, naming the issue that adds the image, for an architecture with no image yet: `Ok`
/// exactly when the table has run facts for `arch`.
pub(crate) fn check_runnable(arch: Arch) -> Result<(), String> {
    facts(arch).map(drop)
}

/// A hex hash of the link script's bytes. Cargo does not track the script, so the hash goes into
/// `-C metadata`: it changes the fingerprint exactly when the script's content changes.
pub(crate) fn script_hash(bytes: &[u8]) -> String {
    use std::hash::{DefaultHasher, Hasher};
    let mut hasher = DefaultHasher::new();
    hasher.write(bytes);
    format!("{:016x}", hasher.finish())
}

/// The path of the link script for `arch`.
fn script_path(root: &Path, arch: Arch) -> PathBuf {
    root.join("crates")
        .join("kernel-image")
        .join("link")
        .join(format!("{}.ld", arch.name()))
}

/// The arguments of the `cargo` run that builds the image (spec 020 section 4.2); `hash` is the
/// [`script_hash`] of the link script.
pub(crate) fn build_args(root: &Path, arch: Arch, panic: bool, hash: &str) -> Vec<OsString> {
    let mut args: Vec<OsString> = [
        "rustc",
        "--locked",
        "-p",
        "kernel-image",
        "--target",
        arch.triple(),
        "--message-format=json-render-diagnostics",
    ]
    .map(OsString::from)
    .to_vec();
    if panic {
        args.extend(["--features", "boot-panic"].map(OsString::from));
    }
    let mut link = OsString::from("link-arg=-T");
    link.push(script_path(root, arch));
    args.extend(["--", "-C"].map(OsString::from));
    args.push(link);
    args.push("-C".into());
    args.push(format!("metadata={hash}").into());
    args
}

/// The child's environment: `parent` without the variables that would pin a toolchain or replace
/// the link argument, and with `RUSTUP_AUTO_INSTALL=0` (lesson xtask-9).
pub(crate) fn build_env(parent: &[(OsString, OsString)]) -> Vec<(OsString, OsString)> {
    let mut env: Vec<_> = parent
        .iter()
        .filter(|(key, _)| {
            let key = key.to_string_lossy();
            !is_removed(&key) && key != "RUSTUP_AUTO_INSTALL"
        })
        .cloned()
        .collect();
    env.push(("RUSTUP_AUTO_INSTALL".into(), "0".into()));
    env
}

/// `text` with control characters escaped, except newline and tab (lesson xtask-10).
fn escape_control(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() && c != '\n' && c != '\t' {
                c.escape_debug().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}

/// `cargo xtask build --arch <arch>`.
pub(crate) fn build(arch: Arch) -> Result<(), String> {
    build_elf(arch, false).map(drop)
}

/// Compiles the image, prints the path of the ELF and returns it (for `run`).
pub(crate) fn build_elf(arch: Arch, panic: bool) -> Result<PathBuf, String> {
    check_runnable(arch)?;
    let root = repository_root(&SystemRunner)?;
    let parent: Vec<(OsString, OsString)> = std::env::vars_os().collect();
    let script = script_path(&root, arch);
    let bytes = std::fs::read(&script)
        .map_err(|e| format!("cannot read the link script {}: {e}", script.display()))?;
    let output = Command::new("cargo")
        .current_dir(&root)
        .args(build_args(&root, arch, panic, &script_hash(&bytes)))
        .env_clear()
        .envs(build_env(&parent))
        .stdin(Stdio::null())
        .output()
        .map_err(|e| format!("failed to start `cargo rustc`: {e}"))?;
    eprint!(
        "{}",
        escape_control(&String::from_utf8_lossy(&output.stderr))
    );
    if !output.status.success() {
        return Err(format!(
            "the build of kernel-image failed ({})",
            output.status
        ));
    }
    // The path comes from cargo, not from a guess: a `build.target-dir` in a cargo config moves it.
    let elf = elf_from_messages(&String::from_utf8_lossy(&output.stdout))?;
    println!("{}", elf.display());
    Ok(elf)
}

/// How long a boot may take before it counts as failed (spec 020 section 4.5).
const DEADLINE: Duration = Duration::from_secs(20);

/// The run facts of `arch` from the table, or the reason it has none yet.
fn facts(arch: Arch) -> Result<RunFacts, String> {
    arch.run_facts().ok_or_else(|| match arch {
        Arch::X86_64 => "no x86_64 kernel image yet: it comes with #114".to_string(),
        Arch::Aarch64 => "no run facts for aarch64".to_string(),
        Arch::Riscv64 => "no run facts for riscv64".to_string(),
    })
}

/// The QEMU arguments: `COMMON`, then the machine arguments of `arch` and the image. Nothing
/// else is passed (spec 020 section 4.5).
fn qemu_args(facts: &RunFacts, elf: &Path) -> Vec<String> {
    let mut args: Vec<String> = COMMON.iter().map(ToString::to_string).collect();
    args.extend(facts.machine_args.iter().map(ToString::to_string));
    args.extend(["-kernel".to_string(), elf.display().to_string()]);
    args
}

/// What the serial output must contain for the boot to count.
fn marker(facts: &RunFacts, panic: bool) -> String {
    if panic {
        ": deliberate".to_string()
    } else {
        format!("image at {:#010x}", facts.load_address)
    }
}

/// True only if `log` has `panicked at crates/kernel-image/src/<name>.rs:<digits>:` (the panic
/// report's location, spec 020 R6).
fn panic_location_ok(log: &str) -> bool {
    const PREFIX: &str = "panicked at crates/kernel-image/src/";
    log.match_indices(PREFIX).any(|(at, _)| {
        let rest = &log[at + PREFIX.len()..];
        let Some(rs) = rest.find(".rs:") else {
            return false;
        };
        let name = &rest[..rs];
        if name.is_empty() || name.contains(|c: char| c.is_whitespace() || c == ':') {
            return false;
        }
        let after = &rest[rs + ".rs:".len()..];
        let digits = after.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && after[digits..].starts_with(':')
    })
}

/// The last 10 lines of `log`, control characters escaped (lesson xtask-10).
fn log_tail(log: &str) -> String {
    let lines: Vec<&str> = log.lines().collect();
    escape_control(&lines[lines.len().saturating_sub(10)..].join("\n"))
}

/// With `panic`, the marker alone is not enough: the location must have been printed too.
fn location_outcome(panic: bool, log: &str) -> Result<(), String> {
    if panic && !panic_location_ok(log) {
        return Err(format!(
            "the panic marker appeared without a `crates/kernel-image/src/<file>.rs:<line>:` \
             location; last lines of the log:\n{}",
            log_tail(log)
        ));
    }
    Ok(())
}

/// Where the serial output of a run is written.
fn log_path(root: &Path, arch: Arch) -> PathBuf {
    root.join("target")
        .join("run")
        .join(format!("{}.log", arch.name()))
}

/// The exit result of `run`: `Ok` only when the marker appeared; otherwise an error with the last
/// 10 lines of `log`, control characters escaped (lesson xtask-10).
fn outcome(found: Result<bool, String>, log: &str) -> Result<(), String> {
    match found {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!(
            "the marker did not appear within {} s; last lines of the log:\n{}",
            DEADLINE.as_secs(),
            log_tail(log)
        )),
        Err(e) if e.contains("cannot start") => {
            Err(format!("{e}; install QEMU (macOS: `brew install qemu`)"))
        }
        Err(e) => Err(e),
    }
}

/// `cargo xtask run --arch <arch> [--panic]`.
pub(crate) fn run(arch: Arch, panic: bool) -> Result<(), String> {
    // Looked up once, before any build: a missing entry fails here.
    let facts = facts(arch)?;
    let elf = build_elf(arch, panic)?;
    let root = repository_root(&SystemRunner)?;
    let log = log_path(&root, arch);
    let marker = marker(&facts, panic);
    let found = run_one(
        facts.qemu,
        &qemu_args(&facts, &elf),
        &marker,
        DEADLINE,
        &log,
    );
    let text = std::fs::read_to_string(&log).unwrap_or_default();
    outcome(found, &text)?;
    location_outcome(panic, &text)?;
    println!("{}: marker `{marker}` seen", arch.name());
    Ok(())
}

/// Parses what follows `build` or `run`: `--arch <a>` once, and for `run` `--panic` at most once.
pub(crate) fn parse_flags(command: &str, args: &[&str]) -> Result<(Arch, bool), String> {
    let allow_panic = command == "run";
    let mut arch = None;
    let mut panic = false;
    let mut rest = args.iter();
    while let Some(&arg) = rest.next() {
        match arg {
            "--arch" => {
                if arch.is_some() {
                    return Err("`--arch` given twice".to_string());
                }
                arch = Some(match rest.next() {
                    Some(&name) => Arch::from_name(name).ok_or_else(|| {
                        format!("unknown architecture `{name}` (x86_64, aarch64, riscv64)")
                    })?,
                    None => return Err("`--arch` needs x86_64, aarch64 or riscv64".to_string()),
                });
            }
            "--panic" if allow_panic => {
                if panic {
                    return Err("`--panic` given twice".to_string());
                }
                panic = true;
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown flag `{arg}` for `{command}`"));
            }
            _ => return Err(format!("`{command}` takes no argument, got `{arg}`")),
        }
    }
    let arch =
        arch.ok_or_else(|| format!("`{command}` needs `--arch <x86_64|aarch64|riscv64>`"))?;
    Ok((arch, panic))
}

#[cfg(test)]
mod tests {
    use crate::targets::Arch;
    use crate::{Command, parse};

    #[test]
    fn build_and_run_parse_for_riscv64() {
        // Mutation: `build` or `run` missing from the match, or the arch dropped.
        assert_eq!(
            parse(&["build", "--arch", "riscv64"]),
            Ok(Command::Build {
                arch: Arch::Riscv64
            })
        );
        assert_eq!(
            parse(&["run", "--arch", "riscv64"]),
            Ok(Command::Run {
                arch: Arch::Riscv64,
                panic: false
            })
        );
    }

    #[test]
    fn run_panic_flag_sets_panic_in_either_order() {
        // Mutation: `panic` always false, or the flag only read after `--arch`.
        let want = Ok(Command::Run {
            arch: Arch::Riscv64,
            panic: true,
        });
        assert_eq!(parse(&["run", "--arch", "riscv64", "--panic"]), want);
        assert_eq!(parse(&["run", "--panic", "--arch", "riscv64"]), want);
    }

    #[test]
    fn other_architectures_parse() {
        // Mutation: the table lists only riscv64.
        assert_eq!(
            parse(&["build", "--arch", "x86_64"]),
            Ok(Command::Build { arch: Arch::X86_64 })
        );
        assert_eq!(
            parse(&["run", "--arch", "aarch64"]),
            Ok(Command::Run {
                arch: Arch::Aarch64,
                panic: false
            })
        );
    }

    #[test]
    fn rejected_forms_are_errors() {
        // Each entry is one row of R1; mutation noted beside it.
        for bad in [
            &["build"][..],                                       // default arch
            &["run"],                                             // default arch
            &["build", "--arch"],                                 // missing value
            &["run", "--arch", "--panic"],                        // flag taken as a value
            &["build", "--arch", "riscv64", "--arch", "riscv64"], // last wins
            &["build", "--arch", "sparc"],                        // unknown arch accepted
            &["build", "--arch", "RISCV64"],                      // case-insensitive match
            &["build", "--arch", "riscv64", "--bogus"],           // unknown flag ignored
            &["run", "--arch", "riscv64", "--bogus"],             // unknown flag ignored
            &["build", "--arch", "riscv64", "--panic"],           // panic allowed on build
            &["run", "--arch", "riscv64", "--panic", "--panic"],  // repeat ignored
            &["build", "--arch", "riscv64", "extra"],             // positional ignored
        ] {
            assert!(parse(bad).is_err(), "{bad:?} must be refused");
        }
    }

    #[test]
    fn unbuilt_architectures_name_their_issue() {
        // Mutation: the issue number wrong, or `Ok` for x86_64; aarch64 still refused.
        let x86 = super::check_runnable(Arch::X86_64).unwrap_err();
        assert!(x86.contains("#114"), "{x86}");
        assert!(!x86.contains("#113"), "{x86}");
        assert_eq!(super::check_runnable(Arch::Aarch64), Ok(()));
        assert_eq!(super::check_runnable(Arch::Riscv64), Ok(()));
    }

    #[test]
    fn runnable_exactly_when_the_table_has_run_facts() {
        // Mutation: `check_runnable` decided apart from `run_facts`, or a None arm without its issue.
        for a in [Arch::X86_64, Arch::Aarch64, Arch::Riscv64] {
            assert_eq!(
                super::check_runnable(a).is_ok(),
                a.run_facts().is_some(),
                "{a:?}"
            );
            assert_eq!(super::facts(a).is_ok(), a.run_facts().is_some(), "{a:?}");
        }
        assert!(super::facts(Arch::X86_64).unwrap_err().contains("#114"));
    }

    #[test]
    fn arch_names_and_triples_match_the_table() {
        // Mutation: a triple not in TRIPLES, or `from_name` and `name` disagreeing.
        for arch in [Arch::X86_64, Arch::Aarch64, Arch::Riscv64] {
            assert_eq!(Arch::from_name(arch.name()), Some(arch));
            assert!(crate::targets::TRIPLES.contains(&arch.triple()));
        }
        assert_eq!(Arch::Riscv64.triple(), "riscv64imac-unknown-none-elf");
        assert_eq!(Arch::X86_64.triple(), "x86_64-unknown-none");
        assert_eq!(Arch::Aarch64.triple(), "aarch64-unknown-none-softfloat");
        assert_eq!(Arch::from_name("sparc"), None);
    }

    fn os(list: &[&str]) -> Vec<std::ffi::OsString> {
        list.iter().map(Into::into).collect()
    }

    #[test]
    fn build_args_are_exactly_the_cargo_rustc_line() {
        // Mutation: `--locked` dropped, the JSON message format dropped (`elf_from_messages` then
        // fails with "cargo reported no `bin` executable"), `--features` always on, the script
        // path off, a flag renamed or reordered, the metadata hash omitted, or a hash that does
        // not come from the argument.
        let root = std::path::Path::new("/r");
        let ld = "link-arg=-T/r/crates/kernel-image/link/riscv64.ld";
        let meta = "metadata=abc123";
        let base = [
            "rustc",
            "--locked",
            "-p",
            "kernel-image",
            "--target",
            "riscv64imac-unknown-none-elf",
            "--message-format=json-render-diagnostics",
        ];
        let mut plain = os(&base);
        plain.extend(os(&["--", "-C", ld, "-C", meta]));
        assert_eq!(
            super::build_args(root, Arch::Riscv64, false, "abc123"),
            plain
        );
        let mut panic = os(&base);
        panic.extend(os(&["--", "-C", ld, "-C", meta]));
        panic.splice(base.len()..base.len(), os(&["--features", "boot-panic"]));
        assert_eq!(
            super::build_args(root, Arch::Riscv64, true, "abc123"),
            panic
        );
        // Mutation: hash independent of the argument.
        let other = super::build_args(root, Arch::Riscv64, false, "def456");
        assert_ne!(other, plain);
        assert!(other.contains(&"metadata=def456".into()));
    }

    #[test]
    fn script_hash_changes_with_the_content() {
        // Mutation: a constant hash, or one that ignores part of the bytes.
        let a = super::script_hash(b". = 0x80200000;");
        assert_eq!(a, super::script_hash(b". = 0x80200000;"));
        assert_ne!(a, super::script_hash(b". = 0x80300000;"));
        assert_ne!(a, super::script_hash(b". = 0x80200000; "));
    }

    #[test]
    fn build_env_removes_the_named_families_and_keeps_the_rest() {
        // Mutation: one family kept, a prefix match too loose (`CARGO_HOME` must survive), or too
        // tight (`CARGO_BUILD_JOBS`), the auto-install guard missing or left at the parent's value.
        let pairs = |list: &[(&str, &str)]| -> Vec<(std::ffi::OsString, std::ffi::OsString)> {
            list.iter().map(|&(k, v)| (k.into(), v.into())).collect()
        };
        let parent = pairs(&[
            ("PATH", "/bin"),
            ("HOME", "/h"),
            ("RUSTUP_TOOLCHAIN", "x"),
            ("CARGO", "/c"),
            ("RUSTC", "/rc"),
            ("RUSTC_WRAPPER", "w"),
            ("RUSTC_WORKSPACE_WRAPPER", "w"),
            ("RUSTDOC", "d"),
            ("RUSTFLAGS", "-D warnings"),
            ("CARGO_ENCODED_RUSTFLAGS", "a"),
            ("CARGO_BUILD_JOBS", "1"),
            ("CARGO_BUILD_TARGET", "t"),
            ("CARGO_TARGET_DIR", "/t"),
            ("CARGO_TARGET_RISCV64IMAC_UNKNOWN_NONE_ELF_RUSTFLAGS", "f"),
            ("CARGO_HOME", "/ch"),
            ("CARGO_BUILDER", "b"),
            ("RUSTUP_HOME", "/rh"),
            ("RUSTUP_AUTO_INSTALL", "1"),
        ]);
        let mut got = super::build_env(&parent);
        got.sort();
        let mut want = pairs(&[
            ("PATH", "/bin"),
            ("HOME", "/h"),
            ("CARGO_HOME", "/ch"),
            ("CARGO_BUILDER", "b"),
            ("RUSTUP_HOME", "/rh"),
            ("RUSTUP_AUTO_INSTALL", "0"),
        ]);
        want.sort();
        assert_eq!(got, want);
        // Absent in the parent, still set.
        assert_eq!(
            super::build_env(&[]),
            pairs(&[("RUSTUP_AUTO_INSTALL", "0")])
        );
    }

    #[test]
    fn child_output_escapes_control_characters_but_keeps_lines() {
        // Mutation: raw escape bytes printed, or newlines escaped so diagnostics run together.
        assert_eq!(
            super::escape_control("a\x1b[31mb\r\nc\td"),
            "a\\u{1b}[31mb\\r\nc\td"
        );
    }

    #[test]
    fn build_and_run_stop_before_any_process_for_unbuilt_arches() {
        // R2: the failure comes from `build`/`run` themselves, naming the issue.
        assert!(super::build(Arch::X86_64).unwrap_err().contains("#114"));
        assert!(
            super::run(Arch::X86_64, false)
                .unwrap_err()
                .contains("#114")
        );
    }

    #[test]
    fn qemu_args_are_common_then_the_virt_flags_and_nothing_else() {
        // Mutation: a flag dropped or reordered, COMMON edited, `-smp` or `-bios` missing.
        let got = super::qemu_args(
            &Arch::Riscv64.run_facts().unwrap(),
            std::path::Path::new("/t/k.elf"),
        );
        let mut want: Vec<String> = crate::qemu::COMMON
            .iter()
            .map(ToString::to_string)
            .collect();
        want.extend(
            [
                "-M", "virt", "-smp", "1", "-bios", "default", "-kernel", "/t/k.elf",
            ]
            .map(String::from),
        );
        assert_eq!(got, want);
    }

    #[test]
    fn aarch64_qemu_args_are_common_then_virt_cortex_a72_and_nothing_else() {
        // Mutation: `-cpu` dropped, `gic-version=3` dropped, `-bios default` copied from riscv64,
        // a flag reordered, or COMMON edited.
        let got = super::qemu_args(
            &Arch::Aarch64.run_facts().unwrap(),
            std::path::Path::new("/t/k.elf"),
        );
        let mut want: Vec<String> = crate::qemu::COMMON
            .iter()
            .map(ToString::to_string)
            .collect();
        want.extend(
            [
                "-M",
                "virt,gic-version=3",
                "-cpu",
                "cortex-a72",
                "-smp",
                "1",
                "-kernel",
                "/t/k.elf",
            ]
            .map(String::from),
        );
        assert_eq!(got, want);
        assert!(!got.iter().any(|a| a == "-bios"), "{got:?}");
    }

    #[test]
    fn qemu_args_exclude_devices_and_host_access() {
        // Mutation: any excluded flag added, or a second `-m`, for any runnable architecture
        // (a check run only for riscv64 would miss aarch64).
        let mut checked = 0;
        for arch in [Arch::X86_64, Arch::Aarch64, Arch::Riscv64] {
            let Some(facts) = arch.run_facts() else {
                continue;
            };
            checked += 1;
            let got = super::qemu_args(&facts, std::path::Path::new("/t/k.elf"));
            for bad in [
                "-drive", "-device", "-accel", "-serial", "-gdb", "-s", "-netdev", "-net",
                "-virtfs", "-fsdev", "-display",
            ] {
                assert!(
                    !got.iter().any(|a| a == bad),
                    "{bad} present for {arch:?}: {got:?}"
                );
            }
            assert_eq!(got.iter().filter(|a| *a == "-m").count(), 1, "{arch:?}");
        }
        assert!(checked >= 2, "the table lost a runnable architecture");
    }

    #[test]
    fn aarch64_marker_names_its_load_address() {
        // Mutation: the riscv64 address, or the marker built from a constant.
        let facts = Arch::Aarch64.run_facts().unwrap();
        assert_eq!(super::marker(&facts, false), "image at 0x40200000");
        assert_eq!(super::marker(&facts, true), ": deliberate");
    }

    #[test]
    fn load_address_equals_the_link_script_origin() {
        // Mutation: a wrong `load_address` in the table, or a link script moved without it. The
        // address is the first `. = 0x...;` line of the script.
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
        let mut checked = 0;
        for arch in [Arch::X86_64, Arch::Aarch64, Arch::Riscv64] {
            let Some(facts) = arch.run_facts() else {
                continue;
            };
            checked += 1;
            let path = super::script_path(&root, arch);
            let text = std::fs::read_to_string(&path).unwrap();
            let origin = text
                .lines()
                .filter_map(|l| l.trim().strip_prefix(". = 0x"))
                .find_map(|rest| {
                    let hex = rest.trim_end().strip_suffix(';')?;
                    usize::from_str_radix(hex, 16).ok()
                })
                .unwrap_or_else(|| panic!("no `. = 0x...;` in {}", path.display()));
            assert_eq!(origin, facts.load_address, "{arch:?}");
        }
        assert!(checked >= 2, "the table lost a runnable architecture");
    }

    #[test]
    fn marker_depends_on_panic() {
        // Mutation: the two strings swapped, or the same for both.
        let facts = Arch::Riscv64.run_facts().unwrap();
        assert_eq!(super::marker(&facts, false), "image at 0x80200000");
        assert_eq!(super::marker(&facts, true), ": deliberate");
    }

    #[test]
    fn panic_location_accepts_a_full_report() {
        // Mutation: always false, or the file name required to be `main.rs`.
        assert!(super::panic_location_ok(
            "x\npanicked at crates/kernel-image/src/boot.rs:12:5: deliberate\n"
        ));
    }

    #[test]
    fn panic_location_rejects_malformed_reports() {
        // Mutations: marker only, other directory, missing `:` after the digits, no digits,
        // non-`.rs` file, always true.
        for bad in [
            "panicked at crates/kernel-image/src/: deliberate",
            "panicked at crates/kernel-image/src/boot.rs: deliberate",
            "panicked at crates/kernel/src/boot.rs:12:5: deliberate",
            "panicked at crates/kernel-image/src/boot.rs:12 deliberate",
            "panicked at crates/kernel-image/src/boot.rs:x:5: deliberate",
            "panicked at crates/kernel-image/src/boot.c:12:5: deliberate",
            "panicked at crates/kernel-image/src/.rs:12:5: deliberate",
            "",
        ] {
            assert!(!super::panic_location_ok(bad), "{bad}");
        }
    }

    #[test]
    fn location_outcome_only_checks_in_panic_mode() {
        // Mutation: checked when not panicking, never checked, or the log not escaped.
        assert_eq!(super::location_outcome(false, "no location"), Ok(()));
        let err = super::location_outcome(true, "oops\x1b: deliberate").unwrap_err();
        assert!(err.contains("\\u{1b}") && !err.contains('\x1b'), "{err}");
        assert_eq!(
            super::location_outcome(
                true,
                "panicked at crates/kernel-image/src/a.rs:1:2: deliberate"
            ),
            Ok(())
        );
    }

    #[test]
    fn deadline_is_twenty_seconds() {
        // Mutation: another value (spec 020 R7).
        assert_eq!(super::DEADLINE, std::time::Duration::from_secs(20));
    }

    #[test]
    fn log_path_is_under_target_run() {
        // Mutation: written outside `target/`, or named by the triple.
        assert_eq!(
            super::log_path(std::path::Path::new("/r"), Arch::Riscv64),
            std::path::PathBuf::from("/r/target/run/riscv64.log")
        );
    }

    #[test]
    fn outcome_marker_seen_is_success() {
        // Mutation: success turned into an error.
        assert_eq!(super::outcome(Ok(true), "whatever"), Ok(()));
    }

    #[test]
    fn outcome_timeout_carries_the_last_ten_lines_escaped() {
        // Mutation: all lines kept, fewer than ten, the first ten kept, no escaping, or no
        // mention of the deadline.
        let log = (1..=12).fold(String::new(), |acc, i| acc + &format!("line{i}\x1b\n"));
        let err = super::outcome(Ok(false), &log).unwrap_err();
        assert!(!err.contains("line2\\"), "{err}");
        assert!(err.contains("line3"), "{err}");
        assert!(err.contains("line12"), "{err}");
        assert!(err.contains("\\u{1b}"), "{err}");
        assert!(!err.contains('\x1b'), "{err}");
        assert!(err.contains("20"), "{err}");
    }

    #[test]
    fn outcome_runner_error_passes_through() {
        // Mutation: the error replaced by a generic message, or turned into success.
        let err =
            super::outcome(Err("cannot start `qemu-system-riscv64`: x".into()), "").unwrap_err();
        assert!(
            err.contains("cannot start `qemu-system-riscv64`: x"),
            "{err}"
        );
        assert!(
            err.contains("install QEMU (macOS: `brew install qemu`)"),
            "{err}"
        );
    }
}
