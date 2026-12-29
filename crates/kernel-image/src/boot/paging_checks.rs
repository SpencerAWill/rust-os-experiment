//! The `paging` scenario (`x86_64` only): the page-table sequence and its `ImageFrame` checks.

/// The `paging` scenario: the page-table sequence on `x86_64`, nothing on aarch64 and riscv64 (they
/// run with translation off, spec 033 R9; `xtask run --paging` refuses those architectures).
pub(super) fn scenario(console: &mut impl core::fmt::Write) -> ! {
    let _active = paging(console);
    crate::entry::park()
}

/// The value written to the test page and compared on read-back (one constant for both).
const TEST_VALUE: u64 = 0xa5a5_a5a5_a5a5_a5a5;

/// Prints `mm: FAIL <what>`, then the line `mm: stopped` (what `xtask run --paging` waits for, so
/// the whole failure is in the log), and parks.
fn fail(console: &mut impl core::fmt::Write, what: core::fmt::Arguments<'_>) -> ! {
    // A failed write is ignored: there is nowhere else to report.
    let _ = writeln!(console, "mm: FAIL {what}");
    let _ = writeln!(console, "mm: stopped");
    crate::entry::park()
}

/// The `ImageFrame` checks of [`paging`]: user, writable and executable mappings of image frames
/// are refused, a read-only supervisor mapping is allowed, and `.user_text` is allowed as user
/// read-execute only.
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
    user_text_checks(console, mapper);
}

/// The `.user_text` checks of [`image_frame_checks`], one per permission bit (spec 038 §4.6).
fn user_text_checks(console: &mut impl core::fmt::Write, mapper: &mut crate::entry::ActiveTables) {
    use crate::entry::ActiveMapError;
    use kernel::mem::paging::Perms;
    // The `.user_text` frame (spec 038 section 4.6): allowed only as user read-execute, never
    // writable (no frame has a writable alias), never executable for the supervisor, never
    // user-readable without execute. One check per permission bit.
    let (user_text, _) = crate::entry::user_text_phys();
    for (user, write, execute) in [
        (true, true, false),
        (true, true, true),
        (false, true, false),
        (false, false, true),
        (true, false, false),
    ] {
        let perms = Perms {
            read: true,
            write,
            execute,
            user,
        };
        match mapper.map(crate::entry::TEST_PAGE + 0x6000, user_text, perms) {
            Err(ActiveMapError::ImageFrame) => {
                let _ = writeln!(
                    console,
                    "mm: refused {user_text:#018x} ImageFrame user={user} w={write} x={execute}"
                );
            }
            other => fail(
                console,
                format_args!("user-text map user={user} w={write} x={execute} gave {other:?}"),
            ),
        }
    }
    let user_rx = Perms {
        read: true,
        write: false,
        execute: true,
        user: true,
    };
    if let Err(e) = mapper.map(crate::entry::TEST_PAGE + 0x6000, user_text, user_rx) {
        fail(
            console,
            format_args!("user read-execute user-text map: {e:?}"),
        );
    }
    match mapper.translate(crate::entry::TEST_PAGE + 0x6000) {
        Some((f, p)) if f == user_text && p == user_rx => {}
        other => fail(
            console,
            format_args!("user-text alias translates to {other:?}"),
        ),
    }
    let _ = writeln!(console, "mm: allowed {user_text:#018x} user read-execute");
}

/// The `paging` scenario's sequence (spec 033 section 4.5 to 4.6): builds tables for the image,
/// switches to them, maps a user test page, reads it back and checks the upper-half refusal and
/// the `TableFrame` refusals (mapping a live table frame is refused) and the `ImageFrame`
/// refusals (a user, writable or executable mapping of an image frame is refused).
fn paging(console: &mut impl core::fmt::Write) -> crate::entry::ActiveTables {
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
    mapper
}
