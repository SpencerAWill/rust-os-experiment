//! RISC-V 64 hardware access: the NS16550A UART of the QEMU `virt` machine.

use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::mem::layout::RISCV64;
use kernel::trap::{Resume, Riscv64Frame};

/// The kernel address of the NS16550A: its page in the direct map (spec 050 section 4.1). The
/// physical address is where QEMU `virt` puts it (an assumption about the machine, not read from
/// the device tree).
#[expect(
    clippy::cast_possible_truncation,
    reason = "this module is compiled for riscv64 only, where `usize` has 64 bits"
)]
const UART_BASE: usize = RISCV64.phys_to_virt(RISCV64.devices[0]) as usize;
/// Offset of the line status register.
const LSR: usize = 5;
/// Line status bit: the transmit holding register is empty.
const LSR_TX_EMPTY: u8 = 1 << 5;
/// The most polls `write_byte` makes while waiting for the transmitter.
const POLL_LIMIT: u32 = 1_000_000;

/// The write side of the `virt` UART.
#[derive(Debug)]
pub struct Uart(());

impl Uart {
    /// A handle on the UART at its fixed `virt` address.
    ///
    /// # Safety
    ///
    /// The code must run on the QEMU `virt` machine with translation on, the NS16550A (physical
    /// `0x1000_0000`) mapped read-write at its direct-map address, and nothing else using it.
    pub unsafe fn new() -> Self {
        Uart(())
    }

    /// Writes one byte once the transmitter is ready.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the transmitter was not ready after 1,000,000 polls; nothing is written.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error> {
        let ready = kernel::poll::poll_until(POLL_LIMIT, || {
            // SAFETY: `Uart::new`'s contract holds for any `Uart`: the NS16550A is mapped at
            // `UART_BASE` and nothing else uses that range; the line status register is a
            // readable byte.
            let lsr = unsafe { ((UART_BASE + LSR) as *const u8).read_volatile() };
            lsr & LSR_TX_EMPTY != 0
        });
        if !ready {
            return Err(fmt::Error);
        }
        // SAFETY: as above, by `Uart::new`'s contract; offset 0 is the transmit holding register, a writable byte.
        unsafe { (UART_BASE as *mut u8).write_volatile(byte) };
        Ok(())
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().try_for_each(|b| self.write_byte(b))
    }
}

/// Suspends the hart until an interrupt is pending (`wfi`).
pub fn wait_for_interrupt() {
    // SAFETY: `wfi` reads and writes no memory and no registers the compiler uses; it may
    // return at any time, including at once, which the callers' loops allow for.
    unsafe { core::arch::asm!("wfi", options(nomem, nostack)) };
}

/// The trap handler `install` takes: called with the saved frame; it returns whether the stub
/// restores the frame and returns (`Resume`) or parks (`Park`, spec 036 R3).
pub type Handler = extern "C" fn(&mut Riscv64Frame) -> Resume;

/// The handler `install` was given, as an address; 0 until then.
static HANDLER: AtomicUsize = AtomicUsize::new(0);

/// Bytes the stub reserves for the frame: its size rounded up to the 16-byte stack alignment.
const FRAME_BYTES: usize = size_of::<Riscv64Frame>().next_multiple_of(16);
/// The kernel stack is 16 KiB, so an offset from its bottom is inside it exactly when it is zero
/// above this many bits (`riscv64.ld` asserts the size).
const STACK_SHIFT: u32 = (16 * 1024_u32).trailing_zeros();

// The trap stub (spec 032 R1, spec 036 §4.2): `stvec` direct mode, so 4-byte aligned. Invariant:
// `sscratch` is 0 while the hart runs in S-mode and the kernel stack top while it runs in
// U-mode (`install` stores 0, `enter_user` and the restore path store the top before `sret` to
// U-mode). The first `csrrw` swaps `sp` and `sscratch`: a non-zero `sp` afterwards is the
// kernel stack top (the trap came from U-mode, `sscratch` now holds the user `sp`); zero means
// `sscratch` held 0, so the trap came from S-mode and the swap is undone. A trap from S-mode is
// then checked, before anything is written to its frame: the whole frame must lie in the kernel
// stack, [`__stack_bottom`, `__stack_top`) (spec 050 section 4.6). An overflow that hits the
// unmapped guard page would otherwise fault again in the stub, each time lowering `sp` by a
// frame, until it walked past the guard and wrote below it. The check is that both the frame's
// lowest address and its last byte, taken as offsets from `__stack_bottom` (wrapping), are below
// the stack's size. It reads no memory, and a failing entry parks without any access. It needs
// one register: `t0` is held in `sscratch` meanwhile and then swapped back, which leaves
// `sscratch` 0. A trap from U-mode starts at the kernel stack top and is not checked. The stub
// then saves x1 to x31 and the status registers into a `Riscv64Frame` (offsets from
// `offset_of!`) on the stack and calls the installed handler with a pointer to the frame. If the
// handler returns `Resume` (1) it restores every register and the status registers from the
// frame (with `SPP` cleared, so it always returns to U-mode) and `sret`s; any other value parks.
// `sscratch` is not 0 in S-mode only in short windows: on entry from U-mode until the `csrrw`
// with zero, on entry from S-mode until the swap is undone and again while it holds `t0` for the
// check, on restore between the `csrw sscratch` and the `sret`, and in `enter_user` between its
// `csrw sscratch` and its `sret`. No store in them can fault: a frame is stored to only at the
// kernel stack top (from U-mode) or after it passed the check (from S-mode), with `sp` 16-byte
// aligned as the calling convention keeps it; the restore path only loads from the frame, and
// `enter_user`'s window accesses no memory.
core::arch::global_asm!(
    ".section .text.trap_entry,\"ax\"",
    ".balign 4",
    ".global hw_trap_entry",
    "hw_trap_entry:",
    "csrrw sp, sscratch, sp",
    "bnez sp, 1f",
    // From S-mode: undo the swap; `sscratch` is 0 again and `sp` the interrupted stack.
    "csrrw sp, sscratch, sp",
    "csrw sscratch, t0",
    // Is the frame's lowest address in the stack? (`la` takes an address; no memory access.)
    "la t0, __stack_bottom",
    "sub t0, sp, t0",
    "addi t0, t0, -{frame_bytes}",
    "srli t0, t0, {stack_shift}",
    "bnez t0, 5f",
    // Is its last byte, just below `sp`, in the stack too?
    "la t0, __stack_bottom",
    "sub t0, sp, t0",
    "addi t0, t0, -1",
    "srli t0, t0, {stack_shift}",
    "bnez t0, 5f",
    "csrrw t0, sscratch, zero",
    "1:",
    "addi sp, sp, -{frame_bytes}",
    "sd x1, {o_ra}(sp)",
    "sd x3, {o_gp}(sp)",
    "sd x4, {o_tp}(sp)",
    "sd x5, {o_t0}(sp)",
    "sd x6, {o_t1}(sp)",
    "sd x7, {o_t2}(sp)",
    "sd x8, {o_s0}(sp)",
    "sd x9, {o_s1}(sp)",
    "sd x10, {o_a0}(sp)",
    "sd x11, {o_a1}(sp)",
    "sd x12, {o_a2}(sp)",
    "sd x13, {o_a3}(sp)",
    "sd x14, {o_a4}(sp)",
    "sd x15, {o_a5}(sp)",
    "sd x16, {o_a6}(sp)",
    "sd x17, {o_a7}(sp)",
    "sd x18, {o_s2}(sp)",
    "sd x19, {o_s3}(sp)",
    "sd x20, {o_s4}(sp)",
    "sd x21, {o_s5}(sp)",
    "sd x22, {o_s6}(sp)",
    "sd x23, {o_s7}(sp)",
    "sd x24, {o_s8}(sp)",
    "sd x25, {o_s9}(sp)",
    "sd x26, {o_s10}(sp)",
    "sd x27, {o_s11}(sp)",
    "sd x28, {o_t3}(sp)",
    "sd x29, {o_t4}(sp)",
    "sd x30, {o_t5}(sp)",
    "sd x31, {o_t6}(sp)",
    // `t0` is saved; take `sscratch` (the user `sp` from U-mode, 0 from S-mode) and leave 0 in it
    // while the core runs.
    "csrrw t0, sscratch, zero",
    "csrr t1, sstatus",
    "sd t1, {o_sstatus}(sp)",
    // `sstatus.SPP` (bit 8) says where the trap came from.
    "andi t1, t1, 0x100",
    "bnez t1, 2f",
    "sd t0, {o_sp}(sp)",
    "j 3f",
    "2:",
    // From S-mode the interrupted stack pointer is the one before the `addi`.
    "addi t0, sp, {frame_bytes}",
    "sd t0, {o_sp}(sp)",
    "3:",
    "csrr t0, sepc",
    "sd t0, {o_sepc}(sp)",
    "csrr t0, scause",
    "sd t0, {o_scause}(sp)",
    "csrr t0, stval",
    "sd t0, {o_stval}(sp)",
    "mv a0, sp",
    "la t0, {handler}",
    "ld t0, 0(t0)",
    "jalr ra, t0, 0",
    // The handler's result is in a0: resume only on exactly 1 (`Resume::Resume`).
    "li t0, 1",
    "bne a0, t0, 5f",
    // Restore. `sp` is the frame again (the handler leaves it unchanged).
    "ld t0, {o_sepc}(sp)",
    "csrw sepc, t0",
    "ld t0, {o_sstatus}(sp)",
    // Always return to U-mode: clear `SPP` (bit 8, -257 is its complement) whatever the frame
    // says, so an edited frame cannot return to S-mode.
    "andi t0, t0, -257",
    "csrw sstatus, t0",
    // The kernel stack top is where this frame ends.
    "addi t0, sp, {frame_bytes}",
    "csrw sscratch, t0",
    "ld x1, {o_ra}(sp)",
    "ld x3, {o_gp}(sp)",
    "ld x4, {o_tp}(sp)",
    "ld x6, {o_t1}(sp)",
    "ld x7, {o_t2}(sp)",
    "ld x8, {o_s0}(sp)",
    "ld x9, {o_s1}(sp)",
    "ld x10, {o_a0}(sp)",
    "ld x11, {o_a1}(sp)",
    "ld x12, {o_a2}(sp)",
    "ld x13, {o_a3}(sp)",
    "ld x14, {o_a4}(sp)",
    "ld x15, {o_a5}(sp)",
    "ld x16, {o_a6}(sp)",
    "ld x17, {o_a7}(sp)",
    "ld x18, {o_s2}(sp)",
    "ld x19, {o_s3}(sp)",
    "ld x20, {o_s4}(sp)",
    "ld x21, {o_s5}(sp)",
    "ld x22, {o_s6}(sp)",
    "ld x23, {o_s7}(sp)",
    "ld x24, {o_s8}(sp)",
    "ld x25, {o_s9}(sp)",
    "ld x26, {o_s10}(sp)",
    "ld x27, {o_s11}(sp)",
    "ld x28, {o_t3}(sp)",
    "ld x29, {o_t4}(sp)",
    "ld x30, {o_t5}(sp)",
    "ld x31, {o_t6}(sp)",
    "ld x5, {o_t0}(sp)",
    // `sp` last: it is the base of every load above.
    "ld sp, {o_sp}(sp)",
    "sret",
    "5: wfi",
    "j 5b",
    frame_bytes = const FRAME_BYTES,
    stack_shift = const STACK_SHIFT,
    o_ra = const offset_of!(Riscv64Frame, ra),
    o_sp = const offset_of!(Riscv64Frame, sp),
    o_gp = const offset_of!(Riscv64Frame, gp),
    o_tp = const offset_of!(Riscv64Frame, tp),
    o_t0 = const offset_of!(Riscv64Frame, t0),
    o_t1 = const offset_of!(Riscv64Frame, t1),
    o_t2 = const offset_of!(Riscv64Frame, t2),
    o_s0 = const offset_of!(Riscv64Frame, s0),
    o_s1 = const offset_of!(Riscv64Frame, s1),
    o_a0 = const offset_of!(Riscv64Frame, a0),
    o_a1 = const offset_of!(Riscv64Frame, a1),
    o_a2 = const offset_of!(Riscv64Frame, a2),
    o_a3 = const offset_of!(Riscv64Frame, a3),
    o_a4 = const offset_of!(Riscv64Frame, a4),
    o_a5 = const offset_of!(Riscv64Frame, a5),
    o_a6 = const offset_of!(Riscv64Frame, a6),
    o_a7 = const offset_of!(Riscv64Frame, a7),
    o_s2 = const offset_of!(Riscv64Frame, s2),
    o_s3 = const offset_of!(Riscv64Frame, s3),
    o_s4 = const offset_of!(Riscv64Frame, s4),
    o_s5 = const offset_of!(Riscv64Frame, s5),
    o_s6 = const offset_of!(Riscv64Frame, s6),
    o_s7 = const offset_of!(Riscv64Frame, s7),
    o_s8 = const offset_of!(Riscv64Frame, s8),
    o_s9 = const offset_of!(Riscv64Frame, s9),
    o_s10 = const offset_of!(Riscv64Frame, s10),
    o_s11 = const offset_of!(Riscv64Frame, s11),
    o_t3 = const offset_of!(Riscv64Frame, t3),
    o_t4 = const offset_of!(Riscv64Frame, t4),
    o_t5 = const offset_of!(Riscv64Frame, t5),
    o_t6 = const offset_of!(Riscv64Frame, t6),
    o_sepc = const offset_of!(Riscv64Frame, sepc),
    o_sstatus = const offset_of!(Riscv64Frame, sstatus),
    o_scause = const offset_of!(Riscv64Frame, scause),
    o_stval = const offset_of!(Riscv64Frame, stval),
    handler = sym HANDLER,
);

unsafe extern "C" {
    /// The first instruction of the trap stub, defined by the `global_asm!` above.
    fn hw_trap_entry();
}

/// Installs the trap entry so that an exception reaches `handler` (spec 032 R1).
///
/// Records `handler`, clears `sscratch` and points `stvec` at the stub in direct mode.
///
/// # Safety
///
/// Call it once, on the boot core, in S-mode, before any other hart runs.
pub unsafe fn install(handler: Handler) {
    HANDLER.store(handler as usize, Ordering::Relaxed);
    let entry = hw_trap_entry as unsafe extern "C" fn() as usize;
    // SAFETY: `sscratch` and `stvec` are supervisor CSRs the kernel owns; `entry` is the
    // 4-byte-aligned stub, so the low two bits are 0 (direct mode). `sscratch` is cleared first:
    // the stub's invariant is 0 while in S-mode, whatever OpenSBI left there. The handler
    // address is stored first, so the stub never reads an empty `HANDLER` once `stvec` points
    // at it. The block is not `nomem`, so the compiler cannot move that store after it.
    unsafe {
        core::arch::asm!(
            "csrw sscratch, zero",
            "csrw stvec, {0}",
            in(reg) entry,
            options(nostack)
        );
    };
}

/// Bytes in a page table.
const TABLE_BYTES: u64 = 4096;

/// Table memory for [`kernel::mem::paging::Mapper`] over the arena, reached through the direct
/// map (spec 050 section 4.1).
#[derive(Debug)]
pub struct ArenaTables {
    /// The arena's physical address; 4 KiB aligned.
    phys_base: u64,
    /// The bytes of the range.
    len: usize,
}

impl ArenaTables {
    /// Table memory over the `len` bytes at physical address `phys_base`. `None` if
    /// `phys_base` is not 4 KiB aligned, or the range reaches past bit 38, the
    /// most the Sv39 direct map can hold (spec 050 section 6).
    ///
    /// # Safety
    ///
    /// `phys_base..phys_base + len` must be RAM that is mapped writable at
    /// `RISCV64.phys_to_virt` of itself for as long as the returned value is used, and a frame of
    /// it that `table` is asked for must be a table frame that nothing accesses but the MMU while
    /// the returned reference is alive (other frames of the range may be accessed elsewhere).
    #[must_use]
    pub unsafe fn new(phys_base: u64, len: usize) -> Option<Self> {
        let in_range = phys_base
            .checked_add(len as u64)
            .is_some_and(|end| end <= 1 << 38);
        (phys_base.is_multiple_of(TABLE_BYTES) && in_range).then_some(Self { phys_base, len })
    }
}

impl kernel::mem::paging::TableMemory for ArenaTables {
    #[expect(
        clippy::cast_possible_truncation,
        reason = "this module is compiled for riscv64 only, where `usize` has 64 bits"
    )]
    fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]> {
        let off = phys.checked_sub(self.phys_base)?;
        if !phys.is_multiple_of(TABLE_BYTES) || (self.len as u64).checked_sub(off)? < TABLE_BYTES {
            return None;
        }
        let ptr = RISCV64.phys_to_virt(phys) as usize as *mut [u64; 512];
        // SAFETY: the check puts the whole 4 KiB frame inside the range of `new`, whose
        // contract makes it mapped, writable and, for a table frame, ours alone; `phys` is 4
        // KiB aligned and the direct map keeps the alignment, so the pointer is aligned for
        // `u64`. `&mut self` keeps the returned reference unique for its lifetime.
        Some(unsafe { &mut *ptr })
    }

    // Implicit reads by the address translation are ordered after earlier writes only by
    // `sfence.vma`, not by `fence` (RISC-V privileged manual 4.2.1): without one here the walk
    // could follow the link to a new table and read the frame's old contents.
    fn publish(&mut self) {
        publish_table_writes();
    }
}

/// Orders earlier page-table writes before later translations, on this hart: `sfence.vma x0, x0`
/// (RISC-V privileged manual 4.2.1), which also covers an entry that was not valid before.
pub fn publish_table_writes() {
    // SAFETY: a fence only; no register or memory the compiler uses is changed. Not `nomem`,
    // so the compiler cannot move the table writes past it.
    unsafe { core::arch::asm!("sfence.vma x0, x0", options(nostack)) };
}

/// Replaces the live translation tables: `satp` gets mode Sv39, ASID 0 and the page number of
/// `root` (RISC-V privileged manual 4.1.11), with `sfence.vma x0, x0` before, so that the table
/// writes are ordered ahead of the walks that read them, and after, since writing `satp` implies
/// no ordering and flushes nothing (4.2.1).
///
/// # Safety
///
/// Call it in S-mode on the only hart, with translation already in Sv39. `root` must be the
/// physical address of a 4 KiB Sv39 root table whose tables map, at the addresses the current
/// ones use, the running code, the stack, the trap stub and its data, the UART and everything
/// else that is still to be accessed.
pub unsafe fn switch_tables(root: u64) {
    /// `satp.MODE` 8, Sv39 (4.1.11, table 118).
    const SV39: u64 = 8 << 60;
    let satp = SV39 | (root >> 12);
    // SAFETY: by the contract, the new tables map the next instruction and all that follows, so
    // execution continues. `satp` is a supervisor CSR the kernel owns. The block is not
    // `nomem`, so the compiler cannot move the table writes after it (lesson kernel-2).
    unsafe {
        core::arch::asm!(
            "sfence.vma x0, x0",
            "csrw satp, {satp}",
            "sfence.vma x0, x0",
            satp = in(reg) satp,
            options(nostack)
        );
    }
}

/// The value of `satp`.
#[must_use]
pub fn satp() -> u64 {
    let value: u64;
    // SAFETY: reading `satp` in S-mode changes nothing.
    unsafe { core::arch::asm!("csrr {0}, satp", out(reg) value, options(nomem, nostack)) };
    value
}

/// The value of `sstatus`.
#[must_use]
pub fn sstatus() -> u64 {
    let value: u64;
    // SAFETY: reading `sstatus` in S-mode changes nothing.
    unsafe { core::arch::asm!("csrr {0}, sstatus", out(reg) value, options(nomem, nostack)) };
    value
}

// The test fault (spec 032 §4.6, spec 050 §4.7): a load from 0x8000000, a low address the page
// tables do not map (measured in chunk 050: scause 13, load page fault).
// `norvc` keeps the faulting instruction a fixed 4 bytes; the label is its address.
core::arch::global_asm!(
    ".section .text.test_fault,\"ax\"",
    ".balign 4",
    ".global hw_test_fault",
    ".global hw_test_fault_insn",
    ".option push",
    ".option norvc",
    "hw_test_fault:",
    "li t0, 0x8000000",
    "hw_test_fault_insn:",
    "ld t0, 0(t0)",
    // Not reached: the load faults and the handler does not return.
    "ret",
    ".option pop",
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
    // SAFETY: `hw_test_fault` is the routine above; it clobbers only `t0`, which the call's
    // clobber list names, and faults into the installed trap stub.
    unsafe {
        core::arch::asm!("call {f}", f = sym hw_test_fault, clobber_abi("C"));
    }
}

// The H-extension probe (spec 044 §4.2): `csrr hstatus` traps as an illegal instruction when H
// is absent; then `hgatp` is written with MODE 8, 9 and 10 (PPN and VMID zero), read back each
// time, written with 0 (Bare) and read once more. `norvc` keeps each instruction 4 bytes; the
// label `hw_test_hext_insn` is the `csrr hstatus`. Returns nothing in registers: it stores
// `hstatus` and the four `hgatp` reads at the buffer in a0 (five u64, in `HextProbe` order).
core::arch::global_asm!(
    ".section .text.test_hext,\"ax\"",
    ".balign 4",
    ".global hw_test_hext",
    ".global hw_test_hext_insn",
    ".option push",
    ".option norvc",
    "hw_test_hext:",
    "hw_test_hext_insn:",
    "csrr t0, hstatus",
    "sd t0, 0(a0)",
    "li t1, 8",
    "slli t1, t1, 60",
    "csrw hgatp, t1",
    "csrr t0, hgatp",
    "sd t0, 8(a0)",
    "li t1, 9",
    "slli t1, t1, 60",
    "csrw hgatp, t1",
    "csrr t0, hgatp",
    "sd t0, 16(a0)",
    "li t1, 10",
    "slli t1, t1, 60",
    "csrw hgatp, t1",
    "csrr t0, hgatp",
    "sd t0, 24(a0)",
    "csrw hgatp, zero",
    "csrr t0, hgatp",
    "sd t0, 32(a0)",
    "ret",
    ".option pop",
);

unsafe extern "C" {
    fn hw_test_hext(out: *mut u64);
    fn hw_test_hext_insn();
}

/// The address of the `csrr hstatus` of [`hext_probe`] (spec 044 §4.2), the instruction that
/// traps when the core has no H extension.
#[must_use]
pub fn hext_probe_address() -> usize {
    hw_test_hext_insn as unsafe extern "C" fn() as usize
}

/// Reads `hstatus` and probes the G-stage modes of `hgatp` (spec 044 §4.2). Only the MODE values
/// 8, 9 and 10 (PPN and VMID zero) and 0 are written to `hgatp`, and it is 0 on return.
///
/// # Safety
///
/// Call once, on the boot hart, in S-mode. Without the H extension the first instruction traps
/// as an illegal instruction and the run does not return. When `mstatus.TVM` is set, an `hgatp`
/// access traps as well.
pub unsafe fn hext_probe() -> kernel::hext::HextProbe {
    let mut out = [0u64; 5];
    // SAFETY: `hw_test_hext` writes five u64 at `out` (which has room for them) and clobbers
    // only `t0` and `t1`, which the C ABI lets a callee clobber; it touches no other memory, and the
    // caller guarantees the mode and hart. `hgatp` is written only with MODE 8, 9, 10 and
    // PPN 0 (no translation uses G-stage, no guest exists) and is 0 on return.
    unsafe { hw_test_hext(out.as_mut_ptr()) };
    kernel::hext::HextProbe {
        hstatus: out[0],
        sv39x4: out[1],
        sv48x4: out[2],
        sv57x4: out[3],
        last: out[4],
    }
}

/// The user address the test program (the `.user_text` section's first byte) is mapped at, and
/// where [`enter_user`] starts it (spec 050 section 4.6). Clear of the `paging` scenario's
/// scratch mappings.
pub const USER_CODE_ENTRY: u64 = 0x4010_0000;
/// The user address of the stack page (one page, read-write, not executable).
pub const USER_STACK: u64 = 0x4010_4000;
/// The top of the user stack page: the `sp` [`enter_user`] starts the program with.
pub const USER_STACK_TOP: u64 = USER_STACK + TABLE_BYTES;
/// The kernel address the program loads from after its last call, to fault in U-mode: the start
/// of the image (the physical load address of `riscv64.ld`, in the high half). A constant,
/// because the program takes no kernel symbol's address; the image checks it against its own
/// start.
pub const USER_FAULT_ADDRESS: u64 = RISCV64.phys_to_virt(0x8020_0000);

const _: () = {
    // The program and its stack are on different pages, with the page below the stack unmapped.
    assert!(USER_CODE_ENTRY.is_multiple_of(TABLE_BYTES) && USER_STACK.is_multiple_of(TABLE_BYTES));
    assert!(USER_CODE_ENTRY < USER_STACK);
};

// The user-mode test program (spec 036 §4.4, spec 050 §4.6), position independent, in its own
// page-aligned section `.user_text` (the linker script gives it page bounds): sentinel loads,
// `ecall`, comparisons, a mask, second `ecall`. Loads of the constants use the assembler's
// 64-bit `li`; `norvc` keeps the `ecall` 4 bytes. After the first call it spills x1 to x31 to
// its stack (stores need no scratch), then compares the spilled values with what they must
// hold; the mask has bit n set when register xn differs (bit 2 is `sp`). Once the second call
// returns it loads from `USER_FAULT_ADDRESS`, a kernel page, which faults in U-mode. It touches
// nothing but its own stack and takes no symbol's address.
/// A constant's bit pattern as the signed immediate the assembler's `li` takes.
const fn as_i64(v: u64) -> i64 {
    i64::from_ne_bytes(v.to_ne_bytes())
}

core::arch::global_asm!(
    ".section .user_text,\"ax\"",
    ".balign 16",
    ".option push",
    ".option norvc",
    ".global hw_test_user",
    ".global hw_test_user_after_call",
    ".global hw_test_user_end",
    ".macro chk slot, reg, val",
    "ld t0, \\slot(sp)",
    "li t1, \\val",
    "xor t0, t0, t1",
    "snez t0, t0",
    "slli t0, t0, \\reg",
    "or t2, t2, t0",
    ".endm",
    "hw_test_user:",
    "addi sp, sp, -256",
    "li x1, {sent}+1",
    "li x3, {sent}+3",
    "li x4, {sent}+4",
    "li x5, {sent}+5",
    "li x6, {sent}+6",
    "li x7, {sent}+7",
    "li x8, {sent}+8",
    "li x9, {sent}+9",
    "li x10, {arg}+0",
    "li x11, {arg}+1",
    "li x12, {arg}+2",
    "li x13, {arg}+3",
    "li x14, {arg}+4",
    "li x15, {arg}+5",
    "li x16, {sent}+16",
    "li x17, {check}",
    "li x18, {sent}+18",
    "li x19, {sent}+19",
    "li x20, {sent}+20",
    "li x21, {sent}+21",
    "li x22, {sent}+22",
    "li x23, {sent}+23",
    "li x24, {sent}+24",
    "li x25, {sent}+25",
    "li x26, {sent}+26",
    "li x27, {sent}+27",
    "li x28, {sent}+28",
    "li x29, {sent}+29",
    "li x30, {sent}+30",
    "li x31, {sent}+31",
    "ecall",
    "hw_test_user_after_call:",
    "sd x1, 0(sp)",
    "sd x3, 16(sp)",
    "sd x4, 24(sp)",
    "sd x5, 32(sp)",
    "sd x6, 40(sp)",
    "sd x7, 48(sp)",
    "sd x8, 56(sp)",
    "sd x9, 64(sp)",
    "sd x10, 72(sp)",
    "sd x11, 80(sp)",
    "sd x12, 88(sp)",
    "sd x13, 96(sp)",
    "sd x14, 104(sp)",
    "sd x15, 112(sp)",
    "sd x16, 120(sp)",
    "sd x17, 128(sp)",
    "sd x18, 136(sp)",
    "sd x19, 144(sp)",
    "sd x20, 152(sp)",
    "sd x21, 160(sp)",
    "sd x22, 168(sp)",
    "sd x23, 176(sp)",
    "sd x24, 184(sp)",
    "sd x25, 192(sp)",
    "sd x26, 200(sp)",
    "sd x27, 208(sp)",
    "sd x28, 216(sp)",
    "sd x29, 224(sp)",
    "sd x30, 232(sp)",
    "sd x31, 240(sp)",
    "li t2, 0",
    // `sp` must be the stack top less the 256 bytes taken.
    "li t0, {top}-256",
    "xor t0, t0, sp",
    "snez t0, t0",
    "slli t0, t0, 2",
    "or t2, t2, t0",
    "chk 0, 1, {sent}+1",
    "chk 16, 3, {sent}+3",
    "chk 24, 4, {sent}+4",
    "chk 32, 5, {sent}+5",
    "chk 40, 6, {sent}+6",
    "chk 48, 7, {sent}+7",
    "chk 56, 8, {sent}+8",
    "chk 64, 9, {sent}+9",
    "chk 72, 10, {status}",
    "chk 80, 11, {value}",
    "chk 88, 12, {arg}+2",
    "chk 96, 13, {arg}+3",
    "chk 104, 14, {arg}+4",
    "chk 112, 15, {arg}+5",
    "chk 120, 16, {sent}+16",
    "chk 128, 17, {check}",
    "chk 136, 18, {sent}+18",
    "chk 144, 19, {sent}+19",
    "chk 152, 20, {sent}+20",
    "chk 160, 21, {sent}+21",
    "chk 168, 22, {sent}+22",
    "chk 176, 23, {sent}+23",
    "chk 184, 24, {sent}+24",
    "chk 192, 25, {sent}+25",
    "chk 200, 26, {sent}+26",
    "chk 208, 27, {sent}+27",
    "chk 216, 28, {sent}+28",
    "chk 224, 29, {sent}+29",
    "chk 232, 30, {sent}+30",
    "chk 240, 31, {sent}+31",
    "mv a0, t2",
    "li a7, {done}",
    "ecall",
    // The core resumed after the last call: load from a kernel page, which faults in U-mode.
    "li t0, {fault}",
    "ld t1, 0(t0)",
    // Not reached: the load faults and the core parks.
    "1: j 1b",
    "hw_test_user_end:",
    ".option pop",
    sent = const as_i64(kernel::call::SENTINEL_BASE),
    arg = const as_i64(kernel::call::ARG_BASE),
    check = const as_i64(kernel::call::CALL_CHECK),
    done = const as_i64(kernel::call::CALL_DONE),
    status = const as_i64(kernel::call::CHECK_STATUS),
    value = const as_i64(kernel::call::CHECK_VALUE),
    top = const as_i64(USER_STACK_TOP),
    fault = const as_i64(USER_FAULT_ADDRESS),
);

unsafe extern "C" {
    fn hw_test_user();
    fn hw_test_user_after_call();
    fn hw_test_user_end();
    /// The first byte of `.user_text` (linker script).
    static __user_text_start: u8;
}

/// The offset of the instruction after the program's first `ecall` from its entry: its user
/// address is `USER_CODE_ENTRY + test_user_after_call_offset()` once the section is mapped
/// there.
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

/// Enters U-mode at [`USER_CODE_ENTRY`] with `sp` = [`USER_STACK_TOP`] (spec 050 section 4.6):
/// sets `sepc`, stores the kernel stack top in `sscratch` (the stub's U-mode invariant), clears
/// `sstatus.SPP` and `SPIE` (user mode) and zeroes `sie`, so no S-level interrupt is enabled
/// while the program runs (in U-mode `sie` alone gates them, privileged ISA 3.1.6.1), zeroes
/// every other general register and executes `sret`. It takes no arguments: the entry and the
/// stack are this module's constants, so no caller can hand it a kernel address.
///
/// # Safety
///
/// Call it once in S-mode with `install` done and the live tables mapping [`USER_CODE_ENTRY`]
/// to the `.user_text` section (user, read, execute) and [`USER_STACK`] to a page the user may
/// read and write; nothing returns here. `x1` to `x31`, all but `sp`, are zeroed before `sret`
/// (spec 050 R7), so no kernel value reaches the program in a general register.
pub unsafe fn enter_user() -> ! {
    // SAFETY: `sepc`, `sscratch`, `sstatus` and `sie` are supervisor CSRs the kernel owns.
    // `__stack_top` is the linker script's kernel stack top (`la` takes its address); the
    // stub's invariant is `sscratch` = that top while in U-mode. `sstatus` bit 8 (`SPP`) is
    // cleared so `sret` enters U-mode, bit 5 (`SPIE`) so `sstatus.SIE` is 0 afterwards, and
    // `sie` is zeroed so no S-level interrupt source is enabled (in U-mode only `sie` masks
    // them). The operands are in `a0` and `a1` and the scratch is `t0`; all are read before the
    // `li`s that zero the registers. The block ends in `sret` and never falls through, so it is
    // `noreturn` and may overwrite any register, including those Rust reserves. It is not
    // `nomem`: the CSR writes change what the following trap does with memory.
    unsafe {
        core::arch::asm!(
            "csrw sepc, a0",
            "csrw sie, zero",
            "la t0, __stack_top",
            "csrw sscratch, t0",
            "li t0, 0x120",
            "csrc sstatus, t0",
            "mv sp, a1",
            "li x1, 0",
            "li x3, 0",
            "li x4, 0",
            "li x5, 0",
            "li x6, 0",
            "li x7, 0",
            "li x8, 0",
            "li x9, 0",
            "li x10, 0",
            "li x11, 0",
            "li x12, 0",
            "li x13, 0",
            "li x14, 0",
            "li x15, 0",
            "li x16, 0",
            "li x17, 0",
            "li x18, 0",
            "li x19, 0",
            "li x20, 0",
            "li x21, 0",
            "li x22, 0",
            "li x23, 0",
            "li x24, 0",
            "li x25, 0",
            "li x26, 0",
            "li x27, 0",
            "li x28, 0",
            "li x29, 0",
            "li x30, 0",
            "li x31, 0",
            "sret",
            in("a0") USER_CODE_ENTRY,
            in("a1") USER_STACK_TOP,
            options(noreturn)
        );
    }
}
