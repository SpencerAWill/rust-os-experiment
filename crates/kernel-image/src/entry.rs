//! The image's entry point: the symbol the linker takes as the entry, and the first Rust call.

// On riscv64 the stub sets the stack, clears `.bss`, and jumps to `rust_entry`; `a0` (hart id)
// and `a1` (device-tree address) pass through untouched.
#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(
    r#"
    .section .text._start, "ax"
    .globl _start
_start:
    la sp, __stack_top
    la t0, __bss_start
    la t1, __bss_end
1:
    bgeu t0, t1, 2f
    sd zero, 0(t0)
    addi t0, t0, 8
    j 1b
2:
    tail rust_entry
"#
);

// On aarch64 the stub is entered by QEMU's `-kernel` loader at EL1 (observed: the stub parks
// otherwise, and the banner printed) with the MMU presumed off (not read back). `x0` was
// measured as 0 for a bare ELF under `-M virt` in M0.4 (`docs/chunks/004-spike-runner/log.toml`,
// `-cpu max`); this image does not read it back. The device tree is expected at `0x4000_0000`
// (unverified). Nothing dereferences `x0`; whoever first uses it must observe it first. The stub
// parks, printing nothing, unless `CurrentEL` is EL1; passes `x0` on as the second argument;
// computes the hart as `MPIDR_EL1.Aff0` (enough for `-smp 1`; not a core identifier on
// multi-cluster machines); sets the stack, clears `.bss`, and jumps to `rust_entry(hart, dtb)`.
//
// It does not set up: the MMU and caches, FP and SIMD access
// (`CPACR_EL1`; the softfloat target emits none, checked on the built ELF), secondary cores, or
// the PSTATE interrupt masks beyond what QEMU hands over. `kmain` installs the exception vectors
// (`VBAR_EL1`) first, through `hw::aarch64::install` (chunk 032).
#[cfg(target_arch = "aarch64")]
core::arch::global_asm!(
    r#"
    .section .text._start, "ax"
    .globl _start
_start:
    mrs x9, CurrentEL
    lsr x9, x9, #2
    cmp x9, #1
    b.ne 3f
    mov x1, x0
    mrs x0, mpidr_el1
    and x0, x0, #0xff
    adrp x9, __stack_top
    add x9, x9, :lo12:__stack_top
    mov sp, x9
    adrp x2, __bss_start
    add x2, x2, :lo12:__bss_start
    adrp x3, __bss_end
    add x3, x3, :lo12:__bss_end
1:
    cmp x2, x3
    b.hs 2f
    str xzr, [x2], #8
    b 1b
2:
    b rust_entry
3:
    wfe
    b 3b
"#
);

// On x86_64 the stub is entered by Limine (base revision 6; `PROTOCOL.md`, "Machine State at
// Entry", of the pinned 12.11.2 archive, read, not run): long mode with paging on and the image at
// its link address, `rsp` on Limine's own stack (at least 64 KiB, return address 0), `DF` and `IF`
// clear, `CS` 0x28 and the data segments 0x30 from Limine's GDT. It loads `rsp` from
// `__stack_top` (the image's own stack, so Limine's bootloader-reclaimable one can be reclaimed
// later) and aligns it to 16, clears `.bss` with `rep stosq`, clears `rbp`, and calls
// `rust_entry(0, 0)`: the hart is 0 (the bootstrap processor; no APIC id is read) and there is no
// device tree. The target is soft-float without SSE, so no SSE or x87 state is enabled.
//
// It does not set up the GDT, TSS and IDT: for base revision 5 and later `PROTOCOL.md` has IDTR
// at base 0, limit 0, so until `kmain` calls `hw::x86_64::install` (its first statement, chunk
// 032) any exception triple-faults, which QEMU `-no-reboot` turns into an exit. It does not set
// up paging beyond Limine's tables, the APIC, FP and SIMD, or secondary cores. The image makes
// one Limine request, the Executable Address request, read in `executable_address`.
#[cfg(target_arch = "x86_64")]
core::arch::global_asm!(
    r#"
    .section .text._start, "ax"
    .globl _start
_start:
    lea rsp, [rip + __stack_top]
    and rsp, -16
    lea rdi, [rip + __bss_start]
    lea rcx, [rip + __bss_end]
    sub rcx, rdi
    shr rcx, 3
    xor eax, eax
    cld
    rep stosq
    xor ebp, ebp
    xor edi, edi
    xor esi, esi
    call rust_entry
1:
    hlt
    jmp 1b
"#
);

#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
use core::sync::atomic::{AtomicBool, AtomicU64, Ordering};

unsafe extern "C" {
    /// The first byte of the image, from the link script; only its address is used.
    safe static __image_start: u8;
}

/// The run-time address of the image's first byte (pc-relative, so where the code actually runs).
pub(crate) fn image_start() -> usize {
    (&raw const __image_start).addr()
}

/// The first Rust function, reached from `_start` with the stack set and `.bss` cleared.
///
/// On aarch64 `dtb` is `x0` on entry: measured as 0 for a bare ELF under `-M virt` in M0.4, not
/// read back by this image, and never dereferenced (see the comment on the aarch64 stub in `entry`).
// SAFETY: `rust_entry` is the only symbol with this name in the image, so the unmangled name
// cannot collide with another definition; it is called only from the assembly above.
#[unsafe(no_mangle)]
extern "C" fn rust_entry(hartid: usize, dtb: usize) -> ! {
    crate::boot::kmain(hartid, dtb)
}

/// The architecture name the boot banner prints.
#[cfg(target_arch = "riscv64")]
pub(crate) const ARCH: &str = "riscv64";

/// The architecture name the boot banner prints.
#[cfg(target_arch = "x86_64")]
pub(crate) const ARCH: &str = "x86_64";

/// The architecture name the boot banner prints.
#[cfg(target_arch = "aarch64")]
pub(crate) const ARCH: &str = "aarch64";

/// The console of the QEMU `virt` machine, for the boot path and the panic handler.
#[cfg(target_arch = "riscv64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `virt` machine (spec 020 §4.3), where
    // the NS16550A is at the address `Uart::new` requires and nothing else uses it.
    unsafe { hw::riscv64::Uart::new() }
}

/// Waits for interrupts forever; where the boot path and the panic handler end.
#[cfg(target_arch = "riscv64")]
pub(crate) fn park() -> ! {
    loop {
        hw::riscv64::wait_for_interrupt();
    }
}

/// Runs the H-extension probe (spec 044 section 4.2) and returns what it read. Without the H
/// extension the first instruction traps and this does not return; the trap report is the result.
#[cfg(all(
    feature = "boot-hext",
    target_arch = "riscv64",
    not(any(feature = "boot-panic", feature = "boot-fault", feature = "boot-entry"))
))]
pub(crate) fn hext_probe() -> kernel::hext::HextProbe {
    // SAFETY: called once from `kmain` after `install_traps`, on the boot hart, in S-mode (the
    // mode the stub's hand-off gives); the probe's contract is the only thing it requires.
    unsafe { hw::riscv64::hext_probe() }
}

/// The console of the QEMU `virt` machine, for the boot path and the panic handler.
#[cfg(target_arch = "aarch64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `virt` machine (spec 021 §4.2), where
    // the PL011 is at the address `Uart::new` requires and nothing else uses it.
    unsafe { hw::aarch64::Uart::new() }
}

/// Waits for interrupts forever; where the boot path and the panic handler end.
#[cfg(target_arch = "aarch64")]
pub(crate) fn park() -> ! {
    loop {
        hw::aarch64::wait_for_interrupt();
    }
}

/// The console of the QEMU `q35` machine (COM1), for the boot path and the panic handler.
#[cfg(target_arch = "x86_64")]
pub(crate) fn console() -> impl core::fmt::Write {
    // SAFETY: this image is built to run only on the QEMU `q35` machine in ring 0 (spec 022
    // section 4.2), where a 16550 answers at COM1 and nothing else uses its ports.
    unsafe { hw::x86_64::Uart::new() }
}

/// Halts the core forever; where the boot path and the panic handler end.
#[cfg(target_arch = "x86_64")]
pub(crate) fn park() -> ! {
    loop {
        hw::x86_64::wait_for_interrupt();
    }
}

/// The Limine base-revision tag (`PROTOCOL.md`, "Base Revisions"): three 8-byte aligned
/// little-endian `u64`, the two magic numbers and the requested revision, 6. Limine finds it in
/// the loaded image and writes 0 over the third word when it supports the revision. When it
/// supports revision 3 or later but not the requested one, it also writes the revision it used
/// into the second word. It is written by something other than this program, so it lives in an
/// `UnsafeCell`.
#[cfg(target_arch = "x86_64")]
#[repr(transparent)]
struct BaseRevision(core::cell::UnsafeCell<[u64; 3]>);

// SAFETY: the only access after the bootloader's write is one volatile read of the third word
// in `base_revision_supported`, on the single core; nothing writes it afterwards.
#[cfg(target_arch = "x86_64")]
unsafe impl Sync for BaseRevision {}

/// The tag, kept by the linker script (`KEEP`) and by `#[used]`, in the writable segment.
#[cfg(target_arch = "x86_64")]
#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision(core::cell::UnsafeCell::new([
    0xf956_2b2d_5c95_a6c8,
    0x6a7b_3849_4453_6bdc,
    6,
]));

/// Whether Limine accepted base revision 6: it sets the tag's third word to 0 when it did.
#[cfg(target_arch = "x86_64")]
pub(crate) fn base_revision_supported() -> bool {
    // SAFETY: `BASE_REVISION` is a live static of three `u64`, so the third word is in bounds,
    // aligned and initialised; the volatile read is needed because the bootloader wrote it
    // before entry, which the compiler cannot see.
    let word = unsafe { BASE_REVISION.0.get().cast::<u64>().add(2).read_volatile() };
    word == 0
}

/// The Limine Executable Address request (`PROTOCOL.md`, "Executable Address Feature"): four id
/// words, the request revision (0), and a response pointer that Limine fills in before entry. It
/// is written by something other than this program, so it lives in an `UnsafeCell`.
#[cfg(target_arch = "x86_64")]
#[repr(C)]
struct ExecutableAddressRequest {
    id: [u64; 4],
    revision: u64,
    response: core::cell::UnsafeCell<*const ExecutableAddressResponse>,
}

/// Limine's answer to the Executable Address request.
#[cfg(target_arch = "x86_64")]
#[repr(C)]
struct ExecutableAddressResponse {
    revision: u64,
    physical_base: u64,
    virtual_base: u64,
}

// SAFETY: the only access after the bootloader's write is one volatile read of `response` in
// `executable_address`, on the single core; nothing writes it afterwards.
#[cfg(target_arch = "x86_64")]
unsafe impl Sync for ExecutableAddressRequest {}

/// The request, kept by the linker script (`KEEP`) and by `#[used]`, in the writable segment.
#[cfg(target_arch = "x86_64")]
#[used]
#[unsafe(link_section = ".limine_requests")]
static EXECUTABLE_ADDRESS_REQUEST: ExecutableAddressRequest = ExecutableAddressRequest {
    id: [
        0xc7b1_dd30_df4c_8b88,
        0x0a82_e883_a194_f07b,
        0x71ba_7686_3cc5_5f63,
        0xb264_4a48_c516_a487,
    ],
    revision: 0,
    response: core::cell::UnsafeCell::new(core::ptr::null()),
};

/// The image's physical and virtual base, `(physical_base, virtual_base)`, from Limine's
/// response; `None` if Limine gave no response, or once `switch_tables` has loaded new tables
/// (spec 033 section 4.2): the response lives in memory the new tables need not map, so it is
/// never dereferenced after the switch.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) fn executable_address() -> Option<(u64, u64)> {
    if ACTIVE_ROOT.load(Ordering::Relaxed) != 0 {
        return None;
    }
    // SAFETY: `EXECUTABLE_ADDRESS_REQUEST` is a live static, so its `response` field is in
    // bounds, aligned and initialised; the volatile read is needed because the bootloader wrote
    // it before entry, which the compiler cannot see.
    let response = unsafe { EXECUTABLE_ADDRESS_REQUEST.response.get().read_volatile() };
    if response.is_null() {
        return None;
    }
    // SAFETY: a non-null response is a pointer Limine wrote to a response struct of this
    // layout that it keeps in memory mapped (in its page tables, which are still the active
    // ones) for the life of the boot-time mapping; nothing writes it, and the fields are plain
    // `u64`, so the volatile reads see initialised values.
    unsafe {
        Some((
            (&raw const (*response).physical_base).read_volatile(),
            (&raw const (*response).virtual_base).read_volatile(),
        ))
    }
}

/// The size of the arena in bytes: 256 frames (spec 033 section 4.2).
pub(crate) const ARENA_SIZE: usize = 0x10_0000;

/// The byte offset of the arena's last frame, the one data frame. It is outside the range
/// `arena_tables` hands to the page-table memory, so it can never be a table frame; the frame
/// allocator covers only the frames before it.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) const DATA_FRAME_OFFSET: usize = ARENA_SIZE - 4096;

/// The arena's memory: page-aligned, zero. Its table frames (all but the last) are reached only
/// through `hw::x86_64::ArenaTables` (made by `arena_tables`), the last frame only through
/// `write_data_word`; it is an `UnsafeCell` so those writes are allowed.
#[repr(C, align(4096))]
struct Arena(
    #[allow(dead_code, reason = "reserves the section's bytes; never read")]
    core::cell::UnsafeCell<[u8; ARENA_SIZE]>,
);

// SAFETY: the static is accessed only through `hw::x86_64::ArenaTables` (the table frames,
// made once by `arena_tables`) and `write_data_word` (the last frame, which `ArenaTables`
// cannot reach), on the single boot core; no reference to the bytes is made anywhere else.
unsafe impl Sync for Arena {}

/// The arena, in the `.arena` section (`NOLOAD`, 1 MiB, from the link script).
#[used]
#[unsafe(link_section = ".arena")]
static ARENA: Arena = Arena(core::cell::UnsafeCell::new([0; ARENA_SIZE]));

#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
unsafe extern "C" {
    /// Link symbols of the `boot-paging` ranges (`x86_64.ld`); only their addresses are used.
    safe static __text_start: u8;
    safe static __text_end: u8;
    safe static __rodata_start: u8;
    safe static __rodata_end: u8;
    safe static __data_start: u8;
    safe static __image_end: u8;
    safe static __arena_start: u8;
    /// The first and one past the last byte of `.user_text` (page-aligned).
    safe static __user_text_start: u8;
    safe static __user_text_end: u8;
}

/// The image's ranges, as run-time (virtual) addresses from the link symbols: each is
/// `[start, end)`; the range starts and `__image_end` are 4 KiB aligned, the other ends need not
/// be.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) struct ImageLayout {
    pub(crate) text: (u64, u64),
    pub(crate) rodata: (u64, u64),
    /// `.limine_requests`, `.data`, `.bss`, the stack and the arena.
    pub(crate) data: (u64, u64),
    /// The arena's first byte.
    pub(crate) arena_start: u64,
}

/// The image's ranges (`x86_64.ld`).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) fn image_layout() -> ImageLayout {
    let a = |s: &u8| core::ptr::from_ref(s).addr() as u64;
    ImageLayout {
        text: (a(&__text_start), a(&__text_end)),
        rodata: (a(&__rodata_start), a(&__rodata_end)),
        data: (a(&__data_start), a(&__image_end)),
        arena_start: a(&__arena_start),
    }
}

/// Set when `arena_tables` has handed out the table memory; it does so once.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static TABLES_TAKEN: AtomicBool = AtomicBool::new(false);
/// The arena's physical address, recorded by `arena_tables` (0 before).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static ARENA_PHYS: AtomicU64 = AtomicU64::new(0);
/// The image's physical range `[start, end)` (`__text_start` to `__image_end` through Limine's
/// base pair), recorded by `arena_tables` (both 0 before, an empty range).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static IMAGE_PHYS_START: AtomicU64 = AtomicU64::new(0);
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static IMAGE_PHYS_END: AtomicU64 = AtomicU64::new(0);
/// The physical range `[start, end)` of `.user_text`, recorded by `arena_tables` (both 0 before).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static USER_TEXT_PHYS_START: AtomicU64 = AtomicU64::new(0);
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static USER_TEXT_PHYS_END: AtomicU64 = AtomicU64::new(0);

/// The physical address of the arena's data frame (the user stack page of `--entry`); 0 plus the
/// offset before `arena_tables` ran.
#[cfg(all(
    target_arch = "x86_64",
    feature = "boot-entry",
    not(any(feature = "boot-panic", feature = "boot-fault"))
))]
pub(crate) fn data_frame_phys() -> u64 {
    ARENA_PHYS
        .load(Ordering::Relaxed)
        .wrapping_add(DATA_FRAME_OFFSET as u64)
}

/// The physical range of the `.user_text` section, `[start, end)` (empty before `arena_tables`).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) fn user_text_phys() -> (u64, u64) {
    (
        USER_TEXT_PHYS_START.load(Ordering::Relaxed),
        USER_TEXT_PHYS_END.load(Ordering::Relaxed),
    )
}

/// The root of the tables `switch_tables` loaded (0 before).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
static ACTIVE_ROOT: AtomicU64 = AtomicU64::new(0);

/// Table memory over the arena's table frames (every frame but the data frame at
/// [`DATA_FRAME_OFFSET`]), with the arena's physical address, which it computes itself from
/// Limine's executable address and the link layout (`arena_start`). It hands them out once: the
/// second call, or a call with no Limine response (or after the switch), returns `None`.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
fn arena_tables() -> Option<(hw::x86_64::ArenaTables, u64)> {
    let (physical_base, virtual_base) = executable_address()?;
    let to_phys = |v: u64| v.wrapping_sub(virtual_base).wrapping_add(physical_base);
    let arena_phys = to_phys(image_layout().arena_start);
    if TABLES_TAKEN.swap(true, Ordering::Relaxed) {
        return None;
    }
    ARENA_PHYS.store(arena_phys, Ordering::Relaxed);
    IMAGE_PHYS_START.store(
        to_phys(core::ptr::from_ref(&__text_start).addr() as u64),
        Ordering::Relaxed,
    );
    IMAGE_PHYS_END.store(
        to_phys(core::ptr::from_ref(&__image_end).addr() as u64),
        Ordering::Relaxed,
    );
    USER_TEXT_PHYS_START.store(
        to_phys(core::ptr::from_ref(&__user_text_start).addr() as u64),
        Ordering::Relaxed,
    );
    USER_TEXT_PHYS_END.store(
        to_phys(core::ptr::from_ref(&__user_text_end).addr() as u64),
        Ordering::Relaxed,
    );
    // SAFETY: `ARENA` is the `.arena` static: `ARENA_SIZE` bytes of writable image memory at
    // `__arena_start` (page-aligned by its type and the link script), mapped by Limine now and
    // by the new tables later. The range given is the table frames only; the one other access
    // to the arena, `write_data_word`, is to the last frame, outside it, so no table frame is
    // accessed by anything but the returned memory. The `TABLES_TAKEN` flag makes this the
    // only `ArenaTables` for the arena. `arena_phys` is derived here from the link address of
    // the arena and Limine's physical/virtual base pair, not supplied by the caller. The pair is
    // trusted, as spec 033 section 6 says: Limine's response is the only source of where the
    // image sits. `switch_tables` proves the tables match that pair (every image page, the arena
    // included, translates to the address computed from it); it catches this image's own mapping
    // errors, not a wrong pair. A wrong pair would make `phys_base` wrong, so table lookups
    // land on other frames of the arena, never outside it.
    let tables = unsafe {
        hw::x86_64::ArenaTables::new(&raw const ARENA as usize, arena_phys, DATA_FRAME_OFFSET)
    };
    tables.map(|t| (t, arena_phys))
}

/// Writes `value` to the first word of the arena's data frame (never a table frame).
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn write_data_word(value: u64) {
    #[allow(
        clippy::cast_ptr_alignment,
        reason = "`Arena` is `align(4096)` and the offset a multiple of 4096"
    )]
    // SAFETY: `DATA_FRAME_OFFSET + 8 <= ARENA_SIZE`, so the word is inside `ARENA`'s bytes;
    // the address is 4096-aligned, so aligned for `u64`; the arena is mapped writable; the
    // frame is outside the range `ArenaTables` reaches, so no table or reference overlaps it.
    unsafe {
        ARENA
            .0
            .get()
            .cast::<u8>()
            .add(DATA_FRAME_OFFSET)
            .cast::<u64>()
            .write_volatile(value);
    }
}

/// The virtual address `boot` maps its test page at (spec 033 section 4.6).
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) const TEST_PAGE: u64 = 0x0000_0000_4000_0000;

/// The number of frames the allocator covers: the arena's table frames (all but the data frame).
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) const FRAMES: usize = DATA_FRAME_OFFSET / 4096;

/// The mapper type of the image's tables.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
type ImageMapper = kernel::mem::paging::Mapper<hw::x86_64::ArenaTables, FRAMES>;

/// Why [`image_tables`] could not build the tables.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
#[derive(Debug)]
pub(crate) enum BuildError {
    /// Limine gave no executable address.
    NoExecutableAddress,
    /// The arena memory was already taken, or its physical address is not 4 KiB aligned.
    NoArena,
    /// The allocator refused the arena's physical address.
    Allocator(kernel::mem::frame::NewError),
    /// The mapper could not be created.
    Mapper(kernel::mem::paging::MapError),
    /// Mapping the page at the address failed.
    Map(u64, kernel::mem::paging::MapError),
}

#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
impl core::fmt::Display for BuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoExecutableAddress => f.write_str("no executable address"),
            Self::NoArena => f.write_str("no arena tables"),
            Self::Allocator(e) => write!(f, "allocator: {e}"),
            Self::Mapper(e) => write!(f, "mapper: {e}"),
            Self::Map(v, e) => write!(f, "map {v:#x}: {e}"),
        }
    }
}

/// Page tables built for the image, not yet loaded. The mapper stays inside: its table memory
/// and allocator are never reachable from safe code, and its root is a frame it took itself, so
/// what [`switch_tables`] checks is what the MMU will walk.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) struct ImageTables {
    mapper: ImageMapper,
    #[cfg(feature = "boot-paging")]
    arena_phys: u64,
}

#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
impl ImageTables {
    /// The arena's physical address.
    #[cfg(feature = "boot-paging")]
    pub(crate) fn arena_phys(&self) -> u64 {
        self.arena_phys
    }
}

/// Builds the allocator and mapper over the arena and maps every page of the image as the link
/// script lays it out (text read-execute, rodata read-only, data read-write), supervisor only.
/// Everything Limine provides is read here, before the switch.
///
/// # Errors
///
/// A [`BuildError`] naming what failed.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) fn image_tables() -> Result<ImageTables, BuildError> {
    use kernel::mem::{
        frame::{Allocator, FRAME_SIZE},
        paging::{Mapper, Perms},
    };
    let (physical_base, virtual_base) =
        executable_address().ok_or(BuildError::NoExecutableAddress)?;
    let layout = image_layout();
    let to_phys = |v: u64| v.wrapping_sub(virtual_base).wrapping_add(physical_base);
    let (tables, arena_phys) = arena_tables().ok_or(BuildError::NoArena)?;
    let alloc = Allocator::<FRAMES>::new(arena_phys).map_err(BuildError::Allocator)?;
    let mut mapper = Mapper::new(tables, alloc).map_err(BuildError::Mapper)?;
    let supervisor = |write, execute| Perms {
        read: true,
        write,
        execute,
        user: false,
    };
    for ((start, end), perms) in [
        (layout.text, supervisor(false, true)),
        (layout.rodata, supervisor(false, false)),
        (layout.data, supervisor(true, false)),
    ] {
        let mut v = start;
        while v < end {
            mapper
                .map(v, to_phys(v), perms)
                .map_err(|e| BuildError::Map(v, e))?;
            v += FRAME_SIZE;
        }
    }
    Ok(ImageTables {
        mapper,
        #[cfg(feature = "boot-paging")]
        arena_phys,
    })
}

/// Why [`ActiveTables::map`] refused.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ActiveMapError {
    /// `phys` is one of the live table frames (the arena's table range).
    TableFrame,
    /// A user, writable or executable mapping of a frame of the kernel image (text, data,
    /// stacks, descriptor tables). The test data frame is refused only when the mapping is
    /// executable. Read-only supervisor mappings are allowed.
    ImageFrame,
    /// `Mapper::map` refused.
    Map(kernel::mem::paging::MapError),
}

#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
impl core::fmt::Display for ActiveMapError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::TableFrame => f.write_str("the frame is a live page table"),
            Self::ImageFrame => f.write_str("the frame belongs to the kernel image"),
            Self::Map(e) => write!(f, "{e}"),
        }
    }
}

/// The page tables `switch_tables` loaded, with the mapper that built them. It exposes only
/// what the boot path needs: no access to the table memory, and the allocator only to take a
/// frame, so safe code cannot rewrite or free the live tables behind the MMU's back. The mapper
/// came from [`image_tables`], whose root the mapper allocated itself, and the switch checked
/// that every image page translates through allocated table frames.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) struct ActiveTables {
    mapper: ImageMapper,
}

#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
impl ActiveTables {
    #[cfg(feature = "boot-paging")]
    /// The root table's physical address (the value in `CR3`).
    pub(crate) fn root(&self) -> u64 {
        self.mapper.root()
    }

    /// Maps `virt` to `phys` in the live tables; the caller flushes the entry with `invlpg`.
    /// Refuses any `phys` in the arena's table frames, whatever the permissions, so a mapping
    /// cannot expose a live table (the data frame after them stays allowed). Also refuses a user
    /// mapping, a writable one and an executable one (`perms.user`, `perms.write` or
    /// `perms.execute`) of any frame in the image's physical range, so the image has no writable
    /// or executable alias (`kernel::mem::image::image_frame_allowed`): the test data frame is
    /// exempt except for an executable mapping, a `.user_text` frame is allowed only as user
    /// read-execute, and read-only supervisor mappings of image frames stay allowed.
    ///
    /// # Errors
    ///
    /// [`ActiveMapError::TableFrame`], [`ActiveMapError::ImageFrame`], or the
    /// [`MapError`](kernel::mem::paging::MapError) from `Mapper::map`.
    pub(crate) fn map(
        &mut self,
        virt: u64,
        phys: u64,
        perms: kernel::mem::paging::Perms,
    ) -> Result<(), ActiveMapError> {
        if kernel::mem::frame::arena_contains(ARENA_PHYS.load(Ordering::Relaxed), FRAMES, phys) {
            return Err(ActiveMapError::TableFrame);
        }
        let data_frame = ARENA_PHYS
            .load(Ordering::Relaxed)
            .wrapping_add(DATA_FRAME_OFFSET as u64);
        let ranges = kernel::mem::image::ImageRanges {
            image: (
                IMAGE_PHYS_START.load(Ordering::Relaxed),
                IMAGE_PHYS_END.load(Ordering::Relaxed),
            ),
            data_frame,
            user_text: user_text_phys(),
        };
        if !kernel::mem::image::image_frame_allowed(&ranges, phys, perms) {
            return Err(ActiveMapError::ImageFrame);
        }
        self.mapper
            .map(virt, phys, perms)
            .map_err(ActiveMapError::Map)
    }

    /// The frame and permissions `virt` translates to, if mapped.
    pub(crate) fn translate(&mut self, virt: u64) -> Option<(u64, kernel::mem::paging::Perms)> {
        self.mapper.translate(virt)
    }

    #[cfg(feature = "boot-paging")]
    /// Takes one more frame from the allocator (allocation only; frames cannot be freed).
    ///
    /// # Errors
    ///
    /// [`AllocError`](kernel::mem::frame::AllocError) when no frame is free.
    pub(crate) fn alloc_frame(&mut self) -> Result<u64, kernel::mem::frame::AllocError> {
        self.mapper.alloc_frame()
    }

    #[cfg(feature = "boot-paging")]
    /// Reads the first word of the test page at [`TEST_PAGE`]. `None` unless the page is mapped
    /// readable to the arena's data frame.
    pub(crate) fn read_test_page(&mut self) -> Option<u64> {
        let data_frame = ARENA_PHYS
            .load(Ordering::Relaxed)
            .checked_add(DATA_FRAME_OFFSET as u64)?;
        if self.mapper.root() != ACTIVE_ROOT.load(Ordering::Relaxed) {
            return None;
        }
        let (frame, perms) = self.mapper.translate(TEST_PAGE)?;
        if frame != data_frame || !perms.read {
            return None;
        }
        hw::x86_64::invlpg(TEST_PAGE);
        // SAFETY: the active tables are this mapper's (root checked), which map `TEST_PAGE`
        // readable to the data frame (checked), a frame of the arena that is mapped; the entry
        // was flushed with `invlpg` just above, so no stale translation is used; `TEST_PAGE` is
        // 4096-aligned, so the word is aligned and inside the page.
        Some(unsafe { (TEST_PAGE as *const u64).read_volatile() })
    }
}

/// Switches to the page tables of `tables`, if they map the whole image as the link script
/// lays it out; `None` (nothing loaded, `tables` dropped) otherwise. On success the mapper moves
/// into the returned [`ActiveTables`].
///
/// Every page of `__text_start..__image_end` (code, read-only data, `.data`, `.bss`, the stack,
/// `GDT`/`IDT`/`TSS` and the trap stacks, the arena) must translate to the physical address
/// Limine loaded it at, with the permissions of its range (effective, over all four levels) and
/// not user-accessible, through table frames the allocator holds allocated, and the running
/// stack must lie inside it. The Limine pair is trusted (spec 033 section 6); this proves the
/// tables match it, which catches mapping errors in this image, not a wrong pair.
#[cfg(all(
    target_arch = "x86_64",
    any(
        feature = "boot-paging",
        all(
            feature = "boot-entry",
            not(any(feature = "boot-panic", feature = "boot-fault"))
        )
    )
))]
pub(crate) fn switch_tables(tables: ImageTables) -> Option<ActiveTables> {
    let ImageTables { mut mapper, .. } = tables;
    let (physical_base, virtual_base) = executable_address()?;
    let layout = image_layout();
    let local = 0u8;
    let stack = core::ptr::from_ref(&local).addr() as u64;
    if !(layout.data.0..layout.data.1).contains(&stack) {
        return None;
    }
    for ((start, end), write, execute) in [
        (layout.text, false, true),
        (layout.rodata, false, false),
        (layout.data, true, false),
    ] {
        let mut v = start;
        while v < end {
            let want = v.wrapping_sub(virtual_base).wrapping_add(physical_base);
            match mapper.translate(v) {
                Some((frame, p))
                    if frame == want && p.write == write && p.execute == execute && !p.user => {}
                _ => return None,
            }
            v += 4096;
        }
    }
    // The running code is `text`, checked above.
    if !(layout.text.0..layout.text.1).contains(&(switch_tables as *const () as u64)) {
        return None;
    }
    let root = mapper.root();
    ACTIVE_ROOT.store(root, Ordering::Relaxed);
    // SAFETY: `root` is `mapper`'s root, a frame the mapper took from its allocator and zeroed
    // itself, in the arena; the tables under it were built by `Mapper::map` only (no safe code
    // holds the table memory or can free a table frame), and every page of the image (text,
    // rodata, data with the stack, the arena and the trap tables and stacks in `.data`/`.bss`)
    // was checked above to translate, through allocated table frames, to where it runs with its
    // permissions. The stack pointer lies in a mapped range and the running code is in the
    // mapped text. The Limine pair those addresses come from is trusted (spec 033 section 6);
    // the check proves the tables match it. The only Limine data used later (the response) is
    // read by `executable_address` just above, which returns `None` from now on. Ring 0 from
    // Limine's entry state.
    unsafe { hw::x86_64::load_cr3(root) };
    Some(ActiveTables { mapper })
}

/// Enters `hw`'s own user-mode test program on its own stack; never returns.
#[cfg(all(
    feature = "boot-entry",
    any(
        target_arch = "riscv64",
        target_arch = "aarch64",
        target_arch = "x86_64"
    ),
    not(any(feature = "boot-panic", feature = "boot-fault"))
))]
pub(crate) fn enter_user() -> ! {
    // SAFETY: called once from `kmain` after `install_traps`, at the privilege level the
    // stub's hand-off gives (S-mode on riscv64, EL1 on aarch64). The entry and the stack top
    // passed are the ones `hw` exports for its own test program and its own 4 KiB stack (read
    // here, not taken from the caller). On x86_64 `enter_user` takes no arguments and runs after
    // `kmain` mapped `USER_CODE_ENTRY` and `USER_STACK` (ring 0 from Limine's entry state).
    unsafe {
        #[cfg(target_arch = "riscv64")]
        hw::riscv64::enter_user(
            hw::riscv64::test_user_entry(),
            hw::riscv64::test_user_stack_top(),
        );
        #[cfg(target_arch = "aarch64")]
        hw::aarch64::enter_user(
            hw::aarch64::test_user_entry(),
            hw::aarch64::test_user_stack_top(),
        );
        #[cfg(target_arch = "x86_64")]
        hw::x86_64::enter_user();
    }
}

/// Installs this architecture's trap entry, with the image's handler.
pub(crate) fn install_traps() {
    // SAFETY: called once, from `kmain` as its first statement, on the boot core: `rust_entry`
    // is the only caller of `kmain`, no other core or hart is started by this image, and no
    // trap can have been taken before (the stubs are not installed until this returns). The
    // image runs in the privilege level `install` requires (ring 0, EL1, S-mode): on aarch64 the
    // entry stub's `CurrentEL` check, on riscv64 S-mode from OpenSBI's hand-off, on x86_64 ring 0
    // from Limine's entry state.
    unsafe {
        #[cfg(target_arch = "riscv64")]
        hw::riscv64::install(crate::trap::handle);
        #[cfg(target_arch = "aarch64")]
        hw::aarch64::install(crate::trap::handle);
        #[cfg(target_arch = "x86_64")]
        hw::x86_64::install(crate::trap::handle);
    }
}
