//! The core crates and the bare-metal triples each is built for (ADR 0010).

/// One crate of the core and how it is built.
pub(crate) struct CoreCrate {
    /// The package name.
    pub(crate) name: &'static str,
    /// Whether it is a `no_main` binary, which a host build cannot link.
    pub(crate) no_main: bool,
}

/// The bare-metal triples every core crate is built for.
pub(crate) const TRIPLES: [&str; 3] = [
    "x86_64-unknown-none",
    "aarch64-unknown-none-softfloat",
    "riscv64imac-unknown-none-elf",
];

/// What booting the image of one architecture under QEMU needs (spec 020 section 4.1).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct RunFacts {
    /// The QEMU binary.
    pub(crate) qemu: &'static str,
    /// The machine arguments, between `COMMON` and `-kernel`.
    pub(crate) machine_args: &'static [&'static str],
    /// The address the image is linked at; the banner prints it.
    pub(crate) load_address: usize,
}

/// A CPU architecture the kernel image is built for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Arch {
    /// 64-bit x86.
    X86_64,
    /// 64-bit Arm.
    Aarch64,
    /// 64-bit RISC-V.
    Riscv64,
}

impl Arch {
    /// Every architecture, in table order.
    pub(crate) const ALL: [Arch; 3] = [Arch::X86_64, Arch::Aarch64, Arch::Riscv64];

    /// The name used on the command line.
    pub(crate) fn name(self) -> &'static str {
        match self {
            Arch::X86_64 => "x86_64",
            Arch::Aarch64 => "aarch64",
            Arch::Riscv64 => "riscv64",
        }
    }

    /// The bare-metal triple, one of [`TRIPLES`].
    pub(crate) fn triple(self) -> &'static str {
        match self {
            Arch::X86_64 => TRIPLES[0],
            Arch::Aarch64 => TRIPLES[1],
            Arch::Riscv64 => TRIPLES[2],
        }
    }

    /// How to boot the image of this architecture, or `None` while it has no image.
    pub(crate) fn run_facts(self) -> Option<RunFacts> {
        match self {
            Arch::Riscv64 => Some(RunFacts {
                qemu: "qemu-system-riscv64",
                machine_args: &["-M", "virt", "-smp", "1", "-bios", "default"],
                load_address: 0x8020_0000,
            }),
            Arch::Aarch64 => Some(RunFacts {
                qemu: "qemu-system-aarch64",
                machine_args: &[
                    "-M",
                    "virt,gic-version=3",
                    "-cpu",
                    "cortex-a72",
                    "-smp",
                    "1",
                ],
                load_address: 0x4020_0000,
            }),
            Arch::X86_64 => None,
        }
    }

    /// The architecture called `name` on the command line, matched exactly.
    pub(crate) fn from_name(name: &str) -> Option<Arch> {
        Arch::ALL.into_iter().find(|a| a.name() == name)
    }
}

/// The core crates, in dependency order.
pub(crate) const CORE_CRATES: &[CoreCrate] = &[
    CoreCrate {
        name: "abi",
        no_main: false,
    },
    CoreCrate {
        name: "kernel",
        no_main: false,
    },
    CoreCrate {
        name: "hw",
        no_main: false,
    },
    CoreCrate {
        name: "kernel-image",
        no_main: true,
    },
];

/// The `--exclude <name>` arguments that keep each `no_main` crate out of a host run.
pub(crate) fn host_excludes(table: &[CoreCrate]) -> Vec<String> {
    table
        .iter()
        .filter(|c| c.no_main)
        .flat_map(|c| ["--exclude".to_string(), c.name.to_string()])
        .collect()
}

/// The `cargo` arguments of the clippy run for each bare-metal triple, in order, with the triple.
/// No `--all-targets`: a bare-metal target has no test harness.
pub(crate) fn triple_clippy_args(table: &[CoreCrate]) -> Vec<(&'static str, Vec<String>)> {
    TRIPLES
        .iter()
        .map(|&triple| {
            let mut args = vec!["clippy".to_string()];
            for c in table {
                args.extend(["-p".to_string(), c.name.to_string()]);
            }
            args.extend(
                ["--target", triple, "--all-features", "--", "-D", "warnings"].map(String::from),
            );
            (triple, args)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mutation: a variant left out of `Arch::ALL` or listed twice. The wildcard-free `match`
    /// stops compiling when a variant is added, so `ALL` and the arm count are revisited.
    #[test]
    fn arch_all_lists_every_variant_once() {
        let arms = |a: Arch| match a {
            Arch::X86_64 => 0,
            Arch::Aarch64 => 1,
            Arch::Riscv64 => 2,
        };
        let mut seen = [false; 3];
        for a in Arch::ALL {
            let i = arms(a);
            assert!(!seen[i], "{a:?} listed twice in Arch::ALL");
            seen[i] = true;
        }
        assert!(
            seen.iter().all(|&s| s),
            "Arch::ALL misses a variant: {seen:?}"
        );
        assert_eq!(Arch::ALL.len(), seen.len());
    }

    const FAKE: &[CoreCrate] = &[
        CoreCrate {
            name: "lib-one",
            no_main: false,
        },
        CoreCrate {
            name: "bin-one",
            no_main: true,
        },
        CoreCrate {
            name: "lib-two",
            no_main: false,
        },
    ];

    /// Mutation: wrong triple order, a missing crate, `--all-targets` added, or the flags moved.
    #[test]
    fn triple_clippy_runs_each_triple_over_the_table_crates() {
        let runs = triple_clippy_args(FAKE);
        assert_eq!(runs.len(), TRIPLES.len());
        for ((triple, args), expected) in runs.iter().zip(TRIPLES) {
            assert_eq!(*triple, expected);
            assert_eq!(
                *args,
                [
                    "clippy",
                    "-p",
                    "lib-one",
                    "-p",
                    "bin-one",
                    "-p",
                    "lib-two",
                    "--target",
                    expected,
                    "--all-features",
                    "--",
                    "-D",
                    "warnings"
                ]
            );
            assert!(!args.iter().any(|a| a == "--all-targets"));
        }
    }

    /// Mutation: a fixed crate list instead of the table.
    #[test]
    fn triple_clippy_with_an_empty_table_names_no_package() {
        for (_, args) in triple_clippy_args(&[]) {
            assert!(!args.iter().any(|a| a == "-p"));
        }
    }

    /// Mutation: ignoring `no_main` (excluding nothing, or everything).
    #[test]
    fn excludes_exactly_the_no_main_crate() {
        assert_eq!(host_excludes(FAKE), ["--exclude", "bin-one"]);
    }

    /// Mutation: always emitting a fixed name instead of reading the table.
    #[test]
    fn excludes_nothing_without_a_no_main_crate() {
        assert_eq!(host_excludes(&FAKE[..1]), Vec::<String>::new());
        assert_eq!(host_excludes(&[]), Vec::<String>::new());
    }

    /// Mutation: one `--exclude` followed by several names (cargo takes one per flag).
    #[test]
    fn repeats_the_flag_per_no_main_crate() {
        let table = [
            CoreCrate {
                name: "a",
                no_main: true,
            },
            CoreCrate {
                name: "b",
                no_main: true,
            },
        ];
        assert_eq!(host_excludes(&table), ["--exclude", "a", "--exclude", "b"]);
    }

    /// Mutation: marking a different crate `no_main`, or dropping the flag from the real table.
    #[test]
    fn real_table_has_kernel_image_as_the_only_no_main() {
        let no_main: Vec<_> = CORE_CRATES
            .iter()
            .filter(|c| c.no_main)
            .map(|c| c.name)
            .collect();
        assert_eq!(no_main, ["kernel-image"]);
        let names: Vec<_> = CORE_CRATES.iter().map(|c| c.name).collect();
        assert_eq!(names, ["abi", "kernel", "hw", "kernel-image"]);
        assert_eq!(
            TRIPLES,
            [
                "x86_64-unknown-none",
                "aarch64-unknown-none-softfloat",
                "riscv64imac-unknown-none-elf"
            ]
        );
    }
}
