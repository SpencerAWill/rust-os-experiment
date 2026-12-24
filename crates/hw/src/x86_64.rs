//! `x86_64` hardware access: the 16550 UART at COM1 (I/O port `0x3F8`) of the QEMU `q35` machine.
//!
//! Write side only, with no setup: QEMU's UART works at reset without baud or line-control
//! programming, which is not true of a real machine, so this driver is not valid on hardware.

use core::fmt;
use core::mem::{offset_of, size_of};
use core::sync::atomic::{AtomicUsize, Ordering};

use kernel::mem::frame::FRAME_SIZE as TABLE_BYTES;
use kernel::trap::{
    FMASK, GDT_NULL, GDT_SLOTS, IDT_GATES, RETURN_CLEAR, RETURN_PATH_IRET, RETURN_PATH_SYSRET,
    Resume, SEL_KERNEL_CODE, SEL_KERNEL_DATA, SEL_TSS, SEL_USER_CODE, SEL_USER_DATA, STAR,
    TSS_SIZE, X86Frame, gdt_kernel_code, gdt_kernel_data, gdt_tss, gdt_user_code, gdt_user_data,
    idt_entries, return_flags, tss_bytes,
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

/// The trap handler `install` takes: called with the saved frame. The exception stubs park if it
/// returns; the `SYSCALL` stub resumes the program on `Resume::Resume` (by `SYSRETQ`) and
/// `Resume::ResumeFull` (by `IRETQ`) and parks on anything else (spec 038 §4.3).
pub type Handler = extern "C" fn(&mut X86Frame) -> Resume;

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
    // The five words the CPU pushes for an interrupt are the `IRETQ` frame, in this order; the
    // `SYSCALL` stub builds them and its return paths read them by these offsets (spec 038 §4.2).
    assert!(offset_of!(X86Frame, rip) == 18 * 8);
    assert!(offset_of!(X86Frame, cs) == 19 * 8);
    assert!(offset_of!(X86Frame, rflags) == 20 * 8);
    assert!(offset_of!(X86Frame, rsp) == 21 * 8);
    assert!(offset_of!(X86Frame, ss) == 22 * 8);
    assert!(size_of::<X86Frame>() == 23 * 8);
};

// The 32 exception stubs and the common stub (spec 032 R1, §4.4). Each stub is 16 bytes, so
// vector `v` is at `hw_trap_stubs + 16 * v`. A stub pushes a zero error code if the CPU does
// not push one (vectors 8, 10 to 14, 17, 21, 29 and 30 do), then its vector, and jumps to the
// common stub, which saves the registers (with `cr2` first in the frame), clears `DF`, aligns
// the stack to 16 bytes and calls the installed handler with a pointer to the frame. A fault
// is never resumed, so there is no restore path here (the `SYSCALL` stub has its own).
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
    // Only a `SYSCALL` frame is ever resumed (its own stub below): park if the handler returns.
    "2: hlt",
    "jmp 2b",
    handler = sym HANDLER,
);

/// The per-core record `IA32_KERNEL_GS_BASE` points at (spec 038 §4.1): after `swapgs` the entry
/// stub finds the core's stack at `gs:[0]` and parks the guest's `rsp` at `gs:[8]`.
#[repr(C)]
struct CoreRecord {
    /// The kernel stack top the `SYSCALL` path runs on (the same stack as the TSS's `rsp0`).
    kernel_rsp: u64,
    /// Scratch for the guest's `rsp` between the stack switch and the frame push.
    user_rsp: u64,
    /// How the previous call returned: the stub stores `RETURN_PATH_SYSRET` or
    /// `RETURN_PATH_IRET` (plain stores, no read-modify-write) just before its `swapgs`, and the
    /// next entry copies it into the frame's `error_code` for the core's check (kernel-5).
    last_path: u64,
}

/// The boot core's record (a static scratch word would not be safe once there is a second core).
static mut CORE_RECORD: CoreRecord = CoreRecord {
    kernel_rsp: 0,
    user_rsp: 0,
    last_path: 0,
};

const _: () = {
    assert!(offset_of!(CoreRecord, kernel_rsp) == 0);
    assert!(offset_of!(CoreRecord, user_rsp) == 8);
    assert!(offset_of!(CoreRecord, last_path) == 16);
};

/// The `rflags` bits a return keeps: [`return_flags`] clears `RETURN_CLEAR` (`IF`, `IOPL`, `NT`,
/// `RF` and `VM`); the stubs apply the same mask in assembly (`and` with this, then `or` 2).
const FLAGS_KEEP: u64 = !RETURN_CLEAR;
/// [`FLAGS_KEEP`] as the sign-extended 32-bit immediate of `and`.
#[allow(clippy::cast_possible_truncation)] // checked by the assert below
const FLAGS_KEEP_IMM: i32 = FLAGS_KEEP as i32;

const _: () = {
    // The immediate sign-extends back to the mask, and the assembly's `(f & KEEP) | 2` is
    // `return_flags` on the values that matter (spec 038 §4.4).
    assert!(FLAGS_KEEP_IMM as i64 == FLAGS_KEEP.cast_signed());
    assert!(return_flags(u64::MAX) == FLAGS_KEEP | 2);
    assert!(return_flags(0) == 2);
    assert!(return_flags(0xCC3) == (0xCC3 & FLAGS_KEEP) | 2);
};

/// The assembly text that jumps to `target` (a local label) exactly when `reg` is not 48-bit
/// canonical; it destroys `reg` and the flags. Bits 63:47 of a canonical value are all equal, so
/// the arithmetic shift gives 0 or -1, and one more makes 1 or 0. The `SYSCALL` stub and
/// `hw_is_canonical48` share it, branch included.
macro_rules! canon48 {
    ($reg:literal, $target:literal) => {
        concat!(
            "sar ", $reg, ", 47\n", "add ", $reg, ", 1\n", "cmp ", $reg, ", 1\n", "ja ", $target,
        )
    };
}

// The `SYSCALL` entry (spec 038 §4.2, R1 to R3). `SYSCALL` leaves the guest's `rsp` in place, the
// return address in `rcx` and the flags in `r11`, and enters with `IF`, `DF`, `TF`, `NT`, `AC`
// and `RF` cleared by `FMASK`. `swapgs` is the first instruction (no memory access before the
// stack switch); the frame is pushed in `X86Frame`'s order, so it is what the trap handler
// gets, with `vector` = 256 and `cs` and `ss` the user selectors. `rcx` and `r11` stay in the
// frame as the hardware left them. After the handler: 1 returns by `SYSRETQ`, 2 by `IRETQ`,
// anything else parks. Both paths load `rcx` from the frame's `rip` and `r11` from its `rflags`
// with the return mask (F.1), and `swapgs` as the last step before the return; the `SYSRETQ`
// path restores the guest's `rsp` just before that. The `IRETQ` path writes `cs` and `ss`
// itself, never reading them from the frame (kernel-4). The `SYSRETQ` path tests the frame's
// `rip` itself for 48-bit canonical form and takes the `IRETQ` path if it is not, whatever the
// handler returned (Intel: `SYSRETQ` with a non-canonical `rcx` faults in ring 0 with the guest's
// `rsp`). Each path stores a word in the core record (`last_path`) that the next entry puts in
// the frame's `error_code`, so the core can tell which tail ran (kernel-5).
core::arch::global_asm!(
    ".section .text.syscall_entry,\"ax\"",
    ".macro hw_pop_regs",
    "add rsp, 8",
    "pop r15",
    "pop r14",
    "pop r13",
    "pop r12",
    "pop r11",
    "pop r10",
    "pop r9",
    "pop r8",
    "pop rdi",
    "pop rsi",
    "pop rbp",
    "pop rbx",
    "pop rdx",
    "pop rcx",
    "pop rax",
    "add rsp, 16",
    ".endm",
    ".balign 16",
    ".global hw_syscall_entry",
    "hw_syscall_entry:",
    "swapgs",
    "mov qword ptr gs:[{ursp}], rsp",
    "mov rsp, qword ptr gs:[{krsp}]",
    "push {ss}",
    "push qword ptr gs:[{ursp}]",
    "push r11",
    "push {cs}",
    "push rcx",
    "push qword ptr gs:[{lpath}]",
    "push {vector}",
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
    "push 0",
    "mov rdi, rsp",
    "mov rbx, rsp",
    "cld",
    "and rsp, -16",
    "mov rax, qword ptr [rip + {handler}]",
    "call rax",
    "mov rsp, rbx",
    "cmp rax, {resume}",
    "je 10f",
    "cmp rax, {resume_full}",
    "je 20f",
    // Park: the handler did not ask for a return.
    "2: hlt",
    "jmp 2b",
    // `SYSRETQ` path, if the frame's `rip` is canonical (`canon48!`); anything else goes to
    // `IRETQ`.
    "10:",
    "mov rax, qword ptr [rsp + {rip_off}]",
    canon48!("rax", "20f"),
    "mov qword ptr gs:[{lpath}], {p_sysret}",
    "hw_pop_regs",
    "mov rcx, qword ptr [rsp]",
    "mov r11, qword ptr [rsp + 16]",
    "and r11, {keep}",
    "or r11, 2",
    "mov rsp, qword ptr [rsp + 24]",
    "swapgs",
    "sysretq",
    // `IRETQ` path: the frame's last five words are the `IRETQ` frame. A #GP from the `iretq`
    // runs in ring 0 with the user GS base swapped in: M3's exception stubs must account for
    // that window. The `sysretq` above cannot fault: its `rip` was checked canonical.
    "20:",
    "mov qword ptr gs:[{lpath}], {p_iret}",
    "hw_pop_regs",
    "mov qword ptr [rsp + 8], {cs}",
    "mov qword ptr [rsp + 32], {ss}",
    "and qword ptr [rsp + 16], {keep}",
    "or qword ptr [rsp + 16], 2",
    "mov rcx, qword ptr [rsp]",
    "mov r11, qword ptr [rsp + 16]",
    "swapgs",
    "iretq",
    handler = sym HANDLER,
    krsp = const offset_of!(CoreRecord, kernel_rsp),
    ursp = const offset_of!(CoreRecord, user_rsp),
    lpath = const offset_of!(CoreRecord, last_path),
    rip_off = const offset_of!(X86Frame, rip),
    p_sysret = const RETURN_PATH_SYSRET,
    p_iret = const RETURN_PATH_IRET,
    ss = const SEL_USER_DATA,
    cs = const SEL_USER_CODE,
    vector = const kernel::trap::VECTOR_SYSCALL,
    resume = const Resume::Resume as u64,
    resume_full = const Resume::ResumeFull as u64,
    keep = const FLAGS_KEEP_IMM,
);

// `hw_is_canonical48(value: u64) -> u64` (SysV): 1 if `canon48!` calls `value` canonical,
// else 0. Boot-checked against `kernel::trap::canonical48` (`canonical48_selftest`).
#[cfg(feature = "test-entry")]
core::arch::global_asm!(
    ".section .text.syscall_entry,\"ax\"",
    ".global hw_is_canonical48",
    "hw_is_canonical48:",
    "xor eax, eax",
    canon48!("rdi", "1f"),
    "inc eax",
    "1:",
    "ret",
);

unsafe extern "C" {
    /// The 32 stubs, 16 bytes each, defined by the `global_asm!` above.
    fn hw_trap_stubs();
    /// The `SYSCALL` entry stub, defined by the `global_asm!` above.
    fn hw_syscall_entry();
}

#[cfg(feature = "test-entry")]
unsafe extern "C" {
    /// The stub's canonical test as a function: 1 if `value` is canonical, else 0.
    fn hw_is_canonical48(value: u64) -> u64;
}

/// The values [`canonical48_selftest`] compares: the edges of both halves and the first
/// non-canonical addresses on each side.
#[cfg(feature = "test-entry")]
const CANONICAL_PROBES: [u64; 6] = [
    0,
    0x7fff_ffff_ffff,
    0x8000_0000_0000,
    0xffff_7fff_ffff_ffff,
    0xffff_8000_0000_0000,
    u64::MAX,
];

/// Runs the `SYSCALL` stub's canonical-address test (the `canon48!` macro, the same
/// instructions the stub runs) on [`CANONICAL_PROBES`] and compares each answer with
/// [`kernel::trap::canonical48`]. `Err` carries the first value on which they differ.
///
/// # Errors
///
/// Returns the first probe on which the stub's test and the core's disagree.
#[cfg(feature = "test-entry")]
pub fn canonical48_selftest() -> Result<(), u64> {
    for value in CANONICAL_PROBES {
        // SAFETY: `hw_is_canonical48` is a leaf function in this module's `global_asm!`: it
        // reads `rdi`, clobbers `rax` and the flags only, touches no memory and follows the
        // SysV calling convention that `extern "C"` declares.
        let asm = unsafe { hw_is_canonical48(value) } == 1;
        if asm != kernel::trap::canonical48(value) {
            return Err(value);
        }
    }
    Ok(())
}

/// Bytes of each trap stack (`rsp0` and the four IST stacks).
const STACK_BYTES: usize = 16 * 1024;

/// A 16-byte aligned stack.
#[repr(C, align(16))]
struct Stack([u8; STACK_BYTES]);

/// The GDT: null, kernel code, kernel data, user data, user code and the 16-byte TSS descriptor
/// (7 slots; the order `SYSRET` needs, spec 038 §4.1). In `.bss`: `ltr` sets the TSS
/// descriptor's busy bit, so it must be writable memory.
static mut GDT: [u64; GDT_SLOTS] = [0; GDT_SLOTS];
/// The 64-bit TSS (`rsp0` and `ist1` to `ist4`). In `.bss`, writable.
static mut TSS: [u8; TSS_SIZE] = [0; TSS_SIZE];
/// The IDT: gates for vectors 0 to 31.
static mut IDT: [[u64; 2]; IDT_GATES] = [[0; 2]; IDT_GATES];
/// The stack for `rsp0` (ring 0 entry from ring 3, exceptions and `SYSCALL` alike).
static mut RSP0_STACK: Stack = Stack([0; STACK_BYTES]);
/// The stack of the double fault (`ist1`), separate so a stack fault can be reported.
static mut IST1_STACK: Stack = Stack([0; STACK_BYTES]);
/// The stack of the debug exception (`ist2`), apart from the others so that none of #DF, #DB,
/// NMI and #MC can land on another's frame or on the guest's `rsp` (spec 038 R12).
static mut IST2_STACK: Stack = Stack([0; STACK_BYTES]);
/// The stack of the NMI (`ist3`).
static mut IST3_STACK: Stack = Stack([0; STACK_BYTES]);
/// The stack of the machine check (`ist4`).
static mut IST4_STACK: Stack = Stack([0; STACK_BYTES]);

/// The `limit` fields of the GDT, IDT and TSS descriptors: size minus one, checked to fit.
const GDT_LIMIT: u16 = limit16(size_of::<[u64; GDT_SLOTS]>());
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
/// Records `handler`, builds a GDT (kernel code and data, user data and code, TSS), a TSS with
/// `rsp0` and the `ist1` to `ist4` stacks (#DF, #DB, NMI and #MC each on their own), and an IDT
/// of 32 gates; then loads them (`lgdt`,
/// `cs` by far return, data segments, `ltr`, `lidt`) and calls [`enable_syscall`], so every
/// `x86_64` image has the `SYSCALL` entry (spec 038 R1). Interrupts stay off.
///
/// # Safety
///
/// Call it once, on the boot core, in ring 0, before any other core runs and before any trap
/// or other use of the GDT, TSS, IDT and trap stacks it writes.
///
/// `handler` must return only [`Resume`] values it means: `Resume::Resume` returns to the guest
/// by `SYSRETQ` and the stub itself falls back to `IRETQ` when the frame's `rip` is not
/// canonical, so a handler need not check that, but it must still leave `rip` and `rsp` as the
/// guest may have them (nothing here checks `rsp`); any other value parks the core.
pub unsafe fn install(handler: Handler) {
    HANDLER.store(handler as usize, Ordering::Relaxed);
    let stubs = hw_trap_stubs as unsafe extern "C" fn() as usize as u64;
    let gdt = &raw mut GDT;
    let tss = &raw mut TSS;
    let idt = &raw mut IDT;
    let rsp0_top = (&raw mut RSP0_STACK as usize + STACK_BYTES) as u64;
    let ist_tops = [
        (&raw mut IST1_STACK as usize + STACK_BYTES) as u64,
        (&raw mut IST2_STACK as usize + STACK_BYTES) as u64,
        (&raw mut IST3_STACK as usize + STACK_BYTES) as u64,
        (&raw mut IST4_STACK as usize + STACK_BYTES) as u64,
    ];
    let [tss_lo, tss_hi] = gdt_tss(tss as usize as u64, TSS_LIMIT);
    // SAFETY: `install` runs once, on the boot core, before any trap or other user of these
    // statics; the pointers are to `static mut`s of exactly these types, so the writes are in
    // bounds and aligned, and nothing else reads them until the loads below.
    unsafe {
        gdt.write([
            GDT_NULL,
            gdt_kernel_code(),
            gdt_kernel_data(),
            gdt_user_data(),
            gdt_user_code(),
            tss_lo,
            tss_hi,
        ]);
        tss.write(tss_bytes(rsp0_top, ist_tops));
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
    // SAFETY: ring 0 on the boot core, once, after the GDT above is loaded (`STAR` names its
    // selectors) and with the record and `rsp0` stack valid for the program.
    unsafe { enable_syscall(rsp0_top) };
}

/// `IA32_EFER`.
const MSR_EFER: u32 = 0xC000_0080;
/// `IA32_STAR`.
const MSR_STAR: u32 = 0xC000_0081;
/// `IA32_LSTAR`.
const MSR_LSTAR: u32 = 0xC000_0082;
/// `IA32_FMASK` (`SFMASK`).
const MSR_FMASK: u32 = 0xC000_0084;
/// `IA32_KERNEL_GS_BASE`.
const MSR_KERNEL_GS_BASE: u32 = 0xC000_0102;
/// `IA32_EFER.SCE`: `SYSCALL` and `SYSRET` enable.
const EFER_SCE: u64 = 1;

/// Reads a model-specific register.
///
/// # Safety
///
/// `msr` must exist on this CPU (otherwise `rdmsr` raises #GP); ring 0.
unsafe fn rdmsr(msr: u32) -> u64 {
    let (lo, hi): (u32, u32);
    // SAFETY: by the contract `msr` exists; `rdmsr` reads a register and touches no memory.
    unsafe {
        core::arch::asm!(
            "rdmsr",
            in("ecx") msr,
            out("eax") lo,
            out("edx") hi,
            options(nomem, nostack, preserves_flags),
        );
    }
    (u64::from(hi) << 32) | u64::from(lo)
}

/// Writes a model-specific register.
///
/// # Safety
///
/// `msr` must exist and `value` be valid for it, and the change must be one the rest of the
/// kernel expects (these writes alter how the next `SYSCALL` and `swapgs` behave); ring 0.
#[allow(clippy::cast_possible_truncation)] // the two halves of `value`, by design
unsafe fn wrmsr(msr: u32, value: u64) {
    // SAFETY: by the contract. Not `nomem`: the registers written here change what the stubs do
    // with memory (kernel-2); `wrmsr` leaves the flags alone.
    unsafe {
        core::arch::asm!(
            "wrmsr",
            in("ecx") msr,
            in("eax") value as u32,
            in("edx") (value >> 32) as u32,
            options(nostack, preserves_flags),
        );
    }
}

/// Sets up the `SYSCALL` entry (spec 038 §4.1): `EFER.SCE`, `STAR`, `LSTAR` = the entry stub,
/// `FMASK`, and `KERNEL_GS_BASE` = the boot core's record with `kernel_rsp` = `rsp0_top`.
/// [`install`] calls it, so every `x86_64` image has it.
///
/// # Safety
///
/// Ring 0, on the boot core, once the GDT [`install`] builds is loaded (`STAR` names its kernel
/// and user selectors) and before the first `SYSCALL`; `rsp0_top` the 16-byte aligned top of a
/// mapped kernel stack.
unsafe fn enable_syscall(rsp0_top: u64) {
    let record = &raw mut CORE_RECORD;
    // SAFETY: single boot core, before any `SYSCALL`, so nothing else touches the record; the
    // pointer is to the static.
    unsafe { (&raw mut (*record).kernel_rsp).write(rsp0_top) };
    let stub = hw_syscall_entry as unsafe extern "C" fn() as usize as u64;
    // SAFETY: these MSRs exist on every x86_64 CPU with `SYSCALL`, which long mode implies;
    // `EFER` is read-modify-write to keep `LME`, `LMA` and `NXE`; `STAR`, `FMASK` and the
    // `kernel::trap` constants are the values spec 038 §4.1 derives; `LSTAR` is the stub's
    // canonical address; `KERNEL_GS_BASE` is the record's address.
    unsafe {
        wrmsr(MSR_EFER, rdmsr(MSR_EFER) | EFER_SCE);
        wrmsr(MSR_STAR, STAR);
        wrmsr(MSR_LSTAR, stub);
        wrmsr(MSR_FMASK, FMASK);
        wrmsr(MSR_KERNEL_GS_BASE, record as usize as u64);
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
    /// `table` is asked for must be a table frame that nothing accesses but the MMU (its accessed
    /// and dirty bit updates) while the returned reference is alive (other frames of the range
    /// may be accessed elsewhere); `phys_base` must be the physical address that range is
    /// mapped from.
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
        // frame ours alone; the offset check puts the whole 4 KiB frame inside it, and
        // `virt_base` and the offset are 4 KiB aligned, so the pointer is aligned for `u64`.
        // `&mut self` keeps the returned reference unique for its lifetime.
        Some(unsafe { &mut *ptr })
    }
}

/// The user address the test program (the `.user_text` section's first byte) is mapped at, and
/// where [`enter_user`] starts it (spec 038 §4.6). Clear of `boot-paging`'s scratch mappings.
pub const USER_CODE_ENTRY: u64 = 0x4010_0000;
/// The user address of the stack page (one page, read-write, not executable).
pub const USER_STACK: u64 = 0x4010_4000;
/// The top of the user stack page: the `rsp` [`enter_user`] starts the program with.
pub const USER_STACK_TOP: u64 = USER_STACK + TABLE_BYTES;

const _: () = {
    // The program and its stack are on different pages, with the page below the stack unmapped.
    assert!(USER_CODE_ENTRY.is_multiple_of(TABLE_BYTES) && USER_STACK.is_multiple_of(TABLE_BYTES));
    assert!(USER_CODE_ENTRY < USER_STACK);
    // Both fit the 31-bit immediates of `push` in `enter_user` and the program's `rsp` check.
    assert!(USER_STACK_TOP < 0x7fff_ffff);
};

// The ring-3 test program (spec 038 §4.5), position independent, in its own page-aligned
// section `.user_text` (the linker script gives it page bounds). It makes `SYSCALL` twice from
// one instruction (a loop, because the core expects one `rip`): first `CALL_CHECK`, then
// `CALL_CHECK_SLOW` (the core returns that one by `IRETQ`). Before each it loads sentinels and
// arguments, sets the flags `X86_TEST_FLAGS` (`DF CF ZF SF OF`, `IF` stays 0) with `popfq`, and
// after it spills every register (stores need no scratch), then compares: a bit of the mask at
// `[rsp + 8]` is set per register that differs (bits 0 to 15: rbx rbp r12 r13 r14 r15 rsi rdi r8
// r9 r10 rax rdx r11 rsp rcx); bit 16 is set if any general register other than `rsp` was not
// zero at the first instruction (the first thing it does, R13). Then it calls `CALL_DONE` with
// the mask and, once that returns, loads from the image's first byte, a kernel page, which
// faults in ring 3. The frame is 256 bytes of the program's own stack: `[rsp]` the phase,
// `[rsp + 8]` the mask, `[rsp + 32 ..]` the spilled registers. It touches nothing but this stack.
#[cfg(feature = "test-entry")]
core::arch::global_asm!(
    ".section .user_text,\"ax\"",
    ".balign 16",
    ".global hw_test_user",
    ".global hw_test_user_after_call",
    ".global hw_test_user_end",
    ".macro chk slot, bit, val",
    "mov rax, qword ptr [rsp + \\slot]",
    "movabs rcx, \\val",
    "cmp rax, rcx",
    "je 1f",
    "or qword ptr [rsp + 8], (1 << \\bit)",
    "1:",
    ".endm",
    "hw_test_user:",
    // Before anything is loaded: the 14 registers other than `rax` and `rsp` ORed into `rax`;
    // a non-zero result means `enter_user` left a kernel value, and sets mask bit 16.
    "or rax, rbx",
    "or rax, rcx",
    "or rax, rdx",
    "or rax, rbp",
    "or rax, rsi",
    "or rax, rdi",
    "or rax, r8",
    "or rax, r9",
    "or rax, r10",
    "or rax, r11",
    "or rax, r12",
    "or rax, r13",
    "or rax, r14",
    "or rax, r15",
    "test rax, rax",
    "setnz al",
    "movzx eax, al",
    "shl rax, {mask_shift}",
    "sub rsp, 256",
    "mov qword ptr [rsp], 0",
    "mov qword ptr [rsp + 8], rax",
    "3:",
    "movabs rbx, {sent}+3",
    "movabs rbp, {sent}+5",
    "movabs r12, {sent}+12",
    "movabs r13, {sent}+13",
    "movabs r14, {sent}+14",
    "movabs r15, {sent}+15",
    "movabs rdi, {arg}+0",
    "movabs rsi, {arg}+1",
    "movabs rdx, {arg}+2",
    "movabs r10, {arg}+3",
    "movabs r8, {arg}+4",
    "movabs r9, {arg}+5",
    "movabs rax, {check}",
    "cmp qword ptr [rsp], 0",
    "je 4f",
    "movabs rax, {slow}",
    "4:",
    "push {flags}",
    "popfq",
    "syscall",
    "hw_test_user_after_call:",
    "mov qword ptr [rsp + 32], rax",
    "mov qword ptr [rsp + 40], rcx",
    "mov qword ptr [rsp + 48], rdx",
    "mov qword ptr [rsp + 56], rbx",
    "mov qword ptr [rsp + 64], rbp",
    "mov qword ptr [rsp + 72], rsi",
    "mov qword ptr [rsp + 80], rdi",
    "mov qword ptr [rsp + 88], r8",
    "mov qword ptr [rsp + 96], r9",
    "mov qword ptr [rsp + 104], r10",
    "mov qword ptr [rsp + 112], r11",
    "mov qword ptr [rsp + 120], r12",
    "mov qword ptr [rsp + 128], r13",
    "mov qword ptr [rsp + 136], r14",
    "mov qword ptr [rsp + 144], r15",
    "mov qword ptr [rsp + 152], rsp",
    "chk 56, 0, {sent}+3",
    "chk 64, 1, {sent}+5",
    "chk 120, 2, {sent}+12",
    "chk 128, 3, {sent}+13",
    "chk 136, 4, {sent}+14",
    "chk 144, 5, {sent}+15",
    "chk 72, 6, {arg}+1",
    "chk 80, 7, {arg}+0",
    "chk 88, 8, {arg}+4",
    "chk 96, 9, {arg}+5",
    "chk 104, 10, {arg}+3",
    "chk 32, 11, {status}",
    "chk 48, 12, {value}",
    "chk 112, 13, {flags}",
    "chk 152, 14, {top}-256",
    // `rcx` must be the address of the instruction after the `syscall`.
    "lea rax, [rip + hw_test_user_after_call]",
    "cmp qword ptr [rsp + 40], rax",
    "je 5f",
    "or qword ptr [rsp + 8], (1 << 15)",
    "5:",
    "cmp qword ptr [rsp], 0",
    "jne 6f",
    "mov qword ptr [rsp], 1",
    "jmp 3b",
    "6:",
    "mov rdi, qword ptr [rsp + 8]",
    "movabs rax, {done}",
    "syscall",
    // The core resumed after the last call: load from a kernel page, which faults in ring 3.
    "movabs rax, offset __image_start",
    "mov rax, qword ptr [rax]",
    // Not reached: the load faults and the core parks.
    "7: jmp 7b",
    "hw_test_user_end:",
    sent = const as_i64(kernel::call::SENTINEL_BASE),
    arg = const as_i64(kernel::call::ARG_BASE),
    check = const as_i64(kernel::call::CALL_CHECK),
    slow = const as_i64(kernel::call::CALL_CHECK_SLOW),
    done = const as_i64(kernel::call::CALL_DONE),
    status = const as_i64(kernel::call::CHECK_STATUS),
    value = const as_i64(kernel::call::CHECK_VALUE),
    flags = const kernel::call::X86_TEST_FLAGS,
    top = const USER_STACK_TOP,
    mask_shift = const kernel::call::GUEST_MASK_ENTRY_REGS.trailing_zeros(),
);

/// A constant's bit pattern as the signed immediate the assembler's `movabs` takes.
#[cfg(feature = "test-entry")]
const fn as_i64(v: u64) -> i64 {
    i64::from_ne_bytes(v.to_ne_bytes())
}

#[cfg(feature = "test-entry")]
unsafe extern "C" {
    fn hw_test_user();
    fn hw_test_user_after_call();
    fn hw_test_user_end();
    /// The first byte of `.user_text` (linker script).
    static __user_text_start: u8;
    /// One past the last byte of `.user_text` (linker script): page-aligned.
    static __user_text_end: u8;
}

/// The offset of the instruction after the program's `SYSCALL` from its entry: its user address
/// is `USER_CODE_ENTRY + test_user_after_call_offset()` once the section is mapped there.
#[cfg(feature = "test-entry")]
#[must_use]
pub fn test_user_after_call_offset() -> usize {
    hw_test_user_after_call as unsafe extern "C" fn() as usize
        - hw_test_user as unsafe extern "C" fn() as usize
}

/// The length in bytes of the program's code (inside the `.user_text` section's pages).
#[cfg(feature = "test-entry")]
#[must_use]
pub fn test_user_len() -> usize {
    hw_test_user_end as unsafe extern "C" fn() as usize
        - hw_test_user as unsafe extern "C" fn() as usize
}

/// The image address of the program's first instruction (`hw_test_user`).
#[cfg(feature = "test-entry")]
#[must_use]
pub fn test_user_entry_address() -> usize {
    hw_test_user as unsafe extern "C" fn() as usize
}

/// The image address of the first byte of `.user_text` (4 KiB aligned).
#[cfg(feature = "test-entry")]
#[must_use]
pub fn user_text_start() -> usize {
    core::ptr::addr_of!(__user_text_start) as usize
}

/// The image address one past the last byte of `.user_text` (4 KiB aligned).
#[cfg(feature = "test-entry")]
#[must_use]
pub fn user_text_end() -> usize {
    core::ptr::addr_of!(__user_text_end) as usize
}

/// Enters ring 3 at [`USER_CODE_ENTRY`] with `rsp` = [`USER_STACK_TOP`] (spec 038 §4.6): builds
/// the `IRETQ` frame with `ss` and `cs` the user selectors (written here, kernel-4) and
/// `rflags` = 2 (`IF` clear), then `iretq`. It takes no arguments: the entry and the stack
/// are this module's constants, so no caller can hand it a kernel address.
///
/// # Safety
///
/// Call it in ring 0 on the boot core after [`install`], with the page tables mapping
/// [`USER_CODE_ENTRY`] to the `.user_text` section (user, read, execute) and [`USER_STACK`] to a
/// page the user may read and write; nothing returns here. The 15 general registers other than
/// `rsp` are zeroed before `iretq`, so no kernel value reaches the program. The only caller is
/// `kmain`.
#[cfg(feature = "test-entry")]
pub unsafe fn enter_user() -> ! {
    // SAFETY: the five pushes make the `IRETQ` frame (`rip`, `cs`, `rflags`, `rsp`, `ss`, in
    // that order from the top) on the current kernel stack; `iretq` pops it and enters ring 3
    // through the GDT's user descriptors (selectors RPL 3, `rflags` bit 1 only so `IF` is
    // clear). The `xor`s zero the 15 general registers other than `rsp` (they use no operand
    // register, only constants appear above, and flags are dead before `iretq` loads them from
    // the frame). The block never falls through, so it is `noreturn`; it uses the stack, so not
    // `nostack`; it is not `nomem` (it hands control to code that uses memory).
    unsafe {
        core::arch::asm!(
            "push {ss}",
            "push {usp}",
            "push 2",
            "push {cs}",
            "push {rip}",
            "xor eax, eax",
            "xor ebx, ebx",
            "xor ecx, ecx",
            "xor edx, edx",
            "xor esi, esi",
            "xor edi, edi",
            "xor ebp, ebp",
            "xor r8d, r8d",
            "xor r9d, r9d",
            "xor r10d, r10d",
            "xor r11d, r11d",
            "xor r12d, r12d",
            "xor r13d, r13d",
            "xor r14d, r14d",
            "xor r15d, r15d",
            "iretq",
            ss = const SEL_USER_DATA,
            usp = const USER_STACK_TOP,
            cs = const SEL_USER_CODE,
            rip = const USER_CODE_ENTRY,
            options(noreturn),
        );
    }
}
