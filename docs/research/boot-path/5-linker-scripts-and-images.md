# Boot path and toolchain: 5. Linker scripts and images

Status: Reference: not a decision (2026-12-06); the evidence for [ADR 0005](../../adr/0005-boot-path-and-toolchain.md), which decides. A part of [the boot path and toolchain note](README.md).

## 5. Linker scripts and images

The linker decides at which memory address each part of the core will sit, and a *linker script* tells it which addresses to use. The linker's output is an ELF file; some loaders want only the raw bytes, UEFI wants a PE file, and a disk (real or emulated) needs a filesystem holding the files. This section gives the addresses each option requires, how each file can be produced on the development Mac, and the steps a build command would have to run.

### 5.1 Link addresses and layout

The bare-metal targets bring no linker script: "These targets don't provide a linker script, so you'll need to bring your own" ([`aarch64-unknown-none.md` at 1.100.0](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/aarch64-unknown-none.md)); on x86_64, "special considerations for binary layout will require linker options or linker scripts" ([`x86_64-unknown-none.md` at 1.100.0](https://github.com/rust-lang/rust/blob/1.100.0/src/doc/rustc/src/platform-support/x86_64-unknown-none.md)). The spike passes its script from a build script, `cargo:rustc-link-arg-bins=-T<script>`, chosen by `CARGO_CFG_TARGET_ARCH` ([`spikes/boot-path/build.rs`](../../../spikes/boot-path/build.rs)); each script puts everything in one `PT_LOAD` segment with flags 7 (read, write, execute) and the stacks in a `NOLOAD` section ([`link-aarch64.ld`](../../../spikes/boot-path/link-aarch64.ld), [`link-riscv64.ld`](../../../spikes/boot-path/link-riscv64.ld)).

| Option | x86_64 | aarch64 | riscv64 |
|---|---|---|---|
| **A. Limine** | virtual `0xffffffff80000000` or above, or a relocatable image (§4.4) | the same | the same |
| **B. UEFI** | a PE32+ image from `x86_64-unknown-uefi`; where it is loaded is the firmware's choice | the same, `aarch64-unknown-uefi` | no Rust target (§5.3) |
| **C. `-kernel`** | a 32-bit PVH or Multiboot entry is needed (§2.3); a bare ELF64 linked at `0x100000` was refused | physical `0x4020_0000`, 2 MiB above the start of RAM | physical `0x8020_0000`, where OpenSBI jumps |

Sources for the table: the Limine row, `PROTOCOL.md` as in §4.4; the UEFI row, the targets of §4.1. The option C row gives the link addresses of ELFs that booted, not where QEMU was seen to place them: the aarch64 spike's ELF is `EXEC` with entry and its one `LOAD` at `0x40200000`, the riscv64 spike's at `0x80200000` with flags "RVC, double-float ABI" (measured here: `llvm-readobj -h -l`, [log](../../chunks/012-boot-path-toolchain/log.toml), 2026-12-06, the spike-ELF entry); both booted under TCG, the aarch64 one under HVF as well (the `aarch64-el2-tcg`, `aarch64-el2-hvf`, `riscv64-*` entries of the same log). OpenSBI's banner reads "Domain0 Next Address 0x80200000" and the x86_64 ELF at `0x100000` was refused without a PVH note (measured here: [M0.4 log](../../chunks/004-spike-runner/log.toml), 2026-11-28, the riscv64-opensbi and x86_64 entries). The aarch64 address was chosen to stay clear of the start of RAM, where QEMU's documentation puts the devicetree (§2.3); where QEMU put it was not read back (same M0.4 log, the aarch64 link-address decision).

**Layout under Limine.** "For ELF executables, `PT_LOAD` permissions are reflected in the mappings: `PF_X` controls executability and `PF_W` controls writability"; the image is physically contiguous with "a single uniform offset" from virtual to physical (`PROTOCOL.md`, "Memory Layout at Entry"). Requests "may be located anywhere inside the loaded executable image as long as they are 8-byte aligned", and start and end markers can bound where Limine looks ("Request", "Requests Delimiters"). *Reasoning:* the spike's single read-write-execute segment would be mapped writable and executable throughout, so a core for Limine wants separate segments for code, read-only data and writable data; and request structures nothing references must be kept by the linker script, or the linker's garbage collection may drop them.

*Reasoning,* for one source tree under options A and C: a `-kernel` boot enters with the MMU off at the physical address (§2.3), and Limine at the higher-half one, so either the core is linked twice (two scripts), or it is linked in the higher half with physical load addresses and an entry stub that runs before paging. Two things that design depends on were not checked (*unverified*): whether QEMU's `-kernel` ELF loader places segments by their physical (`p_paddr`) or virtual address on aarch64 and riscv64, and how one ELF's `e_entry` can serve both, since `-kernel` jumps to it with the MMU off and Limine to a higher-half virtual address.

### 5.2 A raw image from an ELF

`llvm-objcopy` and an identical `rust-objcopy` ship in the `llvm-tools` component, off `PATH` ([dev-environment §6](../dev-environment.md#6-considered-and-left-out); measured again here: `ls` of the sysroot's `bin` and `command -v`, [log](../../chunks/012-boot-path-toolchain/log.toml), 2026-12-06, the llvm-tools entry). `llvm-objcopy -O binary` on the spike's ELFs gave 8908 and 10757 bytes, each equal to its `LOAD` segment's file size; the memory sizes are larger, because `.bss` and the `NOLOAD` stack are not in the file (measured here, same log, the raw-image and spike-ELF entries). *Reasoning:* a raw image starts at the lowest load address, so its first byte is the entry point only when the entry code is placed first (the spike's scripts put `.text._start` first), and the code itself has to zero `.bss`.

No path measured or read here needs a raw image: Limine "does not enforce any specific executable binary format to use, though ELF is strongly recommended" (`PROTOCOL.md`, "General Notes"); UEFI loads PE32+ (§2.2); QEMU's `-kernel` takes the ELF on aarch64 and riscv64 (§2.3). *Reasoning:* a raw image matters only for a loader that wants one, for example a board's firmware that loads a flat image; which boards do is an *assumption* not researched here.

### 5.3 PE images for UEFI

On x86_64 and aarch64 the UEFI targets emit the PE32+ file directly (§4.1). The file goes in `\EFI\BOOT\BOOT{machine type short-name}.EFI` on removable media: `BOOTx64.EFI`, `BOOTAA64.EFI`, `BOOTRISCV64.EFI` (`uefi` 2.11 §3.5.1.1, Table 3.4). For riscv64, `llvm-objcopy` does not convert an ELF to PE: `-O pei-riscv64-little` and `-O efi-app-riscv64` both fail with "invalid output format" (measured here, [log](../../chunks/012-boot-path-toolchain/log.toml), 2026-12-06, the raw-image entry). *Reasoning:* a riscv64 UEFI program then needs a custom target on nightly (§4.2), or a PE header written by hand around a flat image; neither was tried. Under option A only Limine is a UEFI program (it ships `BOOTRISCV64.EFI`, §2.1), and the core stays an ELF.

### 5.4 Disk images on macOS

Options A and B need a FAT volume holding `/EFI/BOOT/BOOT*.EFI` and, for Limine, `limine.conf`, the core and its modules (§2.1; `limine` 12.11.2, `USAGE.md`, "UEFI"). Limine's other routes need more: a BIOS boot runs `limine bios-install` on the image, and the hybrid ISO is made with `xorriso -as mkisofs ...`, "*Note: `xorriso` is required.*" (`USAGE.md`, "BIOS/MBR", "BIOS/UEFI hybrid ISO creation"). Limine is built from its release archive with `./configure` and `make`; the prerequisites are "`GNU make`, `grep`, `sed`, `find`, `awk`, `nasm` (necessary to build the x86 ports), `mtools` (optional, necessary to build `limine-uefi-cd.bin`)" and `gcc` or `llvm/clang` (`INSTALL.md`, "Prerequisites", "Configure"). Building is optional: "For convenience, for point releases, binaries are distributed", as release assets named `limine-binary-*`, and the build steps "are not necessary if using a binary release" ([README at v12.11.2](https://github.com/Limine-Bootloader/Limine/blob/v12.11.2/README.md), "Binary releases", "Build and Install Instructions"). No binary release was downloaded here.

On this Mac (measured here: `command -v`, [log](../../chunks/012-boot-path-toolchain/log.toml), 2026-12-06, the image-tools entry):

| Present | Absent |
|---|---|
| `hdiutil`, `diskutil`, `newfs_msdos`, `fdisk`, `dd`, `truncate`, `qemu-img`, `make` (`/usr/bin`), `clang` | `mtools` (`mformat`, `mcopy`, `mmd`), `xorriso`, `mkisofs`, `mkfs.fat`, `mkfs.vfat`, `sgdisk`, `gdisk`, `nasm`, `gmake` |

Whether `/usr/bin/make` is GNU make, and which filesystems `hdiutil create` can format, were not read: the commands failed in the sandbox or were refused (*unverified*; logged as a dead end). *Reasoning:* without `mtools` or a Linux loop device, a FAT image can be built on macOS either by attaching an image file as a disk (`hdiutil`, `diskutil`) and formatting it with `newfs_msdos`, which goes through the operating system's disk layer, or by installing `mtools`, which writes the filesystem into a file directly; neither was tried, nor was QEMU's `fat:` directory below.

QEMU can skip the image: it "can automatically create a virtual FAT disk image from a directory tree" with `fat:<directory>`, read-only by default, with read-write support "for testing (beta stage)" ([QEMU `docs/system/qemu-block-drivers.rst.inc` at v11.1.3](https://github.com/qemu/qemu/blob/v11.1.3/docs/system/qemu-block-drivers.rst.inc), "Virtual FAT disk images"). Whether EDK2 boots `/EFI/BOOT` from such a disk was not run (*unverified*). Either way the disk is a `-drive` argument, and the spike runner's allowlist has only `-M`, `-machine`, `-cpu`, `-accel`, `-smp`, `-m` and `-bios`, with `-drive` among the flags its tests refuse ([`xtask/src/spike/metadata.rs`](../../../xtask/src/spike/metadata.rs), `QEMU_FLAGS` and the `disallowed_flags` test); the x86_64 EDK2 image also has to be given as pflash ([dev-environment §2](../dev-environment.md#2-qemu-on-this-mac), "The x86 UEFI image must be pflash").

### 5.5 What `cargo xtask` would have to run

*Reasoning,* assembled from §4 and §5.1 to §5.4; none of these pipelines was run for options A or B.

| Option | Build | Image | Run under QEMU |
|---|---|---|---|
| **C** (aarch64, riscv64) | `cargo build --target <triple>` on stable, with a linker script | none: the ELF | `-kernel <elf>`, on riscv64 with `-bios default`; what `cargo xtask spike run` does today |
| **C** (x86_64) | as above, plus a PVH note and a 32-bit entry stub in the core | none | `-kernel <elf>` (QEMU and Xen only, §2.3) |
| **A. Limine** | the core linked in the higher half; Limine from a binary release or built from source (GNU make, `nasm` for x86_64, a C compiler), either pinned and checksummed | a FAT volume with `/EFI/BOOT/BOOT*.EFI`, `limine.conf`, the core and modules (FAT image, or QEMU's `fat:` directory); for BIOS or ISO, `xorriso` and `limine bios-install` | EDK2 as pflash (x86_64) or firmware image, plus `-drive`; on riscv64, EDK2 above OpenSBI |
| **B. UEFI** | `cargo build --target {x86_64,aarch64}-unknown-uefi` on stable; riscv64 needs nightly (§4.2) | the same FAT volume with the core, or an own loader, as `BOOT*.EFI` | as for A |

For A and B the runner would need to pass drives and pflash, which it does not today (§5.4).
