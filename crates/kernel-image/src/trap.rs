//! The trap handler (spec 032 §4.5). On every architecture it dispatches through
//! `kernel::trap::on_trap`: a user call is answered and the stub resumes the program, any other
//! trap is reported over the UART and the stub parks (specs 036 and 038). It does not allocate.

use kernel::trap::Guard;

/// Counts trap entries: the first reports, the second says `trap: nested`, later ones park
/// silently (a console that faults on every write cannot loop).
static GUARD: Guard = Guard::new();

/// The address of the instruction after the test program's first call, set by `kmain` before
/// it enters user mode (spec 036 §4.4); read with plain loads and stores only.
static EXPECTED_PC: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// The test stage between calls, as `Stage::to_u8` gives it (0 is `Stage::Check`).
static CHECK_STAGE: core::sync::atomic::AtomicU8 = core::sync::atomic::AtomicU8::new(0);

/// Records where the program resumes after its first call, for the core's pc check.
#[cfg(all(
    feature = "boot-entry",
    not(any(feature = "boot-panic", feature = "boot-fault"))
))]
pub(crate) fn set_expected_pc(pc: u64) {
    EXPECTED_PC.store(pc, core::sync::atomic::Ordering::Relaxed);
}

/// Dispatches a user call or reports a fault (spec 036 §4.1) and says whether the stub resumes or
/// parks. The test state lives in two statics, loaded and stored (no read-modify-write, lesson
/// kernel-1).
fn handle_call<F: kernel::call::CallFrame>(frame: &mut F) -> kernel::trap::Resume {
    use core::sync::atomic::Ordering::Relaxed;
    use kernel::call::{EntryCheck, Stage};
    let mut check = EntryCheck::new(EXPECTED_PC.load(Relaxed));
    check.stage = Stage::from_u8(CHECK_STAGE.load(Relaxed));
    let resume = kernel::trap::on_trap(
        frame,
        &GUARD,
        &mut kernel::hook::NoHooks,
        &mut check,
        &mut crate::entry::console(),
    );
    CHECK_STAGE.store(check.stage.to_u8(), Relaxed);
    resume
}

/// The handler `hw::install` takes: the monomorphic wrapper for this architecture's frame.
#[cfg(target_arch = "riscv64")]
pub(crate) extern "C" fn handle(frame: &mut kernel::trap::Riscv64Frame) -> kernel::trap::Resume {
    handle_call(frame)
}

/// The handler `hw::install` takes: the monomorphic wrapper for this architecture's frame.
#[cfg(target_arch = "aarch64")]
pub(crate) extern "C" fn handle(frame: &mut kernel::trap::Aarch64Frame) -> kernel::trap::Resume {
    handle_call(frame)
}

/// The handler `hw::install` takes: the monomorphic wrapper for this architecture's frame.
#[cfg(target_arch = "x86_64")]
pub(crate) extern "C" fn handle(frame: &mut kernel::trap::X86Frame) -> kernel::trap::Resume {
    handle_call(frame)
}
