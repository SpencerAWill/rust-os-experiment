# 033: Frame allocator and x86_64 page tables with user pages

- **Status:** Implemented (PR #212, 2026-12-24)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** chunk 032 (merged); blocks #197 · **Decides:** no ADR
- **Issue:** #199, the chunk issue (the pull request closes it)
- **Estimated size:** about 900 changed lines, excluding tests, lockfiles and generated files (`kernel` allocator 120, paging logic 280; `hw` x86_64 150; `kernel-image` 120; link script 15; `xtask` `--paging` 120; CI and README rows 30; the two hosts' tests and the Kani harness are extra)

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

"Mine" marks a decision the maintainer has not made; the grill takes each one. Decided by the maintainer on 2026-12-23: the arena's physical base comes from one Limine Executable Address request, with no HHDM and no memory map (§4.2); the user-page test is a `boot-paging` feature with `cargo xtask run --paging` and its own CI step, not part of every boot (§4.7; this is not what the main session recommended); a user page in the upper half is refused (§4.4); the arena is 1 MiB, 256 frames, in the image (§4.2).

## 1. Summary

The core gets a frame allocator over a fixed arena in its own image, and on x86_64 it builds 4-level page tables from that arena, loads them into CR3, keeps mapping itself with the image's segment permissions, and maps one user page. It runs now because #197 cannot enter ring 3 while Limine's tables hold the core as supervisor-only. At the end, `cargo xtask run --arch x86_64 --paging` shows the switch, a user page read back, and a refused upper-half mapping; the allocator and the walk logic are tested on the host.

## 2. Goals and non-goals

Goals:

- A safe frame allocator of 4 KiB frames over a fixed arena, with a reference-model test and a Kani harness.
- Safe page-table logic (entry encoding, the 4-level walk, `map` and `translate`) over a table-memory accessor trait, host-tested with a `Vec`-backed accessor.
- On x86_64, the core switches to tables it built, still runs, and a user page it mapped reads back.
- aarch64 and riscv64 build the allocator and nothing else: their MMU stays off (aarch64 `SCTLR_EL1.M` = 0, riscv64 `satp` = Bare), which is what #196 needs.

Non-goals:

- No memory-map discovery (Limine's memory map, the devicetree), no HHDM, no huge pages, no multicore, no `map` as a core call and no per-domain address spaces (ADR 0007's map operation, ADR 0012's lock obligation).
- The capability table of chunk 031 is not wired to the allocator; how a `Memory` capability's range maps to frames is a later chunk.
- No MMU on aarch64 or riscv64 (a follow-up once a guest needs isolation there).
- No user-mode entry (#197). The user page is mapped and read back from ring 0 only.
- No freeze of the allocator's or mapper's types: ADR 0007 has not named them.

## 3. Guide-level explanation

`cargo xtask run --arch x86_64 --paging` builds with `boot-paging`, boots, and passes only if the serial log, after the banner and `cap: all checks passed`, shows lines like these (values are examples):

```text
mm: arena phys=0x0000000001a00000 frames=255
mm: tables switched cr3=0x0000000001a00000
mm: user page 0x0000000040000000 -> 0x0000000001aff000 read back 0xa5a5a5a5a5a5a5a5
mm: refused 0xffff800000000000 UpperHalf
mm: refused 0x0000000001a00000 TableFrame
mm: refused 0x0000000001a01000 TableFrame
mm: all checks passed
```

A failure prints `mm: FAIL <what>`. A fault after the switch (a page missing from the new tables) prints chunk 032's `trap:` report, with `cr2` naming the page.

## 4. Reference-level design

### 4.1 Where the code goes

- **`kernel`** (safe), new module `mem` with `frame` (the allocator) and `paging` (the x86_64 entry encoding, walk and `map`). Both compile on every target so host tests cover them; `paging` is x86_64 logic only in the sense of the entry layout, and nothing but x86_64 calls it. *(main session's call)* Test-only `frame/model.rs` and `cfg(kani)` `frame/kani.rs`, as chunk 031's `cap` has.
- **`hw`**, in the existing `x86_64.rs` (no new approved module; `check-unsafe`'s list is unchanged): `load_cr3`, `invlpg` (the boot sequence calls it for the test page after `map`; `map` itself in the safe crate does not flush and its doc says so; a flush is not strictly needed for a page that was not present, so the call is cheap insurance, *main session's call*), `enable_nx_and_wp` (dropped in plan step 1: Limine's entry state already sets `EFER.NXE` and `CR0.WP`), and a `TableMemory` implementation over the arena. A `test-paging` feature is not needed: `boot-paging` only gates `kernel-image` code.
- **`kernel-image`**: in `entry` (the approved module), the Limine Executable Address request, the arena static and the read of the response; in the safe `boot`, the `boot-paging` sequence (§4.7).
- **Linker script `x86_64.ld`**: an `.arena` section (`NOLOAD`, 4 KiB aligned, 1 MiB) in the `data` segment after `.stack` and before `__image_end`, and the symbols `__text_start`, `__text_end`, `__rodata_start`, `__rodata_end`, and `__data_start` (before `.limine_requests`, the first section of the `data` segment). §4.5 maps `__data_start` to `__image_end` RW NX, so `.limine_requests`, `.data`, `.bss`, `.stack` and `.arena` are all covered (*main session's call*). The `.arena` static and, on x86_64, the Limine request are in every image, with or without `boot-paging` (neither prints or runs anything, so a normal boot's output is unchanged); the allocator is created only under `boot-paging` on x86_64. The aarch64 and riscv64 scripts get the same `.arena` section and the static, so the allocator type is built and linked there; they never call it. R9 is checked by the section's size in the ELF (`readelf`), not by inference (specs-9) (*main session's call*).

### 4.2 The arena and addresses

The arena is 256 frames (1 MiB) in `.arena`; the allocator and the tables use the first 255, and the last frame is the test data frame, which `ArenaTables` cannot reach, so it can never be a table (amended in review so the safe `entry` functions stay sound without trusting `boot`). Limine's Executable Address request (`PROTOCOL.md`, unverified until plan step 1 reads it) returns `physical_base` and `virtual_base` of the image; for any image address `v`, `phys(v) = v - virtual_base + physical_base`. The allocator is created with the arena's physical base and works in physical addresses; the `TableMemory` of `hw` converts a table's physical address back to its image address with the same offset. No other physical memory is touched. The formula assumes Limine loads the image at one physical offset, segments and `NOLOAD` sections included; plan step 1 checks this in `PROTOCOL.md`, and if it fails the design goes back to the maintainer. If the request has no response the image prints `mm: FAIL no executable address` and parks (mine: the shortcut has no fallback).

### 4.3 The frame allocator

`kernel::mem::frame::Allocator<const FRAMES: usize>` holds a base physical address and one flag per frame (`[bool; FRAMES]`, 256 bytes for the 1 MiB arena; amended in review: not a packed bitmap). `new(base)` requires `base` 4 KiB aligned (else `Err(NewError)`; it also refuses a base whose arena end overflows `u64`). `alloc() -> Result<u64, AllocError>` returns the lowest free frame's physical address (`Exhausted` if none). `free(phys) -> Result<(), FreeError>` refuses an unaligned or out-of-arena address (`OutOfRange`) and a frame not allocated (`NotAllocated`, which is also what a double free is). No operation panics. A returned frame's contents are not cleared by the allocator; `map` clears the table frames it takes (§4.4). `Allocator::allocated() -> usize` counts for tests. Single owner, `&mut self`, no lock (as the capability table).

### 4.4 The paging logic

`kernel::mem::paging`:

- `Perms { read, write, execute, user: bool }`. x86_64 cannot map a non-readable page, so `read == false` is refused (`Unreadable`). `write && execute` is refused (`WriteExecute`, W^X; mine). Execute false sets NX.
- `trait TableMemory { fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]>; }`: the page table at `phys`, or `None` if `phys` is not a table frame the implementation can reach.
- `Mapper<M: TableMemory>` with `new(mem, alloc)`, which takes the root as a zeroed frame from `Allocator` itself (amended in review: a caller-supplied root could be a frame the allocator still handed out), and `translate` returns `None` if a table frame it walks is not allocated and combines W and U (AND) and NX (OR) over the levels; `map(virt, phys, perms) -> Result<(), MapError>` and `translate(virt) -> Option<(u64, Perms)>`. `map` allocates and zeroes missing intermediate tables from the allocator and sets present, writable and user on every intermediate entry it creates (the effective permission is the AND of levels, so intermediate entries are permissive and the leaf decides; mine; amended in review to say so, the earlier text "as the leaf needs" did not match the code).
- `MapError`, `AllocError` and `FreeError` derive `Debug`, `Clone`, `Copy`, `PartialEq`, `Eq` and implement `core::fmt::Display` and `core::error::Error` (*main session's call*). `MapError`: `Misaligned` (virt or phys not 4 KiB aligned), `PhysOutOfRange` (phys has a bit set at 52 or above, the entry's address field is bits 51..12; added in review so `map` never maps a different frame than it was given), `NonCanonical` (bits 63..48 not a copy of bit 47), `UpperHalf` (`perms.user` and `virt >= 0x0000_8000_0000_0000`: **a user page cannot be mapped over a kernel address**), `AlreadyMapped` (the leaf is present), `Unreadable`, `WriteExecute`, `OutOfFrames`, `BadTable` (the accessor refused a table). The checks are made in the order `Unreadable`, `WriteExecute`, `Misaligned`, `PhysOutOfRange`, `NonCanonical`, `UpperHalf`, `AlreadyMapped` (the walk, no allocation before it finds the leaf free), then `OutOfFrames` and `BadTable` while walking; the first failing check is the error returned (*main session's call*). The checks are made so a refused call changes nothing except `OutOfFrames` after a partial walk, whose new tables stay (stated, not freed; mine).
- `map` only maps 4 KiB pages. A supervisor mapping (`user == false`) is allowed anywhere canonical, which is how the core maps itself.

### 4.5 Building the core's tables (x86_64)

`entry::image_tables` builds (so `kernel-image::boot`, which is safe, never holds a `Mapper`), with a `Mapper` over `hw`'s `TableMemory`: each image page from `__text_start` to `__image_end`, supervisor, with `text` R+X, `rodata` R, `data`, `.bss`, `.arena` and the stack RW with NX, translated by §4.2. It then calls `entry::switch_tables`, which checks every mapping and calls `hw::x86_64::load_cr3(root)` (an unsafe function whose contract is that the tables map the running code, the stack, the trap tables and the arena). Nothing else is mapped: the low half and Limine's direct map disappear, so the core must not read a Limine structure by pointer after the switch (the base-revision word and the Executable Address response are read first). *(Whether anything else the core touches is Limine-mapped is read in plan step 1.)* The mapping of the image is 4 KiB pages: about 2 MiB image, a few hundred entries, 3 or 4 table frames.

### 4.6 The test page

After the switch, with `boot-paging`: map the arena's last frame `f` (the data frame, outside the allocator's 255) with `map(0x0000_0000_4000_0000, f, user rw NX)`, write `0xa5a5_a5a5_a5a5_a5a5` to it through `write_data_word`, read it through the user address from ring 0 (no SMAP on the QEMU CPU: read in plan step 1), compare, and print the `mm:` line. Then try `map(0xffff_8000_0000_0000, f, user read-write, no execute)` (readable, so `Unreadable` is not the error) and print `mm: refused ... UpperHalf` when `Err(UpperHalf)`. Then try to map the live root and a spare allocator frame user read-write at an unmapped low address: `ActiveTables::map` refuses any frame of the table arena with `TableFrame` (added in review so that user code cannot later write the live tables), and boot prints `mm: refused <frame> TableFrame` for each. `mm: all checks passed` closes the run; `mm: FAIL <what>` on any other result.

### 4.7 The runner

`boot-paging` is a `kernel-image` feature (not combined with `boot-panic`, `boot-fault` in the runner). `xtask run --arch x86_64 --paging` builds with it, boots as `run` does, and passes only when the log has the banner marker, `cap: all checks passed`, an `mm: tables switched` line, a `user page` line whose read-back is the written value, a `refused` line naming `UpperHalf`, and `mm: all checks passed`; it ends early on `mm: stopped` (printed after any `mm: FAIL <what>` line, so the reason is not cut off), `trap: stopped` or `trap: nested`. `--paging` on another architecture is an error naming why (their MMU is off). `--paging` with `--panic` or `--fault` is an error. CI runs it in the `boot (x86_64)` job only.

## 5. Requirements

- **033-R1** `Allocator::alloc` MUST return a distinct, 4 KiB aligned frame inside the arena until the arena is exhausted, then `Exhausted`, and never panic.
- **033-R2** `Allocator::free` MUST refuse an unaligned or out-of-arena address with `OutOfRange` and a frame not allocated, including a second free, with `NotAllocated`; a refused call MUST NOT change the allocator.
- **033-R3** The allocator MUST agree with a reference model over every state reachable in a bounded number of operations, and the test MUST reject each of the model's broken variants (as 031's table does); a Kani harness MUST prove the bounds (no returned frame outside the arena, `free` of an out-of-range address never succeeds).
- **033-R4** `Mapper::map` MUST refuse, in the order of §4.4 (`Unreadable`, `WriteExecute`, `Misaligned`, `PhysOutOfRange`, `NonCanonical`, `UpperHalf` for a user page, `AlreadyMapped`); `translate` MUST return `None` for a non-canonical address; each is a tested error with the mapper's tables unchanged, and a test gives a call that fails two checks and expects the earlier one.
- **033-R5** `Mapper::translate` after `map` MUST return the frame and permissions mapped, and `None` for an unmapped address; the entry encoding MUST set NX exactly when `execute` is false and the U bit exactly when `user` is true, at the leaf.
- **033-R6** On x86_64 `kernel-image` MUST map each image segment with the permissions of §4.5 (no page both writable and executable), load the tables into CR3, and continue to run.
- **033-R7** With `boot-paging` the image MUST print the `mm:` lines of §3 and read back the written value through the user address, and MUST refuse the upper-half user mapping.
- **033-R8** Without `boot-paging` the image MUST NOT switch tables: a normal, `--panic` and `--fault` boot's output and exit MUST NOT change on any architecture.
- **033-R9** aarch64 and riscv64 images MUST build with the allocator and the `.arena` section and MUST NOT enable translation.
- **033-R10** No new approved `unsafe` module; `kernel` keeps `forbid(unsafe_code)`; each new `unsafe` in `hw` and `entry` has a `SAFETY` comment.
- **033-R11** `cargo xtask run --arch x86_64 --paging` MUST pass only for the log of §4.7, and fail with the log's last lines otherwise; CI MUST run it in `boot (x86_64)`.

## 6. Cross-cutting concerns

- **`unsafe`:** `hw::x86_64`: `load_cr3` (contract: the tables map the code, stack, trap tables and arena; not `nomem`, per kernel-2), `invlpg`, the `EFER`/`CR0` accesses, and the `TableMemory` over the arena (a pointer from the image address of a frame inside `.arena`, with `&mut self` for exclusivity). `entry`: the Limine request static (written by the bootloader, so in an `UnsafeCell`) and the volatile read of the response. `kernel`: none.
- **Privilege and trust boundaries:** the core trusts Limine's response for one pair of addresses, read once. Nothing from a user is parsed here; the refusal of an upper-half user page is the first guard #197's `map` will rely on.
- **Architecture portability:** the allocator and its arena are shared; the entry layout and walk are x86_64's; aarch64 and riscv64 get a different table format in a later chunk and share nothing but the allocator.
- **Concurrency and memory ordering:** one core, no interrupts handled; `&mut` access to allocator and mapper. After a CR3 write the TLB is flushed whole; `invlpg` is used for one-page changes after the switch (the test page).
- **Interfaces and ABI:** none frozen. The error enums and `Perms` are internal until #197.
- **Goals and scenarios (ADR 0003):** no effect on the role-2 goals or S1 to S4: this adds a mechanism the exokernel needs and fixes no policy; the arena shortcut is recorded as the first thing to replace.
- **Hardware and specification assumptions:** the 4-level paging format, NX, W, U bits, `CR0.WP`, `EFER.NXE` and `invlpg` from the Intel SDM and AMD APM (`reference/text/intel-sdm.txt`, `amd-apm.txt`, sections cited in the plan); Limine's request layout from `PROTOCOL.md` (not in `reference/`; plan step 1 reads it from the publisher). QEMU `q35` with Limine, 4-level paging (no LA57).
- **Testing level:** host unit tests (allocator, model, entries, walk), Kani, and a QEMU x86_64 boot.
- **Performance:** none measured; the arena is 1 MiB of `.bss`, and a boot adds a few hundred page-table writes.
- **Documentation:** `crates/kernel/README.md`, `crates/hw/README.md`, `crates/kernel-image/README.md`, `xtask/README.md` (`--paging`), `docs/roadmap.md` if it names the chunk.
- **Policy changes:** none.

## 7. Alternatives considered

- Parse the memory map first: right for real hardware, a dependency and parsing chunk of its own; nothing in #196 or #197 needs it.
- Edit Limine's tables in place to flip a U bit: the tables are in bootloader-reclaimable memory.
- An HHDM request and a direct map: the core would need a second request and a larger mapping for no current use.
- Page tables on all three architectures: the two translation-off architectures gain nothing for #196, and the tables could not be tested against anything.
- Run the test in every x86_64 boot: simpler, but the maintainer chose a feature and a runner so that normal boots stay on Limine's tables.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1, R2 | `cargo xtask test`: allocator unit tests (alloc to exhaustion, free, double free, unaligned, out of range) |
| R3 | `cargo xtask test`: model test and the broken variants; `cargo kani -p kernel` |
| R4 | `cargo xtask test`: one test per `MapError`, tables compared before and after |
| R5 | `cargo xtask test`: `map` then `translate`, the entry bits |
| R6, R7 | `cargo xtask run --arch x86_64 --paging` log (plan step: read the ELF's segment flags with `readelf` for W^X) |
| R8 | `cargo xtask run --arch <arch>`, `--panic`, `--fault` unchanged on all three |
| R9 | `cargo xtask build` for aarch64 and riscv64; the boot jobs |
| R10 | `cargo xtask check-unsafe`, `cargo xtask ci` |
| R11 | `--paging` with a wrong value patched into a fixture log fails; the CI job |

## 9. Done when

- [x] Allocator model test and Kani harness pass (R1 to R3). (evidence: `cargo xtask test` and `cargo kani -p kernel` (3 harnesses), 43f445d)
- [x] `map` and `translate` tests pass, one per error (R4, R5). (evidence: `cargo xtask test`, 43f445d)
- [x] `--paging` passes on x86_64: switch, user page read back, upper half refused (R6, R7, R11). (evidence: the output quoted in PR #212, 43f445d)
- [x] Normal, `--panic` and `--fault` boots on all three architectures are unchanged (R8, R9). (evidence: nine boots exit 0, e3a33f3)
- [ ] `cargo xtask ci` passes. (local run exit 0 at 43f445d; the required checks on PR #212 pending)

## 10. Open questions

None. The checks of plan step 1 (Limine's CR0/EFER state, its Executable Address request layout and that the image is physically contiguous, whether the core touches any Limine-mapped address after the switch, whether SMAP is off) can change the design and go to the maintainer if they do.

## 11. Prior art and sources

- Intel SDM vol. 3A ch. 5 (paging) and AMD APM vol. 2 ch. 5, for the entry format; Limine `PROTOCOL.md` for the Executable Address request. Read from the publisher's text, no code copied (ADR 0001).
