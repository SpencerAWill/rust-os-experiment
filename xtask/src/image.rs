//! `cargo xtask build --arch <a>` and `cargo xtask run --arch <a> [--panic]`: build the kernel
//! image and boot it under QEMU. Parsing and the architecture check come first; the build and the
//! boot are wired in later steps of chunk 020.

use crate::targets::Arch;

/// Fails, naming the issue that adds the image, for an architecture with no image yet.
pub(crate) fn check_runnable(arch: Arch) -> Result<(), String> {
    match arch {
        Arch::Riscv64 => Ok(()),
        Arch::X86_64 => Err("no x86_64 kernel image yet: it comes with #114".to_string()),
        Arch::Aarch64 => Err("no aarch64 kernel image yet: it comes with #113".to_string()),
    }
}

/// `cargo xtask build --arch <arch>`.
pub(crate) fn build(arch: Arch) -> Result<(), String> {
    check_runnable(arch)?;
    Err("build is not wired yet".to_string())
}

/// `cargo xtask run --arch <arch> [--panic]`.
pub(crate) fn run(arch: Arch, _panic: bool) -> Result<(), String> {
    check_runnable(arch)?;
    Err("run is not wired yet".to_string())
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
        // Mutation: the two issue numbers swapped, or `Ok` for either.
        let x86 = super::check_runnable(Arch::X86_64).unwrap_err();
        assert!(x86.contains("#114"), "{x86}");
        assert!(!x86.contains("#113"), "{x86}");
        let arm = super::check_runnable(Arch::Aarch64).unwrap_err();
        assert!(arm.contains("#113"), "{arm}");
        assert!(!arm.contains("#114"), "{arm}");
        assert_eq!(super::check_runnable(Arch::Riscv64), Ok(()));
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

    #[test]
    fn build_and_run_stop_before_any_process_for_unbuilt_arches() {
        // R2: the failure comes from `build`/`run` themselves, naming the issue.
        assert!(super::build(Arch::Aarch64).unwrap_err().contains("#113"));
        assert!(
            super::run(Arch::X86_64, false)
                .unwrap_err()
                .contains("#114")
        );
    }
}
