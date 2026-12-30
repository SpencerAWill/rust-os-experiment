//! User-call dispatch for the entry path (spec 036 §4.1, §4.4): decode a trap as a call from
//! user mode, run the hooks, check the test program's registers and say whether to resume. Safe
//! code, host-tested on both frames. The two call numbers are provisional test numbers, not part
//! of the interface (ADR 0007 F.1 is exercised, not changed).

use core::fmt::{self, Write};

use abi::Error;

use crate::hook::Hooks;
use crate::trap::{
    Aarch64Frame, Frame, RETURN_PATH_IRET, RETURN_PATH_SYSRET, Riscv64Frame, VECTOR_SYSCALL,
    X86Frame, canonical48,
};

/// The test program's first call: the core checks its registers and the program checks the
/// results (provisional).
pub const CALL_CHECK: u64 = 0x7e57_0001;
/// The test program's second call: the first argument is the guest's mask of failed comparisons,
/// 0 for a pass (provisional).
pub const CALL_DONE: u64 = 0x7e57_0002;
/// The bit of the [`CALL_DONE`] mask that the `x86_64` test program sets when any of the 15
/// general registers other than `rsp` was not zero at its first instruction (bits 0 to 15 are the
/// per-register comparisons). It shows `enter_user` zeroing the registers (spec 038 R13).
pub const GUEST_MASK_ENTRY_REGS: u64 = 1 << 16;
/// Register number `n` holds `SENTINEL_BASE + n` at the first call (`x1` is `ra` on riscv64).
pub const SENTINEL_BASE: u64 = 0x5e57_0000_0000_0000;
/// Argument register `i` holds `ARG_BASE + i` at the first call.
pub const ARG_BASE: u64 = 0xa769_0000_0000_0000;
/// The `x86_64` test program's third call: the same checks as [`CALL_CHECK`], and the core returns
/// by the full path (`IRETQ`); `x86_64` only, provisional (spec 038 §4.5).
pub const CALL_CHECK_SLOW: u64 = 0x7e57_0003;
/// The `rflags` the `x86_64` test program holds at its calls: `DF`, `CF`, `ZF`, `SF`, `OF` and the
/// always-set bit 1.
pub const X86_TEST_FLAGS: u64 = (1 << 10) | 1 | (1 << 6) | (1 << 7) | (1 << 11) | 2;
/// The status the core returns for a good [`CALL_CHECK`].
pub const CHECK_STATUS: u64 = 0;
/// The value the core returns for a good [`CALL_CHECK`].
pub const CHECK_VALUE: u64 = 0x7e57_ca11_0000_0001;

/// The line a good [`CALL_CHECK`] prints (the host tests and `xtask` build their logs from it).
pub const LINE_CHECK_OK: &str = "entry: call 0x7e570001 args ok regs ok pc ok";
/// The line a good [`CALL_CHECK_SLOW`] prints.
pub const LINE_CHECK_SLOW_OK: &str = "entry: call 0x7e570003 args ok regs ok pc ok";
/// The line a passing [`CALL_DONE`] prints first.
pub const LINE_VERDICT_PASS: &str = "entry: guest verdict pass";
/// The line a run prints after a passing verdict: the program then faults on purpose.
pub const LINE_USER_FAULT_NEXT: &str = "entry: user fault next";
/// The line printed after a passing verdict.
pub const LINE_ALL_PASSED: &str = "entry: all checks passed";
/// The last line of a run, pass or fail; `xtask` stops waiting at it.
pub const LINE_STOPPED: &str = "entry: stopped";

/// Writes `entry: user mode pc=0x.. sp=0x..` and a newline.
///
/// # Errors
///
/// Returns `Err` if the writer does.
pub fn write_user_mode(w: &mut dyn Write, pc: u64, sp: u64) -> fmt::Result {
    writeln!(w, "entry: user mode pc={pc:#x} sp={sp:#x}")
}

/// Writes `entry: FAIL <what>` and `entry: stopped`; a failed write is ignored (there is nowhere
/// else to report).
fn fail(w: &mut dyn Write, what: &dyn fmt::Display) {
    let _ = writeln!(w, "entry: FAIL {what}");
    let _ = writeln!(w, "{LINE_STOPPED}");
}

/// What a frame offers the dispatch.
pub trait CallFrame: Frame {
    /// Whether a passing [`CALL_DONE`] ends the run (`entry: stopped`); the default is `true`.
    /// It is `false` on all three frames: each run ends in the program's deliberate fault, so
    /// the core prints [`LINE_USER_FAULT_NEXT`] and resumes.
    const STOP_AFTER_DONE: bool = true;
    /// Whether the test has the [`CALL_CHECK_SLOW`] stage and the return-path trace checks
    /// ([`CallFrame::prior_return`]): `x86_64` only. A frame that sets this must override
    /// [`CallFrame::prior_return`] (the default `None` fails the checks) and, if its program sets
    /// flags, [`CallFrame::flags_ok`].
    const SLOW_RETURN_CHECKS: bool = false;
    /// The trace the entry stub left of how the previous call returned (`x86_64` only: the
    /// frame's `error_code`, [`crate::trap::RETURN_PATH_SYSRET`] or `RETURN_PATH_IRET`, 0 before
    /// any return); `None` for a frame that has no such trace. A frame whose
    /// [`CallFrame::SLOW_RETURN_CHECKS`] is `true` must return `Some` here: the slow-call and
    /// done checks compare it with the path they expect.
    fn prior_return(&self) -> Option<u64> {
        None
    }
    /// `None` if the trap is not a call from user mode; `Some(true)` for a call to dispatch;
    /// `Some(false)` for an unrecognised call (an `SVC` with a non-zero immediate).
    fn user_call(&self) -> Option<bool>;
    /// The call number (`x8`, `a7`).
    fn call_number(&self) -> u64;
    /// The six arguments (`x0`..`x5`, `a0`..`a5`).
    fn args(&self) -> [u64; 6];
    /// Sets the status and value (`x0`,`x1`; `a0`,`a1`).
    fn set_results(&mut self, status: u64, value: u64);
    /// Moves the saved program counter past the call: riscv64 adds 4, aarch64 nothing.
    fn skip_call(&mut self);
    /// The name of the first general register (other than the arguments, the number register and
    /// `sp`) that differs from `SENTINEL_BASE + its register number`.
    fn sentinel_mismatch(&self) -> Option<&'static str>;
    /// Whether the saved flags are the ones the test program set (true where there is no check).
    fn flags_ok(&self) -> bool {
        true
    }
    /// Whether the return for call `number` must take the full path (default: never).
    fn needs_full_return(&self, _number: u64) -> bool {
        false
    }
}

macro_rules! first_mismatch {
    ($f:expr, $($name:ident = $n:expr),+ $(,)?) => {
        $(if $f.$name != SENTINEL_BASE + $n { return Some(stringify!($name)); })+
    };
}

impl CallFrame for Aarch64Frame {
    const STOP_AFTER_DONE: bool = false;
    fn user_call(&self) -> Option<bool> {
        // ESR_EL1.EC 0x15 is SVC from AArch64; vector entry 8 is synchronous from a lower EL.
        if (self.esr >> 26) & 0x3f != 0x15 || self.source != 8 {
            return None;
        }
        Some(self.esr.trailing_zeros() >= 16)
    }
    fn call_number(&self) -> u64 {
        self.x8
    }
    fn args(&self) -> [u64; 6] {
        [self.x0, self.x1, self.x2, self.x3, self.x4, self.x5]
    }
    fn set_results(&mut self, status: u64, value: u64) {
        self.x0 = status;
        self.x1 = value;
    }
    fn skip_call(&mut self) {
        // `ELR_EL1` already holds the instruction after the `SVC`.
    }
    fn sentinel_mismatch(&self) -> Option<&'static str> {
        first_mismatch!(
            self,
            x6 = 6,
            x7 = 7,
            x9 = 9,
            x10 = 10,
            x11 = 11,
            x12 = 12,
            x13 = 13,
            x14 = 14,
            x15 = 15,
            x16 = 16,
            x17 = 17,
            x18 = 18,
            x19 = 19,
            x20 = 20,
            x21 = 21,
            x22 = 22,
            x23 = 23,
            x24 = 24,
            x25 = 25,
            x26 = 26,
            x27 = 27,
            x28 = 28,
            x29 = 29,
            x30 = 30,
        );
        None
    }
}

impl CallFrame for X86Frame {
    const STOP_AFTER_DONE: bool = false;
    const SLOW_RETURN_CHECKS: bool = true;
    fn user_call(&self) -> Option<bool> {
        // A `SYSCALL` frame only. `cs` is synthetic (the stub pushes the constant user selector,
        // 0x23, not the hardware's value), so the RPL test is a placeholder guard against a
        // frame built some other way, not evidence of the caller's privilege: `SYSCALL` from
        // ring 0 is not distinguished here.
        (self.vector == VECTOR_SYSCALL && self.cs & 3 == 3).then_some(true)
    }
    fn prior_return(&self) -> Option<u64> {
        Some(self.error_code)
    }
    fn call_number(&self) -> u64 {
        self.rax
    }
    fn args(&self) -> [u64; 6] {
        [self.rdi, self.rsi, self.rdx, self.r10, self.r8, self.r9]
    }
    fn set_results(&mut self, status: u64, value: u64) {
        self.rax = status;
        self.rdx = value;
    }
    fn skip_call(&mut self) {
        // `rip` already is the address after the `SYSCALL`.
    }
    fn sentinel_mismatch(&self) -> Option<&'static str> {
        first_mismatch!(
            self,
            rbx = 3,
            rbp = 5,
            r12 = 12,
            r13 = 13,
            r14 = 14,
            r15 = 15,
        );
        None
    }
    fn flags_ok(&self) -> bool {
        self.rflags == X86_TEST_FLAGS
    }
    fn needs_full_return(&self, number: u64) -> bool {
        // `SYSRET` with a non-canonical `rcx` faults in ring 0 on the guest's stack (Intel).
        !canonical48(self.rip) || number == CALL_CHECK_SLOW
    }
}

impl CallFrame for Riscv64Frame {
    const STOP_AFTER_DONE: bool = false;
    fn user_call(&self) -> Option<bool> {
        // `scause` 8 is an environment call from U-mode (the interrupt bit makes it another cause).
        (self.scause == 8).then_some(true)
    }
    fn call_number(&self) -> u64 {
        self.a7
    }
    fn args(&self) -> [u64; 6] {
        [self.a0, self.a1, self.a2, self.a3, self.a4, self.a5]
    }
    fn set_results(&mut self, status: u64, value: u64) {
        self.a0 = status;
        self.a1 = value;
    }
    fn skip_call(&mut self) {
        // `ECALL` is 4 bytes and `sepc` is the `ECALL` itself.
        self.sepc = self.sepc.wrapping_add(4);
    }
    fn sentinel_mismatch(&self) -> Option<&'static str> {
        first_mismatch!(
            self,
            ra = 1,
            gp = 3,
            tp = 4,
            t0 = 5,
            t1 = 6,
            t2 = 7,
            s0 = 8,
            s1 = 9,
            a6 = 16,
            s2 = 18,
            s3 = 19,
            s4 = 20,
            s5 = 21,
            s6 = 22,
            s7 = 23,
            s8 = 24,
            s9 = 25,
            s10 = 26,
            s11 = 27,
            t3 = 28,
            t4 = 29,
            t5 = 30,
            t6 = 31,
        );
        None
    }
}

/// What to do with a trap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// A recognised call: restore the frame and return to user mode.
    Resume,
    /// A recognised call whose return must take the full path (`x86_64` `IRETQ`).
    ResumeFull,
    /// Not a call: report the trap and park.
    Report,
    /// The test run is over (the lines are written): park without a fault report.
    Stop,
}

/// Where the test run is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    /// [`CALL_CHECK`] is expected next.
    Check,
    /// [`CALL_CHECK`] passed on a frame with a slow stage; [`CALL_CHECK_SLOW`] is expected next.
    CheckSlow,
    /// The checks passed; [`CALL_DONE`] is expected next.
    Done,
}

impl Stage {
    /// The stage as a byte, for a static that persists it between calls.
    #[must_use]
    pub const fn to_u8(self) -> u8 {
        match self {
            Self::Check => 0,
            Self::CheckSlow => 1,
            Self::Done => 2,
        }
    }

    /// The stage a byte from [`Stage::to_u8`] stands for; any other byte is [`Stage::Check`].
    #[must_use]
    pub const fn from_u8(b: u8) -> Self {
        match b {
            1 => Self::CheckSlow,
            2 => Self::Done,
            _ => Self::Check,
        }
    }
}

/// The test state of spec §4.4: plain data, read and written with loads and stores only.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EntryCheck {
    /// The address of the instruction after the first call, as the program's label gives it.
    pub expected_pc: u64,
    /// The next call expected.
    pub stage: Stage,
}

impl EntryCheck {
    /// A check that expects [`CALL_CHECK`] first and the saved pc to be `expected_pc` after it.
    #[must_use]
    pub const fn new(expected_pc: u64) -> Self {
        Self {
            expected_pc,
            stage: Stage::Check,
        }
    }
}

/// Dispatches one trap. See the module documentation and spec 036 §4.1.
pub fn handle<F: CallFrame, H: Hooks>(
    frame: &mut F,
    hooks: &mut H,
    check: &mut EntryCheck,
    out: &mut dyn Write,
) -> Outcome {
    let Some(known) = frame.user_call() else {
        return Outcome::Report;
    };
    let number = frame.call_number();
    let args = frame.args();
    hooks.call_made(number, &args);
    frame.skip_call();

    let invalid = Error::InvalidArgument as u64;
    // Chosen before the results are set: the call number is still in the frame.
    let resume = if frame.needs_full_return(number) {
        Outcome::ResumeFull
    } else {
        Outcome::Resume
    };
    let has_slow = F::SLOW_RETURN_CHECKS;
    let (status, value, outcome) = if !known {
        (invalid, 0, resume)
    } else if (number == CALL_CHECK && check.stage == Stage::Check)
        || (has_slow && number == CALL_CHECK_SLOW && check.stage == Stage::CheckSlow)
    {
        let slow = number == CALL_CHECK_SLOW;
        // The first return went by `SYSRETQ`: the stub's trace says so (spec 038 R2).
        let path_ok = !slow || frame.prior_return() == Some(RETURN_PATH_SYSRET);
        let checked = match check_call(frame, &args, check) {
            Ok(()) if !path_ok => Err(CheckFail::Path),
            other => other,
        };
        match checked {
            Ok(()) => {
                let line = if slow {
                    LINE_CHECK_SLOW_OK
                } else {
                    LINE_CHECK_OK
                };
                let _ = writeln!(out, "{line}");
                check.stage = if has_slow && !slow {
                    Stage::CheckSlow
                } else {
                    Stage::Done
                };
                (CHECK_STATUS, CHECK_VALUE, resume)
            }
            Err(what) => {
                fail(out, &what);
                (invalid, 0, Outcome::Stop)
            }
        }
    } else if number == CALL_DONE && check.stage == Stage::Done {
        let mask = args[0];
        // The slow call returned by `IRETQ`: the trace says so, or the tail was not taken.
        if has_slow && frame.prior_return() != Some(RETURN_PATH_IRET) {
            fail(out, &CheckFail::Path);
            (invalid, 0, Outcome::Stop)
        } else if mask != 0 {
            if mask & GUEST_MASK_ENTRY_REGS != 0 {
                fail(
                    out,
                    &format_args!(
                        "guest mask={mask:#x} (bit 16: a register was not zero at entry)"
                    ),
                );
            } else {
                fail(out, &format_args!("guest mask={mask:#x}"));
            }
            (0, 0, Outcome::Stop)
        } else if F::STOP_AFTER_DONE {
            let _ = writeln!(out, "{LINE_VERDICT_PASS}");
            let _ = writeln!(out, "{LINE_ALL_PASSED}");
            let _ = writeln!(out, "{LINE_STOPPED}");
            (0, 0, Outcome::Stop)
        } else {
            let _ = writeln!(out, "{LINE_VERDICT_PASS}");
            let _ = writeln!(out, "{LINE_USER_FAULT_NEXT}");
            (0, 0, resume)
        }
    } else if number == CALL_CHECK || number == CALL_DONE || (has_slow && number == CALL_CHECK_SLOW)
    {
        fail(out, &"order");
        (invalid, 0, Outcome::Stop)
    } else {
        (invalid, 0, resume)
    };

    frame.set_results(status, value);
    hooks.call_result(number, status, value);
    if matches!(outcome, Outcome::Resume | Outcome::ResumeFull) {
        hooks.return_to_domain();
    }
    outcome
}

/// The core's side of [`CALL_CHECK`]: arguments, saved registers, program counter. `Err` names
/// the first mismatch.
///
/// # Errors
///
/// Returns the first mismatch.
fn check_call<F: CallFrame>(
    frame: &F,
    args: &[u64; 6],
    check: &EntryCheck,
) -> Result<(), CheckFail> {
    if args.iter().zip(0_u64..).any(|(&a, i)| a != ARG_BASE + i) {
        return Err(CheckFail::Args);
    }
    if let Some(name) = frame.sentinel_mismatch() {
        return Err(CheckFail::Reg(name));
    }
    if frame.pc() != check.expected_pc {
        return Err(CheckFail::Pc);
    }
    if !frame.flags_ok() {
        return Err(CheckFail::Flags);
    }
    Ok(())
}

/// A core-side mismatch, printed after `entry: FAIL `.
enum CheckFail {
    Args,
    Reg(&'static str),
    Pc,
    Flags,
    /// The stub's return-path trace is not the one the previous call should have left.
    Path,
}

impl fmt::Display for CheckFail {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Args => f.write_str("args"),
            Self::Reg(name) => write!(f, "regs {name}"),
            Self::Pc => f.write_str("pc"),
            Self::Flags => f.write_str("flags"),
            Self::Path => f.write_str("path"),
        }
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use std::string::String;
    use std::vec::Vec;

    const PC: u64 = 0x8020_0100;

    #[test]
    fn stage_round_trips_through_u8() {
        for s in [Stage::Check, Stage::CheckSlow, Stage::Done] {
            assert_eq!(Stage::from_u8(s.to_u8()), s);
        }
        assert_eq!(Stage::from_u8(0), Stage::Check);
    }

    #[derive(Default)]
    struct Recorder(Vec<&'static str>);

    impl Hooks for Recorder {
        fn call_made(&mut self, _n: u64, _a: &[u64; 6]) {
            self.0.push("call_made");
        }
        fn call_result(&mut self, _n: u64, _s: u64, _v: u64) {
            self.0.push("call_result");
        }
        fn event_written(&mut self) {
            self.0.push("event_written");
        }
        fn return_to_domain(&mut self) {
            self.0.push("return_to_domain");
        }
        fn async_entry(&mut self, _c: u64) {
            self.0.push("async_entry");
        }
    }

    fn riscv(number: u64) -> Riscv64Frame {
        let mut f = Riscv64Frame {
            ra: SENTINEL_BASE + 1,
            gp: SENTINEL_BASE + 3,
            tp: SENTINEL_BASE + 4,
            t0: SENTINEL_BASE + 5,
            t1: SENTINEL_BASE + 6,
            t2: SENTINEL_BASE + 7,
            s0: SENTINEL_BASE + 8,
            s1: SENTINEL_BASE + 9,
            a0: ARG_BASE,
            a1: ARG_BASE + 1,
            a2: ARG_BASE + 2,
            a3: ARG_BASE + 3,
            a4: ARG_BASE + 4,
            a5: ARG_BASE + 5,
            a6: SENTINEL_BASE + 16,
            a7: number,
            s2: SENTINEL_BASE + 18,
            s3: SENTINEL_BASE + 19,
            s4: SENTINEL_BASE + 20,
            s5: SENTINEL_BASE + 21,
            s6: SENTINEL_BASE + 22,
            s7: SENTINEL_BASE + 23,
            s8: SENTINEL_BASE + 24,
            s9: SENTINEL_BASE + 25,
            s10: SENTINEL_BASE + 26,
            s11: SENTINEL_BASE + 27,
            t3: SENTINEL_BASE + 28,
            t4: SENTINEL_BASE + 29,
            t5: SENTINEL_BASE + 30,
            t6: SENTINEL_BASE + 31,
            sepc: PC - 4,
            scause: 8,
            ..Riscv64Frame::default()
        };
        f.sp = 0x1234;
        f
    }

    fn arm(number: u64) -> Aarch64Frame {
        let mut f = Aarch64Frame {
            elr: PC,
            esr: 0x15 << 26,
            source: 8,
            sp: 0x1234,
            ..Aarch64Frame::default()
        };
        f.x0 = ARG_BASE;
        f.x1 = ARG_BASE + 1;
        f.x2 = ARG_BASE + 2;
        f.x3 = ARG_BASE + 3;
        f.x4 = ARG_BASE + 4;
        f.x5 = ARG_BASE + 5;
        f.x6 = SENTINEL_BASE + 6;
        f.x7 = SENTINEL_BASE + 7;
        f.x8 = number;
        f.x9 = SENTINEL_BASE + 9;
        f.x10 = SENTINEL_BASE + 10;
        f.x11 = SENTINEL_BASE + 11;
        f.x12 = SENTINEL_BASE + 12;
        f.x13 = SENTINEL_BASE + 13;
        f.x14 = SENTINEL_BASE + 14;
        f.x15 = SENTINEL_BASE + 15;
        f.x16 = SENTINEL_BASE + 16;
        f.x17 = SENTINEL_BASE + 17;
        f.x18 = SENTINEL_BASE + 18;
        f.x19 = SENTINEL_BASE + 19;
        f.x20 = SENTINEL_BASE + 20;
        f.x21 = SENTINEL_BASE + 21;
        f.x22 = SENTINEL_BASE + 22;
        f.x23 = SENTINEL_BASE + 23;
        f.x24 = SENTINEL_BASE + 24;
        f.x25 = SENTINEL_BASE + 25;
        f.x26 = SENTINEL_BASE + 26;
        f.x27 = SENTINEL_BASE + 27;
        f.x28 = SENTINEL_BASE + 28;
        f.x29 = SENTINEL_BASE + 29;
        f.x30 = SENTINEL_BASE + 30;
        f
    }

    fn run<F: CallFrame>(
        frame: &mut F,
        check: &mut EntryCheck,
    ) -> (Outcome, Vec<&'static str>, String) {
        let mut hooks = Recorder::default();
        let mut out = String::new();
        let o = handle(frame, &mut hooks, check, &mut out);
        (o, hooks.0, out)
    }

    const GOOD_HOOKS: [&str; 3] = ["call_made", "call_result", "return_to_domain"];
    const STOP_HOOKS: [&str; 2] = ["call_made", "call_result"];

    // Decoding.

    #[test]
    fn riscv_decodes_ecall_from_u_mode_as_a_call() {
        assert_eq!(riscv(1).user_call(), Some(true));
    }

    #[test]
    fn riscv_scause_9_and_2_are_not_user_calls() {
        let mut f = riscv(1);
        f.scause = 9;
        assert_eq!(f.user_call(), None);
        f.scause = 2;
        assert_eq!(f.user_call(), None);
        f.scause = (1 << 63) | 8;
        assert_eq!(f.user_call(), None);
    }

    #[test]
    fn riscv_accessors_and_skip() {
        let mut f = riscv(0x77);
        assert_eq!(f.call_number(), 0x77);
        assert_eq!(f.args(), core::array::from_fn(|i| ARG_BASE + i as u64));
        f.set_results(5, 6);
        assert_eq!((f.a0, f.a1), (5, 6));
        f.skip_call();
        assert_eq!(f.sepc, PC);
    }

    #[test]
    fn aarch64_svc_zero_from_source_8_is_a_call() {
        assert_eq!(arm(1).user_call(), Some(true));
    }

    #[test]
    fn aarch64_svc_with_immediate_one_is_unrecognised() {
        let mut f = arm(1);
        f.esr |= 1;
        assert_eq!(f.user_call(), Some(false));
    }

    #[test]
    fn aarch64_svc_from_source_4_is_not_a_user_call() {
        let mut f = arm(1);
        f.source = 4;
        assert_eq!(f.user_call(), None);
    }

    #[test]
    fn aarch64_data_abort_is_not_a_user_call() {
        let mut f = arm(1);
        f.esr = 0x25 << 26;
        assert_eq!(f.user_call(), None);
    }

    #[test]
    fn aarch64_accessors_and_skip() {
        let mut f = arm(0x77);
        assert_eq!(f.call_number(), 0x77);
        assert_eq!(f.args(), core::array::from_fn(|i| ARG_BASE + i as u64));
        f.set_results(5, 6);
        assert_eq!((f.x0, f.x1), (5, 6));
        f.skip_call();
        assert_eq!(f.elr, PC);
    }

    // Dispatch.

    #[test]
    fn handle_changes_only_the_results_and_pc_on_riscv() {
        let mut f = riscv(0x77);
        let mut expected = f;
        expected.a0 = Error::InvalidArgument as u64;
        expected.a1 = 0;
        expected.sepc = PC;
        let (o, _, _) = run(&mut f, &mut EntryCheck::new(PC));
        assert_eq!(o, Outcome::Resume);
        assert_eq!(f, expected);
    }

    #[test]
    fn handle_changes_only_the_results_and_pc_on_aarch64() {
        let mut f = arm(0x77);
        let mut expected = f;
        expected.x0 = Error::InvalidArgument as u64;
        expected.x1 = 0;
        let (o, _, _) = run(&mut f, &mut EntryCheck::new(PC));
        assert_eq!(o, Outcome::Resume);
        assert_eq!(f, expected);
    }

    #[test]
    fn check_good_riscv_resumes_and_skips_the_call() {
        let mut f = riscv(CALL_CHECK);
        let mut c = EntryCheck::new(PC);
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(out, std::format!("{LINE_CHECK_OK}\n"));
        assert_eq!((f.a0, f.a1), (CHECK_STATUS, CHECK_VALUE));
        assert_eq!(f.sepc, PC);
    }

    #[test]
    fn check_good_aarch64_resumes_without_moving_elr() {
        let mut f = arm(CALL_CHECK);
        let mut c = EntryCheck::new(PC);
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(out, std::format!("{LINE_CHECK_OK}\n"));
        assert_eq!((f.x0, f.x1), (CHECK_STATUS, CHECK_VALUE));
        assert_eq!(f.elr, PC);
    }

    fn assert_fail<F: CallFrame>(mut f: F, what: &str) {
        let mut c = EntryCheck::new(PC);
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Stop);
        assert_eq!(hooks, STOP_HOOKS);
        assert_eq!(out, std::format!("entry: FAIL {what}\n{LINE_STOPPED}\n"));
    }

    #[test]
    fn check_with_a_wrong_argument_stops() {
        let mut f = riscv(CALL_CHECK);
        f.a3 ^= 1;
        assert_fail(f, "args");
        let mut f = arm(CALL_CHECK);
        f.x4 ^= 1;
        assert_fail(f, "args");
    }

    #[test]
    fn check_with_a_wrong_saved_register_stops() {
        let mut f = riscv(CALL_CHECK);
        f.s5 ^= 1;
        assert_fail(f, "regs s5");
        let mut f = arm(CALL_CHECK);
        f.x20 ^= 1;
        assert_fail(f, "regs x20");
    }

    #[test]
    fn check_with_a_wrong_pc_stops() {
        let mut f = riscv(CALL_CHECK);
        f.sepc += 4;
        assert_fail(f, "pc");
        let mut f = arm(CALL_CHECK);
        f.elr += 4;
        assert_fail(f, "pc");
    }

    fn done_check() -> EntryCheck {
        let mut c = EntryCheck::new(PC);
        c.stage = Stage::Done;
        c
    }

    #[test]
    fn riscv_done_with_mask_zero_passes_and_resumes_into_the_fault() {
        let mut f = riscv(CALL_DONE);
        f.a0 = 0;
        let pc = f.sepc;
        let mut c = done_check();
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(
            out,
            std::format!("{LINE_VERDICT_PASS}\n{LINE_USER_FAULT_NEXT}\n")
        );
        assert_eq!((f.a0, f.a1), (0, 0));
        assert_eq!(f.sepc, pc.wrapping_add(4), "resumes past the ECALL");
    }

    #[test]
    fn done_with_a_non_zero_mask_fails_and_stops() {
        let mut f = arm(CALL_DONE);
        f.x0 = 0x21;
        let mut c = done_check();
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Stop);
        assert_eq!(hooks, STOP_HOOKS);
        assert_eq!(
            out,
            std::format!("entry: FAIL guest mask=0x21\n{LINE_STOPPED}\n")
        );
    }

    #[test]
    fn done_before_a_good_check_fails() {
        let mut f = arm(CALL_DONE);
        f.x0 = 0;
        let mut c = EntryCheck::new(PC);
        let (o, _, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Stop);
        assert_eq!(out, std::format!("entry: FAIL order\n{LINE_STOPPED}\n"));
    }

    #[test]
    fn unknown_number_returns_invalid_argument_and_resumes() {
        let mut f = riscv(0x1234);
        let mut c = EntryCheck::new(PC);
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(out, "");
        assert_eq!((f.a0, f.a1), (abi::Error::InvalidArgument as u64, 0));
    }

    #[test]
    fn non_zero_immediate_returns_invalid_argument_and_resumes() {
        let mut f = arm(CALL_CHECK);
        f.esr |= 7;
        let mut c = EntryCheck::new(PC);
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(out, "");
        assert_eq!((f.x0, f.x1), (abi::Error::InvalidArgument as u64, 0));
    }

    #[test]
    fn a_non_call_is_reported_with_no_hooks() {
        let mut f = riscv(CALL_CHECK);
        f.scause = 13;
        let mut c = EntryCheck::new(PC);
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Report);
        assert_eq!(hooks, Vec::<&str>::new());
        assert_eq!(out, "");
    }

    #[test]
    fn the_user_mode_line_uses_the_shared_format() {
        let mut out = String::new();
        write_user_mode(&mut out, 0x1000, 0x2000).unwrap();
        assert_eq!(out, "entry: user mode pc=0x1000 sp=0x2000\n");
    }

    #[test]
    fn the_line_constants_match_the_call_numbers() {
        assert_eq!(
            LINE_CHECK_OK,
            "entry: call 0x7e570001 args ok regs ok pc ok"
        );
        assert_eq!(CALL_CHECK, 0x7e57_0001);
        assert_eq!(CALL_DONE, 0x7e57_0002);
    }

    // aarch64 resumes after the verdict (spec 049 §4.6) and has no slow call.

    #[test]
    fn aarch64_passing_done_announces_the_user_fault_and_resumes() {
        let mut c = EntryCheck::new(PC);
        let (o, _, out) = run(&mut arm(CALL_CHECK), &mut c);
        assert_eq!(
            (o, out),
            (Outcome::Resume, std::format!("{LINE_CHECK_OK}\n"))
        );
        assert_eq!(c.stage, Stage::Done, "no slow-call stage");
        let mut f = arm(CALL_DONE);
        f.x0 = 0;
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(
            out,
            std::format!("{LINE_VERDICT_PASS}\n{LINE_USER_FAULT_NEXT}\n")
        );
    }

    #[test]
    fn aarch64_has_no_slow_call() {
        let mut c = EntryCheck::new(PC);
        c.stage = Stage::CheckSlow;
        let (o, _, out) = run(&mut arm(CALL_CHECK_SLOW), &mut c);
        assert_eq!((o, out), (Outcome::Resume, String::new()));
    }

    // x86_64 (spec 038 §4.5, R1, R2, R4, R5, R8, R11).

    const X86_PC: u64 = PC;

    fn x86(number: u64) -> X86Frame {
        X86Frame {
            vector: VECTOR_SYSCALL,
            cs: u64::from(crate::trap::SEL_USER_CODE),
            ss: u64::from(crate::trap::SEL_USER_DATA),
            rax: number,
            rdi: ARG_BASE,
            rsi: ARG_BASE + 1,
            rdx: ARG_BASE + 2,
            r10: ARG_BASE + 3,
            r8: ARG_BASE + 4,
            r9: ARG_BASE + 5,
            rbx: SENTINEL_BASE + 3,
            rbp: SENTINEL_BASE + 5,
            r12: SENTINEL_BASE + 12,
            r13: SENTINEL_BASE + 13,
            r14: SENTINEL_BASE + 14,
            r15: SENTINEL_BASE + 15,
            rcx: X86_PC,
            r11: 0x246,
            rip: X86_PC,
            rflags: X86_TEST_FLAGS,
            rsp: 0x4010_5000,
            ..X86Frame::default()
        }
    }

    fn x86_check() -> EntryCheck {
        EntryCheck::new(X86_PC)
    }

    #[test]
    fn x86_syscall_frame_dispatches_and_changes_only_the_results() {
        let mut f = x86(0x77);
        let mut expected = f;
        expected.rax = Error::InvalidArgument as u64;
        expected.rdx = 0;
        let (o, hooks, _) = run(&mut f, &mut x86_check());
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(f, expected);
        assert_eq!(f.rip, X86_PC);
    }

    #[test]
    fn x86_accessors_use_the_syscall_registers() {
        let mut f = x86(0x55);
        assert_eq!(f.user_call(), Some(true));
        assert_eq!(f.call_number(), 0x55);
        assert_eq!(f.args(), core::array::from_fn(|i| ARG_BASE + i as u64));
        f.set_results(5, 6);
        assert_eq!((f.rax, f.rdx), (5, 6));
    }

    #[test]
    fn x86_page_fault_and_ring0_syscall_vector_are_reported() {
        let mut f = x86(CALL_CHECK);
        f.vector = 14;
        let (o, hooks, _) = run(&mut f, &mut x86_check());
        assert_eq!((o, hooks), (Outcome::Report, Vec::new()));
        let mut f = x86(CALL_CHECK);
        f.cs = u64::from(crate::trap::SEL_KERNEL_CODE);
        assert_eq!(f.user_call(), None);
        let (o, hooks, _) = run(&mut f, &mut x86_check());
        assert_eq!((o, hooks), (Outcome::Report, Vec::new()));
    }

    #[test]
    fn x86_check_slow_done_sequence_resumes_with_the_right_paths() {
        let mut c = x86_check();
        let mut hooks = Recorder::default();
        let mut out = String::new();
        let mut f = x86(CALL_CHECK);
        assert_eq!(
            handle(&mut f, &mut hooks, &mut c, &mut out),
            Outcome::Resume
        );
        assert_eq!((f.rax, f.rdx), (CHECK_STATUS, CHECK_VALUE));
        let mut f = x86(CALL_CHECK_SLOW);
        f.error_code = crate::trap::RETURN_PATH_SYSRET;
        assert_eq!(
            handle(&mut f, &mut hooks, &mut c, &mut out),
            Outcome::ResumeFull
        );
        assert_eq!((f.rax, f.rdx), (CHECK_STATUS, CHECK_VALUE));
        let mut f = x86(CALL_DONE);
        f.error_code = crate::trap::RETURN_PATH_IRET;
        f.rdi = 0;
        assert_eq!(
            handle(&mut f, &mut hooks, &mut c, &mut out),
            Outcome::Resume
        );
        assert_eq!(
            hooks.0,
            [
                "call_made",
                "call_result",
                "return_to_domain",
                "call_made",
                "call_result",
                "return_to_domain",
                "call_made",
                "call_result",
                "return_to_domain",
            ]
        );
        assert_eq!(
            out,
            std::format!(
                "{LINE_CHECK_OK}\n{LINE_CHECK_SLOW_OK}\n{LINE_VERDICT_PASS}\n{LINE_USER_FAULT_NEXT}\n"
            )
        );
    }

    #[test]
    fn x86_non_canonical_rip_resumes_by_the_full_path() {
        let mut f = x86(0x77);
        f.rip = 0x0000_8000_0000_0000;
        let (o, hooks, _) = run(&mut f, &mut x86_check());
        assert_eq!(o, Outcome::ResumeFull);
        assert_eq!(hooks, GOOD_HOOKS);
        let mut f = x86(0x77);
        f.rip = 0xffff_8000_0000_0000;
        assert_eq!(run(&mut f, &mut x86_check()).0, Outcome::Resume);
    }

    #[test]
    fn x86_calls_out_of_order_stop() {
        for number in [CALL_CHECK_SLOW, CALL_DONE] {
            let mut f = x86(number);
            f.rdi = 0;
            assert_fail(f, "order");
        }
        let mut c = x86_check();
        c.stage = Stage::CheckSlow;
        let (o, _, out) = run(&mut x86(CALL_CHECK), &mut c);
        assert_eq!(o, Outcome::Stop);
        assert_eq!(out, std::format!("entry: FAIL order\n{LINE_STOPPED}\n"));
    }

    #[test]
    fn x86_each_saved_register_is_checked() {
        for name in ["rbx", "rbp", "r12", "r13", "r14", "r15"] {
            let mut f = x86(CALL_CHECK);
            match name {
                "rbx" => f.rbx ^= 1,
                "rbp" => f.rbp ^= 1,
                "r12" => f.r12 ^= 1,
                "r13" => f.r13 ^= 1,
                "r14" => f.r14 ^= 1,
                _ => f.r15 ^= 1,
            }
            assert_fail(f, &std::format!("regs {name}"));
        }
    }

    #[test]
    fn x86_wrong_pc_and_flags_stop() {
        let mut f = x86(CALL_CHECK);
        f.rip += 1;
        assert_fail(f, "pc");
        let mut f = x86(CALL_CHECK);
        f.rflags ^= 1 << 6;
        assert_fail(f, "flags");
        let mut f = x86(CALL_CHECK);
        f.rdx ^= 1;
        assert_fail(f, "args");
    }

    /// The stub's trace of the previous return (spec 038 R2): the slow call must see `SYSRETQ`
    /// for the first return, and done must see `IRETQ` for the slow one, or the run fails.
    #[test]
    fn x86_wrong_return_path_trace_stops() {
        for bad in [0, crate::trap::RETURN_PATH_IRET, 3] {
            let mut f = x86(CALL_CHECK_SLOW);
            f.error_code = bad;
            let mut c = x86_check();
            c.stage = Stage::CheckSlow;
            let (o, _, out) = run(&mut f, &mut c);
            assert_eq!(o, Outcome::Stop, "slow, trace {bad}");
            assert_eq!(out, std::format!("entry: FAIL path\n{LINE_STOPPED}\n"));
        }
        for bad in [0, crate::trap::RETURN_PATH_SYSRET, 3] {
            let mut f = x86(CALL_DONE);
            f.rdi = 0;
            f.error_code = bad;
            let (o, _, out) = run(&mut f, &mut done_check());
            assert_eq!(o, Outcome::Stop, "done, trace {bad}");
            assert_eq!(out, std::format!("entry: FAIL path\n{LINE_STOPPED}\n"));
        }
        // The first call has no earlier return to check, and the other architectures none at all.
        assert_eq!(x86(CALL_CHECK).prior_return(), Some(0));
        assert_eq!(arm(CALL_CHECK).prior_return(), None);
        assert_eq!(riscv(CALL_CHECK).prior_return(), None);
    }

    #[test]
    fn x86_done_with_mask_zero_resumes_but_other_frames_stop() {
        let mut f = x86(CALL_DONE);
        f.error_code = crate::trap::RETURN_PATH_IRET;
        f.rdi = 0;
        let mut c = done_check();
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Resume);
        assert_eq!(hooks, GOOD_HOOKS);
        assert_eq!(
            out,
            std::format!("{LINE_VERDICT_PASS}\n{LINE_USER_FAULT_NEXT}\n")
        );
        assert_eq!((f.rax, f.rdx), (0, 0));
        let mut f = x86(CALL_DONE);
        f.error_code = crate::trap::RETURN_PATH_IRET;
        f.rdi = 4;
        let mut c = done_check();
        let (o, hooks, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Stop);
        assert_eq!(hooks, STOP_HOOKS);
        assert_eq!(
            out,
            std::format!("entry: FAIL guest mask=0x4\n{LINE_STOPPED}\n")
        );
        const {
            assert!(!Riscv64Frame::STOP_AFTER_DONE);
            assert!(!X86Frame::STOP_AFTER_DONE && !Aarch64Frame::STOP_AFTER_DONE);
            assert!(X86Frame::SLOW_RETURN_CHECKS);
            assert!(!Aarch64Frame::SLOW_RETURN_CHECKS && !Riscv64Frame::SLOW_RETURN_CHECKS);
        }
    }

    #[test]
    fn x86_done_names_the_entry_registers_bit() {
        let mut f = x86(CALL_DONE);
        f.error_code = crate::trap::RETURN_PATH_IRET;
        f.rdi = GUEST_MASK_ENTRY_REGS | 4;
        let mut c = done_check();
        let (o, _, out) = run(&mut f, &mut c);
        assert_eq!(o, Outcome::Stop);
        assert_eq!(
            out,
            std::format!(
                "entry: FAIL guest mask=0x10004 (bit 16: a register was not zero at entry)\n{LINE_STOPPED}\n"
            )
        );
    }

    #[test]
    fn x86_unknown_number_is_invalid_argument_and_resumes() {
        let mut f = x86(0x1234);
        let (o, _, out) = run(&mut f, &mut x86_check());
        assert_eq!(o, Outcome::Resume);
        assert_eq!(out, "");
        assert_eq!((f.rax, f.rdx), (Error::InvalidArgument as u64, 0));
    }
}
