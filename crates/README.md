# crates/

Status: Living (2026-12-14). The four crates of the core and the rules that keep their shape ([ADR 0010](../docs/adr/0010-crate-and-workspace-layout.md) decision 1).

## When this applies

- You add or change a crate, its dependencies or its lint attributes.
- You wonder why a lint, a target or a dependency check treats these crates differently from `xtask`.

## Contents

- `README.md`: this file.
- `clippy.toml`: the clippy configuration for the four crates. It sets `check-private-items = true`, so a private `unsafe fn` without a `# Safety` section fails in `hw` and `kernel-image`. The root `clippy.toml` cannot set it: the option is global to the file, and in the root it also enables two pedantic documentation lints for every private and test function, mostly in `xtask`. Clippy reads the file nearest the package, so the root file still applies to `xtask`.
- [`abi/`](abi/README.md): the interface shared between the kernel and its users; `forbid(unsafe_code)`.
- [`kernel/`](kernel/README.md): the architecture-independent logic; `forbid(unsafe_code)`.
- [`hw/`](hw/README.md): hardware access, one module per architecture; `deny(unsafe_code)` with allowed modules.
- [`kernel-image/`](kernel-image/README.md): the bootable `no_main` binary; `deny(unsafe_code)` with one allowed module.

## Layering

`abi` <- `kernel` <- `hw` <- `kernel-image`: each crate depends on those to its left and on nothing to its right. All four are built for the three bare-metal triples; the table of which crate is built for which is in `xtask/src/targets.rs`.

## What guards the shape

- `cargo xtask check-unsafe`: each member has `[lints] workspace = true` and the root attributes its crate needs, and `unsafe_code` is allowed only in the modules of the approved list in `xtask/src/check_unsafe.rs`. Crate roots come from `cargo metadata`, so a manifest `[lib]`, `[[bin]]` or `build =` path is covered, and a root outside the member's directory is a finding. The check reports an `unsafe_code` token in a macro, any `include!`-family identifier or `path` among macro tokens in a core crate, any `#[path]` on a `mod` (also in `cfg_attr`, `r#path` included) and a symlink. Every library root also carries `#![doc(test(attr(forbid(unsafe_code))))]`, because doctests do not inherit the crate's attributes. Known limits: a path package outside the workspace named like a core crate passes `deny-core.toml`, which matches by name, and `unsafe` in an exported `macro_rules!` body of one core crate is not seen in another.
- `cargo xtask clippy`: the host run and one run per triple over the crates built for it.
- `cargo xtask deny`: runs `cargo deny` with `deny.toml` (the `wrappers` bans that keep `kernel` and `hw` from being used by the wrong crate) and with `deny-core.toml` (the allowlist: an unlisted member or external crate fails).

`cargo deny` does not catch a member's own `build.rs` ([ADR 0011](../docs/adr/0011-external-crate-dependencies.md) decision 7); `check-unsafe` requires the member's level attributes on it, and review covers the rest.
