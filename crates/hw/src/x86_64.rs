//! `x86_64` hardware access: the 16550 UART at COM1 (I/O port `0x3F8`) of the QEMU `q35` machine.
//!
//! Write side only, with no setup: QEMU's UART works at reset without baud or line-control
//! programming, which is not true of a real machine, so this driver is not valid on hardware.

use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::mem::frame::FRAME_SIZE as TABLE_BYTES;
use kernel::trap::{
    GDT_NULL, IDT_GATES, SEL_KERNEL_CODE, SEL_KERNEL_DATA, SEL_TSS, TSS_SIZE, X86Frame,
    gdt_kernel_code, gdt_kernel_data, gdt_tss, idt_entries, tss_bytes,
};

/// The I/O port of COM1's transmit holding register (`THR`).
const COM1_DATA: u16 = 0x3F8;
/// The I/O port of COM1's line status register (`LSR`).
const COM1_LSR: u16 = 0x3FD;
/// `LSR` bit 5, `THRE`: the transmit holding register is empty, so a byte may be written.
const LSR_THRE: u8 = 1 << 5;
/// The most polls `write_byte` makes while waiting for the transmit holding register.
const POLL_LIMIT: u32 = 1_000_000;

/// The write side of COM1 on `q35`.
#[derive(Debug)]
pub struct Uart(());

impl Uart {
    /// A handle on the 16550 at COM1.
    ///
    /// # Safety
    ///
    /// The code must run on the QEMU `q35` machine in ring 0 (or with I/O privilege), where
    /// a 16550 answers at I/O ports `0x3F8` to `0x3FF` and nothing else uses them.
    pub unsafe fn new() -> Self {
        Uart(())
    }

    /// Writes one byte once the transmit holding register is empty.
    ///
    /// # Errors
    ///
    /// Returns `Err` if the register was still full after 1,000,000 polls; nothing is written.
    pub fn write_byte(&mut self, byte: u8) -> Result<(), fmt::Error> {
        let ready = kernel::poll::poll_until(POLL_LIMIT, || {
            let lsr: u8;
            // SAFETY: `Uart::new`'s contract holds for any `Uart`: a 16550 answers at COM1 and
            // nothing else uses its ports; `in` from the `LSR` port only reads the device.
            unsafe {
                core::arch::asm!(
                    "in al, dx",
                    in("dx") COM1_LSR,
                    out("al") lsr,
                    options(nomem, nostack, preserves_flags),
                );
            }
            lsr & LSR_THRE != 0
        });
        if !ready {
            return Err(fmt::Error);
        }
        // SAFETY: as above, by `Uart::new`'s contract; the `THR` port takes one data byte once
        // `LSR` bit 5 is set, which the poll above saw.
        unsafe {
            core::arch::asm!(
                "out dx, al",
                in("dx") COM1_DATA,
                in("al") byte,
                options(nomem, nostack, preserves_flags),
            );
        }
        Ok(())
    }
}

impl fmt::Write for Uart {
    fn write_str(&mut self, s: &str) -> fmt::Result {
        s.bytes().try_for_each(|b| self.write_byte(b))
    }
}

/// Halts the core until an interrupt is pending (`hlt`).
pub fn wait_for_interrupt() {
    // SAFETY: `hlt` reads and writes no memory and no registers the compiler uses; it may
    // return at any time (an interrupt or NMI), which the callers' loops allow for. It needs
    // ring 0, which Limine's entry state has (`PROTOCOL.md`, "Machine State at Entry").
    unsafe { core::arch::asm!("hlt", options(nomem, nostack, preserves_flags)) };
}

/// The trap handler `install` takes: called with the saved frame, never returns.
pub type Handler = extern "C" fn(&mut X86Frame) -> !;

/// The handler `install` was given, as an address; 0 until then.
static HANDLER: AtomicUsize = AtomicUsize::new(0);

// The frame is what the stub's pushes leave on the stack, so the order in `X86Frame` is the
// order of the pushes below (spec 032 §4.2); these pin the two ends and the middle.
const _: () = {
    assert!(offset_of!(X86Frame, cr2) == 0);
    // The common stub pushes rax first and r15 last, so rax is highest and r15 lowest.
    assert!(offset_of!(X86Frame, r15) == 8);
    assert!(offset_of!(X86Frame, r14) == 2 * 8);
    assert!(offset_of!(X86Frame, r13) == 3 * 8);
    assert!(offset_of!(X86Frame, r12) == 4 * 8);
    assert!(offset_of!(X86Frame, r11) == 5 * 8);
    assert!(offset_of!(X86Frame, r10) == 6 * 8);
    assert!(offset_of!(X86Frame, r9) == 7 * 8);
    assert!(offset_of!(X86Frame, r8) == 8 * 8);
    assert!(offset_of!(X86Frame, rdi) == 9 * 8);
    assert!(offset_of!(X86Frame, rsi) == 10 * 8);
    assert!(offset_of!(X86Frame, rbp) == 11 * 8);
    assert!(offset_of!(X86Frame, rbx) == 12 * 8);
    assert!(offset_of!(X86Frame, rdx) == 13 * 8);
    assert!(offset_of!(X86Frame, rcx) == 14 * 8);
    assert!(offset_of!(X86Frame, rax) == 15 * 8);
    assert!(offset_of!(X86Frame, vector) == 16 * 8);
    assert!(offset_of!(X86Frame, error_code) == 17 * 8);
    assert!(offset_of!(X86Frame, ss) == 22 * 8);
    assert!(size_of::<X86Frame>() == 23 * 8);
};

// The 32 exception stubs and the common stub (spec 032 R1, §4.4). Each stub is 16 bytes, so
// vector `v` is at `hw_trap_stubs + 16 * v`. A stub pushes a zero error code if the CPU does
// not push one (vectors 8, 10 to 14, 17, 21, 29 and 30 do), then its vector, and jumps to the
// common stub, which saves the registers (with `cr2` first in the frame), clears `DF`, aligns
// the stack to 16 bytes and calls the installed handler with a pointer to the frame. The
// handler does not return, so there is no restore path.
core::arch::global_asm!(
    ".section .text.trap_entry,\"ax\"",
    ".macro hw_stub_noerr v",
    ".balign 16",
    "push 0",
    "push \\v",
    "jmp hw_trap_common",
    ".endm",
    ".macro hw_stub_err v",
    ".balign 16",
    "push \\v",
    "jmp hw_trap_common",
    ".endm",
    ".balign 16",
    ".global hw_trap_stubs",
    "hw_trap_stubs:",
    "hw_stub_noerr 0", "hw_stub_noerr 1", "hw_stub_noerr 2", "hw_stub_noerr 3",
    "hw_stub_noerr 4", "hw_stub_noerr 5", "hw_stub_noerr 6", "hw_stub_noerr 7",
    "hw_stub_err 8", "hw_stub_noerr 9", "hw_stub_err 10", "hw_stub_err 11",
    "hw_stub_err 12", "hw_stub_err 13", "hw_stub_err 14", "hw_stub_noerr 15",
    "hw_stub_noerr 16", "hw_stub_err 17", "hw_stub_noerr 18", "hw_stub_noerr 19",
    "hw_stub_noerr 20", "hw_stub_err 21", "hw_stub_noerr 22", "hw_stub_noerr 23",
    "hw_stub_noerr 24", "hw_stub_noerr 25", "hw_stub_noerr 26", "hw_stub_noerr 27",
    "hw_stub_noerr 28", "hw_stub_err 29", "hw_stub_err 30", "hw_stub_noerr 31",
    ".balign 16",
    "hw_trap_common:",
    "push rax",
    "push rcx",
    "push rdx",
    "push rbx",
    "push rbp",
    "push rsi",
    "push rdi",
    "push r8",
    "push r9",
    "push r10",
    "push r11",
    "push r12",
    "push r13",
    "push r14",
    "push r15",
    "mov rax, cr2",
    "push rax",
    "mov rdi, rsp",
    "cld",
    "and rsp, -16",
    "mov rax, qword ptr [rip + {handler}]",
    "call rax",
    // Not reached: the handler is `-> !`. Park if it ever returns.
    "2: hlt",
    "jmp 2b",
    handler = sym HANDLER,
);

unsafe extern "C" {
    /// The 32 stubs, 16 bytes each, defined by the `global_asm!` above.
    fn hw_trap_stubs();
}

/// Bytes of each trap stack (`rsp0` and the double-fault `ist1`).
const STACK_BYTES: usize = 16 * 1024;

/// A 16-byte aligned stack.
#[repr(C, align(16))]
struct Stack([u8; STACK_BYTES]);

/// The GDT: null, kernel code, kernel data and the 16-byte TSS descriptor (5 slots). In `.bss`:
/// `ltr` sets the TSS descriptor's busy bit, so it must be writable memory.
static mut GDT: [u64; 5] = [0; 5];
/// The 64-bit TSS (`rsp0` and `ist1`). In `.bss`, writable.
static mut TSS: [u8; TSS_SIZE] = [0; TSS_SIZE];
/// The IDT: gates for vectors 0 to 31.
static mut IDT: [[u64; 2]; IDT_GATES] = [[0; 2]; IDT_GATES];
/// The stack for `rsp0` (ring 0 entry; unused until there is a ring 3).
static mut RSP0_STACK: Stack = Stack([0; STACK_BYTES]);
/// The stack of the double fault (`ist1`), separate so a stack fault can be reported.
static mut IST1_STACK: Stack = Stack([0; STACK_BYTES]);

/// The `limit` fields of the GDT, IDT and TSS descriptors: size minus one, checked to fit.
const GDT_LIMIT: u16 = limit16(size_of::<[u64; 5]>());
const IDT_LIMIT: u16 = limit16(size_of::<[[u64; 2]; IDT_GATES]>());
const TSS_LIMIT: u32 = limit16(TSS_SIZE) as u32;

/// `size - 1` as a `u16`.
///
/// # Panics
///
/// Panics (a compile error in a `const`) if `size` is 0 or over 64 KiB.
const fn limit16(size: usize) -> u16 {
    assert!(size >= 1 && size <= 0x1_0000);
    #[allow(clippy::cast_possible_truncation)] // checked by the assert above
    {
        (size - 1) as u16
    }
}

/// The operand of `lgdt` and `lidt`: a 16-bit limit and a 64-bit base.
#[repr(C, packed)]
struct TablePtr {
    limit: u16,
    base: u64,
}

/// Installs the trap entry so that an exception reaches `handler` (spec 032 R1, R5).
///
/// Records `handler`, builds a GDT (kernel code and data, TSS), a TSS with `rsp0` and the
/// double-fault `ist1` stacks, and an IDT of 32 gates; then loads them (`lgdt`, `cs` by far
/// return, data segments, `ltr`, `lidt`). Interrupts stay off.
///
/// # Safety
///
/// Call it once, on the boot core, in ring 0, before any other core runs and before any trap
/// or other use of the GDT, TSS, IDT and trap stacks it writes.
pub unsafe fn install(handler: Handler) {
    HANDLER.store(handler as usize, Ordering::Relaxed);
    let stubs = hw_trap_stubs as unsafe extern "C" fn() as usize as u64;
    let gdt = &raw mut GDT;
    let tss = &raw mut TSS;
    let idt = &raw mut IDT;
    let rsp0_top = (&raw mut RSP0_STACK as usize + STACK_BYTES) as u64;
    let ist1_top = (&raw mut IST1_STACK as usize + STACK_BYTES) as u64;
    let [tss_lo, tss_hi] = gdt_tss(tss as usize as u64, TSS_LIMIT);
    // SAFETY: `install` runs once, on the boot core, before any trap or other user of these
    // statics; the pointers are to `static mut`s of exactly these types, so the writes are in
    // bounds and aligned, and nothing else reads them until the loads below.
    unsafe {
        gdt.write([
            GDT_NULL,
            gdt_kernel_code(),
            gdt_kernel_data(),
            tss_lo,
            tss_hi,
        ]);
        tss.write(tss_bytes(rsp0_top, ist1_top));
        idt.write(idt_entries(|v| stubs + 16 * u64::from(v)));
    }
    let gdtr = TablePtr {
        limit: GDT_LIMIT,
        base: gdt as usize as u64,
    };
    let idtr = TablePtr {
        limit: IDT_LIMIT,
        base: idt as usize as u64,
    };
    // SAFETY: the GDT holds a valid 64-bit kernel code descriptor at `SEL_KERNEL_CODE`, a data
    // descriptor at `SEL_KERNEL_DATA` and an available 64-bit TSS at `SEL_TSS` (the encoders in
    // `kernel::trap`), all in memory that stays valid for the program; `lretq` to the next
    // instruction reloads `cs` from the new GDT; `ds`, `es` and `ss` take the data selector and
    // `fs` and `gs` the null selector; `ltr` marks the TSS busy, which needs the writable
    // `GDT`; the IDT's 32 gates point at the stubs above, which reach `HANDLER` (stored first).
    // The stack is used by the `push`es, so the block does not claim `nostack`.
    unsafe {
        core::arch::asm!(
            "lgdt [{gdtr}]",
            "push {code}",
            "lea {tmp}, [rip + 2f]",
            "push {tmp}",
            "retfq",
            "2:",
            "mov ds, {data:x}",
            "mov es, {data:x}",
            "mov ss, {data:x}",
            "mov {tmp:e}, 0",
            "mov fs, {tmp:x}",
            "mov gs, {tmp:x}",
            "ltr {tss:x}",
            "lidt [{idtr}]",
            gdtr = in(reg) &raw const gdtr,
            idtr = in(reg) &raw const idtr,
            code = in(reg) u64::from(SEL_KERNEL_CODE),
            data = in(reg) u64::from(SEL_KERNEL_DATA),
            tss = in(reg) u64::from(SEL_TSS),
            tmp = out(reg) _,
            options(preserves_flags),
        );
    }
}

// The test fault (spec 032 §4.6): a load from 0x10000000, which Limine leaves unmapped
// (measured in plan step 4: vector 14, `cr2` = the address). The label is the faulting
// instruction's address.
#[cfg(feature = "test-fault")]
core::arch::global_asm!(
    ".section .text.test_fault,\"ax\"",
    ".balign 16",
    ".global hw_test_fault",
    ".global hw_test_fault_insn",
    "hw_test_fault:",
    "mov eax, 0x10000000",
    "hw_test_fault_insn:",
    "mov rax, qword ptr [rax]",
    // Not reached: the load faults and the handler does not return.
    "ret",
);

#[cfg(feature = "test-fault")]
unsafe extern "C" {
    fn hw_test_fault();
    fn hw_test_fault_insn();
}

/// The address of the faulting instruction of [`test_fault`] (spec 032 §4.6).
#[cfg(feature = "test-fault")]
#[must_use]
pub fn test_fault_address() -> usize {
    hw_test_fault_insn as unsafe extern "C" fn() as usize
}

/// Performs the test fault (spec 032 §4.6): a load from an unmapped address.
#[cfg(feature = "test-fault")]
pub fn test_fault() {
    // SAFETY: `hw_test_fault` is the routine above; it clobbers only `rax`, which the call's
    // clobber list covers, and faults into the installed IDT.
    unsafe {
        core::arch::asm!("call {f}", f = sym hw_test_fault, clobber_abi("C"));
    }
}

/// Loads `CR3` with the root table at `phys`, which switches to those page tables and flushes
/// the non-global TLB entries (spec 033 §4.5).
///
/// # Safety
///
/// `phys` is the 4 KiB aligned physical address of a valid 4-level root table. The tables must
/// map everything the core uses after the write: the code that runs next, the stack, the
/// trap tables (GDT, IDT, TSS and trap stacks), the arena and the statics it touches, with the
/// permissions it needs. Nothing else from the previous tables (Limine's structures, the
/// direct map) may be used afterwards. Ring 0 only.
pub unsafe fn load_cr3(phys: u64) {
    // SAFETY: by the contract the new tables map the running code and data, so the next
    // instruction fetch and every later access still resolve. The block is not `nomem`: it
    // changes how every memory access translates, so the compiler must not move memory
    // accesses across it (kernel-2). Flags are untouched by `mov cr3`.
    unsafe {
        core::arch::asm!(
            "mov cr3, {root}",
            root = in(reg) phys,
            options(nostack, preserves_flags),
        );
    }
}

/// Invalidates the TLB entry for the page containing `addr` (`invlpg`).
pub fn invlpg(addr: u64) {
    // SAFETY: `invlpg` only drops a cached translation; it reads and writes no register the
    // compiler uses and any address is accepted (it does not fault for an unmapped one). It is
    // not `nomem`, so memory accesses stay ordered around it. It needs ring 0, which Limine's
    // entry state has.
    unsafe {
        core::arch::asm!(
            "invlpg [{addr}]",
            addr = in(reg) addr,
            options(nostack, preserves_flags),
        );
    }
}

/// The byte offset into an arena of `len` bytes starting at physical address `phys_base` of the
/// table frame at `phys`, or `None` if `phys` is unaligned or the frame is not inside the arena.
const fn arena_offset(phys: u64, phys_base: u64, len: usize) -> Option<usize> {
    if !phys.is_multiple_of(TABLE_BYTES) || phys < phys_base {
        return None;
    }
    let off = phys - phys_base;
    // `len` is a usize and `off + 4096 <= len` is checked without overflow.
    if off > len as u64 || len as u64 - off < TABLE_BYTES {
        return None;
    }
    #[allow(clippy::cast_possible_truncation)] // `off <= len`, which is a usize
    Some(off as usize)
}

/// [`kernel::mem::paging::TableMemory`] over the arena in the image (spec 033 §4.2): a table's
/// physical address is turned into the image address of the same frame, and no other memory
/// is reachable.
#[derive(Debug)]
pub struct ArenaTables {
    /// The image (virtual) address of the arena's first byte; 4 KiB aligned.
    virt_base: usize,
    /// The arena's physical address: `virt_base - virtual_base + physical_base`.
    phys_base: u64,
    /// The arena's length in bytes.
    len: usize,
}

impl ArenaTables {
    /// Table memory over the `len` bytes at image address `virt_base`, whose physical address
    /// is `phys_base`. `None` if `virt_base` or `phys_base` is not 4 KiB aligned.
    ///
    /// # Safety
    ///
    /// `virt_base..virt_base + len` must be mapped, writable memory, and a frame of it that
    /// `table` is asked for must be a table frame that nothing else but the MMU's accessed and
    /// dirty updates accesses while the returned
    /// reference is alive (other frames of the range may be accessed elsewhere); `phys_base`
    /// must be the physical address that range is mapped from.
    pub unsafe fn new(virt_base: usize, phys_base: u64, len: usize) -> Option<Self> {
        if !(virt_base as u64).is_multiple_of(TABLE_BYTES) || !phys_base.is_multiple_of(TABLE_BYTES)
        {
            return None;
        }
        Some(Self {
            virt_base,
            phys_base,
            len,
        })
    }
}

impl kernel::mem::paging::TableMemory for ArenaTables {
    fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]> {
        let off = arena_offset(phys, self.phys_base, self.len)?;
        let ptr = (self.virt_base + off) as *mut [u64; 512];
        // SAFETY: `new`'s contract makes the range mapped and writable and the requested table
        // frame ours alone; the
        // offset check puts the whole 4 KiB frame inside it, and `virt_base` and the offset are
        // 4 KiB aligned, so the pointer is aligned for `u64`. `&mut self` keeps the returned
        // reference unique for its lifetime.
        Some(unsafe { &mut *ptr })
    }
}
