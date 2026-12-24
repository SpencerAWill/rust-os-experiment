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
// measured as 0 for a bare ELF under `-M virt` in M0.4 (`docs/chunks/004-spike-runner/log.md`,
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
// up paging beyond Limine's tables, the APIC, FP and SIMD, secondary cores, and any Limine
// response (the image requests none).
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
/// response; `None` if Limine gave no response. Read it before the first table switch (spec 033
/// section 4.2): the response lives in memory the new tables need not map.
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn executable_address() -> Option<(u64, u64)> {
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

/// The size of the frame allocator's arena in bytes: 256 frames (spec 033 section 4.2).
pub(crate) const ARENA_SIZE: usize = 0x10_0000;

/// The arena's memory: page-aligned, zero. Its table frames are reached only through
/// `hw::x86_64::ArenaTables` (made by `arena_tables`), the one data frame only through
/// `write_arena_word`; it is an `UnsafeCell` so those writes are allowed.
#[repr(C, align(4096))]
struct Arena(
    #[allow(dead_code, reason = "reserves the section's bytes; never read")]
    core::cell::UnsafeCell<[u8; ARENA_SIZE]>,
);

// SAFETY: nothing reads or writes the arena through this static; the later users take its
// address and have a single owner on the single boot core.
unsafe impl Sync for Arena {}

/// The arena, in the `.arena` section (`NOLOAD`, 1 MiB, from the link script).
#[used]
#[unsafe(link_section = ".arena")]
static ARENA: Arena = Arena(core::cell::UnsafeCell::new([0; ARENA_SIZE]));

#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
unsafe extern "C" {
    /// Link symbols of the `boot-paging` ranges (`x86_64.ld`); only their addresses are used.
    safe static __text_start: u8;
    safe static __text_end: u8;
    safe static __rodata_start: u8;
    safe static __rodata_end: u8;
    safe static __data_start: u8;
    safe static __image_end: u8;
    safe static __arena_start: u8;
}

/// The image's ranges, as run-time (virtual) addresses from the link symbols: each is
/// `[start, end)` and 4 KiB aligned at both ends.
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) struct ImageLayout {
    pub(crate) text: (u64, u64),
    pub(crate) rodata: (u64, u64),
    /// `.limine_requests`, `.data`, `.bss`, the stack and the arena.
    pub(crate) data: (u64, u64),
    /// The arena's first byte.
    pub(crate) arena_start: u64,
}

/// The image's ranges (`x86_64.ld`).
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn image_layout() -> ImageLayout {
    let a = |s: &u8| core::ptr::from_ref(s).addr() as u64;
    ImageLayout {
        text: (a(&__text_start), a(&__text_end)),
        rodata: (a(&__rodata_start), a(&__rodata_end)),
        data: (a(&__data_start), a(&__image_end)),
        arena_start: a(&__arena_start),
    }
}

/// Table memory over the whole arena, whose physical address is `arena_phys`. Call once: the
/// result owns the arena's table frames.
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn arena_tables(arena_phys: u64) -> Option<hw::x86_64::ArenaTables> {
    // SAFETY: `ARENA` is the `.arena` static: `ARENA_SIZE` bytes of writable image memory at
    // `__arena_start` (page-aligned by its type and the link script), mapped by Limine now and
    // by the new tables later. Nothing else reads or writes it except `write_arena_word` on a
    // frame the allocator gave out as data, never one of a table; `boot` calls this once, and
    // `arena_phys` is the physical address of that range by the caller's contract.
    unsafe { hw::x86_64::ArenaTables::new(&raw const ARENA as usize, arena_phys, ARENA_SIZE) }
}

/// Writes `value` at byte `offset` of the arena (a data frame, not a table); `false` if the
/// word is not wholly inside the arena or `offset` is not 8-aligned.
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn write_arena_word(offset: usize, value: u64) -> bool {
    if !offset.is_multiple_of(8) || offset > ARENA_SIZE - 8 {
        return false;
    }
    #[allow(
        clippy::cast_ptr_alignment,
        reason = "`Arena` is `align(4096)`, so its start is aligned for `u64`"
    )]
    // SAFETY: the offset is 8-aligned and the word is inside `ARENA`'s bytes (checked); the
    // static is 4096-aligned, so the address is aligned for `u64`; the arena is mapped
    // writable; the frame is a data frame no table or other reference overlaps.
    unsafe {
        ARENA
            .0
            .get()
            .cast::<u64>()
            .add(offset / 8)
            .write_volatile(value);
    }
    true
}

/// The virtual address `boot` maps its test page at (spec 033 section 4.6).
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) const TEST_PAGE: u64 = 0x0000_0000_4000_0000;

/// Reads the first word of the test page at [`TEST_PAGE`].
///
/// The caller must have mapped that page (and made the mapping live) first.
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn read_test_page() -> u64 {
    // SAFETY: by this function's documented precondition `TEST_PAGE` is mapped readable, and
    // it is 4096-aligned so the word is aligned and inside the page. The one caller maps it
    // and flushes it first; an unmapped page would be a page fault, which the installed trap
    // handler reports.
    unsafe { (TEST_PAGE as *const u64).read_volatile() }
}

/// Switches to the page tables whose root is at `root`.
///
/// `boot` calls this only with a root built from [`image_layout`]'s ranges, which map the code,
/// stack, trap tables, statics and arena; nothing Limine mapped is used afterwards.
#[cfg(all(target_arch = "x86_64", feature = "boot-paging"))]
pub(crate) fn switch_tables(root: u64) {
    // SAFETY: `root` is an arena table frame built by `boot` with every page of the image
    // (`__text_start` to `__image_end`) mapped at its link address, which covers the running
    // code, the stack, `GDT`/`IDT`/`TSS` and the trap stacks (they are statics in `.data` or
    // `.bss`), the arena and all statics; the only Limine data used later (the response) is
    // read before. Ring 0 from Limine's entry state.
    unsafe { hw::x86_64::load_cr3(root) }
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
