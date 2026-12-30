//! The first safe Rust function of the image.

use kernel::boot_scenario::BootScenario;

#[cfg(target_arch = "x86_64")]
mod paging_checks;
#[cfg(target_arch = "aarch64")]
mod paging_checks_aarch64;
mod user_mode;

#[cfg(target_arch = "x86_64")]
use paging_checks::scenario as paging_scenario;
#[cfg(target_arch = "aarch64")]
use paging_checks_aarch64::scenario as paging_scenario;

/// Prints the boot banner and the capability demo's lines, then panics on purpose
/// (the `panic` scenario) or parks, or runs the build's other scenario. Never returns.
///
/// `dtb` is passed on, not read. On aarch64 it is `x0` on entry: measured as 0 for a bare ELF under
/// `-M virt` in M0.4, not read back by this image, and never dereferenced (see the comment on the
/// aarch64 stub in `entry::start`).
///
/// # Panics
///
/// In the `panic` scenario, always, on purpose.
pub(crate) fn kmain(hartid: usize, _dtb: usize) -> ! {
    // First, so that a fault anywhere below is reported (spec 032 R1).
    crate::entry::install_traps();
    let mut console = crate::entry::console();
    // Every aarch64 scenario runs on the final tables, not on the stub's early ones (spec 049
    // section 4.3); this is before the banner, so a failure is in the log of every run.
    #[cfg(target_arch = "aarch64")]
    let tables = match crate::entry::final_tables() {
        Ok(tables) => tables,
        Err(e) => paging_checks_aarch64::fail(&mut console, format_args!("{e}")),
    };
    #[cfg(target_arch = "x86_64")]
    if !crate::entry::base_revision_supported() {
        // A failed write is ignored: there is nowhere else to report.
        let _ = core::fmt::Write::write_str(&mut console, "unsupported Limine base revision\n");
        crate::entry::park()
    }
    // A failed write (the UART never became ready) is ignored: there is nowhere else to report.
    let _ = kernel::report::banner(
        crate::entry::ARCH,
        hartid,
        crate::entry::image_start(),
        &mut console,
    );
    // The capability table demo; a failed write is ignored for the same reason.
    let _ = kernel::cap::boot_demo(&mut console);
    match crate::SCENARIO {
        BootScenario::Normal => crate::entry::park(),
        BootScenario::Panic => panic!("deliberate"),
        BootScenario::Fault => fault(&mut console),
        #[cfg(target_arch = "aarch64")]
        BootScenario::Paging => paging_scenario(&mut console, tables),
        #[cfg(not(target_arch = "aarch64"))]
        BootScenario::Paging => paging_scenario(&mut console),
        #[cfg(target_arch = "aarch64")]
        BootScenario::Entry => user_mode::scenario(&mut console, tables),
        #[cfg(not(target_arch = "aarch64"))]
        BootScenario::Entry => user_mode::scenario(&mut console),
        BootScenario::Hext => hext_scenario(&mut console),
    }
}

/// The `fault` scenario: loads from an unmapped address, and the trap report is the test (spec 032
/// §4.6). Never returns.
fn fault(console: &mut impl core::fmt::Write) -> ! {
    let address = test_fault_address();
    let _ = core::fmt::Write::write_fmt(
        console,
        format_args!("fault test: trigger at {address:#x}\n"),
    );
    test_fault();
    // The fault does not return; if the routine does, there is nothing left to do.
    crate::entry::park()
}

/// The `paging` scenario does nothing on riscv64.
#[cfg(target_arch = "riscv64")]
fn paging_scenario(_console: &mut impl core::fmt::Write) -> ! {
    crate::entry::park()
}

/// The `hext` scenario on riscv64: reads `hstatus` and probes `hgatp` (spec 044 section 4.4).
#[cfg(target_arch = "riscv64")]
fn hext_scenario(console: &mut impl core::fmt::Write) -> ! {
    let address = hw::riscv64::hext_probe_address();
    // A failed write is ignored: there is nowhere else to report.
    let _ = kernel::hext::probe_line(address, console);
    let probe = crate::entry::hext_probe();
    let _ = kernel::hext::report(&probe, console);
    crate::entry::park()
}

/// The `hext` scenario does nothing on aarch64 and `x86_64`.
#[cfg(not(target_arch = "riscv64"))]
fn hext_scenario(_console: &mut impl core::fmt::Write) -> ! {
    crate::entry::park()
}

/// The address of this architecture's faulting instruction.
fn test_fault_address() -> usize {
    #[cfg(target_arch = "riscv64")]
    return hw::riscv64::test_fault_address();
    #[cfg(target_arch = "aarch64")]
    return hw::aarch64::test_fault_address();
    #[cfg(target_arch = "x86_64")]
    return hw::x86_64::test_fault_address();
}

/// Runs this architecture's test fault.
fn test_fault() {
    #[cfg(target_arch = "riscv64")]
    hw::riscv64::test_fault();
    #[cfg(target_arch = "aarch64")]
    hw::aarch64::test_fault();
    #[cfg(target_arch = "x86_64")]
    hw::x86_64::test_fault();
}
