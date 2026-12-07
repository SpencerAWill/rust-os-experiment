//! aarch64 entered at EL2 (feature `el2`, the boot path of boards that start at EL2, ADR 0004
//! decision 5): configure `HCR_EL2` and `CNTHCTL_EL2`, `eret` to EL1, leave an EL2 stub.
//! Check 1a: EL1 calls `hvc`, the stub sees EC 0x16 and x0. Check 1b: EL1 takes its physical
//! timer interrupt (needs `CNTHCTL_EL2`, `HCR_EL2.IMO` = 0 and `ICC_SRE_EL2`; GICv3, pinned with
//! `gic-version=3` and checked through `GICD_PIDR2`).
//!
//! Not set up: secondary cores (the entry code assumes one core); MMU and caches (EL2 and EL1
//! run with them off); `VPIDR_EL2` and `VMPIDR_EL2` (EL1 reads of `MIDR_EL1` and `MPIDR_EL1`
//! return their UNKNOWN reset values); `CPTR_EL2` and `CPACR_EL1` are written late, after Rust
//! code has already run at EL2 (`put_str`, `put_hex`, the GICD reads), so FP/SIMD could trap
//! before then. The spike works only because neither the debug nor the release build emits
//! FP/SIMD before the write (disassembly check at 27c6696, in the chunk's log). Code copied
//! from it must write `CPTR_EL2` in the assembly entry, before the first Rust function.
//!
//! Also not set up: the EL2 vector table has only the lower-EL sync slot; the EL1 table only
//! the IRQ slot (other exceptions hang); `.bss` is not zeroed (QEMU's loader zero-fills it, the
//! stub's statics depend on it); the GIC: one redistributor (core 0's), group 1 only, no
//! priorities beyond `ICC_PMR_EL1` = 0xff, no end of interrupt, no ITS/LPIs/GICv2 compatibility;
//! no stage-2 translation; no virtual timer or `CNTVOFF_EL2`.

use crate::{halt, put_hex, put_str};
use core::arch::{asm, global_asm};
use core::ptr::{read_volatile, write_volatile};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

const GICD: usize = 0x0800_0000;
const GICR: usize = 0x080a_0000; // redistributor of core 0
const SGI: usize = GICR + 0x1_0000; // its SGI and PPI frame
const GICD_CTLR_ARE: u32 = 1 << 4; // affinity routing (non-secure view)
const GICD_CTLR_ENABLE_GRP1: u32 = 1 << 1;
const TIMER_PPI: u32 = 30; // the EL1 physical timer

/// Written by the EL2 stub: the exception class and x0 of the last `hvc`.
#[unsafe(no_mangle)]
static HVC_EC: AtomicU64 = AtomicU64::new(0);
#[unsafe(no_mangle)]
static HVC_X0: AtomicU64 = AtomicU64::new(0);

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    ldr x1, =__stack_top
    mov sp, x1
    bl  entry_rust
1:  wfi
    b   1b

// EL2 stub: an `hvc` from EL1 records its class and x0, then returns; anything else is reported.
    .section .text.vectors, "ax"
    .balign 0x800
el2_vectors:
    .space 0x400
    .balign 0x80
    mrs x9, esr_el2
    lsr x9, x9, #26
    cmp x9, #0x16
    b.ne 1f
    ldr x10, =HVC_EC
    str x9, [x10]
    ldr x10, =HVC_X0
    str x0, [x10]
    eret
1:  mrs x0, esr_el2
    bl  unexpected

    .balign 0x800
el1_vectors:
    .space 0x280
    b   irq_el1
"#
);

unsafe extern "C" {
    static el2_vectors: u8;
    static el1_vectors: u8;
}

fn el() -> u64 {
    let v: u64;
    // SAFETY: `CurrentEL` is readable at EL1 and above.
    unsafe { asm!("mrs {}, CurrentEL", out(reg) v, options(nomem, nostack)) }
    v >> 2
}

/// Prints an exception level (0 to 3) and a newline.
fn put_level(level: u64) {
    crate::put_byte(b'0' + (level & 3) as u8);
    put_str("\n");
}

#[unsafe(no_mangle)]
extern "C" fn unexpected(esr: u64) -> ! {
    put_str("UNEXPECTED exception at EL2, esr=");
    put_hex(esr);
    put_str("\n");
    halt()
}

#[unsafe(no_mangle)]
extern "C" fn entry_rust() -> ! {
    let level = el();
    put_str("CurrentEL = EL");
    put_level(level);
    if !cfg!(feature = "el2") || level != 2 {
        put_str("CHECK 1a FAIL: not entered at EL2 (or built without feature el2)\n");
        halt()
    }
    // Before the first ICC_* access, which is undefined on a GICv2 machine. GICD_PIDR2 sits at
    // 0xfe8 in a GICv2 distributor (4 KiB, a read past it faults) and at 0xffe8 in a GICv3's;
    // ArchRev is bits 7:4.
    // SAFETY: read-only ID registers of the distributor of `virt`, MMU off, flat.
    let rev_v2 = (unsafe { read_volatile((GICD + 0xfe8) as *const u32) } >> 4) & 0xf;
    let rev = if rev_v2 == 2 {
        2
    } else {
        // SAFETY: as above; the distributor is not GICv2, so it is the 64 KiB GICv3 one.
        (unsafe { read_volatile((GICD + 0xffe8) as *const u32) } >> 4) & 0xf
    };
    if rev != 3 {
        put_str("CHECK 1b FAIL: the GIC is not v3, ArchRev = ");
        put_hex(u64::from(rev));
        put_str("\n");
        halt()
    }
    put_str("GIC = v3 (GICD_PIDR2.ArchRev = 3)\n");
    // SAFETY: EL2 setup, one core, DAIF stays masked until EL1 unmasks IRQs. CPTR_EL2: no FP
    // trap (written late, see the header); HCR_EL2.RW: EL1 is AArch64, IMO clear: IRQs go to EL1; ICC_SRE_EL2: system register
    // interface on, and EL1 may enable its own; CNTHCTL_EL2: EL1 may use
    // the physical counter and timer; SPSR_EL2: EL1h with DAIF masked; the EL1 stack sits
    // below EL2's.
    unsafe {
        asm!("msr CPTR_EL2, {}", in(reg) 0x33ffu64);
        asm!("msr HCR_EL2, {}", in(reg) 1u64 << 31);
        asm!("msr S3_4_C12_C9_5, {}", "isb", in(reg) 0x9u64); // ICC_SRE_EL2: SRE, Enable (EL1 access)
        asm!("msr CNTHCTL_EL2, {}", in(reg) 3u64);
        asm!("msr SCTLR_EL1, {}", in(reg) 0x30d0_0800u64);
        asm!("msr CPACR_EL1, {}", in(reg) 3u64 << 20);
        asm!("msr VBAR_EL2, {}", in(reg) core::ptr::addr_of!(el2_vectors) as u64);
        asm!("msr VBAR_EL1, {}", in(reg) core::ptr::addr_of!(el1_vectors) as u64);
        asm!("msr SPSR_EL2, {}", in(reg) 0x3c5u64);
        asm!("msr ELR_EL2, {}", in(reg) el1_main as *const () as u64);
        asm!("mov {0}, sp", "sub {0}, {0}, #0x2000", "msr SP_EL1, {0}", out(reg) _);
        asm!("isb", "eret", options(noreturn));
    }
}

fn el1_main() -> ! {
    put_str("now at EL");
    put_level(el());
    // SAFETY: `hvc` enters the EL2 stub, which returns here; the stub overwrites x9 and x10 (and
    // reads x0), so they are declared clobbered.
    unsafe { asm!("mov x0, #0x42", "hvc #0", out("x0") _, out("x9") _, out("x10") _) }
    let (ec, x0) = (HVC_EC.load(Relaxed), HVC_X0.load(Relaxed));
    if ec != 0x16 || x0 != 0x42 {
        put_str("CHECK 1a FAIL\n");
        halt()
    }
    put_str("CHECK 1a ok: the EL2 stub took an hvc from EL1\n");
    // SAFETY: GICv3 of `virt` (MMU off, flat): the distributor, this core's redistributor (the
    // first, at 0x080a0000, its SGI/PPI frame 64 KiB above it) and the CPU interface registers
    // (ICC_*_EL1, enabled for EL1 by ICC_SRE_EL2 in the entry code); EL1 timer registers (allowed
    // by CNTHCTL_EL2), then IRQs unmasked; the timer fires in about 20 ms.
    unsafe {
        write_volatile(GICD as *mut u32, GICD_CTLR_ARE | GICD_CTLR_ENABLE_GRP1);
        let waker = read_volatile((GICR + 0x14) as *const u32);
        write_volatile((GICR + 0x14) as *mut u32, waker & !2); // ProcessorSleep = 0
        while read_volatile((GICR + 0x14) as *const u32) & 4 != 0 {} // ChildrenAsleep
        write_volatile((SGI + 0x80) as *mut u32, 1 << TIMER_PPI); // IGROUPR0: group 1
        write_volatile((SGI + 0x100) as *mut u32, 1 << TIMER_PPI); // ISENABLER0
        asm!("msr S3_0_C12_C12_5, {}", "isb", in(reg) 1u64); // ICC_SRE_EL1: SRE
        asm!("msr S3_0_C4_C6_0, {}", in(reg) 0xffu64); // ICC_PMR_EL1
        asm!("msr S3_0_C12_C12_7, {}", "isb", in(reg) 1u64); // ICC_IGRPEN1_EL1
        let ticks: u64;
        asm!("mrs {}, CNTFRQ_EL0", out(reg) ticks);
        asm!("msr CNTP_TVAL_EL0, {0}", "msr CNTP_CTL_EL0, {1}", "msr daifclr, #2", in(reg) ticks / 50, in(reg) 1u64);
        // Wait 200 ms of the counter (ten times the timer's delay), not a count of `nop`s: on
        // HVF a release build ran 50 million of them in less than 20 ms.
        let start: u64;
        asm!("mrs {}, CNTPCT_EL0", out(reg) start);
        loop {
            let now: u64;
            asm!("mrs {}, CNTPCT_EL0", out(reg) now);
            if now.wrapping_sub(start) > ticks / 5 {
                break;
            }
        }
        let ctl: u64;
        asm!("mrs {}, CNTP_CTL_EL0", out(reg) ctl);
        put_str("CHECK 1b FAIL: no interrupt; CNTP_CTL_EL0 = ");
        put_hex(ctl); // bit 2 (ISTATUS) set: the timer fired, the PPI did not arrive
        put_str("\n");
    }
    halt()
}

#[unsafe(no_mangle)]
extern "C" fn irq_el1() -> ! {
    let iar: u64;
    // SAFETY: ICC_IAR1_EL1 acknowledges the group 1 interrupt (no end of interrupt follows: the
    // run halts).
    unsafe { asm!("mrs {}, S3_0_C12_C12_0", out(reg) iar, options(nomem, nostack)) }
    let id = (iar & 0xffffff) as u32;
    if id == TIMER_PPI && el() == 1 {
        put_str("CHECK 1b ok: EL1 took its physical timer interrupt\nSPIKE DONE\n");
    } else {
        put_str("CHECK 1b FAIL: wrong interrupt\n");
    }
    halt()
}
