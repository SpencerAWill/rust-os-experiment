//! riscv64 under OpenSBI: option A (core in S-mode, guest in U-mode, Sv39 tables) or option B (core
//! in HS-mode, guest in VS-mode behind Sv39x4 G-stage tables), chosen by the `hext` feature.
//!
//! The guest is a few instructions in the `.guest` section: `ecall` to the core, load from an
//! address the core did not map, then loop. The core runs the four checks of the chunk's spec
//! from its trap handler, and arms the timer with the SBI TIME call (OpenSBI turns it into Sstc
//! or the machine timer; the spike does not look which).
//!
//! Not set up (one hart, no `-smp`; under OpenSBI only the boot hart enters, and its id need not
//! be 0): other harts; the guest's own stage 1 in B (`vsatp` is 0) and any HS stage 1 (`satp` is 0
//! in B); `hgatp`'s VMID and TLB maintenance beyond one `hfence.gvma`; `hedeleg`/`hideleg` beyond
//! writing 0 (nothing goes to the guest); `sstatus.FS` is set to Initial for the core and the
//! guest's FP state is not saved; saving more guest registers than a0 to a3 (the trap code uses
//! its own stack and clobbers every other register, which the guest does not use); more than one
//! guest; the core's own traps (`sie` is left to the timer bit only); the M-mode path (#4); zeroing
//! `.bss` (the invalid table entries, including the hole check 3 relies on, depend on QEMU's ELF
//! loader zero-filling it).

use crate::Outcome::{Fail, NotRun, Pass};
use crate::{check, finish, halt, put_hex, put_str};
use core::arch::{asm, global_asm};
use core::ptr::addr_of_mut;
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

const GUEST: u64 = 0x8040_0000; // the guest's only block (2 MiB)
const HOLE: u64 = 0x8060_0000; // the next block: never mapped for the guest
const MAGIC: u64 = 0x1234;
const HEXT: bool = cfg!(feature = "hext");

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    la   sp, __stack_top
    call entry_rust
1:  wfi
    j    1b

// The trap handler saves a0 to a3 (the guest's registers), runs `trap` with the frame in a0, and
// returns with `sret`. It sets its own stack, so the guest's sp is lost; the guest has none.
    .balign 4
    .global trap_entry
trap_entry:
    la   sp, __stack_top
    addi sp, sp, -32
    sd   a0, 0(sp)
    sd   a1, 8(sp)
    sd   a2, 16(sp)
    sd   a3, 24(sp)
    mv   a0, sp
    call trap
    ld   a0, 0(sp)
    ld   a1, 8(sp)
    ld   a2, 16(sp)
    ld   a3, 24(sp)
    sret

// Reads hstatus (CSR 0x600): 1 if it can be read (HS-mode), 0 if that traps (plain S-mode). It
// swaps stvec for its own vector and restores it.
    .global probe_h
probe_h:
    la   t0, 2f
    csrrw t2, stvec, t0
    li   a0, 1
    .option push
    .option norvc
    csrr t1, 0x600
    .option pop
    csrw stvec, t2
    ret
    .balign 4
2:  li   a0, 0
    csrr t0, sepc
    addi t0, t0, 4
    csrw sepc, t0
    sret

    .section .guest, "ax"
    .option norvc
    .global guest
guest:
    li   a0, 0x1234
    ecall
    li   a1, 0x80600000
    lw   a2, 0(a1)
1:  j    1b
"#
);

unsafe extern "C" {
    fn guest();
    fn trap_entry();
    fn probe_h() -> u64;
}

/// Page-sized, page-aligned table. The G-stage root of Sv39x4 is four pages (2048 entries).
#[repr(C, align(16384))]
struct Table([u64; 2048]);
static mut ROOT: Table = Table([0; 2048]);
static mut LEVEL1: Table = Table([0; 2048]);

macro_rules! csrr {
    ($n:literal) => {{
        let v: u64;
        // SAFETY: the callers read CSRs that exist at the core's level; none has a side effect.
        unsafe { asm!(concat!("csrr {}, ", $n), out(reg) v) }
        v
    }};
}

macro_rules! csrw {
    ($n:literal, $v:expr) => {
        {
            let v = $v as u64;
            // SAFETY: the callers write values this spike's setup defines, at the core's level.
            unsafe { asm!(concat!("csrw ", $n, ", {}"), in(reg) v) }
        }
    };
}

/// A Sv39 or Sv39x4 leaf (or, with flags 1, a pointer) to `pa`: V R W X U A D.
const fn pte(pa: u64, flags: u64) -> u64 {
    pa >> 2 | flags
}

/// Arms the timer 20 ms ahead (the timebase is 10 MHz) with SBI TIME (EID 0x54494D45).
fn arm_timer() {
    let when = csrr!("time") + 200_000;
    // SAFETY: an SBI call; OpenSBI keeps what it does not return in.
    unsafe { asm!("ecall", inlateout("a0") when => _, inlateout("a1") 0 => _, in("a6") 0, in("a7") 0x5449_4D45u64) }
    csrw!("sie", 1u64 << 5); // STIE: the supervisor timer interrupt
}

/// Maps the guest's block and enters it. Option B: G-stage (guest in VS-mode, identity from guest
/// physical to host). Option A: Sv39 (core in S-mode, guest in U-mode). Block 3 is left invalid.
fn enter_guest() -> ! {
    // SAFETY: the tables are written once, before translation is enabled, by the only hart.
    let (root, l1) = unsafe { (&mut *addr_of_mut!(ROOT), &mut *addr_of_mut!(LEVEL1)) };
    let (root_pa, l1_pa) = (root as *mut Table as u64, l1 as *mut Table as u64);
    if HEXT {
        root.0[2] = pte(l1_pa, 1); // GPA 0x8000_0000 to 0xc000_0000
        l1.0[2] = pte(GUEST, 0xdf); // V R W X U A D: G-stage leaves need U
        csrw!("0x602", 0u64); // hedeleg: no exception goes to the guest
        csrw!("0x603", 0u64); // hideleg: no interrupt either
        csrw!("0x280", 0u64); // vsatp: guest stage 1 off
        csrw!("0x680", 8u64 << 60 | root_pa >> 12); // hgatp: Sv39x4, VMID 0
        // SAFETY: `hfence.gvma zero, zero`, spelled as a word so no `h` target feature is needed.
        unsafe { asm!(".word 0x62000073") }
        csrw!("0x600", csrr!("0x600") | 1 << 7); // hstatus.SPV: `sret` enters virtualized
        csrw!("sstatus", csrr!("sstatus") | 1 << 8); // SPP: VS-mode is supervisor level
    } else {
        root.0[0] = pte(0, 0xc7); // 0 to 1 GiB: V R W A D, device space, core only
        root.0[2] = pte(l1_pa, 1);
        l1.0[1] = pte(0x8020_0000, 0xcf); // the core: V R W X A D, no U
        l1.0[2] = pte(GUEST, 0xdf); // the guest: the same with U
        csrw!("satp", 8u64 << 60 | root_pa >> 12); // Sv39; identity-mapped, so execution continues
        // SAFETY: flushes the translation cache.
        unsafe { asm!("sfence.vma") }
        csrw!("sstatus", csrr!("sstatus") & !(1 << 8)); // SPP clear: `sret` enters U-mode
    }
    csrw!("sepc", guest as *const () as u64);
    // SAFETY: `sret` enters the guest, set up above; the core runs again only through `trap_entry`.
    unsafe { asm!("sret", options(noreturn)) }
}

#[unsafe(no_mangle)]
extern "C" fn entry_rust() -> ! {
    csrw!("stvec", trap_entry as *const () as u64);
    csrw!("sstatus", csrr!("sstatus") | 1 << 13); // FS: Initial, the compiler may emit FP code
    // SAFETY: `probe_h` restores the `stvec` it borrows and resumes after the read it tries.
    let hs = unsafe { probe_h() } == 1;
    put_str(if HEXT { "mode: option B, core in " } else { "mode: option A, core in " });
    put_str(if hs { "HS-mode (hstatus readable)\n" } else { "S-mode (hstatus traps)\n" });
    if hs == HEXT {
        check(1, "core mode", Pass);
    } else {
        check(1, "core mode", Fail("the mode does not match the option"));
        finish();
    }
    enter_guest()
}

static STEP: AtomicU64 = AtomicU64::new(0);

/// Ends the run when a check cannot go on: later checks are marked not run.
fn stop(from: u8, why: &str) -> ! {
    (from..=4).for_each(|n| check(n, ["", "", "guest calls core", "fault on unmapped memory", "timer preempts guest"][n as usize], NotRun(why)));
    finish()
}

#[unsafe(no_mangle)]
extern "C" fn trap(frame: &mut [u64; 4]) {
    let (scause, sepc) = (csrr!("scause"), csrr!("sepc"));
    put_str("  trap scause=");
    put_hex(scause);
    put_str(" sepc=");
    put_hex(sepc);
    put_str("\n");
    // Where the trap came from: hstatus.SPV (B, from a virtualized hart) or sstatus.SPP (A, from U).
    let from_guest = if HEXT { csrr!("0x600") >> 7 & 1 == 1 } else { csrr!("sstatus") >> 8 & 1 == 0 };
    match STEP.load(Relaxed) {
        0 if scause >> 63 == 0 => {
            // The guest's call: ecall from VS-mode (10), or from U-mode (8).
            if scause == if HEXT { 10 } else { 8 } && frame[0] == MAGIC && from_guest {
                check(2, "guest calls core", Pass);
            } else {
                check(2, "guest calls core", Fail("wrong cause, a0 or origin"));
                stop(3, "the guest's call failed");
            }
            csrw!("sepc", sepc + 4); // past the ecall
            STEP.store(1, Relaxed);
        }
        1 if scause >> 63 == 0 => {
            // The load from HOLE: a guest-page fault (21, or 23 for a store) in B, a load page
            // fault (13) in A. B's htval holds the faulting guest physical address shifted by 2.
            let stval = csrr!("stval");
            put_str("  fault stval=");
            put_hex(stval);
            let at_hole = if HEXT {
                let htval = csrr!("0x643");
                put_str(" htval=");
                put_hex(htval);
                matches!(scause, 21 | 23) && htval << 2 == HOLE
            } else {
                scause == 13
            };
            put_str("\n");
            if at_hole && stval == HOLE && from_guest {
                check(3, "fault on unmapped memory", Pass);
            } else {
                check(3, "fault on unmapped memory", Fail("not a fault at the hole"));
                stop(4, "the fault check failed");
            }
            csrw!("sepc", sepc + 4); // skip the load
            STEP.store(2, Relaxed);
            arm_timer();
        }
        2 if scause == 1 << 63 | 5 => {
            // The supervisor timer interrupt, taken while the guest ran its loop.
            if (GUEST..GUEST + 0x20_0000).contains(&sepc) && from_guest {
                check(4, "timer preempts guest", Pass);
            } else {
                check(4, "timer preempts guest", Fail("not taken in the guest"));
            }
            finish()
        }
        _ => {
            put_str("UNEXPECTED exception\n");
            halt()
        }
    }
}
