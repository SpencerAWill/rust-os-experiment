//! `AArch64` hardware access: the PL011 UART of the QEMU `virt` machine.

use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::mem::layout::{AARCH64, UART_PHYS};
use kernel::trap::{Aarch64Frame, Resume};

/// The kernel address of QEMU `virt`'s first PL011, in the high half (an assumption about the
/// machine, not read from the device tree).
#[expect(
    clippy::cast_possible_truncation,
    reason = "this module is compiled for aarch64 only, where `usize` has 64 bits"
)]
const UART_BASE: usize = AARCH64.phys_to_virt(UART_PHYS) as usize;
/// Offset of the flag register, `UARTFR`.
const UARTFR: usize = 0x18;
/// `UARTFR` bit 5, `TXFF`: the transmit FIFO (or holding register) is full.
const UARTFR_TXFF: u32 = 1 << 5;
/// The most polls `write_byte` makes while waiting for room in the transmitter.
const POLL_LIMIT: u32 = 1_000_000;

/// The write side of the `virt` PL011.
#[derive(Debug)]
pub struct Uart(());

impl Uart {
    /// A handle on the PL011 at its fixed `virt` address.
    ///
    /// # Safety
    ///
    /// The code must run on the QEMU `virt` machine, with the PL011 mapped as Device memory at
    /// the kernel address of `0x0900_0000` (data register at offset 0, flag register at offset
    /// `0x18`, both 4-byte aligned) and nothing else using that range.
    pub unsafe fn new() -> Self {
        Uart(())
    }

    /// Writes one byte once the transmitter has room.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the transmitter was still full after 1,000,000 polls; nothing is
    /// written.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error> {
        let ready = kernel::poll::poll_until(POLL_LIMIT, || {
            // SAFETY: `Uart::new`'s contract holds for any `Uart`: the PL011 is mapped at
            // `UART_BASE` and nothing else uses that range; `UARTFR` is a readable, 4-byte
            // aligned 32-bit register at a non-null address.
            let fr = unsafe { ((UART_BASE + UARTFR) as *const u32).read_volatile() };
            fr & UARTFR_TXFF == 0
        });
        if !ready {
            return Err(fmt::Error);
        }
        // SAFETY: as above, by `Uart::new`'s contract; offset 0 is `UARTDR`, a writable,
        // 4-byte aligned register of which the low byte is the data.
        unsafe { (UART_BASE as *mut u32).write_volatile(u32::from(byte)) };
        Ok(())
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().try_for_each(|b| self.write_byte(b))
    }
}

/// Suspends the core until an interrupt is pending (`wfi`).
pub fn wait_for_interrupt() {
    // SAFETY: `wfi` reads and writes no memory and no registers the compiler uses; it may
    // return at any time, including at once, which the callers' loops allow for.
    unsafe { core::arch::asm!("wfi", options(nomem, nostack)) };
}

/// The trap handler `install` takes: called with the saved frame; it returns whether the stub
/// restores the frame and `eret`s (`Resume`, only for vector entry 8) or parks (`Park`, spec 036
/// R3).
pub type Handler = extern "C" fn(&mut Aarch64Frame) -> Resume;

/// The handler `install` was given, as an address; 0 until then.
static HANDLER: AtomicUsize = AtomicUsize::new(0);

/// Bytes the stub reserves for the frame: its size rounded up to the 16-byte stack alignment.
const FRAME_BYTES: usize = size_of::<Aarch64Frame>().next_multiple_of(16);

/// The bit of `sp` that is clear in the kernel stack and set in the 16 KiB below it: the link
/// script makes the stack 16 KiB, aligned to 32 KiB (spec 049 section 4.3).
const STACK_BIT: u32 = (16 * 1024_u32).trailing_zeros();

// The vector table and trap stub (spec 032 R1, §4.4). `VBAR_EL1` needs 2 KiB alignment; each of
// the 16 entries is 0x80 bytes. Every entry reserves the frame on the current stack and, before
// writing anything to it, checks that it lies in the kernel stack (spec 049 R9): an overflow
// that hits the unmapped guard page would otherwise fault again in the vector, each time lowering
// `sp` by a frame, until it walked past the guard into `.bss` and wrote there. The check is one
// bit of the new `sp` (`STACK_BIT`); a failing entry parks with no memory access. No register is
// free and memory must not be touched, so x0 is held in `TPIDR_EL1` meanwhile (a software
// register the PE makes no use of, Arm ARM DDI 0487 M.d, D24.2.204; nothing else here uses it,
// and no exception can come between the `msr` and the `mrs`, which only test `sp`). The check
// does not catch an `sp` 16 to 32 KiB below the stack, which only a single frame of more than a
// page could jump to past the guard. Entries 8 to 15 come from a lower EL with `SP_EL1` at the
// stack top, so they always pass. Every entry then saves
// x0 and x1, puts its index (0 to 15) in x0 and branches to the common stub, which saves the
// rest into an `Aarch64Frame` (offsets from `offset_of!`) and calls the installed handler with
// a pointer to it. If the handler returns `Resume` (1) and the entry was 8 (synchronous, lower
// EL, AArch64), the stub restores `ELR_EL1`, `SPSR_EL1`, `SP_EL0` and x0 to x30 from the frame,
// drops the frame (`SP_EL1` is the kernel stack top again) and `eret`s; any other return value,
// or any other entry, parks (spec 036 §4.2). Entries 0 to 3
// interrupt code running on `SP_EL0` (the current EL with `SPSel` 0) and entries 8 to 15 come
// from a lower EL (its `SP_EL0`); the frame records `SP_EL0` for both. Only entries 4 to 7
// (current EL on `SP_ELx`) interrupt code on the stack the stub is using.
core::arch::global_asm!(
    ".section .text.trap_entry,\"ax\"",
    ".macro hw_vec idx",
    ".balign 0x80",
    "sub sp, sp, #{frame_bytes}",
    "msr tpidr_el1, x0",
    "mov x0, sp",
    "tbnz x0, #{stack_bit}, hw_trap_park",
    "mrs x0, tpidr_el1",
    "stp x0, x1, [sp, #{o_x0}]",
    "mov x0, #\\idx",
    "b hw_trap_common",
    ".endm",
    ".balign 0x800",
    ".global hw_vectors",
    "hw_vectors:",
    "hw_vec 0", "hw_vec 1", "hw_vec 2", "hw_vec 3",
    "hw_vec 4", "hw_vec 5", "hw_vec 6", "hw_vec 7",
    "hw_vec 8", "hw_vec 9", "hw_vec 10", "hw_vec 11",
    "hw_vec 12", "hw_vec 13", "hw_vec 14", "hw_vec 15",
    ".balign 4",
    "hw_trap_common:",
    "stp x2, x3, [sp, #{o_x2}]",
    "stp x4, x5, [sp, #{o_x4}]",
    "stp x6, x7, [sp, #{o_x6}]",
    "stp x8, x9, [sp, #{o_x8}]",
    "stp x10, x11, [sp, #{o_x10}]",
    "stp x12, x13, [sp, #{o_x12}]",
    "stp x14, x15, [sp, #{o_x14}]",
    "stp x16, x17, [sp, #{o_x16}]",
    "stp x18, x19, [sp, #{o_x18}]",
    "stp x20, x21, [sp, #{o_x20}]",
    "stp x22, x23, [sp, #{o_x22}]",
    "stp x24, x25, [sp, #{o_x24}]",
    "stp x26, x27, [sp, #{o_x26}]",
    "stp x28, x29, [sp, #{o_x28}]",
    "str x30, [sp, #{o_x30}]",
    "str x0, [sp, #{o_source}]",
    // The interrupted stack pointer: the one before the `sub` for entries 4 to 7 (current EL on
    // SP_ELx), SP_EL0 for the others (0 to 3, and 8 to 15 from a lower EL).
    "add x1, sp, #{frame_bytes}",
    "sub x2, x0, #4",
    "cmp x2, #4",
    "b.lo 1f",
    "mrs x1, sp_el0",
    "1:",
    "str x1, [sp, #{o_sp}]",
    "mrs x1, elr_el1",
    "str x1, [sp, #{o_elr}]",
    "mrs x1, spsr_el1",
    "str x1, [sp, #{o_spsr}]",
    "mrs x1, esr_el1",
    "str x1, [sp, #{o_esr}]",
    "mrs x1, far_el1",
    "str x1, [sp, #{o_far}]",
    "mov x0, sp",
    "adrp x1, {handler}",
    "ldr x1, [x1, :lo12:{handler}]",
    "blr x1",
    // The handler's result is in x0: resume only on exactly 1 (`Resume::Resume`) from entry 8.
    "cmp x0, #1",
    "b.ne 2f",
    "ldr x1, [sp, #{o_source}]",
    "cmp x1, #8",
    "b.ne 2f",
    "ldr x1, [sp, #{o_elr}]",
    "msr elr_el1, x1",
    "ldr x1, [sp, #{o_spsr}]",
    // Always return to EL0t: clear M[4:0] whatever the frame says.
    "and x1, x1, #0xffffffffffffffe0",
    "msr spsr_el1, x1",
    "ldr x1, [sp, #{o_sp}]",
    "msr sp_el0, x1",
    "ldp x2, x3, [sp, #{o_x2}]",
    "ldp x4, x5, [sp, #{o_x4}]",
    "ldp x6, x7, [sp, #{o_x6}]",
    "ldp x8, x9, [sp, #{o_x8}]",
    "ldp x10, x11, [sp, #{o_x10}]",
    "ldp x12, x13, [sp, #{o_x12}]",
    "ldp x14, x15, [sp, #{o_x14}]",
    "ldp x16, x17, [sp, #{o_x16}]",
    "ldp x18, x19, [sp, #{o_x18}]",
    "ldp x20, x21, [sp, #{o_x20}]",
    "ldp x22, x23, [sp, #{o_x22}]",
    "ldp x24, x25, [sp, #{o_x24}]",
    "ldp x26, x27, [sp, #{o_x26}]",
    "ldp x28, x29, [sp, #{o_x28}]",
    "ldr x30, [sp, #{o_x30}]",
    "ldp x0, x1, [sp, #{o_x0}]",
    "add sp, sp, #{frame_bytes}",
    "eret",
    // Also where a vector goes, with no register or memory written, on a stack overflow.
    "hw_trap_park:",
    "2: wfi",
    "b 2b",
    stack_bit = const STACK_BIT,
    frame_bytes = const FRAME_BYTES,
    o_x0 = const offset_of!(Aarch64Frame, x0),
    o_x2 = const offset_of!(Aarch64Frame, x2),
    o_x4 = const offset_of!(Aarch64Frame, x4),
    o_x6 = const offset_of!(Aarch64Frame, x6),
    o_x8 = const offset_of!(Aarch64Frame, x8),
    o_x10 = const offset_of!(Aarch64Frame, x10),
    o_x12 = const offset_of!(Aarch64Frame, x12),
    o_x14 = const offset_of!(Aarch64Frame, x14),
    o_x16 = const offset_of!(Aarch64Frame, x16),
    o_x18 = const offset_of!(Aarch64Frame, x18),
    o_x20 = const offset_of!(Aarch64Frame, x20),
    o_x22 = const offset_of!(Aarch64Frame, x22),
    o_x24 = const offset_of!(Aarch64Frame, x24),
    o_x26 = const offset_of!(Aarch64Frame, x26),
    o_x28 = const offset_of!(Aarch64Frame, x28),
    o_x30 = const offset_of!(Aarch64Frame, x30),
    o_source = const offset_of!(Aarch64Frame, source),
    o_sp = const offset_of!(Aarch64Frame, sp),
    o_elr = const offset_of!(Aarch64Frame, elr),
    o_spsr = const offset_of!(Aarch64Frame, spsr),
    o_esr = const offset_of!(Aarch64Frame, esr),
    o_far = const offset_of!(Aarch64Frame, far),
    handler = sym HANDLER,
);

unsafe extern "C" {
    /// The vector table, defined by the `global_asm!` above (2 KiB aligned).
    fn hw_vectors();
}

/// Installs the trap entry so that an exception reaches `handler` (spec 032 R1).
///
/// Records `handler`, points `VBAR_EL1` at the vector table and synchronises.
///
/// # Safety
///
/// Call it once, on the boot core, at EL1, before any other core runs.
pub unsafe fn install(handler: Handler) {
    HANDLER.store(handler as usize, Ordering::Relaxed);
    let table = hw_vectors as unsafe extern "C" fn() as usize;
    // SAFETY: `VBAR_EL1` is an EL1 system register the kernel owns; `table` is the 2 KiB
    // aligned vector table, so the reserved low bits are 0. The handler address is stored
    // first, so the stub never reads an empty `HANDLER` once `VBAR_EL1` points at the table.
    // `isb` makes the write take effect before the next instruction. The block is not `nomem`,
    // so the compiler cannot move the `HANDLER` store after it.
    unsafe {
        core::arch::asm!("msr vbar_el1, {0}", "isb", in(reg) table, options(nostack));
    }
}

/// Bytes in a page table.
const TABLE_BYTES: u64 = 4096;

/// Table memory for [`kernel::mem::paging::Mapper`] over the arena, reached through the direct
/// map (spec 049 section 4.1).
#[derive(Debug)]
pub struct ArenaTables {
    /// The arena's physical address; 4 KiB aligned.
    phys_base: u64,
    /// The bytes of the range.
    len: usize,
}

impl ArenaTables {
    /// Table memory over the `len` bytes at physical address `phys_base`. `None` if
    /// `phys_base` is not 4 KiB aligned, or the range reaches bit 48.
    ///
    /// # Safety
    ///
    /// `phys_base..phys_base + len` must be RAM that is mapped writable at
    /// `AARCH64.phys_to_virt` of
    /// itself for as long as the returned value is used, and a frame of it that `table` is asked
    /// for must be a table frame that nothing accesses but the MMU while the returned reference
    /// is alive (other frames of the range may be accessed elsewhere).
    #[must_use]
    pub unsafe fn new(phys_base: u64, len: usize) -> Option<Self> {
        let in_range = phys_base
            .checked_add(len as u64)
            .is_some_and(|end| end <= 1 << 48);
        (phys_base.is_multiple_of(TABLE_BYTES) && in_range).then_some(Self { phys_base, len })
    }
}

impl kernel::mem::paging::TableMemory for ArenaTables {
    fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]> {
        let off = phys.checked_sub(self.phys_base)?;
        if !phys.is_multiple_of(TABLE_BYTES) || (self.len as u64).checked_sub(off)? < TABLE_BYTES {
            return None;
        }
        let ptr = AARCH64.phys_to_virt(phys) as *mut [u64; 512];
        // SAFETY: the check puts the whole 4 KiB frame inside the range of `new`, whose
        // contract makes it mapped, writable and, for a table frame, ours alone; `phys` is 4
        // KiB aligned and the direct map keeps the alignment, so the pointer is aligned for
        // `u64`. `&mut self` keeps the returned reference unique for its lifetime.
        Some(unsafe { &mut *ptr })
    }

    // The walk is a separate observer, and a write to a table is guaranteed to be observable
    // by it only after a `dsb` (Arm ARM DDI 0487 M.d, D8.2.6.1, RSPVBD): without one here it
    // could follow the link to a new table and read the frame's old contents.
    fn publish(&mut self) {
        // SAFETY: a barrier only; no register or memory the compiler uses is changed. Not
        // `nomem`, so the compiler cannot move the zeroing or the link across it.
        unsafe { core::arch::asm!("dsb ishst", options(nostack, preserves_flags)) };
    }
}

/// Makes earlier writes of new (previously invalid) table entries visible to the table walk.
///
/// The entries include those that link newly allocated tables; that such a table is seen zeroed
/// no later than its link is [`ArenaTables`]' `publish`, which `Mapper` calls between the two.
///
/// An invalid entry is never cached in a TLB (Arm ARM DDI 0487 M.d, D8.16, RXCLRD), so a new
/// mapping needs no TLB invalidation, only `dsb ishst` for the walk to see the writes (D8.2.6)
/// and `isb` for the instructions after it. A changed or removed entry needs more than this.
pub fn publish_table_writes() {
    // SAFETY: barriers only; no register or memory the compiler uses is changed. Not `nomem`,
    // so the compiler cannot move the table writes past it.
    unsafe { core::arch::asm!("dsb ishst", "isb", options(nostack, preserves_flags)) };
}

// The first half of the table switch (spec 049 section 4.3). It runs at its physical address,
// reached through the identity map in `TTBR0_EL1`, because no high address is mapped while
// `TTBR1_EL1` holds the empty table. It touches no memory, so no stack, and returns through `x30`,
// which holds the caller's high address. `x0` is the new `TTBR1_EL1` root, `x1` the empty table.
// The sequence is break-before-make (Arm ARM DDI 0487 M.d, D8.17.1, RDDMVT), with the whole of
// `TTBR1_EL1`'s range in the place of one entry:
// - `dsb ish`: the new tables' writes are visible to the walk (D8.2.6) before they are used.
// - `msr ttbr1_el1, x1`, `isb`: the old translations are replaced by invalid ones (step 1; the
//   `isb` makes the register write take effect, D24.1.2).
// - `dsb ish`: completes it (step 2).
// - `tlbi vmalle1is` (C5.5.78): invalidates every stage 1 EL1&0 entry, walk caches included
//   (step 3).
// - `dsb ish`: the invalidation has completed (step 4); `isb`.
// - `msr ttbr1_el1, x0`, `isb`: the new root (step 5; step 6 is the `isb`, since what is
//   written is a register, and the tables under it are already visible), in effect before the
//   return to the high half.
core::arch::global_asm!(
    ".section .text.switch_ttbr1,\"ax\"",
    ".balign 4",
    ".global hw_switch_ttbr1",
    "hw_switch_ttbr1:",
    "dsb ish",
    "msr ttbr1_el1, x1",
    "isb",
    "dsb ish",
    "tlbi vmalle1is",
    "dsb ish",
    "isb",
    "msr ttbr1_el1, x0",
    "isb",
    "ret",
);

unsafe extern "C" {
    fn hw_switch_ttbr1();
}

/// Replaces the live translation tables: `TTBR1_EL1` gets `high_root` by break-before-make run
/// from the identity map (spec 049 section 4.3), then `TTBR0_EL1` gets `low_root`, which
/// removes the identity map, and the TLB is invalidated again.
///
/// # Safety
///
/// Call it at EL1 on the only core, with the MMU on and `TTBR0_EL1` mapping the image's code at
/// its physical addresses, executable. `high_root` and `low_root` must be the physical addresses
/// of 4 KiB level 0 tables of a 4 KiB granule, 48-bit regime, with `low_root` empty. The tables
/// under `high_root` must map, at the addresses the current tables use, the running code, the
/// stack, the vectors, the UART (as Device memory) and everything else that is still to be
/// accessed, with memory types equal to the current ones. Exceptions that could be taken during
/// the switch (interrupts, `SError`) must be masked or absent.
pub unsafe fn switch_tables(high_root: u64, low_root: u64) {
    let routine = AARCH64.virt_to_phys(hw_switch_ttbr1 as unsafe extern "C" fn() as usize as u64);
    // SAFETY: by the contract, `routine` (in the image's text) is mapped at its physical
    // address and the new tables map the return address and all that follows. The routine
    // changes only `TTBR1_EL1` and the TLB, uses `x0`, `x1` and `x30`, declared below, and no
    // stack. `TTBR0_EL1` is written only after it has returned to the high half: `msr`, `isb`
    // puts the empty table in place, `tlbi vmalle1is` (C5.5.78) removes the identity map's
    // entries, `dsb ish` completes it and `isb` discards what was fetched before. Nothing
    // replaces them, so no second break-before-make is needed. The block is not `nomem`, so
    // the compiler cannot move the table writes after it (lesson kernel-2).
    unsafe {
        core::arch::asm!(
            "blr {routine}",
            "msr ttbr0_el1, x1",
            "isb",
            "tlbi vmalle1is",
            "dsb ish",
            "isb",
            routine = in(reg) routine,
            in("x0") high_root,
            in("x1") low_root,
            out("x30") _,
            options(nostack),
        );
    }
}

// The test fault (spec 032 §4.6): a load from 0xc000000, which `virt` leaves without a device
// between the GIC and the PCIe window start, and which no table maps: the low half is empty
// after the final tables (measured in chunk 049: ESR 0x96000004, a level 0 translation fault,
// FAR = the address). The label is the faulting instruction's address.
core::arch::global_asm!(
    ".section .text.test_fault,\"ax\"",
    ".balign 4",
    ".global hw_test_fault",
    ".global hw_test_fault_insn",
    "hw_test_fault:",
    "movz x0, #0xc00, lsl #16",
    "hw_test_fault_insn:",
    "ldr x0, [x0]",
    // Not reached: the load faults and the handler does not return.
    "ret",
);

unsafe extern "C" {
    fn hw_test_fault();
    fn hw_test_fault_insn();
}

/// The address of the faulting instruction of [`test_fault`] (spec 032 §4.6).
#[must_use]
pub fn test_fault_address() -> usize {
    hw_test_fault_insn as unsafe extern "C" fn() as usize
}

/// Performs the test fault (spec 032 §4.6): a load from an unmapped address.
pub fn test_fault() {
    // SAFETY: `hw_test_fault` is the routine above; it clobbers only `x0`, which the call's
    // clobber list covers, and faults into the installed vector table.
    unsafe {
        core::arch::asm!("bl {f}", f = sym hw_test_fault, clobber_abi("C"));
    }
}

/// The user address the test program (the `.user_text` section's first byte) is mapped at, and
/// where [`enter_user`] starts it (spec 049 section 4.6). Clear of the `paging` scenario's
/// scratch mappings.
pub const USER_CODE_ENTRY: u64 = 0x4010_0000;
/// The user address of the stack page (one page, read-write, not executable).
pub const USER_STACK: u64 = 0x4010_4000;
/// The top of the user stack page: the `SP_EL0` [`enter_user`] starts the program with.
pub const USER_STACK_TOP: u64 = USER_STACK + TABLE_BYTES;
/// The kernel address the program loads from after its last call, to fault at EL0: the start of
/// the image (the physical load address of `aarch64.ld`, in the high half). A constant, because
/// the program takes no kernel symbol's address; the image checks it against its own start.
pub const USER_FAULT_ADDRESS: u64 = AARCH64.phys_to_virt(0x4020_0000);

const _: () = {
    // The program and its stack are on different pages, with the page below the stack unmapped.
    assert!(USER_CODE_ENTRY.is_multiple_of(TABLE_BYTES) && USER_STACK.is_multiple_of(TABLE_BYTES));
    assert!(USER_CODE_ENTRY < USER_STACK);
    // The program's `sp` check builds the value from two 16-bit pieces.
    assert!(USER_STACK_TOP >> 32 == 0);
};

// The user-mode test program (spec 036 §4.4, spec 049 §4.6), position independent, in its own
// page-aligned section `.user_text` (the linker script gives it page bounds). It sets `NZCV`,
// loads sentinels, `svc #0`, spills x0 to x30, `sp` and `NZCV` to its stack with aligned stores,
// compares them with what they must hold and reports a mask (bit n for xn, bit 31 `sp`, bit 32
// `NZCV`) in a second call. Once that returns it loads from `USER_FAULT_ADDRESS`, a kernel page,
// which faults at EL0. It touches nothing but its own stack. Constants are built from 16-bit
// pieces (`movz`/`movk`); the sentinel and argument bases have only their top 16 bits set, which
// the const asserts below check. No atomic read-modify-write is used (lesson kernel-1).
/// A constant's bit pattern as the signed immediate `global_asm!` takes.
const fn as_i64(v: u64) -> i64 {
    i64::from_ne_bytes(v.to_ne_bytes())
}

/// The 16-bit piece of `v` at bit `shift`, as an immediate.
const fn piece(v: u64, shift: u32) -> i64 {
    as_i64((v >> shift) & 0xffff)
}

const _: () = {
    assert!(kernel::call::SENTINEL_BASE.trailing_zeros() >= 48);
    assert!(kernel::call::ARG_BASE.trailing_zeros() >= 48);
    assert!(kernel::call::CALL_CHECK >> 32 == 0);
    assert!(kernel::call::CALL_DONE >> 32 == 0);
    assert!(kernel::call::CHECK_STATUS == 0);
};

core::arch::global_asm!(
    ".section .user_text,\"ax\"",
    ".balign 16",
    ".global hw_test_user",
    ".global hw_test_user_after_call",
    ".global hw_test_user_end",
    // `chk slot, n, hi, mid, lo, low`: bit n of x2 |= (saved value at slot != the constant).
    ".macro chk slot, n, hi, mid, lo, low",
    "ldr x0, [sp, #\\slot]",
    "movz x1, #\\hi, lsl #48",
    "movk x1, #\\mid, lsl #32",
    "movk x1, #\\lo, lsl #16",
    "movk x1, #\\low",
    "cmp x0, x1",
    "cset x0, ne",
    "lsl x0, x0, #\\n",
    "orr x2, x2, x0",
    ".endm",
    "hw_test_user:",
    "sub sp, sp, #272",
    // NZCV = N and C (0xa000_0000), through x0, which is loaded afterwards.
    "movz x0, #0xa000, lsl #16",
    "msr nzcv, x0",
    "movz x0, #{arg_hi}, lsl #48",
    "movk x0, #0",
    "movz x1, #{arg_hi}, lsl #48",
    "movk x1, #1",
    "movz x2, #{arg_hi}, lsl #48",
    "movk x2, #2",
    "movz x3, #{arg_hi}, lsl #48",
    "movk x3, #3",
    "movz x4, #{arg_hi}, lsl #48",
    "movk x4, #4",
    "movz x5, #{arg_hi}, lsl #48",
    "movk x5, #5",
    "movz x6, #{sent_hi}, lsl #48",
    "movk x6, #6",
    "movz x7, #{sent_hi}, lsl #48",
    "movk x7, #7",
    "movz x8, #{check_mid}, lsl #16",
    "movk x8, #{check_low}",
    "movz x9, #{sent_hi}, lsl #48",
    "movk x9, #9",
    "movz x10, #{sent_hi}, lsl #48",
    "movk x10, #10",
    "movz x11, #{sent_hi}, lsl #48",
    "movk x11, #11",
    "movz x12, #{sent_hi}, lsl #48",
    "movk x12, #12",
    "movz x13, #{sent_hi}, lsl #48",
    "movk x13, #13",
    "movz x14, #{sent_hi}, lsl #48",
    "movk x14, #14",
    "movz x15, #{sent_hi}, lsl #48",
    "movk x15, #15",
    "movz x16, #{sent_hi}, lsl #48",
    "movk x16, #16",
    "movz x17, #{sent_hi}, lsl #48",
    "movk x17, #17",
    "movz x18, #{sent_hi}, lsl #48",
    "movk x18, #18",
    "movz x19, #{sent_hi}, lsl #48",
    "movk x19, #19",
    "movz x20, #{sent_hi}, lsl #48",
    "movk x20, #20",
    "movz x21, #{sent_hi}, lsl #48",
    "movk x21, #21",
    "movz x22, #{sent_hi}, lsl #48",
    "movk x22, #22",
    "movz x23, #{sent_hi}, lsl #48",
    "movk x23, #23",
    "movz x24, #{sent_hi}, lsl #48",
    "movk x24, #24",
    "movz x25, #{sent_hi}, lsl #48",
    "movk x25, #25",
    "movz x26, #{sent_hi}, lsl #48",
    "movk x26, #26",
    "movz x27, #{sent_hi}, lsl #48",
    "movk x27, #27",
    "movz x28, #{sent_hi}, lsl #48",
    "movk x28, #28",
    "movz x29, #{sent_hi}, lsl #48",
    "movk x29, #29",
    "movz x30, #{sent_hi}, lsl #48",
    "movk x30, #30",
    "svc #0",
    "hw_test_user_after_call:",
    "stp x0, x1, [sp, #0]",
    "stp x2, x3, [sp, #16]",
    "stp x4, x5, [sp, #32]",
    "stp x6, x7, [sp, #48]",
    "stp x8, x9, [sp, #64]",
    "stp x10, x11, [sp, #80]",
    "stp x12, x13, [sp, #96]",
    "stp x14, x15, [sp, #112]",
    "stp x16, x17, [sp, #128]",
    "stp x18, x19, [sp, #144]",
    "stp x20, x21, [sp, #160]",
    "stp x22, x23, [sp, #176]",
    "stp x24, x25, [sp, #192]",
    "stp x26, x27, [sp, #208]",
    "stp x28, x29, [sp, #224]",
    "str x30, [sp, #240]",
    "mrs x0, nzcv",
    "str x0, [sp, #256]",
    "mov x2, #0",
    // `sp` must be the stack top less the 272 bytes taken.
    "movz x0, #{top_hi}, lsl #16",
    "movk x0, #{top_lo}",
    "sub x0, x0, #272",
    "mov x1, sp",
    "cmp x0, x1",
    "cset x0, ne",
    "lsl x0, x0, #31",
    "orr x2, x2, x0",
    // NZCV: the `mrs` result keeps the flag bits only; compare those with N and C.
    "ldr x0, [sp, #256]",
    "movz x1, #0xa000, lsl #16",
    "cmp x0, x1",
    "cset x0, ne",
    "lsl x0, x0, #32",
    "orr x2, x2, x0",
    "chk 0, 0, 0, 0, 0, {status}",
    "chk 8, 1, {value_hi}, {value_mid}, {value_lo}, {value_low}",
    "chk 16, 2, {arg_hi}, 0, 0, 2",
    "chk 24, 3, {arg_hi}, 0, 0, 3",
    "chk 32, 4, {arg_hi}, 0, 0, 4",
    "chk 40, 5, {arg_hi}, 0, 0, 5",
    "chk 48, 6, {sent_hi}, 0, 0, 6",
    "chk 56, 7, {sent_hi}, 0, 0, 7",
    "chk 64, 8, 0, 0, {check_mid}, {check_low}",
    "chk 72, 9, {sent_hi}, 0, 0, 9",
    "chk 80, 10, {sent_hi}, 0, 0, 10",
    "chk 88, 11, {sent_hi}, 0, 0, 11",
    "chk 96, 12, {sent_hi}, 0, 0, 12",
    "chk 104, 13, {sent_hi}, 0, 0, 13",
    "chk 112, 14, {sent_hi}, 0, 0, 14",
    "chk 120, 15, {sent_hi}, 0, 0, 15",
    "chk 128, 16, {sent_hi}, 0, 0, 16",
    "chk 136, 17, {sent_hi}, 0, 0, 17",
    "chk 144, 18, {sent_hi}, 0, 0, 18",
    "chk 152, 19, {sent_hi}, 0, 0, 19",
    "chk 160, 20, {sent_hi}, 0, 0, 20",
    "chk 168, 21, {sent_hi}, 0, 0, 21",
    "chk 176, 22, {sent_hi}, 0, 0, 22",
    "chk 184, 23, {sent_hi}, 0, 0, 23",
    "chk 192, 24, {sent_hi}, 0, 0, 24",
    "chk 200, 25, {sent_hi}, 0, 0, 25",
    "chk 208, 26, {sent_hi}, 0, 0, 26",
    "chk 216, 27, {sent_hi}, 0, 0, 27",
    "chk 224, 28, {sent_hi}, 0, 0, 28",
    "chk 232, 29, {sent_hi}, 0, 0, 29",
    "chk 240, 30, {sent_hi}, 0, 0, 30",
    "mov x0, x2",
    "movz x8, #{done_mid}, lsl #16",
    "movk x8, #{done_low}",
    "svc #0",
    // The core resumed after the last call: load from a kernel page, which faults at EL0.
    "movz x0, #{fault_3}, lsl #48",
    "movk x0, #{fault_2}, lsl #32",
    "movk x0, #{fault_1}, lsl #16",
    "movk x0, #{fault_0}",
    "ldr x1, [x0]",
    // Not reached: the load faults and the core parks.
    "1: b 1b",
    "hw_test_user_end:",
    sent_hi = const piece(kernel::call::SENTINEL_BASE, 48),
    arg_hi = const piece(kernel::call::ARG_BASE, 48),
    check_mid = const piece(kernel::call::CALL_CHECK, 16),
    check_low = const piece(kernel::call::CALL_CHECK, 0),
    done_mid = const piece(kernel::call::CALL_DONE, 16),
    done_low = const piece(kernel::call::CALL_DONE, 0),
    status = const piece(kernel::call::CHECK_STATUS, 0),
    value_hi = const piece(kernel::call::CHECK_VALUE, 48),
    value_mid = const piece(kernel::call::CHECK_VALUE, 32),
    value_lo = const piece(kernel::call::CHECK_VALUE, 16),
    value_low = const piece(kernel::call::CHECK_VALUE, 0),
    top_hi = const piece(USER_STACK_TOP, 16),
    top_lo = const piece(USER_STACK_TOP, 0),
    fault_3 = const piece(USER_FAULT_ADDRESS, 48),
    fault_2 = const piece(USER_FAULT_ADDRESS, 32),
    fault_1 = const piece(USER_FAULT_ADDRESS, 16),
    fault_0 = const piece(USER_FAULT_ADDRESS, 0),
);

unsafe extern "C" {
    fn hw_test_user();
    fn hw_test_user_after_call();
    fn hw_test_user_end();
    /// The first byte of `.user_text` (linker script).
    static __user_text_start: u8;
}

/// The offset of the instruction after the program's first `svc` from its entry: its user address
/// is `USER_CODE_ENTRY + test_user_after_call_offset()` once the section is mapped there.
#[must_use]
pub fn test_user_after_call_offset() -> usize {
    hw_test_user_after_call as unsafe extern "C" fn() as usize
        - hw_test_user as unsafe extern "C" fn() as usize
}

/// The length in bytes of the program's code (inside the `.user_text` section's pages).
#[must_use]
pub fn test_user_len() -> usize {
    hw_test_user_end as unsafe extern "C" fn() as usize
        - hw_test_user as unsafe extern "C" fn() as usize
}

/// The image address of the program's first instruction (`hw_test_user`).
#[must_use]
pub fn test_user_entry_address() -> usize {
    hw_test_user as unsafe extern "C" fn() as usize
}

/// The image address of the first byte of `.user_text` (4 KiB aligned).
#[must_use]
pub fn user_text_start() -> usize {
    core::ptr::addr_of!(__user_text_start) as usize
}

/// Removes every TLB entry for the page of `virt`, in all address spaces (`TLBI VAAE1IS`, Arm
/// ARM DDI 0487 M.d, C5.5.54; the operand is VA[55:12]).
pub fn invalidate_page(virt: u64) {
    let operand = (virt >> 12) & ((1 << 44) - 1);
    // SAFETY: invalidating a TLB entry changes no translation the tables do not already give; no
    // register or memory the compiler uses is changed. `dsb ishst` first makes earlier table
    // writes visible to the walk, `dsb ish` completes the invalidation and `isb` discards what
    // was fetched before. Not `nomem`, so the compiler cannot move the table writes past it.
    unsafe {
        core::arch::asm!(
            "dsb ishst",
            "tlbi vaae1is, {0}",
            "dsb ish",
            "isb",
            in(reg) operand,
            options(nostack, preserves_flags)
        );
    }
}

/// Enters EL0 at [`USER_CODE_ENTRY`] with `SP_EL0` = [`USER_STACK_TOP`] (spec 049 section 4.6):
/// sets `SP_EL0`, `ELR_EL1` and `SPSR_EL1` (`EL0t`, `DAIF` masked), selects `SP_EL1`, resets it
/// to the kernel stack top and executes `eret`. It takes no arguments: the entry and the stack
/// are this module's constants, so no caller can hand it a kernel address.
///
/// # Safety
///
/// Call it once at EL1 with `install` done and the live tables mapping [`USER_CODE_ENTRY`] to
/// the `.user_text` section (user, read, execute) and [`USER_STACK`] to a page the user may read
/// and write; nothing returns here. `x0` to `x30` are zeroed before `eret` (spec 049 R10), so no
/// kernel value reaches the program in a general register.
pub unsafe fn enter_user() -> ! {
    // SAFETY: `SP_EL0`, `ELR_EL1`, `SPSR_EL1` and `SPSel` are EL1 registers the kernel owns.
    // `__stack_top` is the linker script's kernel stack top; traps from EL0 use `SP_EL1`, so it
    // is set to that top (after `SPSel` = 1, so `mov sp` writes `SP_EL1`). `SPSR_EL1` = 0x3c0 is
    // `M` = `EL0t` with `D`, `A`, `I` and `F` set. The operands are in `x0` and `x1` and the
    // scratch is `x2`; all are read before the `mov`s that zero `x0` to `x30`. The block ends in
    // `eret` and never falls through, so it is `noreturn` and may overwrite any register,
    // including those Rust reserves. It is not `nomem`: the register writes change what the
    // following trap does with memory.
    unsafe {
        core::arch::asm!(
            "msr spsel, #1",
            "msr sp_el0, x1",
            "msr elr_el1, x0",
            "mov x2, #0x3c0",
            "msr spsr_el1, x2",
            "adrp x2, __stack_top",
            "add x2, x2, :lo12:__stack_top",
            "mov sp, x2",
            "mov x0, xzr",
            "mov x1, xzr",
            "mov x2, xzr",
            "mov x3, xzr",
            "mov x4, xzr",
            "mov x5, xzr",
            "mov x6, xzr",
            "mov x7, xzr",
            "mov x8, xzr",
            "mov x9, xzr",
            "mov x10, xzr",
            "mov x11, xzr",
            "mov x12, xzr",
            "mov x13, xzr",
            "mov x14, xzr",
            "mov x15, xzr",
            "mov x16, xzr",
            "mov x17, xzr",
            "mov x18, xzr",
            "mov x19, xzr",
            "mov x20, xzr",
            "mov x21, xzr",
            "mov x22, xzr",
            "mov x23, xzr",
            "mov x24, xzr",
            "mov x25, xzr",
            "mov x26, xzr",
            "mov x27, xzr",
            "mov x28, xzr",
            "mov x29, xzr",
            "mov x30, xzr",
            "eret",
            in("x0") USER_CODE_ENTRY,
            in("x1") USER_STACK_TOP,
            options(noreturn)
        );
    }
}
