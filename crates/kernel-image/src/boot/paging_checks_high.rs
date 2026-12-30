//! The aarch64 and riscv64 `paging` scenario (spec 049 sections 3 and 4.5, spec 050 sections 3
//! and 4.5): checks on the final tables, which every boot of those two has already switched to.

use crate::entry::{ActiveMapError, ActiveTables, FRAMES, LAYOUT, TEST_PAGE};
use kernel::mem::paging::{MapError, Perms};

/// The UART's physical address: a device page, not RAM.
const UART_PHYS: u64 = LAYOUT.devices[0];

/// A frame of the firmware's part of RAM (spec 050 section 4.1), which the core does not use.
#[cfg(target_arch = "riscv64")]
const FIRMWARE_FRAME: u64 = LAYOUT.ram_start;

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

/// The `paging` scenario: reports the switch, reads RAM back through the direct map, maps a user
/// page (and on aarch64 reads it back), and checks the guard page, each refusal of
/// `ActiveTables::map` and, on riscv64, that `sstatus.SUM` is clear.
pub(super) fn scenario(console: &mut impl core::fmt::Write, mut tables: ActiveTables) -> ! {
    let arena_phys = tables.arena_phys();
    let _ = writeln!(console, "mm: arena phys={arena_phys:#018x} frames={FRAMES}");
    #[cfg(target_arch = "aarch64")]
    let _ = writeln!(console, "mm: tables switched ttbr1={:#018x}", tables.root());
    #[cfg(target_arch = "riscv64")]
    switched(console, &tables);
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
    #[cfg(target_arch = "riscv64")]
    sum_clear(console);
    let _ = writeln!(console, "mm: all checks passed");
    crate::entry::park()
}

/// Every `(write, execute)` pair, for the checks of each user permission pattern.
const WRITE_EXECUTE: [(bool, bool); 4] =
    [(false, false), (true, false), (false, true), (true, true)];

/// A user permission set, readable.
fn user(write: bool, execute: bool) -> Perms {
    Perms {
        read: true,
        write,
        execute,
        user: true,
    }
}

/// Prints the live `satp` and fails unless it names the final root with mode Sv39 (8) and ASID 0
/// (RISC-V privileged manual 4.1.11). The early tables have the same mode and map the same
/// addresses, so no other check would notice that the switch did not happen.
#[cfg(target_arch = "riscv64")]
fn switched(console: &mut impl core::fmt::Write, tables: &ActiveTables) {
    let live = hw::riscv64::satp();
    let _ = writeln!(console, "mm: tables switched satp={live:#018x}");
    let want = (8 << 60) | (tables.root() >> 12);
    if live != want {
        fail(console, format_args!("satp is not {want:#018x}"));
    }
}

/// Checks `sstatus.SUM` (bit 18; RISC-V privileged manual 4.1.1.2): the core never reads user
/// pages.
#[cfg(target_arch = "riscv64")]
fn sum_clear(console: &mut impl core::fmt::Write) {
    let sstatus = hw::riscv64::sstatus();
    if sstatus & (1 << 18) != 0 {
        fail(console, format_args!("sstatus.SUM is set: {sstatus:#x}"));
    }
    let _ = writeln!(console, "mm: sstatus SUM clear");
}

/// Maps the data frame at [`TEST_PAGE`], user read-write, and on aarch64 reads it back through
/// that page (riscv64 cannot, with `SUM` clear: `translate` is the check).
fn user_page(console: &mut impl core::fmt::Write, tables: &mut ActiveTables) {
    let data = tables.data_frame();
    if let Err(e) = tables.map(TEST_PAGE, data, user(true, false)) {
        fail(console, format_args!("map test page: {e}"));
    }
    if tables.translate(TEST_PAGE) != Some((data, user(true, false))) {
        fail(console, format_args!("test page translates elsewhere"));
    }
    #[cfg(target_arch = "riscv64")]
    let _ = writeln!(console, "mm: user page {TEST_PAGE:#018x} -> {data:#018x}");
    #[cfg(target_arch = "aarch64")]
    read_back(console, tables);
}

/// Writes the data frame through the direct map and reads it through [`TEST_PAGE`].
#[cfg(target_arch = "aarch64")]
fn read_back(console: &mut impl core::fmt::Write, tables: &mut ActiveTables) {
    let data = tables.data_frame();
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
    let upper = LAYOUT.offset;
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
    // The UART page is not RAM.
    expect_not_ram(console, tables, UART_PHYS, "UART");
    let _ = writeln!(console, "mm: refused {UART_PHYS:#018x} NotRam");
    #[cfg(target_arch = "riscv64")]
    firmware_refusal(console, tables);
}

/// Fails unless mapping `phys` (called `what` in the failure line) is refused as `NotRam` for
/// every user permission pattern (lesson kernel-7).
fn expect_not_ram(
    console: &mut impl core::fmt::Write,
    tables: &mut ActiveTables,
    phys: u64,
    what: &str,
) {
    for (write, execute) in WRITE_EXECUTE {
        match tables.map(TEST_PAGE + 0x1000, phys, user(write, execute)) {
            Err(ActiveMapError::NotRam) => {}
            other => fail(
                console,
                format_args!("{what} map w={write} x={execute} gave {other:?}"),
            ),
        }
    }
}

/// The `NotRam` refusal of a firmware frame.
#[cfg(target_arch = "riscv64")]
fn firmware_refusal(console: &mut impl core::fmt::Write, tables: &mut ActiveTables) {
    expect_not_ram(console, tables, FIRMWARE_FRAME, "firmware");
    let _ = writeln!(console, "mm: refused {FIRMWARE_FRAME:#018x} NotRam");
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
    for (write, execute) in WRITE_EXECUTE {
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
