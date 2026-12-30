//! The `entry` scenario: enters user mode through each architecture's own step.

/// The `entry` scenario: enters user mode through this architecture's own step. Never returns.
#[cfg(target_arch = "riscv64")]
pub(super) fn scenario(console: &mut impl core::fmt::Write) -> ! {
    enter_user(console)
}

/// The `entry` scenario on `x86_64`: the user program needs the image tables, built here silently.
#[cfg(target_arch = "x86_64")]
pub(super) fn scenario(console: &mut impl core::fmt::Write) -> ! {
    let tables = entry_tables(console);
    enter_user_pages(console, tables)
}

/// The `entry` scenario on aarch64: the user program gets its pages in the final tables, which
/// `kmain` has already switched to.
#[cfg(target_arch = "aarch64")]
pub(super) fn scenario(
    console: &mut impl core::fmt::Write,
    tables: crate::entry::ActiveTables,
) -> ! {
    enter_user_pages(console, tables)
}

/// Prints the `entry: user mode` line and enters the test program; never returns.
#[cfg(target_arch = "riscv64")]
fn enter_user(console: &mut impl core::fmt::Write) -> ! {
    use hw::riscv64 as arch;
    let pc = arch::test_user_entry();
    let sp = arch::test_user_stack_top();
    crate::trap::set_expected_pc(arch::test_user_after_call() as u64);
    // A failed write is ignored: there is nowhere else to report.
    let _ = kernel::call::write_user_mode(console, pc as u64, sp as u64);
    crate::entry::enter_user()
}

/// Prints `entry: FAIL <what>` and `entry: stopped` (what `xtask run --entry` waits for), and
/// parks.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn entry_fail(console: &mut impl core::fmt::Write, what: core::fmt::Arguments<'_>) -> ! {
    // A failed write is ignored: there is nowhere else to report.
    let _ = writeln!(console, "entry: FAIL {what}");
    let _ = writeln!(console, "{}", kernel::call::LINE_STOPPED);
    crate::entry::park()
}

/// Builds the image tables and switches to them, silently, for the `entry` scenario.
#[cfg(target_arch = "x86_64")]
fn entry_tables(console: &mut impl core::fmt::Write) -> crate::entry::ActiveTables {
    let tables = match crate::entry::image_tables() {
        Ok(t) => t,
        Err(e) => entry_fail(console, format_args!("{e}")),
    };
    match crate::entry::switch_tables(tables) {
        Some(active) => active,
        None => entry_fail(console, format_args!("the tables do not map the image")),
    }
}

/// The physical address of the `.user_text` section's first page and the address past the
/// section, after the architecture's own checks of it.
#[cfg(target_arch = "x86_64")]
fn user_text(console: &mut impl core::fmt::Write) -> (u64, u64) {
    let (text_phys, text_end) = crate::entry::user_text_phys();
    if text_end <= text_phys {
        entry_fail(console, format_args!("no .user_text section"));
    }
    (text_phys, text_end)
}

/// The physical address of the `.user_text` section's first page. Also checks that the address
/// the program faults on is the image start the banner reports.
#[cfg(target_arch = "aarch64")]
fn user_text(console: &mut impl core::fmt::Write) -> (u64, u64) {
    let image = crate::entry::image_start() as u64;
    if image != hw::aarch64::USER_FAULT_ADDRESS {
        entry_fail(
            console,
            format_args!("the program faults on another address than the image start {image:#x}"),
        );
    }
    let Some(page) = crate::entry::user_text_page() else {
        entry_fail(console, format_args!("no .user_text section"))
    };
    let phys = kernel::mem::layout::virt_to_phys(page);
    (phys, phys + kernel::mem::frame::FRAME_SIZE)
}

/// Maps the user program (`.user_text`, user read-execute) at `USER_CODE_ENTRY` and the stack
/// (the data frame, user read-write, never execute) at `USER_STACK` in the live tables (spec 038
/// section 4.6, spec 049 section 4.6), prints `entry: user mode`, records the expected pc and
/// enters user mode; never returns.
#[cfg(any(target_arch = "x86_64", target_arch = "aarch64"))]
fn enter_user_pages(
    console: &mut impl core::fmt::Write,
    mut tables: crate::entry::ActiveTables,
) -> ! {
    #[cfg(target_arch = "aarch64")]
    use hw::aarch64 as arch;
    #[cfg(target_arch = "x86_64")]
    use hw::x86_64 as arch;
    use kernel::mem::paging::Perms;
    let (text_phys, _) = user_text(console);
    // The program the stub enters is `hw_test_user`, which must be the section's first byte (it
    // is mapped at `USER_CODE_ENTRY`) and fit its one page.
    if arch::user_text_start() != arch::test_user_entry_address() {
        entry_fail(
            console,
            format_args!(
                "hw_test_user {:#x} is not the start of .user_text {:#x}",
                arch::test_user_entry_address(),
                arch::user_text_start()
            ),
        );
    }
    if arch::test_user_len() as u64 > kernel::mem::frame::FRAME_SIZE {
        entry_fail(
            console,
            format_args!(
                "the test program is {} bytes, over one page",
                arch::test_user_len()
            ),
        );
    }
    let code = Perms {
        read: true,
        write: false,
        execute: true,
        user: true,
    };
    let stack = Perms {
        read: true,
        write: true,
        execute: false,
        user: true,
    };
    #[cfg(target_arch = "x86_64")]
    let data = crate::entry::data_frame_phys();
    #[cfg(target_arch = "aarch64")]
    let data = tables.data_frame();
    for (virt, phys, perms) in [
        (arch::USER_CODE_ENTRY, text_phys, code),
        (arch::USER_STACK, data, stack),
    ] {
        if let Err(e) = tables.map(virt, phys, perms) {
            entry_fail(console, format_args!("map {virt:#x}: {e}"));
        }
        #[cfg(target_arch = "x86_64")]
        arch::invlpg(virt);
        #[cfg(target_arch = "aarch64")]
        arch::invalidate_page(virt);
        match tables.translate(virt) {
            Some((frame, p)) if frame == phys && p == perms => {}
            other => entry_fail(console, format_args!("{virt:#x} translates to {other:?}")),
        }
    }
    // The `SYSCALL` stub's canonical test must agree with the core's (R4).
    #[cfg(target_arch = "x86_64")]
    if let Err(value) = arch::canonical48_selftest() {
        entry_fail(
            console,
            format_args!("canonical48 differs between the stub and the core at {value:#x}"),
        );
    }
    crate::trap::set_expected_pc(
        arch::USER_CODE_ENTRY + arch::test_user_after_call_offset() as u64,
    );
    // A failed write is ignored: there is nowhere else to report.
    let _ = kernel::call::write_user_mode(console, arch::USER_CODE_ENTRY, arch::USER_STACK_TOP);
    crate::entry::enter_user()
}
