# crates/kernel/

Status: Living (2026-12-30). The architecture-independent kernel logic, in safe code: panic report and boot banner formatting, a bounded poll, the capability table over memory ranges, and the frame allocator and page-table logic for x86_64, aarch64 and riscv64.

## When this applies

- You add kernel logic that needs no hardware access.

## Contents

- `README.md`: this file.
- `Cargo.toml`: the package; depends on `abi`.
- `src/`: `lib.rs`, with `#![no_std]` and `#![forbid(unsafe_code)]`.
- `src/report.rs`: `panic_report` and `banner`, formatting over `core::fmt::Write`.
- `src/poll.rs`: `poll_until`, a poll bounded by a call count.
- `src/hext.rs`: `HextProbe` and the pure formatter of the `hext:` lines for the H-extension check (chunk 044).
- `src/boot_scenario.rs`: `BootScenario`, `NAMES` and the `const fn` `BootScenario::parse` for the `BOOT_SCENARIO` build variable (chunk 045); an unknown name is a compile error.
- `src/cap/`: the capability table (chunk 031): `mod.rs` (`Kind`, `Rights`), `table.rs` (`Table`: `new`, `derive`, `delete`, `inspect`, and the boot-only `insert_root`), `demo.rs` (`boot_demo`, the `cap:` lines printed at boot), and test-only `model.rs` (a reference model compared over every state reachable in a bounded number of operations, with nine broken variants it must reject) and `kani.rs` (a bounded Kani harness, `cfg(kani)`). One flat table, no lock, `&mut self`.
- `src/mem/`: physical memory (chunk 033): `frame/mod.rs` (with the test-only `model.rs` and the `cfg(kani)` `kani.rs`; `Allocator<FRAMES>`, a frame allocator with one flag per frame over a fixed arena: `new`, `alloc`, `free`, `allocated`, `is_allocated`, and the free function `arena_contains`; `NewError`, `AllocError`, `FreeError`), `paging.rs` (`Perms`, `TableMemory`, `Format`, `Mapper`: `new`, `new_aarch64`, `new_riscv64`, `map`, `map_device`, `translate`, `alloc_frame`; `MapError`; 4 KiB pages, 4 levels, 3 on riscv64) with the entry formats in `paging/x86_64.rs`, `paging/aarch64.rs` and `paging/riscv64.rs`, `layout.rs` (the high-half layout of aarch64 and riscv64: `Layout` with the values `AARCH64` and `RISCV64` and its `phys_to_virt`, `virt_to_phys`, `in_ram`, `map_kernel`, `check_kernel_map`) and `image.rs` (`image_frame_allowed`, `user_only`, `UserMapPolicy`, `Refusal`). `&mut self`, no lock.
- `src/hook.rs`: the `Hooks` trait with the five hook functions of ADR 0009 and `NoHooks`, whose bodies are empty until M5 (chunk 036).
- `src/call.rs`: the user-call dispatch of chunk 036: `CallFrame`, `handle` (hooks, the entry check, `Outcome`), `EntryCheck` and the test constants and `entry:` line texts; `trap::on_trap` and `trap::Resume` make the park-or-resume decision. Chunk 038 adds `CallFrame` for `X86Frame` (`SYSCALL` vector 256; arguments in `rdi rsi rdx r10 r8 r9`), `CALL_CHECK_SLOW`, `Outcome::ResumeFull` (`Resume` value 2), `Stage::CheckSlow` with `Stage::to_u8` and `from_u8`, and the `flags` check. `trap.rs` has the user descriptors, `STAR`, `FMASK`, `return_flags` and `canonical48`.
- `src/trap.rs`: the trap frames (`X86Frame`, `Aarch64Frame`, `Riscv64Frame`, `#[repr(C)]` with const layout assertions), the `Frame` trait with the cause-name tables, `report` (the `trap:` fault report), the nested-trap `Guard`, and the x86_64 GDT, TSS and IDT encoders (pure functions; chunk 032).

`hw` and `kernel-image` may depend on this crate and no other crate may (`wrappers` in `deny.toml`). See [ADR 0010](../../docs/adr/0010-crate-and-workspace-layout.md) decision 1 and [`crates/README.md`](../README.md).
