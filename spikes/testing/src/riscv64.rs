//! riscv64 entry and exit. Feature `finisher` (run with `-bios none`, entered in M-mode): write
//! the `virt` test finisher at 0x10_0000, 0x5555 for pass, `(code << 16) | 0x3333` for fail.
//! Feature `srst` (run with `-bios default`, entered in S-mode behind OpenSBI): SBI System Reset
//! (EID 0x53525354), type 0 (shutdown), reason 0 (none) for pass and 1 (system failure) for
//! fail. Each run reads the realised state first: `mhartid` (M-mode only, the read would trap
//! in S-mode and hang the run) or the SBI probe of the SRST extension.
//!
//! Not set up: one hart (`-smp` is not given; under `-bios none` every hart would enter on this
//! one stack); `FS` is turned on in `mstatus` or `sstatus` before Rust runs, nothing else for
//! FP; no trap vector (`mtvec`/`stvec` are not written, a trap hangs); no MMU (`satp` 0);
//! `.bss` is not zeroed (QEMU's loader zero-fills it); the H extension is off in every run.
//! Whether S-mode can reach the finisher under OpenSBI is not tried.
//!
//! `describe` returns true only if the state is the expected one: `finisher`, `a0` equals
//! `mhartid` (the read succeeded, so the run is in M-mode); `srst`, the probe call succeeded
//! (error 0) and reports the extension present (nonzero).

use crate::guest::{put_hex, put_str};
use core::arch::{asm, global_asm};
#[cfg(feature = "finisher")]
use testing::mmio::WordReg;

#[cfg(feature = "finisher")]
macro_rules! status_csr {
    () => {
        "mstatus"
    };
}
#[cfg(not(feature = "finisher"))]
macro_rules! status_csr {
    () => {
        "sstatus"
    };
}

global_asm!(concat!(
    r#"
    .section .text._start, "ax"
    .global _start
_start:
    la   sp, __stack_top
    li   t0, 0x6000          // FS: the compiler may use FP
    csrs "#,
    status_csr!(),
    r#", t0
    call entry_rust          // a0 = hart id, untouched
1:  wfi
    j    1b
"#
));

/// SBI call; returns (error, value).
#[cfg(not(feature = "finisher"))]
fn sbi(eid: u64, fid: u64, a0: u64, a1: u64) -> (u64, u64) {
    let (err, val);
    // SAFETY: an SBI `ecall` from S-mode; it clobbers only a0 and a1 (SBI calling convention).
    unsafe {
        asm!("ecall", inout("a0") a0 => err, inout("a1") a1 => val,
             in("a6") fid, in("a7") eid, options(nostack));
    }
    (err, val)
}

#[cfg(feature = "finisher")]
/// Prints the state read and returns whether it is the expected one.
pub fn describe(hartid: u64) -> bool {
    let mhartid: u64;
    // SAFETY: the run is entered in M-mode (`-bios none`), where `mhartid` is readable.
    unsafe { asm!("csrr {}, mhartid", out(reg) mhartid, options(nomem, nostack)) };
    put_str("arch=riscv64 mech=virt-test-finisher mode=M a0=");
    put_hex(hartid);
    put_str(" mhartid=");
    put_hex(mhartid);
    put_str("\n");
    hartid == mhartid
}

#[cfg(not(feature = "finisher"))]
/// Prints the state read and returns whether it is the expected one.
pub fn describe(hartid: u64) -> bool {
    // Base extension (0x10), function 3: probe an extension.
    let (err, val) = sbi(0x10, 3, 0x5352_5354, 0);
    put_str("arch=riscv64 mech=sbi-srst mode=S a0=");
    put_hex(hartid);
    put_str(" probe_srst_err=");
    put_hex(err);
    put_str(" probe_srst=");
    put_hex(val);
    put_str("\n");
    err == 0 && val != 0
}

/// Asks the machine to end with a pass or a fail. The call returns: QEMU stops the machine a
/// moment after the request, not at the instruction, so after a `finisher` write the guest can
/// print a few bytes of `EXIT RETURNED` (a stray `E` was seen) before it stops. `srst` also
/// prints the SBI error if the call comes back.
pub fn exit(ok: bool) {
    #[cfg(feature = "finisher")]
    {
        let word: u32 = if ok { 0x5555 } else { (1 << 16) | 0x3333 };
        // SAFETY: 0x10_0000 is the test finisher of `virt`, a 32-bit register.
        unsafe { WordReg::new(0x10_0000 as *mut u32) }.write(word);
    }
    #[cfg(not(feature = "finisher"))]
    {
        let (err, _) = sbi(0x5352_5354, 0, 0, u64::from(!ok));
        put_str("srst returned err=");
        put_hex(err);
        put_str("\n");
    }
}
