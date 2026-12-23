//! The trap handler: reports over the UART, then parks (spec 032 §4.5). It does not allocate.

use kernel::trap::{Entry, Frame, Guard, report, report_nested};

/// Counts trap entries: the first reports, the second says `trap: nested`, later ones park
/// silently (a console that faults on every write cannot loop).
static GUARD: Guard = Guard::new();

/// Writes the report for `frame`, `trap: nested` if one is already being written, or nothing if
/// even that trapped; then parks.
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

/// The handler `hw::install` takes: the monomorphic wrapper for this architecture's frame.
#[cfg(target_arch = "riscv64")]
pub(crate) extern "C" fn handle(frame: &mut kernel::trap::Riscv64Frame) -> ! {
    handler(frame)
}

/// The handler `hw::install` takes: the monomorphic wrapper for this architecture's frame.
#[cfg(target_arch = "aarch64")]
pub(crate) extern "C" fn handle(frame: &mut kernel::trap::Aarch64Frame) -> ! {
    handler(frame)
}

/// The handler `hw::install` takes: the monomorphic wrapper for this architecture's frame.
#[cfg(target_arch = "x86_64")]
pub(crate) extern "C" fn handle(frame: &mut kernel::trap::X86Frame) -> ! {
    handler(frame)
}
