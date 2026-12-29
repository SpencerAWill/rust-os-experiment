# 046: split `entry` and `boot` of `kernel-image` into modules (summary)

## What we are building

The two big files of the boot image, `entry.rs` (795 lines) and `boot.rs` (486), are cut into small modules by job: start stubs, per-architecture glue, the arena, the Limine requests and the paging memory under `entry/`; the `paging` and `entry` scenarios under `boot/`. Nothing the image does changes.

## Why

New boot code has no obvious place to go, and about two thirds of each file is x86_64-only code that sits among shared code, marked with a `cfg` on every item.

## Diagram

```mermaid
flowchart TD
  E["entry.rs (facade: mod + pub(crate) use)"] --> S[start: stubs, rust_entry]
  E --> A[arch: console, park, traps, enter_user]
  E --> AR[arena: .arena section]
  E --> L["limine (x86_64)"]
  E --> P["paging (x86_64)"]
  L -->|raw response| P
  B["boot.rs: kmain"] --> BP[paging_checks]
  B --> BU[user_mode]
```

## What changes for a reader of the code

- `entry.rs` is only the list of what the rest of the image may call; the code is in `entry/`.
- `boot.rs` keeps `kmain` and the small scenarios; `boot/paging_checks.rs` and `boot/user_mode.rs` hold the long ones.
- x86_64-only files carry one `cfg` on their `mod` line instead of one per item.
- `main.rs` and the approved `unsafe` list are unchanged: submodules inherit `entry`'s `allow(unsafe_code)`.

## What the maintainer needs to decide or understand

Two of my calls to confirm: the raw Limine response is private to `entry`, with the "not after the switch" guard as the only way to it; and `hext` and `fault` stay in `boot.rs` because they are tiny. After reading, you should be able to say why the facade lets files move without touching `trap.rs` or `panic.rs`.
