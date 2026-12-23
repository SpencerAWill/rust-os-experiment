//! The trap handler: reports over the UART, then parks (spec 032 §4.5). It does not allocate.

use kernel::trap::{Frame, Guard, report, report_nested};

/// Set by the first trap; a trap while its report is being written is reported as nested.
static GUARD: Guard = Guard::new();

/// Writes the report for `frame`, or `trap: nested` if one is already being written, then parks.
fn handler<F: Frame>(frame: &mut F) -> ! {
    let mut console = crate::entry::console();
    // A failed write is ignored: there is nowhere else to report.
    let _ = if GUARD.enter() {
        report(&mut console, frame)
    } else {
        report_nested(&mut console)
    };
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
