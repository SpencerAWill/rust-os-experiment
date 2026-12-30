//! The aarch64 `paging` scenario (spec 049 sections 3 and 4.5): checks on the final tables,
//! which every aarch64 boot has already switched to.

use crate::entry::{ActiveMapError, ActiveTables, FRAMES, TEST_PAGE};
use kernel::mem::layout::{KERNEL_OFFSET, UART_PHYS};
use kernel::mem::paging::{MapError, Perms};

/// The value written to the test pages and compared on read-back.
const TEST_VALUE: u64 = 0xa5a5_a5a5_a5a5_a5a5;

/// Prints `mm: FAIL <what>`, then the line `mm: stopped` (what `xtask run --paging` waits for, so
/// the whole failure is in the log), and parks.
pub(super) fn fail(console: &mut impl core::fmt::Write, what: core::fmt::Arguments<'_>) -> ! {
    // A failed write is ignored: there is nowhere else to report.
    let _ = writeln!(console, "mm: FAIL {what}");
    let _ = writeln!(console, "mm: stopped");
    crate::entry::park()
}

/// The `paging` scenario: reports the switch, reads RAM back through the direct map and a user
/// page back, and checks the guard page and each refusal of `ActiveTables::map`.
pub(super) fn scenario(console: &mut impl core::fmt::Write, mut tables: ActiveTables) -> ! {
    let arena_phys = tables.arena_phys();
    let _ = writeln!(console, "mm: arena phys={arena_phys:#018x} frames={FRAMES}");
    let _ = writeln!(console, "mm: tables switched ttbr1={:#018x}", tables.root());
    match tables.direct_map_round_trip(TEST_VALUE) {
        Some((virt, read)) if read == TEST_VALUE => {
            let _ = writeln!(
                console,
                "mm: direct map {virt:#018x} read back {read:#018x}"
            );
        }
        other => fail(console, format_args!("direct map gave {other:?}")),
    }
    let guard = crate::entry::guard_page();
    if let Some(mapped) = tables.translate(guard) {
        fail(console, format_args!("the guard page maps to {mapped:?}"));
    }
    let _ = writeln!(console, "mm: guard page {guard:#018x} unmapped");
    user_page(console, &mut tables);
    refusals(console, &mut tables);
    image_frame_checks(console, &mut tables);
    let _ = writeln!(console, "mm: all checks passed");
    crate::entry::park()
}

/// A user permission set, readable.
fn user(write: bool, execute: bool) -> Perms {
    Perms {
        read: true,
        write,
        execute,
        user: true,
    }
}

/// Maps the data frame at [`TEST_PAGE`], user read-write, and reads it back through that page.
fn user_page(console: &mut impl core::fmt::Write, tables: &mut ActiveTables) {
    let data = tables.data_frame();
    if let Err(e) = tables.map(TEST_PAGE, data, user(true, false)) {
        fail(console, format_args!("map test page: {e}"));
    }
    if tables.translate(TEST_PAGE) != Some((data, user(true, false))) {
        fail(console, format_args!("test page translates elsewhere"));
    }
    tables.write_data_word(TEST_VALUE);
    let Some(read) = tables.read_test_page() else {
        fail(console, format_args!("the test page is not mapped"))
    };
    if read != TEST_VALUE {
        fail(console, format_args!("read back {read:#x}"));
    }
    let _ = writeln!(
        console,
        "mm: user page {TEST_PAGE:#018x} -> {data:#018x} read back {read:#018x}"
    );
}

/// The `UpperHalf`, `TableFrame`, `NotUser` and `NotRam` refusals.
fn refusals(console: &mut impl core::fmt::Write, tables: &mut ActiveTables) {
    let data = tables.data_frame();
    // The lowest high-half address.
    let upper = KERNEL_OFFSET;
    match tables.map(upper, data, user(true, false)) {
        Err(ActiveMapError::Map(MapError::UpperHalf)) => {
            let _ = writeln!(console, "mm: refused {upper:#018x} UpperHalf");
        }
        other => fail(console, format_args!("upper-half map gave {other:?}")),
    }
    // A table frame (the high root, and one just allocated) is refused, even user read-write.
    let spare = match tables.alloc_frame() {
        Ok(f) => f,
        Err(e) => fail(console, format_args!("spare frame: {e}")),
    };
    for table in [tables.root(), spare] {
        match tables.map(TEST_PAGE + 0x1000, table, user(true, false)) {
            Err(ActiveMapError::TableFrame) => {
                let _ = writeln!(console, "mm: refused {table:#018x} TableFrame");
            }
            other => fail(console, format_args!("table-frame map gave {other:?}")),
        }
    }
    // A supervisor request is refused whatever the address and the frame.
    let supervisor = Perms {
        read: true,
        write: false,
        execute: false,
        user: false,
    };
    for (virt, phys) in [
        (TEST_PAGE + 0x1000, data),
        (upper, data),
        (upper, tables.root()),
    ] {
        match tables.map(virt, phys, supervisor) {
            Err(ActiveMapError::NotUser) => {}
            other => fail(console, format_args!("supervisor map gave {other:?}")),
        }
    }
    let _ = writeln!(console, "mm: refused {data:#018x} NotUser");
    // The UART page is not RAM: refused for every user permission pattern.
    for (write, execute) in [(false, false), (true, false), (false, true), (true, true)] {
        match tables.map(TEST_PAGE + 0x1000, UART_PHYS, user(write, execute)) {
            Err(ActiveMapError::NotRam) => {}
            other => fail(
                console,
                format_args!("UART map w={write} x={execute} gave {other:?}"),
            ),
        }
    }
    let _ = writeln!(console, "mm: refused {UART_PHYS:#018x} NotRam");
}

/// The frame the live tables give the kernel page at `virt`.
fn frame_of(console: &mut impl core::fmt::Write, tables: &mut ActiveTables, virt: u64) -> u64 {
    match tables.translate(virt) {
        Some((frame, _)) => frame,
        None => fail(console, format_args!("image page {virt:#x} is not mapped")),
    }
}

/// The `ImageFrame` checks, one line per user permission pattern (lesson kernel-7): each image
/// frame is refused; the data frame is refused when executable; a `.user_text` frame, once the
/// section has one, is refused except as user read-execute.
fn image_frame_checks(console: &mut impl core::fmt::Write, tables: &mut ActiveTables) {
    let data = tables.data_frame();
    let probes = crate::entry::image_probe_pages().map(|v| frame_of(console, tables, v));
    let user_text = crate::entry::user_text_page().map(|v| frame_of(console, tables, v));
    for (write, execute) in [(false, false), (true, false), (false, true), (true, true)] {
        let read_execute = execute && !write;
        let frames = probes
            .into_iter()
            .chain(execute.then_some(data))
            .chain(user_text.filter(|_| !read_execute));
        for frame in frames {
            match tables.map(TEST_PAGE + 0x2000, frame, user(write, execute)) {
                Err(ActiveMapError::ImageFrame) => {}
                other => fail(
                    console,
                    format_args!("image frame {frame:#x} w={write} x={execute} gave {other:?}"),
                ),
            }
        }
        let [first, ..] = probes;
        let _ = writeln!(
            console,
            "mm: refused {first:#018x} ImageFrame user=true w={write} x={execute}"
        );
    }
    if let Some(frame) = user_text
        && let Err(e) = tables.map(TEST_PAGE + 0x3000, frame, user(false, true))
    {
        fail(
            console,
            format_args!("user read-execute user-text map: {e}"),
        );
    }
}
