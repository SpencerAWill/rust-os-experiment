# 050: riscv64 page tables: Sv39, high-half kernel and a direct map

- **Status:** Implemented (PR #323, 2026-12-30)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none · **Decides:** [ADR 0014](../../adr/0014-riscv64-address-layout.md)
- **Issue:** #293, the chunk issue (the pull request closes it)
- **Estimated size:** about 1200 changed lines, excluding tests, lockfiles and generated files

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

Decided by the maintainer on 2026-12-30: the core runs in the high half inside a direct map of RAM, as on aarch64 (ADR 0013); the kernel stack gets a guard page; the paging policy and layout are shared with aarch64 (§4.5), and x86_64 stays until #311; the core never sets `SUM`; review is the check for register zeroing.

## 1. Summary

The riscv64 image turns on Sv39 at boot: the core runs in the high half, inside a direct map of RAM, and user code runs from its own low-half pages. Today translation is off and the `--entry` user program can read and write the whole kernel. At the end `cargo xtask run --arch riscv64 --paging` passes, and `--entry` shows a user program that faults when it touches the kernel.

## 2. Goals and non-goals

Goals:

- Every riscv64 boot runs the Rust code with translation on, from high-half addresses.
- No page is writable and executable after the final tables are loaded.
- The core reaches any RAM frame it owns at a fixed offset from the physical address.
- The mapping policy, the layout and the `--paging` checks exist once for aarch64 and riscv64.

Non-goals:

- A guest probe that the registers are zeroed on entry: review is the check, as on aarch64 (maintainer); a follow-up issue asks for one on both.
- CPU protections and refusing a CPU without a required feature (#302), including `scounteren`.
- x86_64 changes (#311); per-domain address spaces, `map` as a core call, ASIDs (#303, #310).
- Superpages in the final tables; `Svpbmt`, `Sv48`; secondary harts.
- Reading the devicetree; a readable report for a kernel stack overflow.
- Real hardware.

## 3. Guide-level explanation

```text
$ cargo xtask run --arch riscv64 --paging
...
mm: arena phys=0x000000008021a000 frames=255
mm: tables switched satp=0x800000000008021a
mm: direct map 0xffffffc08ffff000 read back 0xa5a5a5a5a5a5a5a5
mm: user page 0x0000000040000000 -> 0x0000000080319000
mm: refused 0xffffffc000000000 UpperHalf
mm: refused <table frame> TableFrame
mm: refused <image frame> ImageFrame
mm: refused <UART> NotRam
mm: refused <firmware frame> NotRam
mm: all checks passed
```

Addresses are examples; `xtask` lists every line the verdict requires.

## 4. Reference-level design

### 4.1 Address layout

- Sv39. `KERNEL_OFFSET` = `0xffff_ffc0_0000_0000`, the lowest upper-half address. Kernel virtual address = `KERNEL_OFFSET` + physical address.
- The image is linked at `KERNEL_OFFSET + 0x8020_0000` and loaded at `0x8020_0000`.
- RAM is `0x8000_0000` for 256 MiB. The direct map and every "is it RAM" check cover `[0x8020_0000, 0x9000_0000)` only *(main session's call)*: the first 2 MiB hold OpenSBI, which the core neither maps nor hands out.
- QEMU places the devicetree at `0x8fe0_0000` (measured, `log.toml`); nothing reads it, and it is mapped like other RAM. The direct-map check keeps using the last page of RAM, which is above it.
- The UART's page is mapped at `KERNEL_OFFSET + 0x1000_0000`, read-write. Without `Svpbmt` the platform's memory attributes make it device memory; the entry has no device bit.

### 4.2 Turning translation on

`_start` runs at physical addresses and in assembly only. It clears `.bss`, fills one static root table with three 1 GiB leaves (identity RAM, and the high aliases of RAM and of the UART's gigabyte), clears `sstatus.SUM` and `MXR`, issues `sfence.vma`, writes `satp` with mode Sv39 and ASID 0, reads it back and parks if the mode did not take, issues `sfence.vma`, moves `sp` and the program counter to the high half and calls `rust_entry`. The early leaves are readable, writable and executable and are replaced by §4.3. The link script MUST make the ELF entry point the physical address of `_start`, so that no QEMU version has to translate a high entry *(main session's call)*; measured in plan step 3, and CI's QEMU may differ from 11.1.3.

### 4.3 The final tables

As on aarch64: `kmain`, after installing the trap vector and in every scenario, builds tables from the arena and loads them.

| Range (in the direct map) | Kernel permissions |
|---|---|
| `.text` | read, execute |
| `.rodata`, `.user_text` | read |
| `.data`, `.bss`, stack, arena, other mapped RAM | read, write |
| UART page | read, write |
| Stack guard page | not mapped |

Every kernel leaf has `U` clear and `G` set. Every leaf, user or kernel, is created with `A` set, and with `D` set when writable, so an implementation that faults instead of setting them (`Svade`) behaves as QEMU does. The new root maps no low address, so the identity map is gone; the switch needs no trampoline, since the code runs at addresses both tables map. The `satp` write is preceded and followed by `sfence.vma`.

The upper-half entries of the root table are written while building and MUST NOT change afterwards *(main session's call)*: a later chunk's new address space copies them once.

A failure prints `mm: FAIL <what>`, `mm: stopped` and parks, as on aarch64.

### 4.4 Entry format

`kernel::mem::paging` gains a riscv64 `Format`: one root for both halves, and a level count of 3 (the existing formats have 4; the walk takes it from the format). A virtual address is valid when bits 63..38 are all equal; bit 63 marks the upper half. A physical address has 56 bits. A table entry has `R`, `W`, `X`, `U`, `A`, `D` clear. A leaf has `V` and `R`, and `W`, `X`, `U` from `Perms`. Decoding treats `W` without `R` (reserved) as absent, and a leaf above the last level as large. x86_64 and aarch64 behaviour MUST NOT change.

A new or changed mapping is followed by `sfence.vma` with `rs1` = `rs2` = `x0` before it is relied on, including a mapping added where none was. `TableMemory::publish` for riscv64 is the same instruction, not `fence` *(main session's call)*.

### 4.5 Shared code

Used by both aarch64 and riscv64, split by whether the code needs `unsafe` (maintainer). In `kernel`, host-tested:

- the layout: offset, mappable RAM range and device pages as one per-architecture value, from which `phys_to_virt`, `virt_to_phys`, `in_ram` and `map_kernel` follow;
- the live-table policy now in `kernel-image`'s aarch64 `ActiveTables::map` (the refusals of spec 049 §4.5, in the same order);
- the self-check that the built tables map the image as the layout says.

In `kernel-image`, one copy for the two, not host-tested: building and switching the tables, `ActiveTables` and its `unsafe` reads and writes, and the `--paging` scenario, with the architecture's specifics passed in.

aarch64's behaviour and `mm:` lines MUST NOT change.

### 4.6 User mode and traps

- The test program moves to `.user_text`, is mapped user read-execute at a low address and uses the arena's data frame as its stack. It MUST NOT take the address of any kernel symbol.
- `enter_user` zeroes `x1` to `x31` (all but the user `sp`) before `sret`.
- After a passing verdict the program loads from a kernel address and the run ends in the fault report, as on aarch64.
- The core never sets `sstatus.SUM` (maintainer): it reaches user frames through the direct map. So `--paging` shows the user mapping by `translate`, and `--entry` is the run in which the hardware uses it.
- The trap stub tests, before it writes a frame for a trap from S-mode, that the frame lies in the kernel stack, and parks silently if not; no register is lost. The stack is aligned to make the test cheap. With that test no store in the two `sscratch` windows can fault, and the stub's comment says so.

### 4.7 The fault test

`--fault` loads from `0x800_0000`, unmapped in the new tables, so riscv64 now reports a load page fault (cause 13) where it reported an access fault (cause 5). The verdict changes to match.

### 4.8 Runner and CI

`--paging` is accepted on riscv64. Its row of the architecture table gets the high load address and `entry_ends_in_fault`. CI's `boot` job runs `--paging` on all three, dev and release.

## 5. Requirements

- **050-R1** On every riscv64 boot, Rust code MUST run with `satp` in Sv39 mode at high-half addresses, and the banner MUST report a high image address.
- **050-R2** After the final tables are loaded, no mapping MUST be both writable and executable, and each kernel page MUST have the permissions of §4.3.
- **050-R3** No user mapping MUST reach a kernel frame other than as §4.5's policy allows.
- **050-R4** `Mapper::map` with the riscv64 format MUST refuse the same cases in the same order as the other formats, and `translate` MUST return what was mapped.
- **050-R5** In the final tables, no frame of `[0x8000_0000, 0x8020_0000)` MUST be mapped, and `ActiveTables::map` MUST refuse one, as it refuses the UART (`NotRam`).
- **050-R6** `--paging` on riscv64 MUST pass only if the log shows every line aarch64's verdict requires (the switch, the direct-map read-back, the user mapping and each refusal and check), a `NotRam` refusal of a firmware frame as well as of the UART, a guard-page check and an `sstatus` check *(main session's call)*. The extra lines are riscv64's only.
- **050-R7** `--entry` on riscv64 MUST run the program from user pages with zeroed registers, make both calls with today's checks, and then fault on a kernel address.
- **050-R8** The page below the kernel stack MUST NOT be mapped, and a kernel stack overflow MUST park the hart without writing below the stack.
- **050-R9** `sstatus.SUM` MUST be clear whenever the core's Rust code runs.
- **050-R10** Every other boot MUST still pass; aarch64 and x86_64 output MUST NOT change.
- **050-R11** `kernel` MUST keep `forbid(unsafe_code)`; no new approved `unsafe` module; each new `unsafe` block has a `SAFETY` comment.

## 6. Cross-cutting concerns

- **`unsafe`:** `hw::riscv64`: writing `satp` with its fences (contract: the tables map the running code, stack, trap stub and UART), table memory over the arena through the direct map. `kernel-image::entry`: the stub and its static table.
- **Privilege and trust boundaries:** U-mode is untrusted and is now confined by translation. The core does not follow user pointers. PMP stays as OpenSBI set it.
- **Architecture portability:** walk, allocator, policy and checks shared; entry format and switch per architecture; x86_64 keeps its own copy until #311.
- **Concurrency and memory ordering:** one hart. `fence` and `sfence.vma` order table writes before the MMU relies on them.
- **Interfaces and ABI:** none frozen.
- **Goals and scenarios (ADR 0003):** as ADR 0013: the direct map lets a core bug reach any guest's memory (#312); a fixed offset rules out randomization until changed. Sv39 limits physical memory reachable through the map to 256 GiB.
- **Hardware and specification assumptions:** QEMU `virt`, OpenSBI as shipped with QEMU 11.1.3, Sv39 (required by ADR 0003). RISC-V privileged manual (`reference/text/riscv-isa-manual.txt`): `satp`, `sfence.vma`, Sv39, `SUM`, `Svade`. Section numbers are added when each claim is written into code.
- **Testing level:** host unit tests, QEMU boots.
- **Performance:** not measured.
- **Documentation:** ADR 0014; READMEs of `kernel`, `hw`, `kernel-image`, `xtask`; `book/src/memory.md`, `boot.md` and `index.md`; `CONTRIBUTING.md` and `SECURITY.md` where they say riscv64 runs with the MMU off or name the `--paging` architectures (lesson docs-10).
- **Policy changes:** `.github/workflows/ci.yml` (`--paging` for every architecture).

## 7. Alternatives considered

- Identity map in the low half: every guest table carries the core's entries (rejected by the maintainer).
- A third copy of the paging glue, refactored later (rejected by the maintainer).
- Sharing with x86_64 now: its rules differ and it has no direct map yet (#311).
- Setting `SUM` around reads of user pages: hardware evidence in `--paging`, at the cost of a path where the core can dereference user addresses.
- Mapping the first 2 MiB and relying on PMP to protect OpenSBI: a fault where a refusal belongs.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | the banner line of every riscv64 boot, matched by `xtask` |
| R2 to R5 | host tests of the format, the layout and the policy; `--paging` checks in the guest |
| R6 | `cargo xtask run --arch riscv64 --paging`; `xtask` verdict tests with a line removed |
| R7 | `cargo xtask run --arch riscv64 --entry`; review of `enter_user` |
| R8 | the layout host test, a `translate` check in `--paging`, and one overflow run with temporary code, recorded in `log.toml` and reverted |
| R9 | review; a check of `sstatus` in `--paging` |
| R10 | the boot commands of the CI `boot` job on all three architectures |
| R11 | `cargo xtask check-unsafe`, `cargo xtask ci` |

## 9. Done when

- [x] `--paging` passes on riscv64, dev and release. Run on `a25a1c5`; code unchanged since.
- [x] `--entry` passes on riscv64 with translation on and ends in the expected fault. Run on `a25a1c5`.
- [x] Every other boot passes on all three architectures. 34 boots on `a25a1c5`, none failed.
- [x] `cargo xtask ci` passes. Exit 0 locally on `a25a1c5` (1538 passed, 6 skipped).

## 10. Open questions

None.

## 11. Prior art and sources

RISC-V privileged manual, as in §6. Spec [049](../049-aarch64-page-tables/spec.md) for the design this follows. No code copied (ADR 0001).
