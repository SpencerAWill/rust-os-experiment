# 022: boot x86_64 under QEMU through Limine with serial output and a panic handler

- **Status:** Implemented (PR #133, 2026-12-15)
- **Kind:** build · **Milestone:** M2 (one binary that boots under QEMU on three architectures and prints over serial) · **Depends on:** chunks 020 and 021 (xtask build/run, riscv64 and aarch64 boots, merged) and ADR 0011 (no external crate) · **Decides:** no ADR
- **Issue:** #114, the chunk issue (the pull request closes it)
- **Estimated size:** about 500 changed lines, excluding tests, lockfiles and generated files

Requirement keywords (MUST, MUST NOT, SHOULD, MAY) follow [RFC 2119](https://www.rfc-editor.org/rfc/rfc2119) as clarified by [RFC 8174](https://www.rfc-editor.org/rfc/rfc8174): they are normative only in uppercase.

## 1. Summary

This chunk makes `kernel-image` boot on x86_64 under QEMU `q35`: EDK2 firmware as pflash starts Limine from a FAT volume, Limine loads our ELF in the higher half, and the image writes a banner to COM1 and, with `--panic`, a panic's file and line. It adds the missing pieces `run` needs for a firmware boot: a pinned Limine binary, a staged read-only volume and the pflash and drive arguments. It is the last of the three boot paths, so #115 can then run all of them headless. At the end `cargo xtask run --arch x86_64` prints one kernel line and exits, and ADR 0005 decision 9 ("Limine boots here") is recorded as verified, or the chunk stops and asks, as ADR 0005 decision 4 and the issue say.

## 2. Goals and non-goals

Goals:

- `build` and `run` accept `--arch x86_64` and boot as ADR 0005 decision 3 says (Limine from UEFI).
- ADR 0005 decision 9 is settled by a run, and decision 8 (how the FAT volume is built) by what was measured.
- Where the walk of Limine's response pointers will live is decided (ADR 0010, "What is left open"), without writing one (§4.2).
- The console shape of chunk 021 gets its third implementation, with no trait (§4.2).

Non-goals:

- BIOS boot, the `bootloader`-crate or own-UEFI-loader fallback (ADR 0005 decision 4), unless Limine fails (§4.6).
- Reading any Limine response (memory map, HHDM, modules, RSDP), paging, the IDT, the GDT, APIC, secondary cores, an allocator. A fault before an IDT exists is a triple fault (Limine loads IDTR with base 0, limit 0 from base revision 5), and QEMU's `-no-reboot` then exits.
- Initialising the 16550 (baud, line control): QEMU's model transmits without it, and EDK2 has already used the port; a real machine's state is not assumed (§6).
- Headless tests in CI (#115). `run` stays a developer command, and its network use is one explicit command (§4.1).
- A Limine crate (ADR 0011: none admitted for M2). The protocol is written from `PROTOCOL.md`, not copied from `limine.h` (ADR 0001).
- How one ELF's `e_entry` serves both `-kernel` and Limine (ADR 0005 decision 7): on x86_64 there is no `-kernel`, so only Limine's higher-half entry is exercised.

## 3. Guide-level explanation

```sh
cargo xtask fetch-limine                    # once: downloads the pinned Limine binary release into target/limine/
cargo xtask build --arch x86_64             # target/x86_64-unknown-none/debug/kernel-image
cargo xtask run --arch x86_64               # prints `kernel-image: x86_64 booted, hart 0, image at 0xffffffff80200000`
cargo xtask run --arch x86_64 --panic       # prints `panicked at crates/kernel-image/src/boot.rs:<line>:<col>: deliberate`
```

The log is `target/run/x86_64.log`. `run` never touches the network; if the Limine binary is missing it says to run `fetch-limine`. `cargo xtask doctor` already reports whether `edk2-x86_64-code.fd` is found.

## 4. Reference-level design

### 4.1 xtask

- **Table.** `Arch::run_facts` in `xtask/src/targets.rs` gains the x86_64 row, so `check_runnable` stays derived from the table (lesson xtask-15) and the "arrives with #114" error goes. `RunFacts` gains a `boot` field: `Kernel` (today's `-kernel <elf>` rows) or `LimineUefi` (x86_64). The x86_64 row: `qemu-system-x86_64`, machine arguments `-M q35 -cpu qemu64 -smp 1`, load address `0xffff_ffff_8020_0000` (the higher half, 2 MiB above Limine's floor `0xffffffff80000000`). `-cpu qemu64` pins a model so runs repeat *(main session's call)*. The marker is `image at 0xffffffff80200000`. The existing test that each runnable row's load address equals the `. = ` address in its link script covers the new row (lesson xtask-15) and MUST handle a 16-digit address.
- **The staged volume.** Before QEMU starts, `run` deletes and recreates `target/run/x86_64-esp/` and fills it with exactly three files: `EFI/BOOT/BOOTX64.EFI` (a copy of the pinned binary), `EFI/BOOT/limine.conf` (written by xtask, §4.4) and `kernel` (a copy of the ELF). Nothing else is staged.
- **QEMU arguments for `LimineUefi`:** `COMMON`, then `-M q35 -cpu qemu64 -smp 1`, then `-drive if=pflash,format=raw,unit=0,readonly=on,file=<edk2-x86_64-code.fd>` and `-drive format=raw,if=virtio,readonly=on,file=fat:<staging dir>` (QEMU's vvfat is read-only unless the name carries `rw:`, which it does not). *Amended 2026-12-15 after the first run:* the form without `if=virtio,readonly=on` is rejected by QEMU 11.1.3 (`Block node is read-only`, the default IDE disk cannot be read-only); `media=cdrom` starts but EDK2 then mounts no FAT filesystem; `if=virtio,readonly=on` boots Limine to `kmain`. No `-bios` (EDK2 x86_64 refuses it, dev-environment §2), `-accel`, `-device`, `-serial`, `-kernel` or gdb flag. Chunk 020 §4.5 is amended for this row only: it shares one read-only host directory (the staged volume under `target/`) and reads one firmware file read-only; the 20 s deadline, the kill guard, `COMMON` and "writes only under `target/`" hold. *Amended 2026-12-15 after review:* `run` also fails, with the same `fetch-limine` hint, when `limine-binary.tar.gz` is missing beside the binary or no longer has the pinned digest; it refuses a firmware or volume path that is not UTF-8 or contains `,` or `:` (QEMU's `-drive` syntax cannot carry them); and `fetch-limine` refuses a symlinked `target/` or `target/limine/`. *(main session's call)*
- **Firmware lookup.** `edk2-x86_64-code.fd` is found by the same search `doctor` already does (`QEMU -L help` directories); `run` calls a function both share instead of repeating it. A missing file fails with `doctor`'s hint.
- **`cargo xtask fetch-limine`** (new, the only network use of this chunk): downloads `limine-binary.tar.gz` of release v12.11.2 to `target/limine/`, checks its SHA-256 against a constant in `xtask/src/limine.rs`, and extracts the one member `BOOTX64.EFI` into a fresh empty directory with the host `tar`, so no other member of the archive is written. A checksum mismatch deletes the download and fails. The release's `.sig` file is not checked (the SHA-256 is pinned from the first download, which is recorded in `log.md` with the command; the pin is therefore trust-on-first-use). The download and checksum code are those `refs --fetch` already has, reused, not copied. Limine's licence text and `3RDPARTY.md` "must accompany those binaries"; nothing is redistributed, since `target/` is untracked. *(maintainer chose the pinned binary release, 2026-12-15)*
- **Who runs it.** The sandbox allows only `github.com`, and the release asset redirects to `release-assets.githubusercontent.com`, so `fetch-limine` cannot run sandboxed. The maintainer runs it with `! cargo xtask fetch-limine`, once per clone; the sandbox allowlist and `check-settings` stay unchanged. The SHA-256 of `limine-binary.tar.gz` v12.11.2, measured by the maintainer on 2026-12-15 with `curl -sL <url> | shasum -a 256`, is `d799cc87cf633ee25911a6c521b57700c01046443e5bc63e7e58fd84f21f2d4f`; it goes into `limine.rs`; the builder never downloads. Agent-run QEMU boots need the file already present, so the maintainer's `fetch-limine` is a precondition of the work stage's boot steps, stated in the plan. *(maintainer chose, 2026-12-15)*
- `Arch::X86_64`'s `build` needs a non-PIE link (§4.2); the extra `rustc` argument, if any, is in `build_args` for that architecture only.

### 4.2 The image

- **Link script** `crates/kernel-image/link/x86_64.ld`: `ENTRY(_start)`, `. = 0xffffffff80200000;`, program headers for code (`R X`), read-only data (`R`) and data and `.bss` (`R W`), each starting on a 4 KiB boundary (Limine maps `PF_X` and `PF_W` as given, "Memory Layout at Entry"), so no segment is writable and executable. Sections `.text` (`_start` first), `.rodata`, `.limine_requests` (in the writable data segment, because Limine writes the base-revision word and later the response pointers; kept with `KEEP`, since the linker's garbage collection would drop a tag nothing references), `.data`, `.bss`, a NOLOAD 16 KiB stack, and the symbols `__image_start`, `__image_end`, `__bss_start`, `__bss_end`, `__stack_top`. The ELF MUST be `ET_EXEC` with no `PT_DYNAMIC` (a static PIE would let Limine slide it, and the printed address would not equal the link address). `.bss`'s size is read from `llvm-readobj` and logged; it is non-empty only if a static is placed in it, and the log says so if it is empty (lesson specs-9). The image has no static that exists only for a test.
- **Limine request.** One `#[used] static` in `entry`'s `.limine_requests` section, of a `#[repr(transparent)]` wrapper over `UnsafeCell<[u64; 3]>` with an `unsafe impl Sync` (Limine writes it, so a plain immutable static would be unsound; *main session's call*): the base-revision tag `[0xf9562b2d5c95a6c8, 0x6a7b384944536bdc, 6]` (three little-endian `u64`, 8-byte aligned; `PROTOCOL.md`, "Base Revisions"). Revision 6 is requested because it is the newest and the older ones are deprecated *(main session's call)*. `kmain` reads the third word with a volatile read after boot: Limine sets it to 0 when the revision is supported; if it is not 0 the image prints `unsupported Limine base revision` and parks.
- **Entry stub** (`entry.rs`, the approved `unsafe` module): `global_asm!` at `_start`, reached with `rsp` on Limine's stack (at least 64 KiB, return address 0), `DF`/`IF` clear, paging on, long mode, `CS`/`DS` as Limine sets them (`PROTOCOL.md`, "x86-64"). It loads `rsp` from `__stack_top` (the image's own stack, so the bootloader-reclaimable one can be reclaimed later), aligns it to 16, zeroes `.bss` with `rep stosq`, clears `rbp`, and calls `rust_entry(hart, dtb)` with `hart = 0` (the bootstrap processor; no APIC id is read, *main session's call*) and `dtb = 0` (there is none on x86_64). The target `x86_64-unknown-none` is soft-float without SSE, so no SSE or x87 state is enabled; §4.4 checks that the image holds none. Its header lists what it does not set up (spikes-2): the GDT and IDT (Limine's stay), the TSS, paging beyond Limine's tables, the APIC, FP and SIMD, secondary cores, and any Limine response.
- **COM1** (`hw/src/x86_64.rs`, approved): a write-only driver for the 16550 at I/O port `0x3F8`: `write_byte` waits while `LSR` (`0x3FD`) bit 5 (transmit holding register empty) is clear, for at most 1,000,000 polls, then writes the byte to `0x3F8` with `out`; `Err` if the wait ran out. A `core::fmt::Write` impl; `wait_for_interrupt` is `hlt`. `Uart::new` is `unsafe` with the `q35` contract, taking no port (spikes-10), as on the other two.
- **Console shape.** `entry` gains the x86_64 `console()`, `park()`, `ARCH` and `image_start()`; `boot.rs` and `panic.rs` drop the `cfg(any(...))` guards and the spin fallbacks, since every architecture now has them. `boot-panic`'s comment in `kernel-image/Cargo.toml` names x86_64 too. `kmain` prints `kernel-image: x86_64 booted, hart 0, image at <addr>` through `kernel::report::banner`.
- **Where the response walk lives** (ADR 0010, "What is left open"). **In `kernel-image`'s `entry` module, not a new module of `hw`.** The requests are statics in this image's own sections, and the response pointers lead into memory Limine wrote for this image, so the code that places the request and follows its answer is image-specific; `hw` stays what ADR 0010 says (access to devices and CPU state). This chunk writes none, because it reads no response. The first chunk that reads one (the memory map, for an allocator) adds the walk there, or if `entry` grows past one reviewable module it proposes a new named module and the change to `check-unsafe`'s approved list, as ADR 0006 requires. ADR 0010's row is annotated, not rewritten. *(main session's call)*

### 4.3 The Limine configuration

`limine.conf`, written by `run`, holds one entry: `timeout: 0` and an entry `/kernel` with `protocol: limine` and `path: boot():/kernel` (`CONFIG.md`, "Options", "Paths"). It is looked up at `/EFI/BOOT/limine.conf` on UEFI (`CONFIG.md`, "Location of the config file"). The syntax is as read from the pinned 12.11.2 archive; whether this exact text boots is what the run shows.

### 4.4 Running, and what is read back

- `run --arch x86_64` is chunk 020 §4.4 with the `LimineUefi` row: build, stage, start QEMU, wait for the marker, kill, write `target/run/x86_64.log`. With `--panic` the log must also hold `panicked at crates/kernel-image/src/<file>.rs:<line>:`. The serial stream also carries EDK2's and Limine's own output; the marker is matched as a line end (lesson xtask-14), and what is printed to the terminal has control characters escaped (lesson xtask-10), which matters here because firmware writes terminal escape sequences.
- **Layout:** `llvm-readobj --elf-output-style=GNU -lhs` of the ELF (type, program headers with flags, entry, symbols) goes in `log.md` with the command. The printed `image at` address is the run-time address of `__image_start` (pc-relative), and MUST equal the link address. The physical address Limine chose is not read (no Executable Address request); the log says so.
- **No FP or SIMD:** the same logged `llvm-objdump -d --no-show-raw-insn` search as chunk 021 §4.4, on instruction text only, for `xmm`/`ymm`/`zmm`/`st` registers and x87 and SSE mnemonics; the command, output and a count of zero go in `log.md`. A non-zero count is a stop-and-ask. It is a logged command, not an `xtask` check.
- **The volume (ADR 0005 decision 8).** The run shows whether EDK2 reads a QEMU `fat:` directory and finds `\EFI\BOOT\BOOTX64.EFI` on it. If it does not, the chunk stops and asks before switching to `hdiutil` and `newfs_msdos`, or `mtools`, because that adds a host tool or a per-host path. The answer, with the QEMU and EDK2 versions, goes in `log.md` and in the decision 8 annotation.

### 4.5 Documentation

`xtask/README.md` (the new command, the x86_64 row, the amended §4.5 for this row), the READMEs of `kernel-image` and `hw`, `crates/README.md` only if layering text changes, the `boot-panic` comment, and dated annotations on ADR 0005 decisions 6, 7, 8 and 9 and its Consequences bullet "Open, with a named place", and on ADR 0010's open row.

### 4.6 If Limine does not boot

If, after the checks in `doctor` and a reading of the serial log, the Limine boot does not reach `kmain` on this machine for a reason the chunk cannot fix inside its scope (EDK2 will not read the volume, Limine rejects the config or the image), the chunk stops and asks, as AGENTS.md says. ADR 0005 decision 4 then applies (a loader on `x86_64-unknown-uefi`, `boot-handover` per ADR 0010), this issue is split, and the failure with its log goes in `log.md` and in a decision 9 annotation.

## 5. Requirements

- **022-R1** `run --arch x86_64` MUST build the image, stage the volume, boot it under QEMU `q35` from EDK2 and Limine, and exit 0 only if the serial output contains a line ending `image at 0xffffffff80200000` before the 20 s deadline; `build --arch x86_64` MUST produce an ELF for `x86_64-unknown-none` linked with `crates/kernel-image/link/x86_64.ld`.
- **022-R2** `run --arch x86_64 --panic` MUST exit 0 only if the serial output contains `panicked at crates/kernel-image/src/` followed by a file, line and column.
- **022-R3** The QEMU argument list for x86_64 MUST be exactly `COMMON`, `-M q35 -cpu qemu64 -smp 1`, the one pflash drive (read-only) and the one `fat:` drive (no `rw:`) over the staging directory, none of `-bios`, `-kernel`, `-device`, `-accel`, `-serial` or a gdb flag; `run` MUST write only under `target/`, and the staging directory MUST hold exactly the three files of §4.1.
- **022-R4** `fetch-limine` MUST verify the SHA-256 of the download before extracting, MUST extract only `BOOTX64.EFI`, and MUST NOT run at all as part of `build`, `run`, `test` or `ci`; `run` MUST NOT use the network.
- **022-R5** The ELF MUST be `ET_EXEC` with no `PT_DYNAMIC`, MUST have no segment that is both writable and executable, MUST contain the base-revision tag in a section the linker keeps, and its entry MUST be `_start`; the printed address of `__image_start` MUST equal the link address.
- **022-R6** The image MUST read the base-revision tag's third word after entry and park, after printing a message, unless it is 0.
- **022-R7** The built ELF MUST contain no FP, SSE or x87 instruction.
- **022-R8** Every `unsafe` block MUST carry a `SAFETY` comment and sit in `kernel-image::entry` or `hw::x86_64`; `cargo xtask check-unsafe` MUST pass without a change to its approved list. `Uart::new` MUST be `unsafe` and take no port.
- **022-R9** The panic handler MUST NOT allocate and MUST reach `park()` even if every UART write fails; `write_byte` MUST be bounded and fallible.
- **022-R10** The riscv64 and aarch64 boots MUST keep working after the console refactor: `run` and `run --panic` still exit 0 on both.
- **022-R11** The answers MUST be in `log.md`: whether Limine boots here (ADR 0005 decision 9), whether a `fat:` directory is read by EDK2 (decision 8), the layout and its read-back, the FP search; and the ADRs annotated (ADR 0005 decisions 6 to 9 and the Consequences bullet, ADR 0010's open row).

## 6. Cross-cutting concerns

- **`unsafe`:** `entry` (`global_asm!`, the `#[unsafe(no_mangle)]` symbols, the volatile read of the Limine tag) and `hw::x86_64` (`in`/`out` and `hlt`). Both are already approved modules.
- **Privilege and trust boundaries:** the host runs QEMU with a guest that sees one read-only host directory under `target/` and one read-only firmware file, and serial output goes to a log, which the host escapes. Limine and EDK2 are trusted code in role A of ADR 0003 (ADR 0005 Consequences). The Limine binary is downloaded from GitHub and trusted on first use, then pinned by SHA-256; the archive is untrusted data until checked and only one member is extracted. Nothing from a response is dereferenced, since none is requested.
- **Architecture portability:** shared: xtask plumbing, `kmain`, the panic handler and `kernel::report`; per architecture: link script, stub, UART. After this chunk all three use `console()` and `park()`.
- **Concurrency and memory ordering:** one core (`-smp 1`), no interrupts; Limine parks the other cores and masks interrupts (`PROTOCOL.md`). The one volatile read is of memory the bootloader wrote before entry.
- **Interfaces and ABI:** the entry contract with Limine (base revision 6, System V without FP/SIMD) and the on-disk layout `EFI/BOOT/` plus `kernel`. `kmain`'s signature is internal and not frozen.
- **Goals and scenarios (ADR 0003):** no effect: it is the x86_64 boot ADR 0005 already chose. Limine turns the IOMMUs off at entry (`PROTOCOL.md`), which ADR 0005 already records for S4.
- **Hardware and specification assumptions:** QEMU 11.1.3 `q35` with EDK2 `edk2-x86_64-code.fd` as read-only pflash reaches the UEFI shell (measured in dev-environment §2, with no variable store); that Limine then boots from a `fat:` volume is what this run shows. The entry state is as `PROTOCOL.md` of the pinned 12.11.2 archive says, which was read, not run. The 16550 at `0x3F8` is present on `q35` and needs no setup under QEMU, which is not true of a real machine: the UART is not valid on hardware. UEFI 2.11 §3.5.1.1 gives the `\EFI\BOOT\BOOTX64.EFI` name (`reference/text/uefi.txt`); the 16550 datasheet and QEMU's `fat:` behaviour are not in `reference/text/`, so those claims are unverified until the run. Checked against ADR 0003's minimum CPU: nothing beyond x86-64 long mode and NX, which Limine enables when present.
- **Testing level:** host unit tests for the table row, the argument list, the staging step and the checksum check; one QEMU boot per mode, plus the two regression boots on each other architecture (R10) and one `fetch-limine`, each announced first and run only after `cargo xtask ci --quick` passes (chunk 020's rule); evidence in `log.md` naming the commit (specs-4). The UART's port I/O is not host-tested.
- **Performance:** only the time to the marker is noted.
- **Documentation:** §4.5.
- **Policy changes:** none to a CI-enforced policy. A new `xtask` command is added; no check is added or changed. `check-unsafe`'s approved list stays.

## 7. Alternatives considered

- **Build Limine from the pinned source archive:** rejected by the maintainer, it needs `nasm` and a C toolchain on this Mac and in CI.
- **A developer-supplied path to `BOOTX64.EFI`:** rejected, no pin or checksum, so runs would not repeat across machines.
- **`hdiutil` and `newfs_msdos`, or `mtools`, for the volume:** not chosen first; a per-host path, or a new host dependency in `doctor`. They are the next step if `fat:` fails (§4.4).
- **BIOS boot:** rejected in the issue, since the fallback loader and real machines need UEFI.
- **A Limine crate:** rejected, ADR 0011 admits none for M2 and one base-revision word needs no crate.
- **The response walk in a new module of `hw`:** rejected for now (§4.2); revisited by the first chunk that reads a response.
- **Fetching inside `run`:** rejected, `run` should not use the network, and a missing pin should fail loudly.

## 8. Verification

| Requirement | Verified by |
|---|---|
| R1 | unit tests of the table row and marker; `cargo xtask run --arch x86_64` once, output in `log.md` |
| R2 | `cargo xtask run --arch x86_64 --panic` once, output in `log.md` |
| R3 | unit test of the x86_64 argument list (exact list, none of the excluded flags) and of the staging step (exactly three files, under `target/`) |
| R4 | unit tests of the checksum check (a wrong hash fails and deletes, a right one extracts one member); `fetch-limine` run once, command and output in `log.md`; a test that `build`, `run`, `test` and `ci` do not call it |
| R5 | `llvm-readobj` output and the printed address, in `log.md`; test that the table's load address equals the link script's |
| R6 | review of `kmain`; the run shows the supported path; the unsupported path is review only, since the pinned Limine supports revision 6 |
| R7 | `llvm-objdump` search on instruction text, command, output and zero count in `log.md` |
| R8 | `cargo xtask check-unsafe`; review |
| R9 | review; existing host tests of `report` with a failing writer |
| R10 | the four riscv64 and aarch64 `run` invocations after the refactor, in `log.md` |
| R11 | `log.md` entries, the ADR annotations, `git grep` for the old wording after staging |

## 9. Done when

- [x] `cargo xtask run --arch x86_64` prints the kernel's line and exits 0; its output is in `log.md`.
- [x] `--panic` prints the panic location and exits 0; its output is in `log.md`.
- [x] riscv64 and aarch64 still boot in both modes after the refactor.
- [x] Layout, the FP search, the `fat:` answer and ADR 0005 decision 9 are in `log.md`; the ADRs are annotated.
- [x] READMEs updated; `cargo xtask ci` passes (exit 0 on `2b1e9f6`, the last code commit; the close-out commit changes documents only).

## 10. Open questions

None. What the run may show and the chunk cannot know now (EDK2 not reading `fat:`, Limine refusing the config, a PIE link, the archive's member name) each has its step in §4: a stop-and-ask or a measured fix.

## 11. Prior art and sources

[Chunk 020](../020-xtask-build-run-riscv64-boot/spec.md) and [chunk 021](../021-boot-aarch64-qemu-serial/spec.md) (whose structure this follows); [ADR 0005](../../adr/0005-boot-path-and-toolchain.md) decisions 3, 4, 8 and 9; [ADR 0010](../../adr/0010-crate-and-workspace-layout.md) (the open row); [ADR 0011](../../adr/0011-external-crate-dependencies.md); the boot-path note, [2-bootloaders.md](../../research/boot-path/2-bootloaders.md) and [5-linker-scripts-and-images.md](../../research/boot-path/5-linker-scripts-and-images.md); Limine 12.11.2 `PROTOCOL.md` ("Base Revisions", "Memory Layout at Entry", "x86-64"), `CONFIG.md` and `USAGE.md` ("UEFI"), read from the pinned archive and studied, not copied (ADR 0001).
