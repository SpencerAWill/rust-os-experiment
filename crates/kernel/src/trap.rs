//! Trap frames, cause names and the fault report, for the three architectures (spec 032 §4.2,
//! §4.3). The frames are `#[repr(C)]` data the entry assembly fills in, with no padding (checked
//! at compile time); safe code on every target. Role: the core in kernel mode sees every fault
//! first. See the book page "Privilege" (book/src/privilege.md).

use core::fmt::{self, Write};
use core::sync::atomic::{AtomicU8, Ordering};

/// Defines one frame struct (`#[repr(C)]`, all `u64`, fields in the order given) and checks its
/// layout at compile time: no padding, and every field at `8 * its index`.
macro_rules! frame {
    ($(#[$meta:meta])* $name:ident { $($field:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[repr(C)]
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
        pub struct $name {
            $(
                #[doc = concat!("The `", stringify!($field), "` slot.")]
                pub $field: u64,
            )+
        }

        impl $name {
            /// Calls `f` with each field's name and value, in memory order.
            fn fields(&self, f: &mut dyn FnMut(&'static str, u64)) {
                $(f(stringify!($field), self.$field);)+
            }
        }

        const _: () = {
            let offsets = [$(core::mem::offset_of!($name, $field)),+];
            assert!(core::mem::size_of::<$name>() == 8 * offsets.len());
            let mut i = 0;
            while i < offsets.len() {
                assert!(offsets[i] == 8 * i);
                i += 1;
            }
        };
    };
}

frame! {
    /// The `x86_64` frame, lowest address first: the stub's `cr2` slot, the 15 general registers
    /// in reverse push order, the vector and error code, then what the CPU pushed. In a `SYSCALL`
    /// frame `error_code` is the stub's trace of the previous return (`RETURN_PATH_SYSRET` or
    /// `RETURN_PATH_IRET`, 0 before any).
    X86Frame {
        cr2, r15, r14, r13, r12, r11, r10, r9, r8, rdi, rsi, rbp, rbx, rdx, rcx, rax,
        vector, error_code, rip, cs, rflags, rsp, ss,
    }
}

frame! {
    /// The aarch64 frame: `x0` to `x30`, the interrupted `sp`, the exception registers and the
    /// index (0 to 15) of the vector entry taken.
    Aarch64Frame {
        x0, x1, x2, x3, x4, x5, x6, x7, x8, x9, x10, x11, x12, x13, x14, x15, x16, x17, x18,
        x19, x20, x21, x22, x23, x24, x25, x26, x27, x28, x29, x30,
        sp, elr, spsr, esr, far, source,
    }
}

frame! {
    /// The riscv64 frame: `x1` to `x31` under their ABI names, then the supervisor trap registers.
    Riscv64Frame {
        ra, sp, gp, tp, t0, t1, t2, s0, s1, a0, a1, a2, a3, a4, a5, a6, a7,
        s2, s3, s4, s5, s6, s7, s8, s9, s10, s11, t3, t4, t5, t6,
        sepc, sstatus, scause, stval,
    }
}

/// What the report needs of a frame.
pub trait Frame {
    /// The architecture's name, as the banner prints it.
    const ARCH: &'static str;
    /// The raw cause value (`x86_64` vector, aarch64 `ESR_EL1`, riscv64 `scause`).
    fn cause(&self) -> u64;
    /// The cause's name from the architecture's table.
    fn cause_name(&self) -> &'static str;
    /// The program counter of the trap.
    fn pc(&self) -> u64;
    /// The fault address, for causes that have one.
    fn fault_addr(&self) -> Option<u64>;
    /// Calls `f` with each register's name and value, in a fixed order.
    fn registers(&self, f: &mut dyn FnMut(&'static str, u64));
}

/// Intel SDM Vol. 3 Table 6-1 names; the reserved vectors are `reserved`.
fn x86_name(vector: u64) -> &'static str {
    match vector {
        0 => "divide error",
        1 => "debug",
        2 => "nmi",
        3 => "breakpoint",
        4 => "overflow",
        5 => "bound range",
        6 => "invalid opcode",
        7 => "device not available",
        8 => "double fault",
        9 => "coprocessor segment overrun",
        10 => "invalid tss",
        11 => "segment not present",
        12 => "stack segment",
        13 => "general protection",
        14 => "page fault",
        16 => "x87 floating point",
        17 => "alignment check",
        18 => "machine check",
        19 => "simd floating point",
        20 => "virtualization",
        21 => "control protection",
        28 => "hypervisor injection",
        29 => "vmm communication",
        30 => "security",
        _ => "reserved",
    }
}

impl Frame for X86Frame {
    const ARCH: &'static str = "x86_64";
    fn cause(&self) -> u64 {
        self.vector
    }
    fn cause_name(&self) -> &'static str {
        x86_name(self.vector)
    }
    fn pc(&self) -> u64 {
        self.rip
    }
    fn fault_addr(&self) -> Option<u64> {
        (self.vector == 14).then_some(self.cr2)
    }
    fn registers(&self, f: &mut dyn FnMut(&'static str, u64)) {
        self.fields(f);
    }
}

/// The exception class (`ESR_EL1.EC`, bits 31:26) of an `ESR_EL1` value.
fn esr_class(esr: u64) -> u64 {
    (esr >> 26) & 0x3f
}

impl Frame for Aarch64Frame {
    const ARCH: &'static str = "aarch64";
    fn cause(&self) -> u64 {
        self.esr
    }
    fn cause_name(&self) -> &'static str {
        // The name is static, so an unlisted class is `other ec`; the raw `cause=` carries it.
        match esr_class(self.esr) {
            0x00 => "unknown reason",
            0x0e => "illegal execution state",
            0x15 => "svc",
            0x20 => "instruction abort lower",
            0x21 => "instruction abort current",
            0x22 => "pc alignment",
            0x24 => "data abort lower",
            0x25 => "data abort current",
            0x26 => "sp alignment",
            0x30 => "breakpoint lower",
            0x31 => "breakpoint current",
            0x34 => "watchpoint lower",
            0x35 => "watchpoint current",
            0x3c => "brk",
            _ => "other ec",
        }
    }
    fn pc(&self) -> u64 {
        self.elr
    }
    fn fault_addr(&self) -> Option<u64> {
        // Arm ARM DDI 0487 D1.4 (exception entry): `FAR_EL1` holds a VA for instruction and data
        // aborts, PC alignment faults and watchpoints; for every other exception, SP alignment
        // included, it is UNKNOWN. For the aborts and watchpoints, `ESR_EL1.FnV` (ISS bit 10)
        // set means it is UNKNOWN too (D24.2, `ESR_ELx` ISS encodings; RES0 unless the fault
        // is a synchronous external abort).
        let fnv = self.esr & (1 << 10) != 0;
        match esr_class(self.esr) {
            0x22 => Some(self.far),
            0x20 | 0x21 | 0x24 | 0x25 | 0x34 | 0x35 if !fnv => Some(self.far),
            _ => None,
        }
    }
    fn registers(&self, f: &mut dyn FnMut(&'static str, u64)) {
        self.fields(f);
    }
}

/// The `scause` interrupt bit.
const RISCV_INTERRUPT: u64 = 1 << 63;

impl Frame for Riscv64Frame {
    const ARCH: &'static str = "riscv64";
    fn cause(&self) -> u64 {
        self.scause
    }
    fn cause_name(&self) -> &'static str {
        if self.scause & RISCV_INTERRUPT != 0 {
            return "interrupt";
        }
        match self.scause {
            0 => "instruction address misaligned",
            1 => "instruction access fault",
            2 => "illegal instruction",
            3 => "breakpoint",
            4 => "load address misaligned",
            5 => "load access fault",
            6 => "store address misaligned",
            7 => "store access fault",
            8 => "ecall from u-mode",
            9 => "ecall from s-mode",
            12 => "instruction page fault",
            13 => "load page fault",
            15 => "store page fault",
            _ => "reserved",
        }
    }
    fn pc(&self) -> u64 {
        self.sepc
    }
    fn fault_addr(&self) -> Option<u64> {
        if self.scause & RISCV_INTERRUPT != 0 {
            return None;
        }
        matches!(self.scause, 0 | 1 | 4 | 5 | 6 | 7 | 12 | 13 | 15).then_some(self.stval)
    }
    fn registers(&self, f: &mut dyn FnMut(&'static str, u64)) {
        self.fields(f);
    }
}

/// Writes the fault report: the marker line, the registers (four to a line), `trap: stopped`.
///
/// # Errors
///
/// Returns `Err` if the writer does; what was written before the failure stays written.
pub fn report<F: Frame>(w: &mut dyn Write, frame: &F) -> fmt::Result {
    write!(
        w,
        "trap: {} {} cause={:#018x} pc={:#018x} addr=",
        F::ARCH,
        frame.cause_name(),
        frame.cause(),
        frame.pc()
    )?;
    match frame.fault_addr() {
        Some(a) => writeln!(w, "{a:#018x}")?,
        None => writeln!(w, "none")?,
    }
    let mut result = Ok(());
    let mut n = 0usize;
    frame.registers(&mut |name, value| {
        if result.is_err() {
            return;
        }
        let sep = if n == 0 {
            "  "
        } else if n.is_multiple_of(4) {
            "\n  "
        } else {
            " "
        };
        result = write!(w, "{sep}{name}={value:#018x}");
        n += 1;
    });
    result?;
    if n > 0 {
        writeln!(w)?;
    }
    writeln!(w, "trap: stopped")
}

/// What the nested-trap guard says to do with one trap entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// The first entry: write the report.
    First,
    /// The second: the report itself trapped; write `trap: nested` only.
    Nested,
    /// The third and later: writing even that line trapped; park without writing.
    Parked,
}

/// The nested-trap guard (spec 032 §4.5): three states, so that a console that faults on every
/// write cannot loop. The first [`Guard::enter`] gives [`Entry::First`], the second
/// [`Entry::Nested`], every later one [`Entry::Parked`]. One core with interrupts off, so
/// `Relaxed`, and a plain load then store rather than a read-modify-write: on aarch64 with the
/// MMU off a read-modify-write compiles to exclusive or LSE atomic instructions (`ldxr`/`stxr`,
/// or `ldadd`/`cas` in an LSE build), which may fault on Device memory (DFSC 0b110101) and bring
/// back the unbounded trap loop this guard exists to stop.
#[derive(Debug, Default)]
pub struct Guard(AtomicU8);

impl Guard {
    /// A guard that has not been entered.
    #[must_use]
    pub const fn new() -> Self {
        Self(AtomicU8::new(0))
    }

    /// Counts one entry (saturating at 2) and says what it is.
    ///
    /// A load and a store, not an atomic read-modify-write: one core, so nothing races, and no
    /// exclusives are emitted (see [`Guard`]).
    pub fn enter(&self) -> Entry {
        let before = self.0.load(Ordering::Relaxed);
        self.0
            .store(before.saturating_add(1).min(2), Ordering::Relaxed);
        match before {
            0 => Entry::First,
            1 => Entry::Nested,
            _ => Entry::Parked,
        }
    }
}

/// Writes the nested-trap line, `trap: nested`, and no frame.
///
/// # Errors
///
/// Returns `Err` if the writer does.
pub fn report_nested(w: &mut dyn Write) -> fmt::Result {
    writeln!(w, "trap: nested")
}

/// What a handler tells the stub: park, or restore the frame and return to the interrupted
/// code. `#[repr(u64)]` so the stub can compare the return register; it parks on anything but 1
/// (and, on `x86_64`, 2).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Resume {
    /// Park: never return to the stub's restore path.
    Park = 0,
    /// Restore the frame and return to user mode.
    Resume = 1,
    /// Restore the frame and return to user mode by the full path (`x86_64` `IRETQ`); the other
    /// architectures' stubs park on it and their handlers never return it.
    ResumeFull = 2,
}

/// The trap decision (spec 036 §4.1, R10): dispatches `frame` and goes through the guard only
/// for a trap that ends the run, so a resumed call does not use up the guard.
/// [`crate::call::Outcome::Report`] writes the fault report (or `trap: nested`, or nothing);
/// [`crate::call::Outcome::Stop`] has written its own lines, so only a nested or later entry
/// writes the nested line or nothing. Both park.
pub fn on_trap<F: crate::call::CallFrame, H: crate::hook::Hooks>(
    frame: &mut F,
    guard: &Guard,
    hooks: &mut H,
    check: &mut crate::call::EntryCheck,
    out: &mut dyn Write,
) -> Resume {
    use crate::call::Outcome;
    let outcome = crate::call::handle(frame, hooks, check, out);
    match outcome {
        Outcome::Resume => return Resume::Resume,
        Outcome::ResumeFull => return Resume::ResumeFull,
        Outcome::Report | Outcome::Stop => {}
    }
    // A failed write is ignored: there is nowhere else to report.
    match guard.enter() {
        Entry::First => {
            if outcome == Outcome::Report {
                let _ = report(out, frame);
            }
        }
        Entry::Nested => {
            let _ = report_nested(out);
        }
        Entry::Parked => {}
    }
    Resume::Park
}

// x86_64 descriptor encoders (spec 032 §4, R5). Pure values; `hw` places them in statics.

/// The null descriptor (GDT slot 0).
pub const GDT_NULL: u64 = 0;
/// Selector of the kernel code segment (GDT slot 1, RPL 0).
pub const SEL_KERNEL_CODE: u16 = 0x08;
/// Selector of the kernel data segment (GDT slot 2, RPL 0).
pub const SEL_KERNEL_DATA: u16 = 0x10;
/// Selector of the user data segment (GDT slot 3, RPL 3): `STAR[63:48]` + 8, the `SS` of `SYSRET`.
pub const SEL_USER_DATA: u16 = 0x1b;
/// Selector of the user 64-bit code segment (GDT slot 4, RPL 3): `STAR[63:48]` + 16, the `CS`
/// of `SYSRET`.
pub const SEL_USER_CODE: u16 = 0x23;
/// Selector of the TSS (GDT slots 5 and 6, RPL 0).
pub const SEL_TSS: u16 = 0x28;
/// Number of 8-byte GDT slots: null, kernel code and data, user data and code, the TSS (two).
pub const GDT_SLOTS: usize = 7;
/// The vector number of a `SYSCALL` entry in an `X86Frame`: above every IDT vector (0 to 255).
pub const VECTOR_SYSCALL: u64 = 256;
/// `IA32_STAR`: `SYSCALL` kernel `CS` 0x08 in bits 47:32, `SYSRET` base 0x10 in bits 63:48.
pub const STAR: u64 = 0x0010_0008_0000_0000;
/// `IA32_FMASK`: the `rflags` bits cleared on `SYSCALL` entry: `IF`, `DF`, `TF`, `NT`, `AC`,
/// `RF` (kernel-6).
pub const FMASK: u64 = (1 << 9) | (1 << 10) | (1 << 8) | (1 << 14) | (1 << 18) | (1 << 16);
/// The `rflags` bits a return to the guest clears: `IF`, `IOPL` (bits 12 and 13), `NT`, `RF`, `VM`.
pub const RETURN_CLEAR: u64 = (1 << 9) | (3 << 12) | (1 << 14) | (1 << 16) | (1 << 17);
/// Size in bytes of the 64-bit TSS.
pub const TSS_SIZE: usize = 104;
/// The same size as the I/O bitmap base (no bitmap).
const TSS_IOMAP_BASE: u16 = 104;
/// Number of IDT gates: vectors 0 to 31.
pub const IDT_GATES: usize = 32;
/// The vector of the debug exception (#DB), on `ist2`.
pub const VECTOR_DEBUG: u8 = 1;
/// The vector of the non-maskable interrupt (NMI), on `ist3`.
pub const VECTOR_NMI: u8 = 2;
/// The vector of the double fault, on `ist1`.
pub const VECTOR_DOUBLE_FAULT: u8 = 8;
/// The vector of the machine check (#MC), on `ist4`.
pub const VECTOR_MACHINE_CHECK: u8 = 18;
/// What the `SYSCALL` stub leaves in a frame's `error_code` when the previous return went by
/// `SYSRETQ` (0 before any return).
pub const RETURN_PATH_SYSRET: u64 = 1;
/// The same when the previous return went by `IRETQ`.
pub const RETURN_PATH_IRET: u64 = 2;

/// The IST index (1 to 4) of `vector`, or 0 for none: #DF, #DB, NMI and #MC each have their own
/// stack, so one of them arriving in the `SYSCALL` stub's window (ring 0 with a guest `rsp`)
/// never pushes its frame where the guest chose (spec 038 R12).
#[must_use]
pub const fn ist_index(vector: u8) -> u8 {
    match vector {
        VECTOR_DOUBLE_FAULT => 1,
        VECTOR_DEBUG => 2,
        VECTOR_NMI => 3,
        VECTOR_MACHINE_CHECK => 4,
        _ => 0,
    }
}

/// The 64-bit kernel code descriptor: present, DPL 0, code, execute/read, `L` set, limit ignored.
#[must_use]
pub const fn gdt_kernel_code() -> u64 {
    0x00AF_9A00_0000_FFFF
}

/// The kernel data descriptor: present, DPL 0, data, read/write.
#[must_use]
pub const fn gdt_kernel_data() -> u64 {
    0x00CF_9200_0000_FFFF
}

/// The 64-bit user code descriptor: the kernel's with DPL 3.
#[must_use]
pub const fn gdt_user_code() -> u64 {
    gdt_kernel_code() | (3 << 45)
}

/// The user data descriptor: the kernel's with DPL 3.
#[must_use]
pub const fn gdt_user_data() -> u64 {
    gdt_kernel_data() | (3 << 45)
}

/// The `rflags` a return to the guest loads: `IF`, `IOPL`, `NT`, `RF` and `VM` cleared, bit 1
/// set (spec 038 §4.4, kernel-6). Used by the `SYSRET` and `IRETQ` paths alike.
#[must_use]
pub const fn return_flags(rflags: u64) -> u64 {
    (rflags & !RETURN_CLEAR) | 2
}

/// Whether `addr` is canonical in 48 bits: sign-extending bit 47 gives `addr` back.
#[must_use]
pub const fn canonical48(addr: u64) -> bool {
    let top = addr >> 47; // bits 63:47, 17 bits
    top == 0 || top == 0x1_FFFF
}

/// The 16-byte descriptor of an available 64-bit TSS at `base` with `limit`, as `[low, high]`.
#[must_use]
pub const fn gdt_tss(base: u64, limit: u32) -> [u64; 2] {
    let limit = limit as u64;
    let low = (limit & 0xFFFF)
        | ((base & 0xFF_FFFF) << 16)
        | (0x89_u64 << 40)
        | (((limit >> 16) & 0xF) << 48)
        | (((base >> 24) & 0xFF) << 56);
    [low, base >> 32]
}

/// The bytes of a 64-bit TSS with `rsp0` and `ist1` to `ist4` (the tops of the four IST stacks,
/// at offsets 36, 44, 52 and 60) set, everything else zero and the I/O bitmap base at the TSS
/// size (no bitmap).
#[must_use]
pub fn tss_bytes(rsp0: u64, ist: [u64; 4]) -> [u8; TSS_SIZE] {
    let mut b = [0_u8; TSS_SIZE];
    b[4..12].copy_from_slice(&rsp0.to_le_bytes());
    for (i, top) in ist.iter().enumerate() {
        let at = 36 + 8 * i;
        b[at..at + 8].copy_from_slice(&top.to_le_bytes());
    }
    b[102..104].copy_from_slice(&TSS_IOMAP_BASE.to_le_bytes());
    b
}

/// A 16-byte interrupt gate (present, DPL 0, type 0xE) to `handler` through the kernel code
/// segment, with IST index `ist` (0 for none), as `[low, high]`.
#[must_use]
pub const fn idt_gate(handler: u64, ist: u8) -> [u64; 2] {
    let low = (handler & 0xFFFF)
        | ((SEL_KERNEL_CODE as u64) << 16)
        | (((ist & 0x7) as u64) << 32)
        | (0x8E_u64 << 40)
        | (((handler >> 16) & 0xFFFF) << 48);
    [low, handler >> 32]
}

/// The 32 gates for vectors 0 to 31; `handler(v)` gives the stub address of vector `v`. Vectors
/// 8, 1, 2 and 18 use `ist1` to `ist4` ([`ist_index`]); the others use none.
#[must_use]
pub fn idt_entries(handler: impl Fn(u8) -> u64) -> [[u64; 2]; IDT_GATES] {
    let mut idt = [[0_u64; 2]; IDT_GATES];
    for (v, gate) in (0_u8..).zip(idt.iter_mut()) {
        *gate = idt_gate(handler(v), ist_index(v));
    }
    idt
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use core::mem::{offset_of, size_of};
    use std::string::String;

    #[test]
    fn x86_layout() {
        assert_eq!(size_of::<X86Frame>(), 23 * 8);
        assert_eq!(offset_of!(X86Frame, cr2), 0);
        // The 15 general registers, in the stub's push order (rax first, so highest) from the
        // frame's low end up: r15 at 8 to rax at 15 * 8.
        let pushed = [
            offset_of!(X86Frame, rax),
            offset_of!(X86Frame, rcx),
            offset_of!(X86Frame, rdx),
            offset_of!(X86Frame, rbx),
            offset_of!(X86Frame, rbp),
            offset_of!(X86Frame, rsi),
            offset_of!(X86Frame, rdi),
            offset_of!(X86Frame, r8),
            offset_of!(X86Frame, r9),
            offset_of!(X86Frame, r10),
            offset_of!(X86Frame, r11),
            offset_of!(X86Frame, r12),
            offset_of!(X86Frame, r13),
            offset_of!(X86Frame, r14),
            offset_of!(X86Frame, r15),
        ];
        for (i, off) in pushed.iter().enumerate() {
            assert_eq!(*off, (15 - i) * 8, "push {i}");
        }
        assert_eq!(offset_of!(X86Frame, vector), 16 * 8);
        assert_eq!(offset_of!(X86Frame, error_code), 17 * 8);
        assert_eq!(offset_of!(X86Frame, rip), 18 * 8);
        assert_eq!(offset_of!(X86Frame, cs), 19 * 8);
        assert_eq!(offset_of!(X86Frame, rflags), 20 * 8);
        assert_eq!(offset_of!(X86Frame, rsp), 21 * 8);
        assert_eq!(offset_of!(X86Frame, ss), 22 * 8);
    }

    #[test]
    fn aarch64_layout() {
        assert_eq!(size_of::<Aarch64Frame>(), 37 * 8);
        assert_eq!(offset_of!(Aarch64Frame, x0), 0);
        assert_eq!(offset_of!(Aarch64Frame, x30), 30 * 8);
        assert_eq!(offset_of!(Aarch64Frame, sp), 31 * 8);
        assert_eq!(offset_of!(Aarch64Frame, elr), 32 * 8);
        assert_eq!(offset_of!(Aarch64Frame, spsr), 33 * 8);
        assert_eq!(offset_of!(Aarch64Frame, esr), 34 * 8);
        assert_eq!(offset_of!(Aarch64Frame, far), 35 * 8);
        assert_eq!(offset_of!(Aarch64Frame, source), 36 * 8);
    }

    #[test]
    fn riscv64_layout() {
        assert_eq!(size_of::<Riscv64Frame>(), 35 * 8);
        assert_eq!(offset_of!(Riscv64Frame, ra), 0);
        assert_eq!(offset_of!(Riscv64Frame, sp), 8);
        assert_eq!(offset_of!(Riscv64Frame, t6), 30 * 8);
        assert_eq!(offset_of!(Riscv64Frame, sepc), 31 * 8);
        assert_eq!(offset_of!(Riscv64Frame, sstatus), 32 * 8);
        assert_eq!(offset_of!(Riscv64Frame, scause), 33 * 8);
        assert_eq!(offset_of!(Riscv64Frame, stval), 34 * 8);
    }

    fn x86(vector: u64, cr2: u64) -> X86Frame {
        X86Frame {
            vector,
            cr2,
            rip: 0x1234,
            ..X86Frame::default()
        }
    }

    #[test]
    fn x86_cause_rows() {
        let rows: [(u64, &str); 32] = [
            (0, "divide error"),
            (1, "debug"),
            (2, "nmi"),
            (3, "breakpoint"),
            (4, "overflow"),
            (5, "bound range"),
            (6, "invalid opcode"),
            (7, "device not available"),
            (8, "double fault"),
            (9, "coprocessor segment overrun"),
            (10, "invalid tss"),
            (11, "segment not present"),
            (12, "stack segment"),
            (13, "general protection"),
            (14, "page fault"),
            (15, "reserved"),
            (16, "x87 floating point"),
            (17, "alignment check"),
            (18, "machine check"),
            (19, "simd floating point"),
            (20, "virtualization"),
            (21, "control protection"),
            (22, "reserved"),
            (23, "reserved"),
            (24, "reserved"),
            (25, "reserved"),
            (26, "reserved"),
            (27, "reserved"),
            (28, "hypervisor injection"),
            (29, "vmm communication"),
            (30, "security"),
            (31, "reserved"),
        ];
        for (v, name) in rows {
            assert_eq!(x86(v, 0).cause_name(), name, "vector {v}");
            assert_eq!(x86(v, 9).fault_addr(), (v == 14).then_some(9), "vector {v}");
        }
        assert_eq!(x86(32, 0).cause_name(), "reserved");
        assert_eq!(x86(14, 0).cause(), 14);
        assert_eq!(x86(14, 0).pc(), 0x1234);
        assert_eq!(X86Frame::ARCH, "x86_64");
    }

    fn a64(esr: u64) -> Aarch64Frame {
        Aarch64Frame {
            esr,
            far: 0x77,
            elr: 0x4321,
            ..Aarch64Frame::default()
        }
    }

    #[test]
    fn aarch64_cause_rows() {
        // (EC, name, addr present)
        let rows: [(u64, &str, bool); 15] = [
            (0x00, "unknown reason", false),
            (0x0e, "illegal execution state", false),
            (0x15, "svc", false),
            (0x20, "instruction abort lower", true),
            (0x21, "instruction abort current", true),
            (0x22, "pc alignment", true),
            (0x24, "data abort lower", true),
            (0x25, "data abort current", true),
            (0x26, "sp alignment", false),
            (0x30, "breakpoint lower", false),
            (0x31, "breakpoint current", false),
            (0x34, "watchpoint lower", true),
            (0x35, "watchpoint current", true),
            (0x3c, "brk", false),
            (0x3f, "other ec", false),
        ];
        for (ec, name, addr) in rows {
            // The IL bit and an ISS value must not change the class.
            let f = a64((ec << 26) | (1 << 25) | 0x45);
            assert_eq!(f.cause_name(), name, "EC {ec:#x}");
            assert_eq!(f.fault_addr(), addr.then_some(0x77), "EC {ec:#x}");
        }
        // FnV (ISS bit 10) set: FAR_EL1 is UNKNOWN for the aborts and watchpoints.
        for ec in [0x20_u64, 0x21, 0x24, 0x25, 0x34, 0x35] {
            assert_eq!(a64((ec << 26) | (1 << 10)).fault_addr(), None, "EC {ec:#x}");
            assert_eq!(
                a64((ec << 26) | (1 << 10) | 0x10).fault_addr(),
                None,
                "EC {ec:#x}"
            );
        }
        // Bit 10 means nothing to the PC alignment class, whose FAR is always the PC.
        assert_eq!(a64((0x22 << 26) | (1 << 10)).fault_addr(), Some(0x77));
        let f = a64((0x25 << 26) | 0x45);
        assert_eq!(f.cause(), (0x25 << 26) | 0x45);
        assert_eq!(f.pc(), 0x4321);
        assert_eq!(Aarch64Frame::ARCH, "aarch64");
    }

    fn rv(scause: u64) -> Riscv64Frame {
        Riscv64Frame {
            scause,
            stval: 0x55,
            sepc: 0x999,
            ..Riscv64Frame::default()
        }
    }

    #[test]
    fn riscv64_cause_rows() {
        let rows: [(u64, &str, bool); 16] = [
            (0, "instruction address misaligned", true),
            (1, "instruction access fault", true),
            (2, "illegal instruction", false),
            (3, "breakpoint", false),
            (4, "load address misaligned", true),
            (5, "load access fault", true),
            (6, "store address misaligned", true),
            (7, "store access fault", true),
            (8, "ecall from u-mode", false),
            (9, "ecall from s-mode", false),
            (10, "reserved", false),
            (11, "reserved", false),
            (12, "instruction page fault", true),
            (13, "load page fault", true),
            (14, "reserved", false),
            (15, "store page fault", true),
        ];
        for (c, name, addr) in rows {
            let f = rv(c);
            assert_eq!(f.cause_name(), name, "scause {c}");
            assert_eq!(f.fault_addr(), addr.then_some(0x55), "scause {c}");
        }
        let f = rv((1 << 63) | 5);
        assert_eq!(f.cause_name(), "interrupt");
        assert_eq!(f.fault_addr(), None);
        assert_eq!(f.cause(), (1 << 63) | 5);
        assert_eq!(f.pc(), 0x999);
        assert_eq!(Riscv64Frame::ARCH, "riscv64");
    }

    fn report_of(f: &impl Frame) -> String {
        let mut s = String::new();
        report(&mut s, f).unwrap();
        s
    }

    #[test]
    fn report_with_addr() {
        let mut f = rv(5);
        f.stval = 0x1000;
        f.sepc = 0x8020_3a1c;
        f.ra = 0xabc;
        let s = report_of(&f);
        let mut lines = s.lines();
        assert_eq!(
            lines.next().unwrap(),
            "trap: riscv64 load access fault cause=0x0000000000000005 \
             pc=0x0000000080203a1c addr=0x0000000000001000"
        );
        assert_eq!(
            lines.next().unwrap(),
            "  ra=0x0000000000000abc sp=0x0000000000000000 gp=0x0000000000000000 \
             tp=0x0000000000000000"
        );
        assert_eq!(s.lines().last().unwrap(), "trap: stopped");
        assert!(s.ends_with("trap: stopped\n"));
        assert!(s.contains(" sepc=0x"));
        assert!(s.contains("stval=0x0000000000001000\n"));
        // 35 registers: 8 full lines of four and one of three.
        assert_eq!(s.lines().count(), 1 + 9 + 1);
    }

    #[test]
    fn report_without_addr() {
        let f = x86(6, 0);
        let s = report_of(&f);
        assert_eq!(
            s.lines().next().unwrap(),
            "trap: x86_64 invalid opcode cause=0x0000000000000006 \
             pc=0x0000000000001234 addr=none"
        );
        assert!(s.ends_with("trap: stopped\n"));
        assert!(s.contains("  cr2=0x"));
    }

    #[test]
    fn report_reports_writer_failure() {
        struct Broken;
        impl core::fmt::Write for Broken {
            fn write_str(&mut self, _: &str) -> core::fmt::Result {
                Err(core::fmt::Error)
            }
        }
        assert!(report(&mut Broken, &x86(6, 0)).is_err());
    }

    #[test]
    fn guard_has_three_states_and_stays_parked() {
        let g = Guard::new();
        assert_eq!(g.enter(), Entry::First);
        assert_eq!(g.enter(), Entry::Nested);
        for _ in 0..1000 {
            assert_eq!(g.enter(), Entry::Parked);
        }
    }

    /// What the handler writes for one entry (the image's handler does the same match).
    fn handle(g: &Guard, out: &mut String) {
        match g.enter() {
            Entry::First => report(out, &x86(6, 0)).unwrap(),
            Entry::Nested => report_nested(out).unwrap(),
            Entry::Parked => {}
        }
    }

    #[test]
    fn nested_path_writes_only_the_marker_and_the_third_entry_nothing() {
        let g = Guard::new();
        let mut out = String::new();
        handle(&g, &mut out);
        let first = out.clone();
        assert!(first.starts_with("trap: x86_64"));
        out.clear();
        handle(&g, &mut out);
        assert_eq!(out, "trap: nested\n");
        out.clear();
        handle(&g, &mut out);
        handle(&g, &mut out);
        assert_eq!(out, "");
    }

    #[test]
    fn gdt_descriptors() {
        assert_eq!(GDT_NULL, 0);
        assert_eq!(gdt_kernel_code(), 0x00AF_9A00_0000_FFFF);
        assert_eq!(gdt_kernel_data(), 0x00CF_9200_0000_FFFF);
        assert_eq!(
            (
                SEL_KERNEL_CODE,
                SEL_KERNEL_DATA,
                SEL_USER_DATA,
                SEL_USER_CODE,
                SEL_TSS
            ),
            (0x08, 0x10, 0x1b, 0x23, 0x28)
        );
        // 7 slots: null, kernel code, kernel data, user data, user code, TSS (two slots).
        assert_eq!(GDT_SLOTS, 7);
        assert_eq!(usize::from(SEL_TSS) / 8, 5);
        assert_eq!(usize::from(SEL_TSS) / 8 + 2, GDT_SLOTS);
    }

    #[test]
    fn user_descriptors() {
        const DPL3: u64 = 3 << 45;
        assert_eq!(gdt_user_data(), gdt_kernel_data() | DPL3);
        assert_eq!(gdt_user_code(), gdt_kernel_code() | DPL3);
        assert_ne!(gdt_user_code(), gdt_kernel_code());
        let code = gdt_user_code();
        assert_eq!((code >> 45) & 3, 3); // DPL
        assert_eq!((code >> 47) & 1, 1); // present
        assert_eq!((code >> 43) & 1, 1); // executable
        assert_eq!((code >> 53) & 1, 1); // L
        assert_eq!((code >> 54) & 1, 0); // D clear with L
        let data = gdt_user_data();
        assert_eq!((data >> 45) & 3, 3);
        assert_eq!((data >> 43) & 1, 0); // not executable
        assert_eq!((data >> 41) & 1, 1); // writable
    }

    #[test]
    fn star_selector_arithmetic() {
        assert_eq!(STAR, 0x0010_0008_0000_0000);
        // Derived from STAR itself (kernel-5): SYSRET loads SS from base + 8 and CS from
        // base + 16, both with RPL 3; SYSCALL loads CS from STAR[47:32].
        let base = (STAR >> 48) as u16;
        assert_eq!((base + 8) | 3, SEL_USER_DATA);
        assert_eq!((base + 16) | 3, SEL_USER_CODE);
        assert_eq!(((STAR >> 32) & 0xFFFF) as u16, SEL_KERNEL_CODE);
        assert_eq!(SEL_USER_DATA, 0x1b);
        assert_eq!(SEL_USER_CODE, 0x23);
        assert_eq!(SEL_TSS, 0x28);
    }

    #[test]
    fn fmask_bits() {
        let named = [
            ("IF", 1_u64 << 9),
            ("DF", 1 << 10),
            ("TF", 1 << 8),
            ("NT", 1 << 14),
            ("AC", 1 << 18),
            ("RF", 1 << 16),
        ];
        let mut expect = 0;
        for (name, bit) in named {
            assert_ne!(FMASK & bit, 0, "{name}");
            expect |= bit;
        }
        assert_eq!(FMASK, expect, "exactly those bits");
    }

    #[test]
    fn return_flags_clears_and_keeps() {
        for (name, bit) in [
            ("IF", 1_u64 << 9),
            ("IOPL0", 1 << 12),
            ("IOPL1", 1 << 13),
            ("NT", 1 << 14),
            ("RF", 1 << 16),
            ("VM", 1 << 17),
        ] {
            assert_eq!(return_flags(bit | 2), 2, "{name} cleared");
            assert_eq!(return_flags(bit), 2, "{name} cleared, bit 1 set");
        }
        let kept = 1 | (1 << 6) | (1 << 7) | (1 << 10) | (1 << 11); // CF ZF SF DF OF
        assert_eq!(return_flags(kept), kept | 2);
        assert_eq!(return_flags(0), 2);
        assert_eq!(return_flags(u64::MAX) & 2, 2);
    }

    #[test]
    fn canonical48_edges() {
        assert!(canonical48(0));
        assert!(canonical48(0x7fff_ffff_ffff));
        assert!(canonical48(0xffff_8000_0000_0000));
        assert!(canonical48(u64::MAX));
        assert!(!canonical48(0x8000_0000_0000));
        assert!(!canonical48(0x0001_0000_0000_0000));
        assert!(!canonical48(0xffff_7fff_ffff_ffff));
    }

    #[test]
    fn syscall_vector_is_outside_the_idt() {
        assert_eq!(VECTOR_SYSCALL, 256);
        assert!(VECTOR_SYSCALL >= IDT_GATES as u64);
    }

    #[test]
    fn tss_descriptor_fields() {
        let base = 0xFFFF_8000_1234_5678_u64;
        let [lo, hi] = gdt_tss(base, 103);
        assert_eq!(lo & 0xFFFF, 103); // limit 15:0
        assert_eq!((lo >> 16) & 0xFF_FFFF, base & 0xFF_FFFF); // base 23:0
        assert_eq!((lo >> 40) & 0xFF, 0x89); // present, available 64-bit TSS
        assert_eq!((lo >> 48) & 0xF, 0); // limit 19:16
        assert_eq!((lo >> 56) & 0xFF, (base >> 24) & 0xFF); // base 31:24
        assert_eq!(hi, base >> 32);
    }

    #[test]
    fn tss_layout() {
        let b = tss_bytes(
            0x1111_2222_3333_4444,
            [
                0x5555_6666_7777_8888,
                0x0101_0202_0303_0404,
                0x0505_0606_0707_0808,
                0x0909_0A0A_0B0B_0C0C,
            ],
        );
        assert_eq!(b.len(), 104);
        assert_eq!(b[4..12], 0x1111_2222_3333_4444_u64.to_le_bytes()); // rsp0
        assert_eq!(b[36..44], 0x5555_6666_7777_8888_u64.to_le_bytes()); // ist1
        assert_eq!(b[44..52], 0x0101_0202_0303_0404_u64.to_le_bytes()); // ist2
        assert_eq!(b[52..60], 0x0505_0606_0707_0808_u64.to_le_bytes()); // ist3
        assert_eq!(b[60..68], 0x0909_0A0A_0B0B_0C0C_u64.to_le_bytes()); // ist4
        assert_eq!(b[102..104], 104_u16.to_le_bytes()); // no I/O bitmap
        let nonzero = b.iter().filter(|x| **x != 0).count();
        assert_eq!(nonzero, 8 * 5 + 1); // rsp0, ist1 to ist4 and the iomap base's 0x68
    }

    #[test]
    fn idt_gates() {
        let h = 0xFFFF_8000_DEAD_BEEF_u64;
        let g = idt_gate(h, 0);
        assert_eq!(g[0] & 0xFFFF, h & 0xFFFF);
        assert_eq!((g[0] >> 16) & 0xFFFF, u64::from(SEL_KERNEL_CODE));
        assert_eq!((g[0] >> 32) & 0x7, 0); // ist
        assert_eq!((g[0] >> 40) & 0xFF, 0x8E); // present, DPL 0, interrupt gate
        assert_eq!((g[0] >> 48) & 0xFFFF, (h >> 16) & 0xFFFF);
        assert_eq!(g[1], h >> 32);
        assert_eq!((idt_gate(h, 1)[0] >> 32) & 0x7, 1);
    }

    /// The IST index of each vector: 1 for #DF, 2 for #DB, 3 for NMI, 4 for #MC, 0 otherwise
    /// (spec 038 R12).
    fn expected_ist(v: usize) -> u64 {
        match v {
            8 => 1,
            1 => 2,
            2 => 3,
            18 => 4,
            _ => 0,
        }
    }

    #[test]
    fn each_ist_vector_has_its_own_stack_index() {
        let idt = idt_entries(|v| 0x1000 + u64::from(v));
        assert_eq!(idt.len(), 32);
        for (v, g) in idt.iter().enumerate() {
            let ist = (g[0] >> 32) & 0x7;
            assert_eq!(ist, expected_ist(v), "vector {v}");
            let h = 0x1000 + v as u64;
            assert_eq!(g[0] & 0xFFFF, h & 0xFFFF);
        }
        // Four distinct non-zero indexes, each on exactly one vector.
        let mut used: std::vec::Vec<u64> = idt
            .iter()
            .map(|g| (g[0] >> 32) & 0x7)
            .filter(|i| *i != 0)
            .collect();
        used.sort_unstable();
        assert_eq!(used, [1, 2, 3, 4]);
    }

    // The trap decision (spec 036 R10, lesson kernel-3).

    mod decision {
        use super::super::*;
        use crate::call::{ARG_BASE, CALL_CHECK, EntryCheck, SENTINEL_BASE};
        use crate::hook::NoHooks;
        use std::string::String;

        fn good_call() -> Aarch64Frame {
            let mut f = Aarch64Frame {
                elr: 0x1000,
                esr: 0x15 << 26,
                source: 8,
                x8: CALL_CHECK,
                ..Aarch64Frame::default()
            };
            f.x0 = ARG_BASE;
            f.x1 = ARG_BASE + 1;
            f.x2 = ARG_BASE + 2;
            f.x3 = ARG_BASE + 3;
            f.x4 = ARG_BASE + 4;
            f.x5 = ARG_BASE + 5;
            let regs = [
                &mut f.x6, &mut f.x7, &mut f.x9, &mut f.x10, &mut f.x11, &mut f.x12, &mut f.x13,
                &mut f.x14, &mut f.x15, &mut f.x16, &mut f.x17, &mut f.x18, &mut f.x19, &mut f.x20,
                &mut f.x21, &mut f.x22, &mut f.x23, &mut f.x24, &mut f.x25, &mut f.x26, &mut f.x27,
                &mut f.x28, &mut f.x29, &mut f.x30,
            ];
            let nums = [
                6, 7, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27,
                28, 29, 30,
            ];
            for (r, n) in regs.into_iter().zip(nums) {
                *r = SENTINEL_BASE + n;
            }
            f
        }

        fn fault() -> Aarch64Frame {
            Aarch64Frame {
                esr: 0x25 << 26,
                source: 4,
                ..Aarch64Frame::default()
            }
        }

        #[test]
        fn call_call_fault_reports_the_fault_in_full() {
            let guard = Guard::new();
            let mut check = EntryCheck::new(0x1000);
            let mut out = String::new();
            let mut c1 = good_call();
            assert_eq!(
                on_trap(&mut c1, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Resume
            );
            let mut c2 = good_call();
            c2.x8 = 0x99;
            assert_eq!(
                on_trap(&mut c2, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Resume
            );
            out.clear();
            let mut f = fault();
            assert_eq!(
                on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Park
            );
            assert!(out.starts_with("trap: aarch64 data abort current"), "{out}");
            assert!(out.ends_with("trap: stopped\n"));
            assert!(!out.contains("nested"));
        }

        fn x86_call(number: u64) -> X86Frame {
            let mut f = X86Frame {
                vector: VECTOR_SYSCALL,
                cs: u64::from(SEL_USER_CODE),
                rax: number,
                rip: 0x1000,
                rflags: crate::call::X86_TEST_FLAGS,
                rdi: ARG_BASE,
                rsi: ARG_BASE + 1,
                rdx: ARG_BASE + 2,
                r10: ARG_BASE + 3,
                r8: ARG_BASE + 4,
                r9: ARG_BASE + 5,
                ..X86Frame::default()
            };
            f.rbx = SENTINEL_BASE + 3;
            f.rbp = SENTINEL_BASE + 5;
            f.r12 = SENTINEL_BASE + 12;
            f.r13 = SENTINEL_BASE + 13;
            f.r14 = SENTINEL_BASE + 14;
            f.r15 = SENTINEL_BASE + 15;
            f
        }

        #[test]
        fn x86_on_trap_maps_resume_and_full() {
            let guard = Guard::new();
            let mut check = EntryCheck::new(0x1000);
            let mut out = String::new();
            let mut f = x86_call(CALL_CHECK);
            let r = on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out);
            assert_eq!(r, Resume::Resume);
            assert_eq!(r as u64, 1);
            let mut f = x86_call(crate::call::CALL_CHECK_SLOW);
            f.error_code = RETURN_PATH_SYSRET; // the stub's trace of the first return
            let r = on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out);
            assert_eq!(r, Resume::ResumeFull);
            assert_eq!(r as u64, 2);
        }

        #[test]
        fn x86_call_call_fault_reports_the_fault_in_full() {
            let guard = Guard::new();
            let mut check = EntryCheck::new(0x1000);
            let mut out = String::new();
            let mut f = x86_call(CALL_CHECK);
            on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out);
            let mut f = x86_call(0x99);
            on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out);
            out.clear();
            let mut f = X86Frame {
                vector: 14,
                cr2: 0x4000,
                cs: 0x23,
                ..X86Frame::default()
            };
            assert_eq!(
                on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Park
            );
            assert!(out.starts_with("trap: x86_64 page fault"), "{out}");
            assert!(out.ends_with("trap: stopped\n"));
            assert!(!out.contains("nested"));
        }

        #[test]
        fn fault_fault_is_nested() {
            let guard = Guard::new();
            let mut check = EntryCheck::new(0x1000);
            let mut out = String::new();
            let mut f = fault();
            assert_eq!(
                on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Park
            );
            out.clear();
            assert_eq!(
                on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Park
            );
            assert_eq!(out, "trap: nested\n");
            out.clear();
            assert_eq!(
                on_trap(&mut f, &guard, &mut NoHooks, &mut check, &mut out),
                Resume::Park
            );
            assert_eq!(out, "");
        }
    }
}
