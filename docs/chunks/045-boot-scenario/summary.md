# 045: one build-time boot scenario in place of the `boot-*` features (summary)

## What we are building

The boot image picks what it does after its banner (normal, panic, fault, paging, entry, hext) from one build-time value, `BOOT_SCENARIO`, instead of five Cargo features that override each other. `cargo xtask run` keeps its flags and sets the value for you.

## Why

The five features are meant to add up, but they do not: each one says "unless panic or fault or ...". About 40 long `cfg` predicates repeat that, and every new boot step makes them longer. A scenario behind a feature that CI never builds alone can also break unseen, which happened in chunk 044.

## Diagram

```mermaid
flowchart LR
  X[xtask run --fault] -->|BOOT_SCENARIO=fault| B[cargo build]
  B --> C["const SCENARIO (kernel::boot_scenario)"]
  C --> M["kmain: match SCENARIO"]
  M --> S[normal / panic / fault / paging / entry / hext]
```

## What changes for a reader of the code

- `kernel::boot_scenario`: the enum, its names and the parser, tested on the host.
- `kernel-image` `boot.rs`, `entry.rs`, `trap.rs`: `cfg` on features becomes `match` on the constant; only `target_arch` stays a `cfg`.
- `hw`: the `test-*` features are gone, so the test routines are always built.
- `xtask` `image.rs`: sets `BOOT_SCENARIO` and puts the name in the build's hash.

## What the maintainer needs to decide or understand

The cost: the user-mode test program, the fault routine and the H-extension probe now ship in the normal image. The gain: every scenario is linted in every build. If `hw`'s test code does not compile on some target, the chunk stops and asks rather than switching approach. After reading, you should be able to say why an environment variable cannot go in a `cfg` and what the constant does instead.
