//! The image's start stubs: the symbol the linker takes as the entry, and the first Rust call.

// On riscv64 OpenSBI enters the stub in S-mode at the physical address of `_start`, with `satp`
// Bare (privileged manual 4.1.11), `a0` the hart id and `a1` the device-tree address; both pass
// through to `rust_entry` untouched. The image is linked in the high half (`KERNEL_OFFSET` +
// 0x8020_0000), so the link script makes the entry point physical. Until `satp` is written the
// code runs at physical addresses, and `la` (pc-relative) yields physical addresses, also for
// the addresses still used just after the write.
//
// The stub clears `.bss` and builds the early root table (spec 050 section 4.2), which lives in
// `.bss`: three 1 GiB leaves (manual 4.4.1), at index 2 (RAM, identity), 258 (RAM, high alias)
// and 256 (the gigabyte at 0, which holds the UART, high alias). The leaves are supervisor-only,
// readable, writable and executable, with `A` and `D` set, until the final tables replace them.
//
// Turning Sv39 on:
// - `sstatus.SUM` (bit 18) and `MXR` (bit 19) are cleared (4.1.1.2).
// - `sfence.vma` (4.2.1): the table writes come before the walks that read them.
// - `satp` = MODE 8 (Sv39), ASID 0, the root's page number (4.1.11). An unsupported MODE makes
//   the whole write have no effect, so the stub reads it back and parks if it differs.
// - `sfence.vma`: no translation from before the write is used. The next fetch is translated
//   through the identity leaf.
// Then `sp` and the program counter move to the high half and it jumps to `rust_entry`. A park
// prints nothing. It does not install a trap vector; `kmain` does that first.
#[cfg(target_arch = "riscv64")]
core::arch::global_asm!(
    r#"
    .section .text._start, "ax"
    .globl _start
_start:
    la t0, __bss_start
    la t1, __bss_end
1:
    bgeu t0, t1, 2f
    sd zero, 0(t0)
    addi t0, t0, 8
    j 1b
2:
    la t0, early_root
    li t1, {ram_leaf}
    sd t1, {ram_identity}(t0)
    li t2, {ram_high}
    add t2, t0, t2
    sd t1, 0(t2)
    li t1, {device_leaf}
    li t2, {device_high}
    add t2, t0, t2
    sd t1, 0(t2)

    li t1, {sum_mxr}
    csrc sstatus, t1
    sfence.vma x0, x0
    srli t0, t0, 12
    li t1, {sv39}
    or t0, t0, t1
    csrw satp, t0
    csrr t1, satp
    bne t0, t1, 3f
    sfence.vma x0, x0

    li t0, {offset}
    la sp, __stack_top
    add sp, sp, t0
    la t1, rust_entry
    add t1, t1, t0
    jr t1
3:
    wfi
    j 3b

    .section .bss.early_tables, "aw", @nobits
    .balign 4096
early_root:
    .space 4096
"#,
    ram_leaf = const early::RAM_LEAF,
    device_leaf = const early::DEVICE_LEAF,
    ram_identity = const early::RAM_IDENTITY_BYTE,
    ram_high = const early::RAM_HIGH_BYTE,
    device_high = const early::DEVICE_HIGH_BYTE,
    sum_mxr = const early::SUM_MXR,
    sv39 = const early::SATP_SV39,
    offset = const kernel::mem::layout::RISCV64.offset,
);

/// The values the riscv64 stub writes (RISC-V privileged manual).
#[cfg(target_arch = "riscv64")]
mod early {
    use kernel::mem::layout::RISCV64;

    /// PTE bits `V R W X A D` (manual 4.4.1).
    const LEAF: u64 = 1 | 1 << 1 | 1 << 2 | 1 << 3 | 1 << 6 | 1 << 7;
    /// The 1 GiB leaf for RAM: the page number goes in bits 53:10.
    pub(super) const RAM_LEAF: u64 = (RISCV64.ram_start >> 12) << 10 | LEAF;
    /// The 1 GiB leaf for physical 0, which holds the UART.
    pub(super) const DEVICE_LEAF: u64 = LEAF;

    /// The byte offset in the root table of the entry that translates `virt`: `VPN[2]` is
    /// bits 38:30 (manual 4.4.1).
    const fn root_byte(virt: u64) -> u64 {
        (virt >> 30 & 0x1ff) * 8
    }

    /// The identity entry for RAM: within the 12-bit store offset.
    pub(super) const RAM_IDENTITY_BYTE: u64 = root_byte(RISCV64.ram_start);
    /// The high-half entry for RAM.
    pub(super) const RAM_HIGH_BYTE: u64 = root_byte(RISCV64.phys_to_virt(RISCV64.ram_start));
    /// The high-half entry for the UART's gigabyte.
    pub(super) const DEVICE_HIGH_BYTE: u64 = root_byte(RISCV64.phys_to_virt(0));
    /// `sstatus.SUM` (bit 18) and `MXR` (bit 19).
    pub(super) const SUM_MXR: u64 = 1 << 18 | 1 << 19;
    /// `satp.MODE` = 8, Sv39 (manual 4.1.11, table 118).
    pub(super) const SATP_SV39: u64 = 8 << 60;

    // The three leaves are what the stub's Rust code touches: RAM is one aligned gigabyte and
    // the UART is below 1 GiB.
    const _: () = assert!(RISCV64.ram_start == 2 << 30 && RISCV64.devices[0] < 1 << 30);
    const _: () = assert!(RAM_IDENTITY_BYTE == 16 && RAM_HIGH_BYTE == 258 * 8);
    const _: () = assert!(DEVICE_HIGH_BYTE == 256 * 8);
}

// On aarch64 the stub is entered by QEMU's `-kernel` loader at EL1 (observed: the stub parks
// otherwise, and the banner printed), presumably with the MMU off (not read back). The image is
// linked in the high half (`KERNEL_OFFSET` + 0x4020_0000) and loaded at 0x4020_0000, so `_start`
// runs at physical addresses, and the link script makes the entry point the physical address of
// `_start`. Measured in chunk 049 with QEMU 11.1.3: it also enters at 0x4020_0000 when `e_entry`
// is the high address of `_start` (it translates an entry inside a segment); the physical entry
// point does not depend on that. Until the MMU is on, `adrp` yields physical addresses; only the
// `ldr xN, =symbol` literals yield the high ones.
//
// The device tree is at 0x4000_0000, 1 MiB long, below the image (measured in chunk 049 with the
// QEMU 11.1.3 monitor's `info roms`); `x0` was measured as 0 for a bare ELF under `-M virt` in
// M0.4 (`docs/chunks/004-spike-runner/log.toml`, `-cpu max`). This image reads neither. Nothing
// dereferences `x0`; whoever first uses it must observe it first.
//
// The stub parks, printing nothing, unless `CurrentEL` is EL1; passes `x0` on as the second
// argument; computes the hart as `MPIDR_EL1.Aff0` (enough for `-smp 1`; not a core identifier on
// multi-cluster machines); clears `.bss`; and builds the early tables (spec 049 section 4.2),
// which live in `.bss`: one level 0 table whose entry 0 points at a level 1 table with two 1 GiB
// blocks, Device at 0 (the UART) and Normal at 0x4000_0000 (RAM). Both `TTBR0_EL1` (the identity
// map) and `TTBR1_EL1` (the high half) get the level 0 table, since an address and its
// `KERNEL_OFFSET` alias have the same indices. The blocks are EL1 only and writable and
// executable at EL1 until the final tables replace them.
//
// Turning the MMU on (Arm ARM DDI 0487 M.d):
// - `dsb sy`: the table writes are complete before a walk can read them (D8.2.6).
// - `MAIR_EL1` (D24.2.126), `TCR_EL1` (D24.2.193) with `IPS` taken from
//   `ID_AA64MMFR0_EL1.PARange` (D24.2.87) and capped at 48 bits (0b101), and both `TTBR`s
//   (D24.2.208, D24.2.211), then `isb`.
// - `tlbi vmalle1`, `dsb nsh`: a TLB's state after reset may be UNKNOWN (D8.16.1); `ic iallu`
//   (C5.3.39), `dsb nsh`, `isb` likewise for the instruction cache before it is enabled.
// - `SCTLR_EL1` (D24.2.174): set `M` (bit 0), `C` (bit 2) and `I` (bit 12), clear `WXN` (bit 19),
//   which would make the writable early blocks non-executable; then `isb`. The next fetch is
//   translated through the identity map.
// Then `sp` and the program counter move to the high half and it calls `rust_entry(hart, dtb)`.
//
// It does not set up: FP and SIMD access (`CPACR_EL1`; the softfloat target emits none, checked
// on the built ELF), secondary cores, or the PSTATE interrupt masks beyond what QEMU hands over.
// `kmain` installs the exception vectors (`VBAR_EL1`) first, through `hw::aarch64::install`
// (chunk 032).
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
    adrp x2, early_l0
    add x2, x2, :lo12:early_l0
    adrp x3, early_l1
    add x3, x3, :lo12:early_l1
    orr x4, x3, #{table}
    str x4, [x2]
    ldr x4, ={device_block}
    str x4, [x3]
    ldr x4, ={ram_block}
    str x4, [x3, #8]
    dsb sy

    ldr x4, ={mair}
    msr mair_el1, x4
    mrs x5, id_aa64mmfr0_el1
    and x5, x5, #0xf
    mov x6, #5
    cmp x5, x6
    csel x5, x5, x6, lo
    ldr x4, ={tcr}
    bfi x4, x5, #32, #3
    msr tcr_el1, x4
    msr ttbr0_el1, x2
    msr ttbr1_el1, x2
    isb
    tlbi vmalle1
    dsb nsh
    ic iallu
    dsb nsh
    isb
    mrs x4, sctlr_el1
    bic x4, x4, #{wxn}
    ldr x5, ={sctlr_on}
    orr x4, x4, x5
    msr sctlr_el1, x4
    isb

    ldr x4, =__stack_top
    mov sp, x4
    ldr x4, =rust_entry
    br x4
3:
    wfe
    b 3b
    .ltorg

    .section .bss.early_tables, "aw", @nobits
    .balign 4096
early_l0:
    .space 4096
early_l1:
    .space 4096
"#,
    table = const early::TABLE,
    device_block = const early::DEVICE_BLOCK,
    ram_block = const early::RAM_BLOCK,
    mair = const kernel::mem::paging::MAIR_EL1,
    tcr = const early::TCR,
    wxn = const early::SCTLR_WXN,
    sctlr_on = const early::SCTLR_ON,
);

/// The values the aarch64 stub writes (Arm ARM DDI 0487 M.d).
#[cfg(target_arch = "aarch64")]
mod early {
    use kernel::mem::layout::{RAM_BASE, UART_PHYS};

    /// A table descriptor: valid, with bit 1 set (D8.3.1).
    pub(super) const TABLE: u64 = 0b11;
    /// Block descriptor bits (D8.3.1): valid with bit 1 clear, `AF`, and `UXN` (bit 54).
    const BLOCK: u64 = 1 | 1 << 10 | 1 << 54;
    /// The first 1 GiB, which holds the UART: attribute 0 (Device), `PXN` (bit 53).
    pub(super) const DEVICE_BLOCK: u64 = BLOCK | 1 << 53;
    /// The 1 GiB from RAM's start: attribute 1 (Normal), Inner Shareable.
    pub(super) const RAM_BLOCK: u64 = RAM_BASE | BLOCK | 1 << 2 | 0b11 << 8;
    /// `TCR_EL1` without `IPS` (D24.2.193): `T0SZ` = `T1SZ` = 16 (48-bit), both halves 4 KiB
    /// granule (`TG0` 0b00, `TG1` 0b10), walks Inner Shareable and Write-Back cacheable.
    pub(super) const TCR: u64 = {
        let t0 = 16 | 0b01 << 8 | 0b01 << 10 | 0b11 << 12;
        let t1 = 16 << 16 | 0b01 << 24 | 0b01 << 26 | 0b11 << 28 | 0b10 << 30;
        t0 | t1
    };
    /// `SCTLR_EL1.WXN`, bit 19.
    pub(super) const SCTLR_WXN: u64 = 1 << 19;
    /// `SCTLR_EL1.{M, C, I}`, bits 0, 2 and 12.
    pub(super) const SCTLR_ON: u64 = 1 | 1 << 2 | 1 << 12;

    // The two blocks cover what the stub's Rust code touches.
    const _: () = assert!(RAM_BASE == 1 << 30 && UART_PHYS < 1 << 30);
}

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
/// On riscv64 and aarch64 translation is on and the code runs at its high addresses. On
/// aarch64 `dtb` is `x0` on entry:
/// measured as 0 for a bare ELF under `-M virt` in M0.4, not read back by this image, and never
/// dereferenced (see the comment on the aarch64 stub above).
// SAFETY: `rust_entry` is the only symbol with this name in the image, so the unmangled name
// cannot collide with another definition; it is called only from the assembly above.
#[unsafe(no_mangle)]
extern "C" fn rust_entry(hartid: usize, dtb: usize) -> ! {
    crate::boot::kmain(hartid, dtb)
}
