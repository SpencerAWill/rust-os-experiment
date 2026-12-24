//! The first safe Rust function of the image.

// `boot-paging` does nothing on aarch64 and riscv64 (they run with translation off, spec 033 R9):
// not a `compile_error!`, because CI lints every crate with `--all-features` on all three targets.
// `xtask run --paging` refuses those architectures.

/// Prints the boot banner and the capability demo's lines, then panics on purpose
/// (`boot-panic`) or parks. Never returns.
///
/// `dtb` is passed on, not read. On aarch64 it is `x0` on entry: measured as 0 for a bare ELF under
/// `-M virt` in M0.4, not read back by this image, and never dereferenced (see the comment on the
/// aarch64 stub in `entry`).
///
/// # Panics
///
/// With the `boot-panic` feature, always, on purpose.
pub(crate) fn kmain(hartid: usize, _dtb: usize) -> ! {
    // First, so that a fault anywhere below is reported (spec 032 R1).
    crate::entry::install_traps();
    let mut console = crate::entry::console();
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
    #[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
    paging(&mut console);
    // `boot-fault` wins over `boot-panic`: the fault is the test (spec 032 §4.6).
    #[cfg(feature = "boot-fault")]
    {
        let address = test_fault_address();
        let _ = core::fmt::Write::write_fmt(
            &mut console,
            format_args!("fault test: trigger at {address:#x}\n"),
        );
        test_fault();
        // The fault does not return; if the routine does, there is nothing left to do.
        crate::entry::park()
    }
    #[cfg(all(feature = "boot-panic", not(feature = "boot-fault")))]
    panic!("deliberate");
    // `boot-entry` yields to `boot-fault` and `boot-panic` (spec 036 §4.6).
    #[cfg(all(
        feature = "boot-entry",
        any(target_arch = "riscv64", target_arch = "aarch64"),
        not(any(feature = "boot-panic", feature = "boot-fault"))
    ))]
    enter_user(&mut console);
    #[cfg(not(any(
        feature = "boot-panic",
        feature = "boot-fault",
        all(
            feature = "boot-entry",
            any(target_arch = "riscv64", target_arch = "aarch64")
        )
    )))]
    crate::entry::park()
}

/// Prints the `entry: user mode` line and enters the test program; never returns.
#[cfg(all(
    feature = "boot-entry",
    any(target_arch = "riscv64", target_arch = "aarch64"),
    not(any(feature = "boot-panic", feature = "boot-fault"))
))]
fn enter_user(console: &mut impl core::fmt::Write) -> ! {
    #[cfg(target_arch = "aarch64")]
    use hw::aarch64 as arch;
    #[cfg(target_arch = "riscv64")]
    use hw::riscv64 as arch;
    let pc = arch::test_user_entry();
    let sp = arch::test_user_stack_top();
    crate::trap::set_expected_pc(arch::test_user_after_call() as u64);
    // A failed write is ignored: there is nowhere else to report.
    let _ = kernel::call::write_user_mode(console, pc as u64, sp as u64);
    crate::entry::enter_user()
}

/// The address of this architecture's faulting instruction.
#[cfg(feature = "boot-fault")]
fn test_fault_address() -> usize {
    #[cfg(target_arch = "riscv64")]
    return hw::riscv64::test_fault_address();
    #[cfg(target_arch = "aarch64")]
    return hw::aarch64::test_fault_address();
    #[cfg(target_arch = "x86_64")]
    return hw::x86_64::test_fault_address();
}

/// Runs this architecture's test fault.
#[cfg(feature = "boot-fault")]
fn test_fault() {
    #[cfg(target_arch = "riscv64")]
    hw::riscv64::test_fault();
    #[cfg(target_arch = "aarch64")]
    hw::aarch64::test_fault();
    #[cfg(target_arch = "x86_64")]
    hw::x86_64::test_fault();
}

/// The value written to the test page and compared on read-back (one constant for both).
#[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
const TEST_VALUE: u64 = 0xa5a5_a5a5_a5a5_a5a5;

/// Prints `mm: FAIL <what>`, then the line `mm: stopped` (what `xtask run --paging` waits for, so
/// the whole failure is in the log), and parks.
#[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
fn fail(console: &mut impl core::fmt::Write, what: core::fmt::Arguments<'_>) -> ! {
    // A failed write is ignored: there is nowhere else to report.
    let _ = writeln!(console, "mm: FAIL {what}");
    let _ = writeln!(console, "mm: stopped");
    crate::entry::park()
}

/// The `ImageFrame` checks of [`paging`]: user, writable and executable mappings of image frames
/// are refused, a read-only supervisor mapping is allowed.
#[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
fn image_frame_checks(
    console: &mut impl core::fmt::Write,
    mapper: &mut crate::entry::ActiveTables,
    data_frame: u64,
) {
    use crate::entry::ActiveMapError;
    use kernel::mem::paging::Perms;
    // A user mapping of an image frame (text, a data-section frame, then the last image frame
    // below the arena) is refused. The physical addresses come from the live tables, not from
    // the check itself.
    let layout = crate::entry::image_layout();
    let user_rw = Perms {
        read: true,
        write: true,
        execute: false,
        user: true,
    };
    for virt in [layout.text.0, layout.data.0, layout.arena_start - 0x1000] {
        let Some((image_frame, _)) = mapper.translate(virt) else {
            fail(console, format_args!("image page {virt:#x} is not mapped"))
        };
        match mapper.map(crate::entry::TEST_PAGE + 0x2000, image_frame, user_rw) {
            Err(ActiveMapError::ImageFrame) => {
                let _ = writeln!(
                    console,
                    "mm: refused {image_frame:#018x} ImageFrame user=true w=true x=false"
                );
            }
            other => fail(console, format_args!("image-frame map gave {other:?}")),
        }
        // A supervisor mapping that is writable or executable is refused too (no writable or
        // executable alias of the image); a read-only supervisor mapping stays allowed.
        for (write, execute) in [(true, false), (false, true), (true, true)] {
            let perms = Perms {
                read: true,
                write,
                execute,
                user: false,
            };
            match mapper.map(crate::entry::TEST_PAGE + 0x3000, image_frame, perms) {
                Err(ActiveMapError::ImageFrame) => {
                    let _ = writeln!(
                        console,
                        "mm: refused {image_frame:#018x} ImageFrame user=false w={write} x={execute}"
                    );
                }
                other => fail(
                    console,
                    format_args!("supervisor w={write} x={execute} gave {other:?}"),
                ),
            }
        }
    }
    // A read-only supervisor mapping of an image frame is allowed.
    let Some((text_frame, _)) = mapper.translate(layout.text.0) else {
        fail(console, format_args!("text page is not mapped"))
    };
    let supervisor_ro = Perms {
        read: true,
        write: false,
        execute: false,
        user: false,
    };
    if let Err(e) = mapper.map(crate::entry::TEST_PAGE + 0x4000, text_frame, supervisor_ro) {
        fail(
            console,
            format_args!("read-only supervisor image map: {e:?}"),
        );
    }
    match mapper.translate(crate::entry::TEST_PAGE + 0x4000) {
        Some((f, p)) if f == text_frame && !p.write && !p.execute && !p.user => {}
        other => fail(
            console,
            format_args!("read-only supervisor alias translates to {other:?}"),
        ),
    }
    let _ = writeln!(
        console,
        "mm: allowed {text_frame:#018x} read-only supervisor"
    );
    // The test data frame is allowed non-executable but refused executable, supervisor or user.
    for user in [false, true] {
        let perms = Perms {
            read: true,
            write: false,
            execute: true,
            user,
        };
        match mapper.map(crate::entry::TEST_PAGE + 0x5000, data_frame, perms) {
            Err(ActiveMapError::ImageFrame) => {
                let _ = writeln!(
                    console,
                    "mm: refused {data_frame:#018x} ImageFrame user={user} w=false x=true"
                );
            }
            other => fail(
                console,
                format_args!("executable data-frame map (user={user}) gave {other:?}"),
            ),
        }
    }
}

/// The `boot-paging` sequence (spec 033 section 4.5 to 4.6): builds tables for the image,
/// switches to them, maps a user test page, reads it back and checks the upper-half refusal and
/// the `TableFrame` refusals (mapping a live table frame is refused) and the `ImageFrame`
/// refusals (a user, writable or executable mapping of an image frame is refused).
#[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
fn paging(console: &mut impl core::fmt::Write) {
    use crate::entry::ActiveMapError;
    use kernel::mem::paging::{MapError, Perms};
    let tables = match crate::entry::image_tables() {
        Ok(t) => t,
        Err(e) => fail(console, format_args!("{e}")),
    };
    let arena_phys = tables.arena_phys();
    let _ = writeln!(
        console,
        "mm: arena phys={arena_phys:#018x} frames={}",
        crate::entry::FRAMES
    );
    let Some(mut mapper) = crate::entry::switch_tables(tables) else {
        fail(console, format_args!("the tables do not map the image"))
    };
    let _ = writeln!(console, "mm: tables switched cr3={:#018x}", mapper.root());
    // The user test page: the arena's data frame, mapped user read-write, no execute.
    let frame = arena_phys + crate::entry::DATA_FRAME_OFFSET as u64;
    let user_rw = Perms {
        read: true,
        write: true,
        execute: false,
        user: true,
    };
    if let Err(e) = mapper.map(crate::entry::TEST_PAGE, frame, user_rw) {
        fail(console, format_args!("map test page: {e}"));
    }
    hw::x86_64::invlpg(crate::entry::TEST_PAGE);
    if mapper.translate(crate::entry::TEST_PAGE).map(|(f, _)| f) != Some(frame) {
        fail(console, format_args!("test page translates elsewhere"));
    }
    crate::entry::write_data_word(TEST_VALUE);
    let Some(read) = mapper.read_test_page() else {
        fail(console, format_args!("the test page is not mapped"))
    };
    if read != TEST_VALUE {
        fail(console, format_args!("read back {read:#x}"));
    }
    let _ = writeln!(
        console,
        "mm: user page {:#018x} -> {frame:#018x} read back {read:#018x}",
        crate::entry::TEST_PAGE
    );
    let upper = 0xffff_8000_0000_0000;
    let spare = match mapper.alloc_frame() {
        Ok(f) => f,
        Err(e) => fail(console, format_args!("spare frame: {e}")),
    };
    match mapper.map(upper, frame, user_rw) {
        Err(ActiveMapError::Map(MapError::UpperHalf)) => {
            let _ = writeln!(console, "mm: refused {upper:#018x} UpperHalf");
        }
        other => fail(console, format_args!("upper-half map gave {other:?}")),
    }
    // A table frame (the root, and the spare just allocated) is refused, even user read-write.
    for table in [mapper.root(), spare] {
        match mapper.map(crate::entry::TEST_PAGE + 0x1000, table, user_rw) {
            Err(ActiveMapError::TableFrame) => {
                let _ = writeln!(console, "mm: refused {table:#018x} TableFrame");
            }
            other => fail(console, format_args!("table-frame map gave {other:?}")),
        }
    }
    image_frame_checks(console, &mut mapper, frame);
    let _ = writeln!(console, "mm: all checks passed");
}
