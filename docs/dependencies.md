# Dependencies from outside the workspace

Status: Living (2026-12-14). The table of crates admitted into core and guest crates under [ADR 0011](adr/0011-external-crate-dependencies.md); the rule, the admission criteria and the checks are the ADR's, the evidence behind it is [the external-crates note](research/external-crates/README.md).

A chunk that admits a crate adds, in the same pull request, its row here, its `[workspace.dependencies]` entry, the member's `workspace = true` line and its entry in the allowlist file (the second `deny.toml`, [ADR 0011](adr/0011-external-crate-dependencies.md) decision 4). A crate's transitive crates each get a row. A bump of a version changes its row, its allow entry and `Cargo.lock` together.

## Columns

| Column | Content |
|---|---|
| Crate | The name, which the `deny.toml` entry repeats |
| Version | Exact, as in `Cargo.lock` |
| Features | The features enabled, with `default-features = false` stated |
| Licence | As `cargo deny list` reports it |
| Used by, and targets | The workspace crates that depend on it (or "via `<crate>`"), and the target gate |
| Why, and the cost of our own | What it replaces, and what writing it ourselves would cost |
| `unsafe` | Blocks, functions, impls and traits, with the method ([ADR 0011](adr/0011-external-crate-dependencies.md#decision)) |
| Build-time code | None, or each build script and proc-macro |
| Maintenance | Release date, repository state and advisories, at admission or the last bump |
| Admitted | The chunk and issue, and the date |

## Rows

None. No crate is admitted for M2: every candidate examined (`limine`, `bitflags`, `spin` and the serial-port crates) lost on the criteria or is left to the chunk that needs it ([D.1](research/external-crates/d-rule.md#d1-the-criteria-applied-to-each-candidate)).

Host tools (`xtask`, `spikes/`) and dev-dependencies are outside this table.
