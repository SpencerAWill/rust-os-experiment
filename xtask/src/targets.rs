//! The core crates and the bare-metal triples each is built for (ADR 0010).

/// One crate of the core and how it is built.
pub(crate) struct CoreCrate {
    /// The package name.
    pub(crate) name: &'static str,
    /// Whether it is a `no_main` binary, which a host build cannot link.
    pub(crate) no_main: bool,
}

/// The bare-metal triples every core crate is built for.
#[allow(dead_code)] // read by the per-triple clippy of a later step
pub(crate) const TRIPLES: [&str; 3] = [
    "x86_64-unknown-none",
    "aarch64-unknown-none-softfloat",
    "riscv64imac-unknown-none-elf",
];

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

#[cfg(test)]
mod tests {
    use super::*;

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
