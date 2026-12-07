//! riscv64 under OpenSBI (`-bios default`), entered in S-mode with a0 = hart id, a1 = the
//! devicetree. Check 2: SBI `sbi_probe_extension` finds `TIME`, an SBI timer interrupt arrives
//! (2a, 2b), and with feature `sstc` a `stimecmp` timer interrupt too (2c). Each timer check clears
//! any earlier deadline, requires `sip.STIP` clear, and requires the trap at or after the deadline. Check 3 (feature
//! `smp`): SBI `HSM` starts the other hart, SBI `IPI` interrupts it, and it reports that.
//!
//! Not set up: `sstatus.FS` is turned on at both entries, nothing else for FP; no MMU (satp 0),
//! no PLIC or AIA, no SSWI/ACLINT path; the H extension is off in every run; only harts 0 and
//! 1 (`-smp 2`), the other hart's id is assumed to be `1 - boot hart`; a single trap vector
//! that records `scause` and masks interrupts (an exception skips 4 bytes, it is not
//! diagnosed); `.bss` is not zeroed (QEMU's loader zero-fills it); no stack guard; `sscratch`
//! and `stvec` are taken over and not restored.

use crate::{halt, put_hex, put_str};
use core::arch::{asm, global_asm};
use core::sync::atomic::{AtomicU64, Ordering::Relaxed};

const INTERRUPT: u64 = 1 << 63;
const TIME_EID: u64 = 0x5449_4d45;
/// How long to wait for a trap or a flag, in `time` ticks (10 MHz under QEMU `virt`: 0.5 s).
const WAIT_TICKS: u64 = 5_000_000;

/// Per hart (0 for the boot hart, 1 for the other): `scause` of the last trap, and a save slot
/// for the trap vector's `t1`.
static SLOTS: [AtomicU64; 4] = [const { AtomicU64::new(0) }; 4];
/// Set by the second hart: it is up (`UP`), and it took the IPI (`GOT`).
static UP: AtomicU64 = AtomicU64::new(0);
static GOT: AtomicU64 = AtomicU64::new(0);

global_asm!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    la   sp, __stack_top
    li   t0, 0x6000          // sstatus.FS: the compiler may use FP
    csrs sstatus, t0
    call entry_rust
1:  wfi
    j    1b

// Entered by SBI HSM `hart_start`: a0 = hart id, a1 = the stack top given as the opaque value.
    .global secondary
secondary:
    mv   sp, a1
    li   t0, 0x6000
    csrs sstatus, t0
    call secondary_rust
1:  wfi
    j    1b

// Trap vector. sscratch holds this hart's slot address (slot 0 = scause, slot 1 = saved t1).
// An interrupt is recorded and masked; an exception is recorded and its instruction skipped.
    .balign 4
    .global trap
trap:
    csrrw t0, sscratch, t0
    sd   t1, 8(t0)
    csrr t1, scause
    sd   t1, 0(t0)
    bltz t1, 2f
    csrr t1, sepc
    addi t1, t1, 4
    csrw sepc, t1
    j    3f
2:  csrw sie, zero
    csrci sip, 2
3:  ld   t1, 8(t0)
    csrrw t0, sscratch, t0
    sret
"#
);

unsafe extern "C" {
    fn secondary();
}

/// Returns (error, value) of an SBI call.
fn sbi(eid: u64, fid: u64, a0: u64, a1: u64, a2: u64) -> (u64, u64) {
    let (err, val);
    // SAFETY: `ecall` from S-mode enters the firmware, which follows the SBI calling convention
    // and clobbers nothing else.
    unsafe {
        asm!("ecall", inlateout("a0") a0 => err, inlateout("a1") a1 => val,
             in("a2") a2, in("a6") fid, in("a7") eid, options(nostack));
    }
    (err, val)
}

fn time() -> u64 {
    let t;
    // SAFETY: `time` is readable in S-mode once OpenSBI enables it (`mcounteren.TM`).
    unsafe { asm!("csrr {}, time", out(reg) t, options(nomem, nostack)) }
    t
}

/// Points `stvec` and `sscratch` at the trap vector and this hart's slots, unmasks the interrupt
/// `sie_bit` and waits (bounded) for a trap; returns the recorded `scause`, 0 on timeout.
fn take_interrupt(hart_slot: usize, sie_bit: u64, arm: impl FnOnce()) -> u64 {
    let slot = &SLOTS[hart_slot * 2];
    slot.store(0, Relaxed);
    // SAFETY: the trap vector keeps the contract in the assembly above; interrupts stay masked
    // until `sie` and `sstatus.SIE` are set here, and the vector masks them again.
    unsafe {
        asm!("csrw sscratch, {s}", "la {t}, trap", "csrw stvec, {t}", "csrs sie, {b}",
             "csrsi sstatus, 2", s = in(reg) slot, t = out(reg) _, b = in(reg) sie_bit);
    }
    arm();
    let end = time() + WAIT_TICKS;
    while slot.load(Relaxed) == 0 && time() < end {}
    slot.load(Relaxed)
}

/// One timer check (`what` names it): clears any deadline left from before (SBI `set_timer` of
/// the largest value, which also drops `sip.STIP`), fails if `STIP` is still set, then arms the
/// timer with `arm` (it returns the deadline it set), and requires the supervisor timer
/// interrupt, taken at or after that deadline.
fn timer_check(what: &str, arm: impl FnOnce() -> u64) {
    sbi(TIME_EID, 0, u64::MAX, 0, 0);
    let sip: u64;
    // SAFETY: `sip` is readable in S-mode.
    unsafe { asm!("csrr {}, sip", out(reg) sip, options(nomem, nostack)) }
    if sip & (1 << 5) != 0 {
        fail_with(what, "sip.STIP still set before arming");
    }
    let mut deadline = 0;
    let cause = take_interrupt(0, 1 << 5, || deadline = arm());
    let at = time();
    if cause != INTERRUPT | 5 {
        fail_with(what, "no timer interrupt");
    }
    if at < deadline {
        fail_with(what, "interrupt before the armed deadline");
    }
}

fn fail(what: &str) -> ! {
    put_str("CHECK ");
    put_str(what);
    put_str(" FAIL\n");
    halt()
}

fn fail_with(what: &str, why: &str) -> ! {
    put_str("CHECK ");
    put_str(what);
    put_str(" FAIL: ");
    put_str(why);
    put_str("\n");
    halt()
}

/// The devicetree blob the firmware passed in a1, as bytes (its size is at offset 4).
fn dtb_blob(dtb: u64) -> &'static [u8] {
    // SAFETY: the firmware passes a valid devicetree blob in a1 that stays in place.
    unsafe {
        let size = u32::from_be(core::ptr::read((dtb + 4) as *const u32));
        core::slice::from_raw_parts(dtb as *const u8, size as usize)
    }
}

/// Whether the realised devicetree lists `sstc` in a `riscv,isa` string (the first hart's:
/// the string is `rv64..._sstc_...`, so the name sits between `_` and `_` or the end).
fn dtb_has_sstc(dtb: u64) -> bool {
    let blob = dtb_blob(dtb);
    blob.windows(6)
        .any(|w| w[0] == b'_' && &w[1..5] == b"sstc" && (w[5] == b'_' || w[5] == 0))
}

/// Whether a `riscv,isa` string in the devicetree has the H extension: the base part of the
/// string (`rv64` up to the first `_` or the end) contains `h`, as in `rv64imafdch_zicsr_...`.
fn dtb_has_h(dtb: u64) -> bool {
    let blob = dtb_blob(dtb);
    let mut i = 0;
    while i + 4 <= blob.len() {
        if &blob[i..i + 4] == b"rv64" {
            let mut j = i + 4;
            while j < blob.len() && blob[j] != b'_' && blob[j] != 0 {
                if blob[j] == b'h' {
                    return true;
                }
                j += 1;
            }
        }
        i += 1;
    }
    false
}

#[unsafe(no_mangle)]
extern "C" fn entry_rust(hart: u64, dtb: u64) -> ! {
    put_str("hart id = ");
    put_hex(hart);
    if dtb_has_h(dtb) {
        put_str("\nH extension in the devicetree: yes\n");
        fail("2 (the devicetree's riscv,isa has the H extension)");
    }
    let sstc = dtb_has_sstc(dtb);
    put_str(if sstc {
        "\nsstc in the devicetree: yes\n"
    } else {
        "\nsstc in the devicetree: no\n"
    });
    if sstc != cfg!(feature = "sstc") {
        fail("2 (the devicetree's sstc differs from the run's feature)");
    }
    let (err, probe) = sbi(0x10, 3, TIME_EID, 0, 0);
    if err != 0 || probe == 0 {
        fail("2a");
    }
    put_str("CHECK 2a ok: sbi_probe_extension finds TIME\n");
    timer_check("2b (SBI set_timer)", || {
        let deadline = time() + 200_000;
        sbi(TIME_EID, 0, deadline, 0, 0);
        deadline
    });
    put_str("CHECK 2b ok: SBI TIME set_timer, supervisor timer interrupt\n");
    if cfg!(feature = "sstc") {
        timer_check("2c (stimecmp)", || {
            let deadline = time() + 200_000;
            // SAFETY: 0x14d is `stimecmp`; OpenSBI enables Sstc when the devicetree lists it.
            unsafe { asm!("csrw 0x14d, {}", in(reg) deadline) }
            deadline
        });
        put_str("CHECK 2c ok: stimecmp written directly, supervisor timer interrupt\n");
    }
    if cfg!(feature = "smp") {
        check_smp(hart);
    }
    put_str("SPIKE DONE\n");
    halt()
}

fn check_smp(hart: u64) {
    let other = 1 - hart.min(1);
    let (err, _) = sbi(
        0x48_534d,
        0,
        other,
        secondary as *const () as u64,
        stack2_top(),
    );
    if err != 0 {
        fail("3: HSM hart_start refused");
    }
    wait_for(&UP, "3: the second hart did not start");
    let (err, _) = sbi(0x73_5049, 0, 1 << other, 0, 0); // IPI: hart mask, mask base 0
    if err != 0 {
        fail("3: IPI send refused");
    }
    wait_for(&GOT, "3: the second hart took no IPI");
    put_str("CHECK 3 ok: HSM started hart ");
    put_hex(other);
    put_str(", it took an SBI IPI\n");
}

fn stack2_top() -> u64 {
    unsafe extern "C" {
        static __stack2_top: u8;
    }
    core::ptr::addr_of!(__stack2_top) as u64
}

fn wait_for(flag: &AtomicU64, what: &str) {
    let end = time() + WAIT_TICKS;
    while time() < end {
        if flag.load(Relaxed) != 0 {
            return;
        }
    }
    fail(what)
}

#[unsafe(no_mangle)]
extern "C" fn secondary_rust(hart: u64) -> ! {
    UP.store(1, Relaxed);
    if take_interrupt(1, 1 << 1, || ()) == INTERRUPT | 1 {
        put_str("hart ");
        put_hex(hart);
        put_str(" took the IPI (scause supervisor software interrupt)\n");
        GOT.store(1, Relaxed);
    }
    halt()
}
