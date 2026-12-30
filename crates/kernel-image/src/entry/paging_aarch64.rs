//! The aarch64 final tables (spec 049 sections 4.3 and 4.5): building them over the arena,
//! switching to them, and the live tables' safe handle.

use core::sync::atomic::{AtomicBool, Ordering};

use kernel::mem::{
    frame::{Allocator, FRAME_SIZE, arena_contains},
    image::{ImageRanges, image_frame_allowed, user_only},
    layout::{
        ImageSpans, RAM_BASE, RAM_SIZE, UART_PHYS, in_ram, map_kernel, phys_to_virt, virt_to_phys,
    },
    paging::{Aarch64, MapError, Mapper, Perms},
};

/// The byte offset of the arena's last frame, the one data frame. It is outside the range the
/// page-table memory gets, so it can never be a table frame.
const DATA_FRAME_OFFSET: usize = super::arena::ARENA_SIZE - 4096;

/// The number of frames the allocator covers: the arena's table frames.
pub(crate) const FRAMES: usize = DATA_FRAME_OFFSET / 4096;

/// The user address the `paging` scenario maps its test page at, in the low half.
pub(crate) const TEST_PAGE: u64 = 0x0000_0000_4000_0000;

/// The physical address of the last page of RAM: outside the image and the arena, and used by
/// nothing else (the device tree is at the start of RAM).
const DIRECT_MAP_PAGE: u64 = RAM_BASE + RAM_SIZE - FRAME_SIZE;

unsafe extern "C" {
    /// Link symbols (`aarch64.ld`); only their addresses are used.
    safe static __text_start: u8;
    safe static __text_end: u8;
    safe static __rodata_start: u8;
    safe static __rodata_end: u8;
    safe static __user_text_start: u8;
    safe static __user_text_end: u8;
    safe static __data_start: u8;
    safe static __bss_start: u8;
    safe static __guard_start: u8;
    safe static __guard_end: u8;
    safe static __stack_bottom: u8;
    safe static __stack_top: u8;
    safe static __image_end: u8;
}

/// The kernel (high-half) address of a link symbol.
fn address(symbol: &u8) -> u64 {
    core::ptr::from_ref(symbol).addr() as u64
}

/// The image's physical ranges, as `map_kernel` takes them.
fn image_spans() -> ImageSpans {
    let span = |start: &u8, end: &u8| (virt_to_phys(address(start)), virt_to_phys(address(end)));
    ImageSpans {
        text: span(&__text_start, &__text_end),
        rodata: span(&__rodata_start, &__rodata_end),
        user_text: span(&__user_text_start, &__user_text_end),
        data: span(&__data_start, &__image_end),
        guard: span(&__guard_start, &__guard_end),
    }
}

/// The kernel addresses of one page each of `.text`, `.bss` and the stack: image pages of three
/// kinds, for the `ImageFrame` checks.
pub(crate) fn image_probe_pages() -> [u64; 3] {
    [
        address(&__text_start),
        address(&__bss_start) & !(FRAME_SIZE - 1),
        address(&__stack_bottom),
    ]
}

/// The kernel address of the first page of `.user_text`, or `None` while the section is empty.
pub(crate) fn user_text_page() -> Option<u64> {
    let start = address(&__user_text_start);
    (start < address(&__user_text_end)).then_some(start)
}

/// The kernel address of the page below the stack.
pub(crate) fn guard_page() -> u64 {
    address(&__guard_start)
}

/// Set once the arena's table memory has been handed out.
static TABLES_TAKEN: AtomicBool = AtomicBool::new(false);

/// The mapper type of the final tables.
type ImageMapper = Mapper<hw::aarch64::ArenaTables, FRAMES, Aarch64>;

/// Why [`final_tables`] could not build or load the tables.
#[derive(Debug)]
pub(crate) enum BuildError {
    /// The arena memory was already taken, or its physical address is not 4 KiB aligned.
    NoArena,
    /// The allocator refused the arena's physical address.
    Allocator(kernel::mem::frame::NewError),
    /// The mapper could not be created.
    Mapper(MapError),
    /// Mapping the page at the address failed.
    Map(u64, MapError),
    /// The built tables do not map the page at the address as the running image needs.
    Check(u64),
}

impl core::fmt::Display for BuildError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NoArena => f.write_str("no arena tables"),
            Self::Allocator(e) => write!(f, "allocator: {e}"),
            Self::Mapper(e) => write!(f, "mapper: {e}"),
            Self::Map(v, e) => write!(f, "map {v:#x}: {e}"),
            Self::Check(v) => write!(f, "the tables are wrong at {v:#x}"),
        }
    }
}

/// Why [`ActiveTables::map`] refused.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum ActiveMapError {
    /// Not a user mapping: the kernel's own map is built once and never changes.
    NotUser,
    /// `phys` is outside RAM: a device page, or nothing.
    NotRam,
    /// `phys` is one of the live table frames (the arena's table range).
    TableFrame,
    /// A frame of the kernel image, other than as `image_frame_allowed` permits.
    ImageFrame,
    /// `Mapper::map` refused.
    Map(MapError),
}

impl core::fmt::Display for ActiveMapError {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::NotUser => f.write_str("only user mappings can be added"),
            Self::NotRam => f.write_str("the frame is not in RAM"),
            Self::TableFrame => f.write_str("the frame is a live page table"),
            Self::ImageFrame => f.write_str("the frame belongs to the kernel image"),
            Self::Map(e) => write!(f, "{e}"),
        }
    }
}

/// The page tables `final_tables` loaded, with the mapper that built them. It exposes no access
/// to the table memory and no way to free a frame, so safe code cannot rewrite the live tables
/// behind the MMU's back.
pub(crate) struct ActiveTables {
    mapper: ImageMapper,
    ranges: ImageRanges,
    arena_phys: u64,
}

/// Builds the final tables (spec 049 section 4.3) over the arena, checks that they map the
/// running image, and switches to them. It takes no input, and hands the arena out once.
///
/// # Errors
///
/// A [`BuildError`] naming what failed; nothing is loaded then.
pub(crate) fn final_tables() -> Result<ActiveTables, BuildError> {
    let arena_phys = virt_to_phys((&raw const super::arena::ARENA).addr() as u64);
    // A load and a store, not a swap: one core, and no atomic read-modify-write (lesson
    // kernel-1).
    if TABLES_TAKEN.load(Ordering::Relaxed) {
        return Err(BuildError::NoArena);
    }
    TABLES_TAKEN.store(true, Ordering::Relaxed);
    // SAFETY: `ARENA` is the `.arena` static, `ARENA_SIZE` bytes of RAM inside the image, mapped
    // writable now by the stub's early block and after the switch by `map_kernel`, both at
    // `phys_to_virt` of its physical address. The range given is the table frames only; the one
    // other access to the arena, `write_data_word`, is to the last frame, outside it. The
    // `TABLES_TAKEN` flag makes this the only `ArenaTables` for the arena.
    let tables = unsafe { hw::aarch64::ArenaTables::new(arena_phys, DATA_FRAME_OFFSET) }
        .ok_or(BuildError::NoArena)?;
    let alloc = Allocator::<FRAMES>::new(arena_phys).map_err(BuildError::Allocator)?;
    let mut mapper = Mapper::new_aarch64(tables, alloc).map_err(BuildError::Mapper)?;
    let spans = image_spans();
    map_kernel(&mut mapper, &spans).map_err(|(v, e)| BuildError::Map(v, e))?;
    check(&mut mapper, &spans)?;
    // SAFETY: EL1 on the only core, with the MMU on and `TTBR0_EL1` still holding the stub's
    // identity map of RAM. Both roots are frames this mapper took from its allocator and zeroed;
    // the low one is empty, as `map_kernel` maps high addresses only. `check` just verified that
    // the tables under the high root map every page of the image (the code, with the vectors,
    // the data, the stack and the arena) at the address it has now, and the UART as `map_kernel`
    // does, with `map_device`; the rest of RAM is Normal memory with the attributes of the early
    // block. Interrupts and `SError` are presumed masked, as QEMU is presumed to enter the kernel
    // (not read back).
    unsafe { hw::aarch64::switch_tables(mapper.high_root(), mapper.low_root()) };
    Ok(ActiveTables {
        mapper,
        ranges: ImageRanges {
            image: (spans.text.0, spans.data.1),
            data_frame: arena_phys + DATA_FRAME_OFFSET as u64,
            user_text: spans.user_text,
        },
        arena_phys,
    })
}

/// Checks that the built tables map every page of the image at `phys_to_virt` of itself with the
/// permissions of its range, the guard page not at all and the UART, and that the running code
/// and stack are inside what was checked.
///
/// # Errors
///
/// [`BuildError::Check`] with the first wrong address.
fn check(mapper: &mut ImageMapper, spans: &ImageSpans) -> Result<(), BuildError> {
    let kernel = |write, execute| Perms {
        read: true,
        write,
        execute,
        user: false,
    };
    for ((start, end), perms) in [
        (spans.text, kernel(false, true)),
        (spans.rodata, kernel(false, false)),
        (spans.user_text, kernel(false, false)),
        ((spans.data.0, spans.guard.0), kernel(true, false)),
        ((spans.guard.1, spans.data.1), kernel(true, false)),
        ((UART_PHYS, UART_PHYS + FRAME_SIZE), kernel(true, false)),
    ] {
        let mut phys = start;
        while phys < end {
            let virt = phys_to_virt(phys);
            if mapper.translate(virt) != Some((phys, perms)) {
                return Err(BuildError::Check(virt));
            }
            phys += FRAME_SIZE;
        }
    }
    let guard = phys_to_virt(spans.guard.0);
    if mapper.translate(guard).is_some() {
        return Err(BuildError::Check(guard));
    }
    let local = 0u8;
    let stack = address(&local);
    if !(address(&__stack_bottom)..address(&__stack_top)).contains(&stack) {
        return Err(BuildError::Check(stack));
    }
    let code = final_tables as *const () as u64;
    if !(address(&__text_start)..address(&__text_end)).contains(&code) {
        return Err(BuildError::Check(code));
    }
    Ok(())
}

impl ActiveTables {
    /// The high half's root table's physical address (the value in `TTBR1_EL1`).
    pub(crate) fn root(&self) -> u64 {
        self.mapper.high_root()
    }

    /// The arena's physical address.
    pub(crate) fn arena_phys(&self) -> u64 {
        self.arena_phys
    }

    /// The physical address of the arena's data frame.
    pub(crate) fn data_frame(&self) -> u64 {
        self.ranges.data_frame
    }

    /// Adds a user mapping in the low half to the live tables (spec 049 section 4.5). Refuses,
    /// in this order: a mapping that is not for user mode, any frame outside RAM (the UART and
    /// every other device page), any frame of the arena's table range, a frame of the image other
    /// than as `image_frame_allowed` permits (the data frame, never executable; `.user_text`,
    /// user read-execute only), and whatever `Mapper::map` refuses (a high address, a mapping
    /// that exists).
    ///
    /// # Errors
    ///
    /// The first failing check, as an [`ActiveMapError`].
    pub(crate) fn map(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), ActiveMapError> {
        if !user_only(perms) {
            return Err(ActiveMapError::NotUser);
        }
        if !in_ram(phys) {
            return Err(ActiveMapError::NotRam);
        }
        if arena_contains(self.arena_phys, FRAMES, phys) {
            return Err(ActiveMapError::TableFrame);
        }
        if !image_frame_allowed(&self.ranges, phys, perms) {
            return Err(ActiveMapError::ImageFrame);
        }
        let result = self.mapper.map(virt, phys, perms);
        // Also after a failure, which can leave new tables behind.
        hw::aarch64::publish_table_writes();
        result.map_err(ActiveMapError::Map)
    }

    /// The frame and permissions `virt` translates to, if mapped.
    pub(crate) fn translate(&mut self, virt: u64) -> Option<(u64, Perms)> {
        self.mapper.translate(virt)
    }

    /// Takes one more frame from the allocator (allocation only; frames cannot be freed).
    ///
    /// # Errors
    ///
    /// [`AllocError`](kernel::mem::frame::AllocError) when no frame is free.
    pub(crate) fn alloc_frame(&mut self) -> Result<u64, kernel::mem::frame::AllocError> {
        self.mapper.alloc_frame()
    }

    /// Writes `value` to the first word of the arena's data frame (never a table frame).
    pub(crate) fn write_data_word(&mut self, value: u64) {
        let word = phys_to_virt(self.ranges.data_frame) as *mut u64;
        // SAFETY: the data frame is the arena's last, inside `ARENA`'s bytes and outside the
        // range the table memory reaches, so no table or reference overlaps it; the live tables
        // map it writable in the direct map; it is 4 KiB aligned.
        unsafe { word.write_volatile(value) };
    }

    /// Reads the first word of the test page at [`TEST_PAGE`]. `None` unless the page is mapped
    /// for user mode, readable, to the data frame.
    pub(crate) fn read_test_page(&mut self) -> Option<u64> {
        let (frame, perms) = self.mapper.translate(TEST_PAGE)?;
        if frame != self.ranges.data_frame || !perms.read || !perms.user {
            return None;
        }
        // SAFETY: the live tables are this mapper's and map `TEST_PAGE` readable to the data
        // frame (checked). EL1 may read a user page: `PSTATE.PAN` is clear (the CPU modelled,
        // a Cortex-A72, has no PAN; #302). The address is 4 KiB aligned.
        Some(unsafe { (TEST_PAGE as *const u64).read_volatile() })
    }

    /// Writes `value` to the last page of RAM through the direct map and reads it back:
    /// `(address, value read)`. `None` unless the page is mapped there, supervisor read-write.
    pub(crate) fn direct_map_round_trip(&mut self, value: u64) -> Option<(u64, u64)> {
        let virt = phys_to_virt(DIRECT_MAP_PAGE);
        let read_write = Perms {
            read: true,
            write: true,
            execute: false,
            user: false,
        };
        if self.mapper.translate(virt) != Some((DIRECT_MAP_PAGE, read_write))
            || DIRECT_MAP_PAGE < self.ranges.image.1
        {
            return None;
        }
        let word = virt as *mut u64;
        // SAFETY: the live tables map the page read-write (checked), and it is RAM above the
        // image (checked), so no Rust object is in it: the kernel uses no memory outside the
        // image, and the device tree is at the start of RAM. The address is 4 KiB aligned.
        unsafe {
            word.write_volatile(value);
            Some((virt, word.read_volatile()))
        }
    }
}
