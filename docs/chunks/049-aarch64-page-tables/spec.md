# 049: aarch64 page tables: high-half kernel and a direct map

- **Status:** Implemented (PR #316, 2026-12-30)
- **Kind:** build · **Tier:** full · **Milestone:** M3 (exokernel core) · **Depends on:** none · **Decides:** [ADR 0013](../../adr/0013-aarch64-address-layout.md)
- **Issue:** #292, the chunk issue (the pull request closes it)
- **Estimated size:** about 900 changed lines, excluding tests, lockfiles and generated files

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

"Mine" marks a decision the maintainer has not made; the grill takes each one. Decided by the maintainer on 2026-12-30: the kernel runs in the high half (`TTBR1_EL1`) and user space in the low half (`TTBR0_EL1`); all of RAM is mapped into the high half now, which settles ADR 0007 open item 20 (#95) for aarch64; the kernel stack gets a guard page; ADR 0013 records the layout; x86_64's direct map is #311. Speculative-execution protections are #312 and address randomization #313.

## 1. Summary

The aarch64 image turns on address translation at boot: the core runs in the high half, inside a direct map of all RAM, and user code runs from its own low-half pages. Today the MMU is off and the `--entry` user program can read and write the whole kernel, so no capability can be enforced. At the end `cargo xtask run --arch aarch64 --paging` passes, and `--entry` shows a user program that faults when it touches the kernel.

## 2. Goals and non-goals

Goals:

- Every aarch64 boot runs the Rust code with the MMU and caches on, from high-half addresses.
- No page is writable and executable after the final tables are loaded.
- The core can reach any RAM frame at a fixed offset from its physical address.
- The page-table walk, `map` and `translate` are shared with x86_64; the entry format is per architecture and host-tested.

Non-goals:

- PAN, and refusing to boot on a CPU without a required feature (#302).
- riscv64 (#293); changing the x86_64 layout or giving x86_64 a direct map (#311).
- A readable report for a kernel stack overflow, which needs a separate fault stack; guard pages on the other architectures.
- Per-domain address spaces, `map` as a core call, block mappings in the final tables, ASIDs.
- Reading the RAM size from the devicetree; handing out frames outside the arena.
- Relaxing lesson kernel-1 (no atomic read-modify-write in code that can run with the MMU off).
- Real hardware, and the cache maintenance it would need around enabling the MMU.

## 3. Guide-level explanation

```text
$ cargo xtask run --arch aarch64 --paging
...
mm: arena phys=0x000000004021a000 frames=255
mm: tables switched ttbr1=0x000000004021a000
mm: direct map 0xffff00004ffff000 read back 0xa5a5a5a5a5a5a5a5
mm: user page 0x0000000040000000 -> 0x0000000040319000 read back 0xa5a5a5a5a5a5a5a5
mm: refused 0xffff000000000000 UpperHalf
mm: refused <table frame> TableFrame
mm: refused <image frame> ImageFrame user=true w=true x=false
mm: all checks passed
```

Addresses are examples and the sample is abridged: `aarch64_paging_lines` in `xtask/src/image.rs` lists every `mm:` line the verdict requires. `--entry` prints today's lines up to the verdict, then `entry: user fault next`; the program reads a kernel address and the ordinary fault report appears, as on x86_64.

## 4. Reference-level design

### 4.1 Address layout (mine)

- 4 KiB granule, 48-bit virtual addresses in both halves (`T0SZ` = `T1SZ` = 16).
- `KERNEL_OFFSET` = `0xffff_0000_0000_0000`, the lowest `TTBR1_EL1` address. Kernel virtual address = `KERNEL_OFFSET` + physical address.
- The image is linked at `KERNEL_OFFSET + 0x4020_0000` and loaded at `0x4020_0000`, so it sits inside the direct map and each of its pages has one kernel address.
- The direct map covers RAM, `0x4000_0000` for 256 MiB, the size every boot already gets (`-m 256M`, `xtask/src/qemu.rs`). Physical and kernel addresses are converted only by one pair of functions in `kernel` *(main session's call)*, so the layout can change later.
- The UART's page is mapped at `KERNEL_OFFSET + 0x0900_0000` as Device memory, read-write, never executable.

### 4.2 Turning the MMU on

The aarch64 `_start` stub, running at physical addresses, fills one level 0 and one level 1 table (static, in the image) with two 1 GiB blocks: `0` Device and `0x4000_0000` Normal. It loads the same level 0 table into `TTBR0_EL1` and `TTBR1_EL1` (the indices of an address and of its `KERNEL_OFFSET` alias are equal), sets `MAIR_EL1`, `TCR_EL1` (`IPS` from `ID_AA64MMFR0_EL1.PARange`) and `SCTLR_EL1.{M,C,I}` with the barriers the manual requires, moves `sp` and the program counter to the high half, and calls `rust_entry`. It clears `.bss` before writing the tables. These early tables are writable and executable and are replaced by the next step.

### 4.3 The final tables

`kmain`, after installing the trap vectors and in every scenario, builds tables from the arena and loads them (mine: every scenario, so no boot keeps the early tables):

| Range (in the direct map) | Kernel permissions |
|---|---|
| `.text` | read, execute |
| `.rodata`, `.user_text` | read |
| `.data`, `.bss`, stack, arena, all other RAM | read, write |
| UART page | read, write, Device |
| Stack guard page | not mapped |

The guard is one page directly below the 16 KiB stack. An unmapped page alone is not enough: each vector lowers `sp` by the frame size before it stores, so repeated faults walk past the guard into `.bss`. The stack is therefore aligned to 32 KiB, and each current-EL vector MUST test, before it writes the frame, that the frame lies in the stack, and park silently if not *(main session's call)*. The test must not lose any register.

Every kernel page has `UXN` set and no EL0 access; every page that is not `.text` has `PXN` set. `TTBR0_EL1` then holds an empty table, so the identity map is gone. 4 KiB pages take about 133 table frames of the arena's 255.

If building or loading the tables fails, in any scenario, the image prints `mm: FAIL <what>` and `mm: stopped` and parks *(main session's call)*.

The final tables map addresses the early 1 GiB blocks already map, so `TTBR1_EL1` MUST NOT be overwritten in place (mine; break-before-make, D8.17.1): the switch runs from the identity map in `TTBR0_EL1`, points `TTBR1_EL1` at an empty table, invalidates the TLB, then loads the new root, and only then returns to the high half. QEMU is not expected to show a violation, so review is the check.

### 4.4 Paging logic (`kernel::mem::paging`, mine)

The walk, `map`, `translate` and `MapError` stay in one `Mapper`, generic over an entry format with an x86_64 and an aarch64 implementation. The format encodes table and leaf descriptors, decodes them, and says which addresses are valid and which root each half uses (x86_64: one root; aarch64: one per half, both from the same allocator). x86_64 behaviour MUST NOT change.

- aarch64 valid addresses: bits 63..48 all 0 (low) or all 1 (high).
- A user page in the high half is refused (`UpperHalf`).
- `PhysOutOfRange`: a physical address with a bit set at 48 or above *(main session's call)*.
- Leaf: `AF` set; `AP[2:1]`, `PXN`, `UXN` from `Perms`; a user page always has `PXN`; a user-executable page is the only one with `UXN` clear. Table descriptors set no hierarchical restriction.
- Device memory is chosen by a new `Perms`-independent argument or method, so user mappings cannot ask for it.

### 4.5 Image-frame policy

The live tables are reached only through a safe `ActiveTables`, as on x86_64. On aarch64 it accepts only user mappings in the low half. A supervisor request is refused, whatever the frame (a new error, `NotUser`) *(main session's call)*, since the direct map is built once, before `ActiveTables` exists; a high-half user request that passes the checks below is refused by `Mapper::map` (`UpperHalf`). A mapping of a frame outside RAM (the UART and every other device page) is refused (a new error, `NotRam`). A mapping of a table frame is refused (`TableFrame`), and a mapping of an image frame is refused (`ImageFrame`) by `kernel::mem::image` except the data frame (never executable) and `.user_text` (user read-execute only). The x86_64 rules, which also allow a read-only supervisor alias, do not change.

*Amendment of 2026-12-30 (second; approved by the maintainer):* the high-half wording above now matches the code, and the `NotRam` refusal is new (049-R11). x86_64's `ActiveTables::map` is not changed by this chunk.

### 4.6 User mode

The aarch64 test program moves to `.user_text`, is mapped user read-execute at a low address, and uses the arena's data frame, user read-write, as its stack. It MUST NOT take the address of any kernel symbol. After a passing verdict call the core prints `entry: guest verdict pass` and `entry: user fault next` and resumes; the program loads from a kernel address, and the run ends in the fault report (a data abort from EL0), which `xtask` requires; `entry: stopped` is then a failure. "Resume after the verdict" becomes its own `CallFrame` constant, separate from `STOP_AFTER_DONE`'s slow call and return-path checks, which are x86_64's *(main session's call)*. `xtask`'s fault verdict gets an aarch64 form.

*Amendment of 2026-12-30 (approved by the maintainer):* `enter_user` on aarch64 zeroes `x0` to `x30` before `eret`, so the program starts with no kernel value in a general register, as x86_64 does (038-R13). riscv64, whose MMU is off, does not change.

### 4.7 Runner and CI

`--paging` is accepted on aarch64 (still refused on riscv64). The aarch64 row of the architecture table gets the high load address and `entry_ends_in_fault`. CI's `boot (aarch64)` job runs `--paging`, dev and release.

## 5. Requirements

- **049-R1** On every aarch64 boot, Rust code MUST run with `SCTLR_EL1.M` set at high-half addresses, and the banner MUST report a high image address.
- **049-R2** After `kmain` loads the final tables, no mapping MUST be both writable and executable at EL1 or EL0, and each kernel page MUST have the permissions of §4.3.
- **049-R3** `TTBR0_EL1` MUST NOT map any kernel page unless §4.5 allows it.
- **049-R4** `Mapper::map` with the aarch64 format MUST refuse the same cases in the same order as spec 033 §4.4, with the address rules of §4.4, and `translate` MUST return what was mapped.
- **049-R5** `--paging` on aarch64 MUST pass only if the log shows the switch, a RAM frame outside the image read back through the direct map, a user page read back, and the `UpperHalf`, `TableFrame` and `ImageFrame` refusals.
- **049-R6** `--entry` on aarch64 MUST run the program from user pages, make both calls with today's checks, and then fault on a kernel address.
- **049-R7** `--panic`, `--fault`, `--release` and the normal boot MUST still pass on aarch64; x86_64 and riscv64 output MUST NOT change.
- **049-R8** `kernel` MUST keep `forbid(unsafe_code)`; no new approved `unsafe` module; each new `unsafe` block has a `SAFETY` comment.
- **049-R9** After the final tables are loaded, the page below the kernel stack MUST NOT be mapped, and a kernel stack overflow MUST park the core without writing below the stack.
- **049-R10** On aarch64, `enter_user` MUST zero `x0` to `x30` before `eret` (amendment of 2026-12-30).
- **049-R11** On aarch64, `ActiveTables::map` MUST refuse a mapping of a physical address outside RAM (second amendment of 2026-12-30).

## 6. Cross-cutting concerns

- **`unsafe`:** `hw::aarch64`: writing `TTBR0_EL1`/`TTBR1_EL1` with the barriers and TLB invalidation (contract: the tables map the running code, stack, vectors and UART), table memory over the arena through the direct map. `kernel-image::entry`: the stub and its static tables.
- **Privilege and trust boundaries:** EL0 is untrusted and is now confined by translation. The core does not read user memory in this chunk. PAN is #302.
- **Architecture portability:** the walk and allocator are shared; the format is per architecture; riscv64 (#293) adds a third.
- **Concurrency and memory ordering:** one core. Table writes are followed by `dsb`/`isb` before the MMU relies on them; a changed or removed entry needs `tlbi`. Memory becomes Normal cacheable, so atomics would work, but no code changes to use them.
- **Interfaces and ABI:** none frozen. `KERNEL_OFFSET` is internal.
- **Goals and scenarios (ADR 0003):** the direct map means a core bug or speculative read can reach any guest's memory; that hardening is left open ([#312](https://github.com/SpencerAWill/rust-os-experiment/issues/312)). A fixed `KERNEL_OFFSET` rules out address randomization until changed.
- **Hardware and specification assumptions:** QEMU `virt`, `cortex-a72`, RAM at `0x4000_0000`. Arm ARM DDI 0487 M.d: D8.1 (registers, address sizes), D8.2.4 (`TTBR` selection), D8.2.8 (4 KiB granule), D8.3.1 (descriptors), D8.4 (permissions), D8.5.1 (Access flag), D8.6 (memory attributes), D8.17.1 (break-before-make). QEMU's `-kernel` loader places a segment by its physical address (`p_paddr`, measured in chunk 021, ADR 0005's aarch64 annotation). Unverified until plan step 1: the entry point to give it when virtual and load addresses differ, and that the devicetree does not overlap the image.
- **Testing level:** host unit tests (both formats, the layout table of §4.3), QEMU boots.
- **Performance:** not measured.
- **Documentation:** ADR 0013; READMEs of `kernel`, `hw`, `kernel-image`, `xtask`; `book/src/memory.md` and `boot.md`.
- **Policy changes:** `.github/workflows/ci.yml` (two `--paging` steps in the `boot` job).

## 7. Alternatives considered

- Identity map under `TTBR0`: less boot work, but user and kernel share a table and guests lose part of the low half.
- A separate high-half address for the image plus a direct map: two kernel addresses for every image page, and rules to keep them consistent.
- Deciding the direct map and building it later, or no direct map (guest memory only from the arena): rejected by the maintainer.
- 2 MiB blocks in the direct map: fewer table frames, more code in the walk; the arena has room.
- A second `Mapper` written for aarch64: copies the checks of spec 033 §4.4.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | the banner line of every aarch64 boot, matched by `xtask` |
| R2, R3 | host test that builds §4.3's tables over a `Vec` and translates every page; `--paging` checks in the guest |
| R4 | host tests, one per `MapError`, for the aarch64 format; existing x86_64 tests unchanged |
| R5 | `cargo xtask run --arch aarch64 --paging`; `xtask` verdict tests with a line removed |
| R6 | `cargo xtask run --arch aarch64 --entry` |
| R7 | the boot commands of the CI `boot` job on all three architectures |
| R8 | `cargo xtask check-unsafe`, `cargo xtask ci` |
| R9 | the layout host test, a `translate` check of the guard page in `--paging`, and one overflow run with temporary code during the work stage, recorded in `log.toml` and then reverted |
| R10 | review of `enter_user`'s assembly; `cargo xtask run --arch aarch64 --entry` still passes |
| R11 | a `NotRam` line in `--paging` for the UART page, required by the `xtask` verdict |

## 9. Done when

- [x] `--paging` passes on aarch64, dev and release (R2 to R5, R9, R11). Run at 5ae2bba, dev and release.
- [x] `--entry` passes on aarch64 with translation on and ends in the expected fault (R1, R6). Run at 5ae2bba, dev and release.
- [x] Every other boot passes on all three architectures (R7). 28 boot commands of the CI `boot` job run locally at 5ae2bba.
- [x] `cargo xtask ci` passes. Exit 0 before the pull request was opened.

## 10. Open questions

None.

## 11. Prior art and sources

Arm ARM DDI 0487 M.d (`reference/text/arm-arm.txt`), sections as in §6. Spec [033](../033-frame-allocator-x86-page-tables/spec.md) for the x86_64 design this follows. No code copied (ADR 0001).
