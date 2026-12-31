//! `cargo xtask spike`: run a spike's QEMU runs from its `Cargo.toml` metadata.

pub(crate) mod compile;
mod metadata;

pub(crate) use metadata::Arch;

use crate::doctor::{Line, SystemRunner};
use crate::metrics::repository_root;
use crate::qemu::{COMMON, run_one_in, sweep};
use metadata::{Run, Variant, parse, valid_name, variants};
use std::ffi::{OsStr, OsString};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// How much of a run's log is printed after it.
const LOG_TAIL_BYTES: usize = 64 * 1024;

/// The side effects of `spike run`, replaced by fakes in tests.
pub(crate) trait Steps {
    fn sweep(&self) -> Vec<Line>;
    /// The toolchain the build of `topic` will use.
    fn toolchain(&self, root: &Path, topic: &str) -> Result<String, String>;
    /// Builds one variant and returns its ELF.
    fn build(&self, root: &Path, topic: &str, variant: &Variant) -> Result<PathBuf, String>;
    /// Starts QEMU in `cwd`, writes its output to `log`; whether the marker appeared.
    fn boot(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        run: &Run,
        log: &Path,
    ) -> Result<bool, String>;
    /// `cargo deny` on the spike `topic`'s dependencies.
    fn deny(&self, root: &Path, topic: &str) -> Result<(), String>;
}

/// The real [`Steps`].
struct System;

impl Steps for System {
    fn sweep(&self) -> Vec<Line> {
        sweep(&SystemRunner, "spike")
    }

    fn toolchain(&self, root: &Path, topic: &str) -> Result<String, String> {
        compile::toolchain(root, topic)
    }

    fn build(&self, root: &Path, topic: &str, variant: &Variant) -> Result<PathBuf, String> {
        compile::build(root, topic, variant)
    }

    fn boot(
        &self,
        program: &str,
        args: &[String],
        cwd: &Path,
        run: &Run,
        log: &Path,
    ) -> Result<bool, String> {
        run_one_in(
            program,
            args,
            &run.marker,
            Duration::from_secs(run.deadline_secs),
            log,
            Some(cwd),
        )
    }

    fn deny(&self, root: &Path, topic: &str) -> Result<(), String> {
        let status = std::process::Command::new("cargo")
            .current_dir(root)
            .args(deny_args(root, topic))
            .status()
            .map_err(|e| format!("cannot start `cargo deny`: {e}"))?;
        if status.success() {
            Ok(())
        } else {
            let manifest = deny_manifest(topic);
            Err(format!("`cargo deny` for {manifest} failed ({status})"))
        }
    }
}

/// The spike's manifest, relative to the repository root.
fn deny_manifest(topic: &str) -> String {
    format!("spikes/{topic}/Cargo.toml")
}

/// The arguments of `cargo` for [`Steps::deny`].
fn deny_args(root: &Path, topic: &str) -> Vec<String> {
    vec![
        "deny".to_string(),
        "--manifest-path".to_string(),
        deny_manifest(topic),
        // The builds pass it too: deny must not rewrite a lockfile they would refuse.
        "--locked".to_string(),
        "--config".to_string(),
        root.join("deny.toml").to_string_lossy().into_owned(),
        "check".to_string(),
    ]
}

/// `cargo xtask spike run <topic> [--arch <arch>]`.
pub(crate) fn run(topic: &str, arch: Option<Arch>) -> Result<(), String> {
    let root = repository_root()?;
    run_with(&System, &root, topic, arch, &mut std::io::stdout())
}

/// `cargo xtask spike check`.
pub(crate) fn check() -> Result<(), String> {
    let root = repository_root()?;
    check_with(&System, &root, &mut std::io::stdout())
}

/// Spec 4.5, with the side effects in `steps`: every spike is checked, whatever happens to the
/// others; one line per spike and step.
fn check_with(steps: &dyn Steps, root: &Path, out: &mut dyn Write) -> Result<(), String> {
    let mut say = |text: String| {
        let _ = writeln!(out, "{text}");
    };
    let found = spike_dirs(root);
    if found.is_empty() {
        say("no spike with a Cargo.toml under spikes/, nothing to check".to_string());
        return Ok(());
    }
    let mut failed = 0usize;
    for dir in &found {
        // A name that breaks the rule is reported and never handed on to a step.
        let Some(topic) = valid_dir(dir) else {
            // `{:?}` on purpose: it escapes what is not UTF-8 or not printable.
            #[allow(clippy::unnecessary_debug_formatting)]
            let line = format!(
                "FAIL spike {dir:?}: bad spike name (must be UTF-8 and match [a-z0-9][a-z0-9-]*)"
            );
            say(line);
            failed += 1;
            continue;
        };
        let mut ok = true;
        let mut step = |result: Result<String, String>, what: &str| match result {
            Ok(detail) => say(format!("ok spike {topic}: {what}{detail}")),
            Err(e) => {
                ok = false;
                say(format!("FAIL spike {topic}: {what}: {e}"));
            }
        };
        let manifest_path = root.join("spikes").join(topic).join("Cargo.toml");
        let parsed = std::fs::read_to_string(&manifest_path)
            .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))
            .and_then(|text| parse(topic, &text).map_err(|findings| findings.join("; ")));
        match parsed {
            Err(e) => step(Err(e), "metadata"),
            Ok(runs) => {
                step(Ok(format!(" ({} runs)", runs.len())), "metadata");
                match steps.toolchain(root, topic) {
                    Err(e) => step(Err(e), "toolchain"),
                    Ok(toolchain) => {
                        step(Ok(format!(" {toolchain}")), "toolchain");
                        for variant in variants(&runs) {
                            let what = format!("build {}", variant.dir_name());
                            step(
                                steps
                                    .build(root, topic, &variant)
                                    .map(|elf| format!(" -> {}", elf.display())),
                                &what,
                            );
                        }
                    }
                }
            }
        }
        step(steps.deny(root, topic).map(|()| String::new()), "deny");
        if !ok {
            failed += 1;
        }
    }
    if failed == 0 {
        Ok(())
    } else {
        Err(format!(
            "spike check: {failed} of {} spike(s) failed",
            found.len()
        ))
    }
}

/// The names of the directories of `spikes/` that have a `Cargo.toml`, sorted, valid or not.
fn spike_dirs(root: &Path) -> Vec<OsString> {
    let mut found: Vec<OsString> = std::fs::read_dir(root.join("spikes"))
        .into_iter()
        .flatten()
        .flatten()
        .filter(|e| e.path().join("Cargo.toml").is_file())
        .map(|e| e.file_name())
        .collect();
    found.sort();
    found
}

/// Whether a directory name is a valid spike name (spec 4.2): UTF-8 and `[a-z0-9][a-z0-9-]*`.
fn valid_dir(name: &OsStr) -> Option<&str> {
    name.to_str().filter(|n| valid_name(n, false))
}

/// The valid spike names under `spikes/`, sorted.
fn topics(root: &Path) -> Vec<String> {
    spike_dirs(root)
        .iter()
        .filter_map(|n| valid_dir(n).map(str::to_string))
        .collect()
}

/// The QEMU arguments of one run (spec 4.4.4): the common flags (without `-m 256M` when the run
/// gives its own `-m`), the name tag, the run's own, then the kernel.
fn qemu_args(topic: &str, run: &Run, elf: &Path) -> Vec<String> {
    let own_memory = run.qemu.iter().step_by(2).any(|flag| flag == "-m");
    let mut args = Vec::new();
    let mut common = COMMON.iter();
    while let Some(flag) = common.next() {
        if own_memory && *flag == "-m" {
            common.next();
        } else {
            args.push((*flag).to_string());
        }
    }
    args.push("-name".to_string());
    args.push(format!("xtask-spike-{topic}-{}", run.name));
    args.extend(run.qemu.iter().cloned());
    args.push("-kernel".to_string());
    args.push(elf.to_string_lossy().into_owned());
    args
}

/// The order of spec 4.4.2, from step 2 on, with the side effects in `steps`.
fn run_with(
    steps: &dyn Steps,
    root: &Path,
    topic: &str,
    arch: Option<Arch>,
    out: &mut dyn Write,
) -> Result<(), String> {
    let say = |out: &mut dyn Write, text: &str| {
        let _ = writeln!(out, "{text}");
    };
    // 2. The topic.
    let found = topics(root);
    let listing = if found.is_empty() {
        "none".to_string()
    } else {
        found.join(", ")
    };
    if !valid_name(topic, false) {
        return Err(format!(
            "bad spike name {topic:?} (must match [a-z0-9][a-z0-9-]*); spikes with a Cargo.toml: {listing}"
        ));
    }
    let manifest_path = root.join("spikes").join(topic).join("Cargo.toml");
    if !manifest_path.is_file() {
        return Err(format!(
            "no spikes/{topic}/Cargo.toml; spikes with a Cargo.toml: {listing}"
        ));
    }
    // 3. The metadata, then the architecture filter.
    let manifest = std::fs::read_to_string(&manifest_path)
        .map_err(|e| format!("cannot read {}: {e}", manifest_path.display()))?;
    let all = parse(topic, &manifest).map_err(|findings| findings.join("\n"))?;
    let kept: Vec<Run> = all
        .iter()
        .filter(|r| arch.is_none_or(|a| r.arch == a))
        .cloned()
        .collect();
    if kept.is_empty() {
        let mut have: Vec<&str> = all.iter().map(|r| r.arch.as_str()).collect();
        have.sort_unstable();
        have.dedup();
        return Err(format!(
            "spikes/{topic} has no run for {}; it has: {}",
            arch.map_or("any architecture", Arch::as_str),
            have.join(", ")
        ));
    }
    // 4. The sweep.
    for line in steps.sweep() {
        say(out, &line.to_string());
    }
    // 5. The builds.
    let toolchain = steps.toolchain(root, topic)?;
    say(out, &format!("spike {topic}: toolchain {toolchain}"));
    let mut elfs: Vec<(Variant, PathBuf)> = Vec::new();
    for variant in variants(&kept) {
        say(
            out,
            &format!("spike {topic}: building {}", variant.dir_name()),
        );
        let elf = steps.build(root, topic, &variant)?;
        elfs.push((variant, elf));
    }
    boot_all(steps, root, topic, &kept, &elfs, out)
}

/// Spec 4.4.2 steps 6 and 7: boots every run in order, then the summary.
fn boot_all(
    steps: &dyn Steps,
    root: &Path,
    topic: &str,
    kept: &[Run],
    elfs: &[(Variant, PathBuf)],
    out: &mut dyn Write,
) -> Result<(), String> {
    let say = |out: &mut dyn Write, text: &str| {
        let _ = writeln!(out, "{text}");
    };
    // 6. The boots, whether or not an earlier one failed.
    let cwd = root.join("target").join("spike").join(topic);
    std::fs::create_dir_all(&cwd).map_err(|e| format!("cannot create {}: {e}", cwd.display()))?;
    let mut failed = 0usize;
    let mut results = Vec::new();
    for run in kept {
        let wanted = Variant {
            arch: run.arch,
            features: run.features.clone(),
        };
        let Some((_, elf)) = elfs.iter().find(|(v, _)| *v == wanted) else {
            return Err(format!("no build for run {}", run.name));
        };
        let rel = format!("target/spike/{topic}/{}.log", run.name);
        let log = cwd.join(format!("{}.log", run.name));
        let args = qemu_args(topic, run, elf);
        say(out, &format!("== spike {topic}/{}: log {rel}", run.name));
        let started = Instant::now();
        let outcome = steps.boot(run.arch.qemu_program(), &args, &cwd, run, &log);
        let elapsed = started.elapsed();
        print_log(out, &log);
        let line = match outcome {
            Ok(true) => format!(
                "ok spike {topic}/{}: \"{}\" after {:.1} s",
                run.name,
                run.marker,
                elapsed.as_secs_f32()
            ),
            Ok(false) => {
                failed += 1;
                format!(
                    "FAIL spike {topic}/{}: no \"{}\" within {} s, log {rel}",
                    run.name, run.marker, run.deadline_secs
                )
            }
            Err(e) => {
                failed += 1;
                format!("FAIL spike {topic}/{}: {e}, log {rel}", run.name)
            }
        };
        say(out, &line);
        results.push(line);
    }
    // 7. The summary.
    if failed == 0 {
        Ok(())
    } else {
        say(out, "");
        for line in &results {
            say(out, line);
        }
        Err(format!("spike {topic}: {failed} run(s) failed"))
    }
}

/// Prints the last [`LOG_TAIL_BYTES`] of the log at `path`, saying so when it cuts.
fn print_log(out: &mut dyn Write, path: &Path) {
    let bytes = match std::fs::read(path) {
        Ok(b) => b,
        Err(e) => {
            let _ = writeln!(out, "(cannot read the log {}: {e})", path.display());
            return;
        }
    };
    let tail = if bytes.len() > LOG_TAIL_BYTES {
        let _ = writeln!(out, "(log cut: the last 64 KiB of {} bytes)", bytes.len());
        &bytes[bytes.len() - LOG_TAIL_BYTES..]
    } else {
        &bytes[..]
    };
    let text = String::from_utf8_lossy(tail);
    let _ = write!(out, "{text}");
    if !text.ends_with('\n') {
        let _ = writeln!(out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::qemu::tests::temp;
    use std::cell::RefCell;
    use std::collections::HashMap;
    use std::fmt::Write as _;

    fn run_of(name: &str, arch: Arch, qemu: &[&str]) -> Run {
        Run {
            name: name.to_string(),
            arch,
            qemu: qemu.iter().map(|s| (*s).to_string()).collect(),
            marker: "DONE".to_string(),
            deadline_secs: 10,
            features: Vec::new(),
        }
    }

    fn strings(list: &[&str]) -> Vec<String> {
        list.iter().map(|s| (*s).to_string()).collect()
    }

    #[test]
    fn deny_args_keep_the_spikes_lockfile() {
        assert_eq!(
            deny_args(Path::new("/r"), "t"),
            strings(&[
                "deny",
                "--manifest-path",
                "spikes/t/Cargo.toml",
                "--locked",
                "--config",
                "/r/deny.toml",
                "check",
            ])
        );
    }

    #[test]
    fn qemu_args_aarch64_and_riscv64() {
        let a = run_of(
            "tcg",
            Arch::Aarch64,
            &["-M", "virt", "-cpu", "max", "-accel", "tcg"],
        );
        assert_eq!(
            qemu_args("t", &a, Path::new("/e/a.elf")),
            strings(&[
                "-nographic",
                "-monitor",
                "none",
                "-no-reboot",
                "-m",
                "256M",
                "-nic",
                "none",
                "-name",
                "xtask-spike-t-tcg",
                "-M",
                "virt",
                "-cpu",
                "max",
                "-accel",
                "tcg",
                "-kernel",
                "/e/a.elf",
            ])
        );
        let r = run_of(
            "big",
            Arch::Riscv64,
            &["-M", "virt", "-m", "1G", "-bios", "none"],
        );
        let args = qemu_args("t", &r, Path::new("/e/r.elf"));
        assert_eq!(
            args,
            strings(&[
                "-nographic",
                "-monitor",
                "none",
                "-no-reboot",
                "-nic",
                "none",
                "-name",
                "xtask-spike-t-big",
                "-M",
                "virt",
                "-m",
                "1G",
                "-bios",
                "none",
                "-kernel",
                "/e/r.elf",
            ])
        );
        assert!(!args.contains(&"256M".to_string()), "no -m 256M");
    }

    #[test]
    fn every_spike_run_has_no_network_and_a_name_tag() {
        let runs = parse(
            "entry-state",
            include_str!("../../spikes/entry-state/Cargo.toml"),
        )
        .unwrap();
        assert_ne!(runs.len(), 0);
        for run in &runs {
            let args = qemu_args("entry-state", run, Path::new("/e/x.elf"));
            let at = |flag: &str| -> Vec<usize> {
                (0..args.len()).filter(|&i| args[i] == flag).collect()
            };
            let nic = at("-nic");
            assert_eq!(nic.len(), 1, "{}: one -nic", run.name);
            assert_eq!(args[nic[0] + 1], "none", "{}", run.name);
            for flag in ["-netdev", "-net", "-device", "-serial", "-gdb", "-s"] {
                assert!(at(flag).is_empty(), "{}: no {flag}", run.name);
            }
            let name = at("-name");
            assert_eq!(name.len(), 1, "{}: one -name", run.name);
            assert_eq!(
                args[name[0] + 1],
                format!("xtask-spike-entry-state-{}", run.name)
            );
            assert_eq!(at("-m").len(), 1, "{}: one memory size", run.name);
            assert_eq!(at("-kernel").len(), 1, "{}: one kernel", run.name);
        }
    }

    /// A fake [`Steps`] that records the order of what it was asked to do.
    #[derive(Default)]
    struct Fake {
        events: RefCell<Vec<String>>,
        fail_toolchain: bool,
        /// Build variant `dir_name`s that fail.
        fail_build: Vec<&'static str>,
        /// Run names whose boot gives this; the others see their marker.
        boots: HashMap<&'static str, Result<bool, String>>,
        log: Option<Vec<u8>>,
        /// Topics whose `deny` fails.
        fail_deny: Vec<&'static str>,
        /// Every topic passed to `toolchain`, `build` or `deny`.
        topics_seen: RefCell<Vec<String>>,
        /// `<root>/target/spike/<topic>`, the only working directory a boot may get.
        expected_cwd: RefCell<Option<PathBuf>>,
    }

    impl Fake {
        fn events(&self) -> Vec<String> {
            self.events.borrow().clone()
        }
    }

    impl Steps for Fake {
        fn sweep(&self) -> Vec<Line> {
            self.events.borrow_mut().push("sweep".to_string());
            vec![Line::new(
                crate::doctor::Status::Ok,
                "spike",
                "leftover",
                "none",
            )]
        }

        fn toolchain(&self, _: &Path, topic: &str) -> Result<String, String> {
            self.topics_seen.borrow_mut().push(topic.to_string());
            self.events.borrow_mut().push("toolchain".to_string());
            if self.fail_toolchain {
                Err(format!("toolchain of {topic} is not installed"))
            } else {
                Ok("fake-1.0".to_string())
            }
        }

        fn build(&self, _: &Path, topic: &str, variant: &Variant) -> Result<PathBuf, String> {
            self.topics_seen.borrow_mut().push(topic.to_string());
            let name = variant.dir_name();
            self.events.borrow_mut().push(format!("build {name}"));
            if self.fail_build.contains(&name.as_str()) {
                Err(format!("build of {name} failed"))
            } else {
                Ok(PathBuf::from(format!("/elf/{name}")))
            }
        }

        fn boot(
            &self,
            _: &str,
            args: &[String],
            cwd: &Path,
            run: &Run,
            log: &Path,
        ) -> Result<bool, String> {
            let expected = self.expected_cwd.borrow().clone().expect("set by `go`");
            assert_eq!(cwd, expected);
            assert!(cwd.is_dir(), "the working directory exists");
            assert_eq!(log, cwd.join(format!("{}.log", run.name)));
            let kernel = args.last().unwrap();
            self.events
                .borrow_mut()
                .push(format!("boot {} {kernel}", run.name));
            let bytes = self
                .log
                .clone()
                .unwrap_or_else(|| b"guest output\n".to_vec());
            std::fs::write(log, bytes).unwrap();
            self.boots
                .get(run.name.as_str())
                .cloned()
                .unwrap_or(Ok(true))
        }

        fn deny(&self, _: &Path, topic: &str) -> Result<(), String> {
            self.topics_seen.borrow_mut().push(topic.to_string());
            self.events.borrow_mut().push(format!("deny {topic}"));
            if self.fail_deny.contains(&topic) {
                Err("advisory found".to_string())
            } else {
                Ok(())
            }
        }
    }

    const MANIFEST_HEAD: &str = "[package]\nname = \"t\"\nversion = \"0.1.0\"\n";

    /// A scratch repository root with `spikes/<topic>/Cargo.toml` listing `runs`
    /// (name, arch, features).
    fn root_with(dir: &str, topic: &str, runs: &[(&str, &str, &[&str])]) -> PathBuf {
        let root = temp(dir);
        let spike = root.join("spikes").join(topic);
        std::fs::create_dir_all(&spike).unwrap();
        let mut manifest = MANIFEST_HEAD.to_string();
        for (name, arch, features) in runs {
            let features: Vec<String> = features.iter().map(|f| format!("\"{f}\"")).collect();
            let _ = write!(
                manifest,
                "[[package.metadata.spike.run]]\nname = \"{name}\"\narch = \"{arch}\"\n\
                 qemu = [\"-M\", \"virt\"]\nmarker = \"DONE\"\ndeadline_secs = 10\n\
                 features = [{}]\n",
                features.join(", ")
            );
        }
        std::fs::write(spike.join("Cargo.toml"), manifest).unwrap();
        root
    }

    fn go(
        fake: &Fake,
        root: &Path,
        topic: &str,
        arch: Option<Arch>,
    ) -> (Result<(), String>, String) {
        *fake.expected_cwd.borrow_mut() = Some(root.join("target").join("spike").join(topic));
        let mut out = Vec::new();
        let result = run_with(fake, root, topic, arch, &mut out);
        (result, String::from_utf8(out).unwrap())
    }

    const THREE: &[(&str, &str, &[&str])] = &[
        ("a1", "aarch64", &[]),
        ("r1", "riscv64", &[]),
        ("r2", "riscv64", &["nobios"]),
    ];

    #[test]
    fn run_order_sweep_then_builds_then_boots() {
        let root = root_with("order", "t", THREE);
        let fake = Fake::default();
        let (result, out) = go(&fake, &root, "t", None);
        assert_eq!(result, Ok(()), "{out}");
        assert_eq!(
            fake.events(),
            [
                "sweep",
                "toolchain",
                "build aarch64",
                "build riscv64",
                "build riscv64+nobios",
                "boot a1 /elf/aarch64",
                "boot r1 /elf/riscv64",
                "boot r2 /elf/riscv64+nobios",
            ]
        );
        assert!(out.contains("fake-1.0"), "the toolchain is printed: {out}");
        assert!(
            out.contains("leftover"),
            "the sweep lines are printed: {out}"
        );
    }

    #[test]
    fn a_failed_build_boots_nothing() {
        let root = root_with("failbuild", "t", THREE);
        let fake = Fake {
            fail_build: vec!["riscv64"],
            ..Fake::default()
        };
        let (result, _) = go(&fake, &root, "t", None);
        let err = result.unwrap_err();
        assert!(err.contains("build of riscv64 failed"), "{err}");
        assert!(
            fake.events().iter().all(|e| !e.starts_with("boot")),
            "{:?}",
            fake.events()
        );
        // A failed toolchain query fails before any build or boot as well.
        let fake = Fake {
            fail_toolchain: true,
            ..Fake::default()
        };
        let (result, _) = go(&fake, &root, "t", None);
        assert!(result.unwrap_err().contains("not installed"));
        assert_eq!(fake.events(), ["sweep", "toolchain"]);
    }

    #[test]
    fn a_failed_run_does_not_stop_later_runs() {
        let root = root_with("failrun", "t", THREE);
        let fake = Fake {
            boots: HashMap::from([("a1", Ok(false)), ("r1", Err("cannot start".to_string()))]),
            ..Fake::default()
        };
        let (result, out) = go(&fake, &root, "t", None);
        assert!(result.is_err());
        let boots = fake
            .events()
            .into_iter()
            .filter(|e| e.starts_with("boot"))
            .count();
        assert_eq!(boots, 3, "{out}");
        assert!(out.contains("ok spike t/r2"), "{out}");
    }

    #[test]
    fn arch_filter_keeps_matching_runs_and_fails_when_none() {
        let root = root_with("arch", "t", THREE);
        let fake = Fake::default();
        let (result, _) = go(&fake, &root, "t", Some(Arch::Riscv64));
        assert_eq!(result, Ok(()));
        let events = fake.events();
        assert!(events.iter().all(|e| !e.contains("aarch64")), "{events:?}");
        assert_eq!(events.iter().filter(|e| e.starts_with("boot")).count(), 2);

        let root = root_with("arch-none", "t", &[("a1", "aarch64", &[])]);
        let fake = Fake::default();
        let (result, _) = go(&fake, &root, "t", Some(Arch::Riscv64));
        let err = result.unwrap_err();
        assert!(
            err.contains("aarch64"),
            "names the architectures it has: {err}"
        );
        assert!(fake.events().is_empty(), "nothing ran: {:?}", fake.events());
    }

    #[test]
    fn unknown_topic_lists_topics() {
        let root = root_with("unknown", "alpha", &[("a1", "aarch64", &[])]);
        std::fs::create_dir_all(root.join("spikes/zeta")).unwrap(); // no Cargo.toml
        std::fs::create_dir_all(root.join("spikes/beta")).unwrap();
        std::fs::write(root.join("spikes/beta/Cargo.toml"), MANIFEST_HEAD).unwrap();
        let fake = Fake::default();
        let (result, _) = go(&fake, &root, "nope", None);
        let err = result.unwrap_err();
        assert!(err.contains("nope"), "{err}");
        assert!(err.contains("alpha") && err.contains("beta"), "{err}");
        assert!(!err.contains("zeta"), "{err}");
        assert_eq!(fake.events(), Vec::<String>::new());
    }

    #[test]
    fn bad_topic_name_refused() {
        let root = root_with("badtopic", "t", &[("a1", "aarch64", &[])]);
        for bad in ["", "../t", "T", "-t", "a/b", "a_b", ".."] {
            let fake = Fake::default();
            let (result, _) = go(&fake, &root, bad, None);
            assert!(result.is_err(), "{bad:?} must be refused");
            assert!(fake.events().is_empty(), "{bad:?}");
        }
    }

    #[test]
    fn exit_status_is_failure_exactly_when_a_run_failed() {
        let root = root_with(
            "exit",
            "t",
            &[("a1", "aarch64", &[]), ("a2", "aarch64", &[])],
        );
        let (result, _) = go(&Fake::default(), &root, "t", None);
        assert_eq!(result, Ok(()));
        for failing in [("a1", Ok(false)), ("a2", Err("boom".to_string()))] {
            let fake = Fake {
                boots: HashMap::from([failing]),
                ..Fake::default()
            };
            let (result, _) = go(&fake, &root, "t", None);
            assert!(result.is_err());
        }
    }

    #[test]
    fn log_tail_is_cut_at_64_kib_and_says_so() {
        let root = root_with("tail", "t", &[("a1", "aarch64", &[])]);
        let mut log = b"FIRSTLINE\n".to_vec();
        log.extend(std::iter::repeat_n(b'x', LOG_TAIL_BYTES));
        log.extend(b"\nLASTLINE\n");
        let fake = Fake {
            log: Some(log),
            ..Fake::default()
        };
        let (_, out) = go(&fake, &root, "t", None);
        assert!(!out.contains("FIRSTLINE"), "the head is cut");
        assert!(out.contains("LASTLINE"));
        assert!(out.contains("64 KiB"), "says it cut");
        // A short log is printed whole and without the note.
        let fake = Fake::default();
        let (_, out) = go(&fake, &root, "t", None);
        assert!(out.contains("guest output"));
        assert!(!out.contains("64 KiB"), "{out}");
    }

    #[test]
    fn result_lines() {
        let root = root_with(
            "lines",
            "t",
            &[
                ("good", "aarch64", &[]),
                ("late", "aarch64", &[]),
                ("dead", "aarch64", &[]),
            ],
        );
        let fake = Fake {
            boots: HashMap::from([
                ("late", Ok(false)),
                ("dead", Err("cannot start `qemu`".to_string())),
            ]),
            ..Fake::default()
        };
        let (_, out) = go(&fake, &root, "t", None);
        let line = |prefix: &str| -> String {
            out.lines()
                .find(|l| l.starts_with(prefix))
                .unwrap_or_else(|| panic!("no line starting {prefix:?} in {out}"))
                .to_string()
        };
        let ok = line("ok spike t/good: ");
        assert!(ok.starts_with("ok spike t/good: \"DONE\" after "), "{ok}");
        assert!(ok.ends_with(" s"), "{ok}");
        assert_eq!(
            line("FAIL spike t/late"),
            "FAIL spike t/late: no \"DONE\" within 10 s, log target/spike/t/late.log"
        );
        assert_eq!(
            line("FAIL spike t/dead"),
            "FAIL spike t/dead: cannot start `qemu`, log target/spike/t/dead.log"
        );
    }

    /// Adds a second spike `topic` with the given manifest text to `root`.
    fn add_spike(root: &Path, topic: &str, manifest: &str) {
        let dir = root.join("spikes").join(topic);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(dir.join("Cargo.toml"), manifest).unwrap();
    }

    fn check_it(fake: &Fake, root: &Path) -> (Result<(), String>, String) {
        let mut out = Vec::new();
        let result = check_with(fake, root, &mut out);
        (result, String::from_utf8(out).unwrap())
    }

    #[test]
    fn check_builds_each_variant_then_denies() {
        let root = root_with("check-order", "t", THREE);
        let fake = Fake::default();
        let (result, out) = check_it(&fake, &root);
        assert_eq!(result, Ok(()), "{out}");
        assert_eq!(
            fake.events(),
            [
                "toolchain",
                "build aarch64",
                "build riscv64",
                "build riscv64+nobios",
                "deny t",
            ],
            "no sweep and no boot"
        );
        for step in ["metadata", "build aarch64", "build riscv64+nobios", "deny"] {
            assert!(
                out.lines()
                    .any(|l| l.starts_with("ok spike t") && l.contains(step)),
                "an ok line for {step}: {out}"
            );
        }
    }

    #[test]
    fn check_runs_every_spike_after_one_fails() {
        let root = root_with("check-all", "a", &[("a1", "aarch64", &[])]);
        add_spike(
            &root,
            "b",
            "[package]\nname = \"b\"\nbogus = 1\n[[package.metadata.spike.run]]\nname = \"!\"\n",
        );
        add_spike(
            &root,
            "c",
            &std::fs::read_to_string(root.join("spikes/a/Cargo.toml")).unwrap(),
        );
        // `a` fails its build, `b` its metadata, `c` its deny.
        let fake = Fake {
            fail_build: vec!["aarch64"],
            fail_deny: vec!["c"],
            ..Fake::default()
        };
        let (result, out) = check_it(&fake, &root);
        let err = result.unwrap_err();
        assert!(err.contains('3'), "counts the failed spikes: {err}");
        let events = fake.events();
        assert!(events.contains(&"deny a".to_string()), "{events:?}");
        assert!(events.contains(&"deny c".to_string()), "{events:?}");
        assert!(events.contains(&"build aarch64".to_string()));
        assert!(
            out.lines()
                .any(|l| l.starts_with("FAIL spike a") && l.contains("build")),
            "{out}"
        );
        assert!(
            out.lines()
                .any(|l| l.starts_with("FAIL spike b") && l.contains("metadata")),
            "{out}"
        );
        assert!(
            out.lines()
                .any(|l| l.starts_with("FAIL spike c") && l.contains("deny")),
            "{out}"
        );
        assert!(
            out.find("spike a").unwrap() < out.find("spike b").unwrap(),
            "name order"
        );
    }

    #[test]
    fn check_with_no_spike_succeeds_and_says_so() {
        let root = temp("check-none");
        std::fs::create_dir_all(root.join("spikes")).unwrap();
        let fake = Fake::default();
        let (result, out) = check_it(&fake, &root);
        assert_eq!(result, Ok(()));
        assert!(out.contains("no spike"), "{out}");
        assert_eq!(fake.events(), Vec::<String>::new());
        // No `spikes/` directory at all is the same.
        let root = temp("check-no-dir");
        let (result, out) = check_it(&fake, &root);
        assert_eq!(result, Ok(()));
        assert!(out.contains("no spike"), "{out}");
    }

    #[test]
    fn check_reports_bad_spike_names_and_never_passes_them_on() {
        let root = root_with("check-badname", "good", &[("a1", "aarch64", &[])]);
        let manifest = std::fs::read_to_string(root.join("spikes/good/Cargo.toml")).unwrap();
        add_spike(&root, "Foo_Bar", &manifest);
        add_spike(&root, "x; rm -rf", &manifest);
        let fake = Fake::default();
        let (result, out) = check_it(&fake, &root);
        let err = result.unwrap_err();
        assert!(err.contains("2 of 3"), "{err}");
        for bad in ["Foo_Bar", "x; rm -rf"] {
            let want = format!("FAIL spike {bad:?}: bad spike name");
            assert!(out.lines().any(|l| l.starts_with(&want)), "{want}: {out}");
        }
        let seen = fake.topics_seen.borrow().clone();
        assert!(seen.iter().all(|t| t == "good"), "{seen:?}");
        assert!(seen.contains(&"good".to_string()), "good is still checked");
        // `spike run` lists only the valid names.
        let (result, _) = go(&fake, &root, "nope", None);
        let err = result.unwrap_err();
        assert!(err.contains("good"), "{err}");
        assert!(!err.contains("Foo_Bar") && !err.contains("rm -rf"), "{err}");
    }

    #[cfg(unix)]
    #[test]
    fn check_reports_a_non_utf8_spike_name() {
        use std::os::unix::ffi::OsStrExt;
        let root = root_with("check-nonutf8", "good", &[("a1", "aarch64", &[])]);
        let dir = root
            .join("spikes")
            .join(std::ffi::OsStr::from_bytes(b"bad\xff"));
        if std::fs::create_dir_all(&dir).is_err() {
            eprintln!("skipped: this file system refuses a non-UTF-8 name");
            return;
        }
        std::fs::write(dir.join("Cargo.toml"), MANIFEST_HEAD).unwrap();
        let fake = Fake::default();
        let (result, out) = check_it(&fake, &root);
        assert!(result.unwrap_err().contains("1 of 2"));
        assert!(
            out.contains("FAIL spike \"bad\\xFF\": bad spike name"),
            "{out}"
        );
        assert!(fake.topics_seen.borrow().iter().all(|t| t == "good"));
    }

    #[test]
    fn check_skips_a_topic_without_cargo_toml() {
        let root = root_with("check-skip", "t", &[("a1", "aarch64", &[])]);
        std::fs::create_dir_all(root.join("spikes/notes")).unwrap();
        let fake = Fake::default();
        let (result, out) = check_it(&fake, &root);
        assert_eq!(result, Ok(()), "{out}");
        assert!(!out.contains("notes"), "{out}");
        assert!(fake.events().iter().all(|e| !e.contains("notes")));
        assert_eq!(
            fake.events()
                .iter()
                .filter(|e| e.starts_with("deny"))
                .count(),
            1
        );
    }
}
