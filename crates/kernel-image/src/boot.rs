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
    #[cfg(not(any(feature = "boot-panic", feature = "boot-fault")))]
    crate::entry::park()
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

/// Prints `mm: FAIL <what>` and parks.
#[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
fn fail(console: &mut impl core::fmt::Write, what: core::fmt::Arguments<'_>) -> ! {
    // A failed write is ignored: there is nowhere else to report.
    let _ = core::fmt::Write::write_fmt(console, format_args!("mm: FAIL {what}\n"));
    crate::entry::park()
}

/// The `boot-paging` sequence (spec 033 section 4.5 to 4.6): builds tables for the image,
/// switches to them, maps a user test page, reads it back and checks the upper-half refusal.
#[cfg(all(feature = "boot-paging", target_arch = "x86_64"))]
fn paging(console: &mut impl core::fmt::Write) {
    use kernel::mem::{
        frame::Allocator,
        paging::{MapError, Mapper, Perms},
    };
    const FRAMES: usize = crate::entry::ARENA_SIZE / 4096;
    // Everything Limine provides is read before the switch.
    let Some((physical_base, virtual_base)) = crate::entry::executable_address() else {
        fail(console, format_args!("no executable address"))
    };
    let layout = crate::entry::image_layout();
    let to_phys = |v: u64| v.wrapping_sub(virtual_base).wrapping_add(physical_base);
    let arena_phys = to_phys(layout.arena_start);
    let _ = core::fmt::Write::write_fmt(
        console,
        format_args!("mm: arena phys={arena_phys:#018x} frames={FRAMES}\n"),
    );
    let Some(tables) = crate::entry::arena_tables(arena_phys) else {
        fail(console, format_args!("arena tables"))
    };
    let mut alloc = match Allocator::<FRAMES>::new(arena_phys) {
        Ok(a) => a,
        Err(e) => fail(console, format_args!("allocator: {e}")),
    };
    let root = match alloc.alloc() {
        Ok(r) => r,
        Err(e) => fail(console, format_args!("root frame: {e}")),
    };
    let mut mapper = match Mapper::new(tables, alloc, root) {
        Ok(m) => m,
        Err(e) => fail(console, format_args!("mapper: {e}")),
    };
    let supervisor = |write, execute| Perms {
        read: true,
        write,
        execute,
        user: false,
    };
    for ((start, end), perms) in [
        (layout.text, supervisor(false, true)),
        (layout.rodata, supervisor(false, false)),
        (layout.data, supervisor(true, false)),
    ] {
        let mut v = start;
        while v < end {
            if let Err(e) = mapper.map(v, to_phys(v), perms) {
                fail(console, format_args!("map {v:#x}: {e}"));
            }
            v += 4096;
        }
    }
    crate::entry::switch_tables(mapper.root());
    let _ = core::fmt::Write::write_fmt(
        console,
        format_args!("mm: tables switched cr3={:#018x}\n", mapper.root()),
    );
    // The user test page: a fresh frame, mapped user read-write, no execute.
    let frame = match mapper.allocator_mut().alloc() {
        Ok(f) => f,
        Err(e) => fail(console, format_args!("test frame: {e}")),
    };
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
    let offset = usize::try_from(frame - arena_phys).unwrap_or(usize::MAX);
    if !crate::entry::write_arena_word(offset, TEST_VALUE) {
        fail(console, format_args!("test frame outside the arena"));
    }
    let read = crate::entry::read_test_page();
    if read != TEST_VALUE {
        fail(console, format_args!("read back {read:#x}"));
    }
    let _ = core::fmt::Write::write_fmt(
        console,
        format_args!(
            "mm: user page {:#018x} -> {frame:#018x} read back {read:#018x}\n",
            crate::entry::TEST_PAGE
        ),
    );
    let upper = 0xffff_8000_0000_0000;
    let spare = match mapper.allocator_mut().alloc() {
        Ok(f) => f,
        Err(e) => fail(console, format_args!("spare frame: {e}")),
    };
    match mapper.map(upper, spare, user_rw) {
        Err(MapError::UpperHalf) => {
            let _ = core::fmt::Write::write_fmt(
                console,
                format_args!("mm: refused {upper:#018x} UpperHalf\n"),
            );
        }
        other => fail(console, format_args!("upper-half map gave {other:?}")),
    }
    let _ = core::fmt::Write::write_str(console, "mm: all checks passed\n");
}
