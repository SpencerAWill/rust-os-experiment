//! The trap handler: reports over the UART, then parks (spec 032 §4.5). On riscv64 and aarch64
//! it dispatches through `kernel::trap::on_trap`: a user call is answered and the stub resumes
//! the program, any other trap is reported and the stub parks (spec 036). It does not allocate.

use kernel::trap::Guard;
#[cfg(target_arch = "x86_64")]
use kernel::trap::{Entry, Frame, report, report_nested};

/// Counts trap entries: the first reports, the second says `trap: nested`, later ones park
/// silently (a console that faults on every write cannot loop).
static GUARD: Guard = Guard::new();

/// Writes the report for `frame`, `trap: nested` if one is already being written, or nothing if
/// even that trapped; then parks.
#[cfg(target_arch = "x86_64")]
fn handler<F: Frame>(frame: &mut F) -> ! {
    match GUARD.enter() {
        // A failed write is ignored: there is nowhere else to report.
        Entry::First => {
            let _ = report(&mut crate::entry::console(), frame);
        }
        Entry::Nested => {
            let _ = report_nested(&mut crate::entry::console());
        }
        Entry::Parked => {}
    }
    crate::entry::park()
}

/// The address of the instruction after the test program's first call, set by `kmain` before
/// it enters user mode (spec 036 §4.4); read with plain loads and stores only.
#[cfg(any(target_arch = "riscv64", target_arch = "aarch64"))]
static EXPECTED_PC: core::sync::atomic::AtomicU64 = core::sync::atomic::AtomicU64::new(0);

/// True once the first test call passed, so the second is expected next.
#[cfg(any(target_arch = "riscv64", target_arch = "aarch64"))]
static CHECK_PASSED: core::sync::atomic::AtomicBool = core::sync::atomic::AtomicBool::new(false);

/// Records where the program resumes after its first call, for the core's pc check.
#[cfg(all(
    feature = "boot-entry",
    any(target_arch = "riscv64", target_arch = "aarch64"),
    not(any(feature = "boot-panic", feature = "boot-fault"))
))]
pub(crate) fn set_expected_pc(pc: u64) {
    EXPECTED_PC.store(pc, core::sync::atomic::Ordering::Relaxed);
}

/// Dispatches a user call or reports a fault (spec 036 §4.1) and says whether the stub resumes or
/// parks. The test state lives in two statics, loaded and stored (no read-modify-write, lesson
/// kernel-1).
#[cfg(any(target_arch = "riscv64", target_arch = "aarch64"))]
fn handle_call<F: kernel::call::CallFrame>(frame: &mut F) -> kernel::trap::Resume {
    use core::sync::atomic::Ordering::Relaxed;
    use kernel::call::{EntryCheck, Stage};
    let mut check = EntryCheck::new(EXPECTED_PC.load(Relaxed));
    if CHECK_PASSED.load(Relaxed) {
        check.stage = Stage::Done;
    }
    let resume = kernel::trap::on_trap(
        frame,
        &GUARD,
        &mut kernel::hook::NoHooks,
        &mut check,
        &mut crate::entry::console(),
    );
    CHECK_PASSED.store(check.stage == Stage::Done, Relaxed);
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
    handler(frame)
}
