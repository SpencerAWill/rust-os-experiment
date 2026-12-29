# 047: Boot a release-profile image and decide on overflow checks (summary)

## What we are building

`cargo xtask build` and `run` get a `--release` flag, and CI's `boot` job repeats every boot it already runs (normal, panic, fault, entry or paging) with an optimized image, on all three architectures. Integer overflow checks stay on in both profiles, and the release profile says so in `Cargo.toml`.

## Why

Only the unoptimized image is ever booted. A fault that appears only under optimization, likely in the `unsafe` and assembly code, would go unseen until much later.

## Diagram

```mermaid
flowchart LR
  X["xtask run --release"] --> C["cargo rustc --release"]
  P["Cargo.toml: profile.release overflow-checks = true"] --> C
  C --> E["release ELF"]
  E --> Q["QEMU boot, same checks as dev"]
  CI["CI boot job: each scenario, dev then release"] --> X
```

## What changes for a reader of the code

- `xtask/src/image.rs`: the flag, and `build_args` adds `--release` before `--`.
- Root `Cargo.toml`: a `[profile.release]` with the setting and the reason.
- `.github/workflows/ci.yml`: release steps in the `boot` job; no job or required check is added.
- A host test that an overflow panics, run in both profiles.
- Book, `xtask` README and changelog describe the flag.

## What the maintainer needs to decide or understand

You chose on in both profiles, over your first lean of off. Two of my calls to confirm: the booted image's own overflow state is not observed, since it follows from the profile and the host test checks the same one; and the log path `target/run/<arch>.log` is shared by both profiles. After reading, you should be able to say what a release boot catches that the dev boot cannot.
