//! aarch64: option A (core at EL1, guest at EL0, stage-1 tables) or option B (core at EL2, guest
//! at EL1, stage-2 tables), chosen by the `el2` feature; check 1 requires `CurrentEL` to match.
//!
//! The guest is a few instructions in the `.guest` section: call the core (`svc` for A, `hvc` for
//! B), load from an address the core did not map, then loop forever. The core runs the four checks
//! of the chunk's spec from its exception handler. The guest has no stack and uses only x0 to x3.
//!
//! Not set up (the entry code assumes one core, no `-smp`): secondary cores; EL2's own stage 1
//! (option B's core runs with its MMU off, so its accesses are device-type and flat); the
//! guest's stage 1 in B (off); the interrupt controller beyond one PPI (the timer) on GICv3,
//! single core, no priorities or groups beyond group 1; FP/SIMD for the guest (the core gets
//! access: `CPTR_EL2` at EL2, `CPACR_EL1` at EL1); saving more guest registers than x0 to x3; more
//! than one guest; and the core's own exceptions (it keeps DAIF masked). Also not done: `.bss` is
//! never zeroed, so the invalid table entries (including the hole check 3 relies on) depend on
//! QEMU's ELF loader zero-filling it; and no TLB invalidation before stage 1 (A) or stage 2 (B)
//! is enabled.

use crate::Outcome::{Fail, NotRun, Pass};
use crate::{check, finish, halt, put_byte, put_hex, put_str};
use core::arch::{asm, global_asm};
use core::ptr::{addr_of_mut, read_volatile, write_volatile};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

const GUEST: u64 = 0x4040_0000; // the guest's only block (2 MiB)
const HOLE: u64 = 0x4060_0000; // the next block: never mapped for the guest
const MAGIC: u64 = 0x1234;
const GICD: usize = 0x0800_0000;
const GICR_SGI: usize = 0x080a_0000 + 0x1_0000;

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    msr SPSel, #1
    ldr x1, =__stack_top
    mov sp, x1
    bl  entry_rust
1:  wfi
    b   1b

// Each vector slot saves x0 to x3 (the guest's registers), passes its index in x0 and the saved
// frame in x1, and runs `trap`. Index 8 is a synchronous exception from the lower level, 9 an IRQ.
    .macro vec idx
    .balign 0x80
    sub sp, sp, #32
    stp x0, x1, [sp]
    stp x2, x3, [sp, #16]
    mov x0, #\idx
    b   common
    .endm
    .section .text.vectors, "ax"
    .balign 0x800
    .global vectors
vectors:
    .irp i, 0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15
    vec \i
    .endr
common:
    mov x1, sp
    bl  trap
    ldp x0, x1, [sp]
    ldp x2, x3, [sp, #16]
    add sp, sp, #32
    eret

    .section .guest, "ax"
    .global guest_a
    .global guest_b
guest_a:
    mov x0, #0x1234
    svc #0
    b   guest_rest
guest_b:
    mov x0, #0x1234
    hvc #0
guest_rest:
    movz x1, #0x4060, lsl #16
    ldr x2, [x1]
1:  b   1b
"#
);

unsafe extern "C" {
    fn guest_a();
    fn guest_b();
    static vectors: u8;
}

/// Page-sized, page-aligned translation table.
#[repr(C, align(4096))]
struct Table([u64; 512]);
static mut LEVEL1: Table = Table([0; 512]);
static mut LEVEL2: Table = Table([0; 512]);

fn el() -> u64 {
    let v: u64;
    // SAFETY: `CurrentEL` is readable at EL1 and above.
    unsafe { asm!("mrs {}, CurrentEL", out(reg) v, options(nomem, nostack)) }
    v >> 2
}

/// Reads `<name>_el2` when the core is at EL2, else `<name>_el1`.
macro_rules! rd {
    ($n:literal) => {{
        let v: u64;
        // SAFETY: the register exists at the core's level and reading it has no side effect.
        unsafe {
            if el() == 2 {
                asm!(concat!("mrs {}, ", $n, "_el2"), out(reg) v)
            } else {
                asm!(concat!("mrs {}, ", $n, "_el1"), out(reg) v)
            }
        }
        v
    }};
}

/// Writes `<name>_el2` when the core is at EL2, else `<name>_el1`.
macro_rules! wr {
    ($n:literal, $v:expr) => {{
        let v: u64 = $v;
        // SAFETY: the callers write values this spike's setup defines, at the core's level.
        unsafe {
            if el() == 2 {
                asm!(concat!("msr ", $n, "_el2, {}"), in(reg) v)
            } else {
                asm!(concat!("msr ", $n, "_el1, {}"), in(reg) v)
            }
        }
    }};
}

fn isb() {
    // SAFETY: a barrier.
    unsafe { asm!("dsb sy", "isb") }
}

/// The PPI the core's timer raises: the EL2 physical timer (B) or the EL1 physical timer (A).
fn timer_intid() -> u32 {
    if el() == 2 { 26 } else { 30 }
}

/// Enables the timer's PPI on the GICv3 distributor, redistributor and CPU interface.
fn gic_init() {
    let (id, w) = (timer_intid(), |a: usize, v: u32| {
        // SAFETY: GICv3 registers of QEMU's `virt`, mapped (A) or flat (B).
        unsafe { write_volatile(a as *mut u32, v) }
    });
    w(GICD, 0x13); // ARE and the groups' enables; bits a layout lacks are RES0
    w(GICR_SGI - 0x1_0000 + 0x14, 0); // GICR_WAKER: wake the redistributor
    // SAFETY: as above.
    while unsafe { read_volatile((GICR_SGI - 0x1_0000 + 0x14) as *const u32) } & 4 != 0 {}
    w(GICR_SGI + 0x80, !0); // group 1
    w(GICR_SGI + 0x400 + (id as usize / 4) * 4, 0x8080_8080); // priorities
    w(GICR_SGI + 0x100, 1 << id); // enable the timer PPI
    // SAFETY: CPU-interface registers; SRE first, as the ICC registers need it.
    unsafe {
        if el() == 2 {
            asm!("msr ICC_SRE_EL2, {}", in(reg) 0xfu64);
        } else {
            asm!("msr ICC_SRE_EL1, {}", in(reg) 0x7u64);
        }
        asm!("isb", "msr ICC_PMR_EL1, {0}", "msr ICC_IGRPEN1_EL1, {1}", "isb", in(reg) 0xffu64, in(reg) 1u64);
    }
}

/// Fires the timer in 20 ms.
fn arm_timer() {
    let ticks: u64;
    // SAFETY: reads and writes the timer registers of the core's level.
    unsafe {
        asm!("mrs {}, CNTFRQ_EL0", out(reg) ticks);
        if el() == 2 {
            asm!("msr CNTHP_TVAL_EL2, {0}", "msr CNTHP_CTL_EL2, {1}", in(reg) ticks / 50, in(reg) 1u64);
        } else {
            asm!("msr CNTP_TVAL_EL0, {0}", "msr CNTP_CTL_EL0, {1}", in(reg) ticks / 50, in(reg) 1u64);
        }
    }
}

/// Maps the guest's block and enters it. Option B: stage 2 (guest at EL1). Option A: stage 1
/// (core at EL1, guest at EL0). Block 3 is left invalid in both.
fn enter_guest() -> ! {
    // SAFETY: the tables are written once, before translation is enabled, by the only core.
    let (l1, l2) = unsafe { (&mut *addr_of_mut!(LEVEL1), &mut *addr_of_mut!(LEVEL2)) };
    let (entry, spsr);
    if el() == 2 {
        l1.0[1] = l2 as *mut Table as u64 | 3;
        l2.0[2] = GUEST | 0x7fd; // valid block, normal WB, read/write, inner shareable, accessed
        // 39-bit IPA (level 1 start), 40-bit PA, non-cacheable table walks
        // SAFETY: EL2 registers (the core is at EL2); HCR_EL2 bits RW (guest AArch64), IMO (IRQs
        // to EL2), VM (stage 2). The guest's EL1 state: stage 1 off, its timers never used.
        unsafe {
            asm!("msr VTCR_EL2, {}", in(reg) 25u64 | 1 << 6 | 2 << 16 | 1 << 31);
            asm!("msr VTTBR_EL2, {}", in(reg) l1 as *mut Table as u64);
            asm!("msr HCR_EL2, {}", in(reg) 1u64 << 31 | 1 << 4 | 1);
            asm!("msr SCTLR_EL1, {}", in(reg) 0x30d0_0800u64);
        }
        (entry, spsr) = (guest_b as *const () as u64, 0x3c5); // EL1h, DAIF masked: IRQs go to EL2 anyway
    } else {
        l1.0[0] = 0x401 | 3 << 53; // 0 to 1 GiB: device-nGnRnE, core only, no execute (PXN, UXN)
        l1.0[1] = l2 as *mut Table as u64 | 3;
        l2.0[1] = 0x4020_0000 | 0x705 | 1 << 54; // the core: normal WB, EL1 only, not executable at EL0
        l2.0[2] = GUEST | 0x745; // the guest: read/write at EL0 and EL1
        // SAFETY: stage 1 for TTBR0: 39-bit VA, 40-bit PA, non-cacheable walks, TTBR1 off.
        unsafe {
            asm!("msr MAIR_EL1, {}", in(reg) 0xff00u64);
            asm!("msr TCR_EL1, {}", in(reg) 25u64 | 1 << 23 | 2 << 32);
            asm!("msr TTBR0_EL1, {}", in(reg) l1 as *mut Table as u64);
        }
        isb();
        // SAFETY: the core's image and the UART are mapped, so execution continues after `isb`.
        unsafe { asm!("msr SCTLR_EL1, {}", "isb", in(reg) 0x30d0_1805u64) } // M, C, I on
        (entry, spsr) = (guest_a as *const () as u64, 0); // EL0t, DAIF unmasked: PSTATE.I masks an IRQ taken from EL0 to EL1
    }
    wr!("elr", entry);
    wr!("spsr", spsr);
    isb();
    // SAFETY: `eret` enters the guest, set up above; the core runs again only through `vectors`.
    unsafe { asm!("eret", options(noreturn)) }
}

#[unsafe(no_mangle)]
extern "C" fn entry_rust() -> ! {
    let level = el();
    // SAFETY: FP/SIMD access for the core (the target enables neon), vectors, DAIF stays masked.
    unsafe {
        if level == 2 {
            asm!("msr CPTR_EL2, {}", in(reg) 0x33ffu64);
        } else {
            asm!("msr CPACR_EL1, {}", in(reg) 3u64 << 20);
        }
    }
    wr!("vbar", core::ptr::addr_of!(vectors) as u64);
    isb();
    put_str(if cfg!(feature = "el2") { "mode: option B, core at EL" } else { "mode: option A, core at EL" });
    put_byte(b'0' + level as u8);
    put_str("\n");
    let want = if cfg!(feature = "el2") { 2 } else { 1 };
    if level != want {
        check(1, "core mode", Fail("CurrentEL differs from the option this run is named for"));
        finish();
    }
    check(1, "core mode", Pass);
    gic_init();
    enter_guest()
}

static STEP: AtomicU64 = AtomicU64::new(0);

/// Ends the run when a check cannot go on: later checks are marked not run.
fn stop(from: u8, why: &str) -> ! {
    (from..=4).for_each(|n| check(n, ["", "", "guest calls core", "fault on unmapped memory", "timer preempts guest"][n as usize], NotRun(why)));
    finish()
}

#[unsafe(no_mangle)]
extern "C" fn trap(idx: u64, frame: &mut [u64; 4]) {
    let (esr, elr, b) = (rd!("esr"), rd!("elr"), el() == 2);
    let ec = esr >> 26;
    put_str("  trap idx=");
    put_hex(idx);
    put_str(" esr=");
    put_hex(esr);
    put_str(" elr=");
    put_hex(elr);
    put_str("\n");
    match (idx, STEP.load(Relaxed)) {
        (8, 0) => {
            // The guest's call: HVC (EC 0x16) from EL1, or SVC (0x15) from EL0.
            let from_level = rd!("spsr") & 0xf; // 0 is EL0t, 5 is EL1h
            if ec == if b { 0x16 } else { 0x15 } && frame[0] == MAGIC && from_level == if b { 5 } else { 0 } {
                check(2, "guest calls core", Pass);
            } else {
                check(2, "guest calls core", Fail("wrong exception class, x0 or origin"));
                stop(3, "the guest's call failed");
            }
            STEP.store(1, Relaxed);
        }
        (8, 1) => {
            // The load from HOLE: a data abort from the lower level (EC 0x24), translation fault.
            let far = rd!("far");
            put_str("  fault far=");
            put_hex(far);
            put_str(" dfsc=");
            put_hex(esr & 0x3f);
            if b {
                let hpfar: u64;
                // SAFETY: `HPFAR_EL2` is readable at EL2 and holds the faulting IPA.
                unsafe { asm!("mrs {}, HPFAR_EL2", out(reg) hpfar) }
                put_str(" hpfar=");
                put_hex(hpfar);
            }
            put_str("\n");
            if ec == 0x24 && esr & 0x3c == 0x04 && far == HOLE {
                check(3, "fault on unmapped memory", Pass);
            } else {
                check(3, "fault on unmapped memory", Fail("not a translation fault at the hole"));
                stop(4, "the fault check failed");
            }
            wr!("elr", elr + 4); // skip the load
            STEP.store(2, Relaxed);
            arm_timer();
        }
        (9, 2) => {
            let id: u64;
            // SAFETY: acknowledges the interrupt at the CPU interface.
            unsafe { asm!("mrs {}, ICC_IAR1_EL1", out(reg) id) }
            put_str("  irq intid=");
            put_hex(id);
            put_str("\n");
            if id == u64::from(timer_intid()) && (GUEST..GUEST + 0x20_0000).contains(&elr) {
                check(4, "timer preempts guest", Pass);
            } else {
                check(4, "timer preempts guest", Fail("wrong interrupt or not taken in the guest"));
            }
            finish()
        }
        _ => {
            put_str("UNEXPECTED exception\n");
            halt()
        }
    }
}
