//! The final tables of aarch64 and riscv64 (spec 049 sections 4.3 and 4.5, spec 050 sections 4.3
//! and 4.5): building them over the arena, switching to them, and the live tables' safe handle.

use core::sync::atomic::{AtomicBool, Ordering};

use kernel::mem::{
    frame::{Allocator, FRAME_SIZE},
    image::{ImageRanges, Refusal, UserMapPolicy},
    layout::{ImageSpans, Layout},
    paging::{MapError, Mapper, Perms},
};

#[cfg(target_arch = "aarch64")]
use hw::aarch64 as arch;
#[cfg(target_arch = "riscv64")]
use hw::riscv64 as arch;

/// This architecture's direct-map layout.
#[cfg(target_arch = "aarch64")]
pub(crate) const LAYOUT: Layout = kernel::mem::layout::AARCH64;
/// This architecture's direct-map layout.
#[cfg(target_arch = "riscv64")]
pub(crate) const LAYOUT: Layout = kernel::mem::layout::RISCV64;

/// This architecture's page-table format.
#[cfg(target_arch = "aarch64")]
type ArchFormat = kernel::mem::paging::Aarch64;
/// This architecture's page-table format.
#[cfg(target_arch = "riscv64")]
type ArchFormat = kernel::mem::paging::Riscv64;

/// The byte offset of the arena's last frame, the one data frame. It is outside the range the
/// page-table memory gets, so it can never be a table frame.
const DATA_FRAME_OFFSET: usize = super::arena::ARENA_SIZE - 4096;

/// The number of frames the allocator covers: the arena's table frames.
pub(crate) const FRAMES: usize = DATA_FRAME_OFFSET / 4096;

/// The user address the `paging` scenario maps its test page at, in the low half.
pub(crate) const TEST_PAGE: u64 = 0x0000_0000_4000_0000;

/// The physical address of the last page of RAM: outside the image and the arena, and used by
/// nothing else (the device tree is at the start of RAM on aarch64, and below this page on
/// riscv64, at `0x8fe0_0000`, measured in chunk 050).
const DIRECT_MAP_PAGE: u64 = LAYOUT.ram_end - FRAME_SIZE;

unsafe extern "C" {
    /// Link symbols (`aarch64.ld`, `riscv64.ld`); only their addresses are used.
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

/// The image's physical ranges, as `Layout::map_kernel` takes them.
fn image_spans() -> ImageSpans {
    let phys = |symbol| LAYOUT.virt_to_phys(address(symbol));
    let span = |start, end| (phys(start), phys(end));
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
type ImageMapper = Mapper<arch::ArenaTables, FRAMES, ArchFormat>;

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
    policy: UserMapPolicy,
}

/// Builds the final tables (spec 049 section 4.3) over the arena, checks that they map the
/// running image, and switches to them. It takes no input, and hands the arena out once.
///
/// # Errors
///
/// A [`BuildError`] naming what failed; nothing is loaded then.
pub(crate) fn final_tables() -> Result<ActiveTables, BuildError> {
    let arena_phys = LAYOUT.virt_to_phys((&raw const super::arena::ARENA).addr() as u64);
    // A load and a store, not a swap: one core, and no atomic read-modify-write (lesson
    // kernel-1).
    if TABLES_TAKEN.load(Ordering::Relaxed) {
        return Err(BuildError::NoArena);
    }
    TABLES_TAKEN.store(true, Ordering::Relaxed);
    // SAFETY: `ARENA` is the `.arena` static, `ARENA_SIZE` bytes of RAM inside the image, mapped
    // writable now by the stub's early tables and after the switch by `map_kernel`, both at
    // `phys_to_virt` of its physical address. The range given is the table frames only; the
    // other accesses to the arena (aarch64: `write_data_word`) are to the last frame, outside it.
    // The `TABLES_TAKEN` flag makes this the only `ArenaTables` for the arena.
    let tables = unsafe { arch::ArenaTables::new(arena_phys, DATA_FRAME_OFFSET) }
        .ok_or(BuildError::NoArena)?;
    let alloc = Allocator::<FRAMES>::new(arena_phys).map_err(BuildError::Allocator)?;
    #[cfg(target_arch = "aarch64")]
    let mapper = Mapper::new_aarch64(tables, alloc);
    #[cfg(target_arch = "riscv64")]
    let mapper = Mapper::new_riscv64(tables, alloc);
    let mut mapper = mapper.map_err(BuildError::Mapper)?;
    let spans = image_spans();
    LAYOUT
        .map_kernel(&mut mapper, &spans)
        .map_err(|(v, e)| BuildError::Map(v, e))?;
    LAYOUT
        .check_kernel_map(&mut mapper, &spans)
        .map_err(BuildError::Check)?;
    check_running()?;
    #[cfg(target_arch = "aarch64")]
    // SAFETY: EL1 on the only core, with the MMU on and `TTBR0_EL1` still holding the stub's
    // identity map of RAM. Both roots are frames this mapper took from its allocator and zeroed;
    // the low one is empty, as `map_kernel` maps high addresses only. `check_kernel_map` and
    // `check_running` just verified that the tables under the high root map every page of the
    // image (the code, with the vectors, the data, the stack and the arena) at the address it has
    // now, and the UART as `map_kernel` does, with `map_device`; the rest of RAM is Normal memory
    // with the attributes of the early block. Interrupts and `SError` are presumed masked, as QEMU
    // is presumed to enter the kernel (not read back).
    unsafe {
        arch::switch_tables(mapper.high_root(), mapper.low_root());
    }
    #[cfg(target_arch = "riscv64")]
    // SAFETY: S-mode on the only hart, in Sv39 on the stub's early tables. The root is a frame
    // this mapper took from its allocator and zeroed. `check_kernel_map` and `check_running` just
    // verified that the tables under it map every page of the image (the code, with the trap
    // stub, the data, the stack and the arena) at the address it has now, and the UART, so what
    // runs next and what it accesses stay mapped.
    unsafe {
        arch::switch_tables(mapper.root());
    }
    Ok(ActiveTables {
        mapper,
        policy: UserMapPolicy {
            layout: LAYOUT,
            image: ImageRanges {
                image: (spans.text.0, spans.data.1),
                data_frame: arena_phys + DATA_FRAME_OFFSET as u64,
                user_text: spans.user_text,
            },
            tables_base: arena_phys,
            table_frames: FRAMES,
        },
    })
}

/// Checks that the running code and stack are inside the ranges `check_kernel_map` covers.
///
/// # Errors
///
/// [`BuildError::Check`] with the address that is outside.
fn check_running() -> Result<(), BuildError> {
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
    #[cfg(target_arch = "aarch64")]
    pub(crate) fn root(&self) -> u64 {
        self.mapper.high_root()
    }

    /// The one root table's physical address.
    #[cfg(target_arch = "riscv64")]
    pub(crate) fn root(&self) -> u64 {
        self.mapper.root()
    }

    /// The arena's physical address.
    pub(crate) fn arena_phys(&self) -> u64 {
        self.policy.tables_base
    }

    /// The physical address of the arena's data frame.
    pub(crate) fn data_frame(&self) -> u64 {
        self.policy.image.data_frame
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
        if let Some(refusal) = self.policy.refusal(phys, perms) {
            return Err(match refusal {
                Refusal::NotUser => ActiveMapError::NotUser,
                Refusal::NotRam => ActiveMapError::NotRam,
                Refusal::TableFrame => ActiveMapError::TableFrame,
                Refusal::ImageFrame => ActiveMapError::ImageFrame,
            });
        }
        let result = self.mapper.map(virt, phys, perms);
        // Also after a failure, which can leave new tables behind.
        arch::publish_table_writes();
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
    #[cfg(target_arch = "aarch64")]
    pub(crate) fn write_data_word(&mut self, value: u64) {
        let word = LAYOUT.phys_to_virt(self.policy.image.data_frame) as *mut u64;
        // SAFETY: the data frame is the arena's last, inside `ARENA`'s bytes and outside the
        // range the table memory reaches, so no table or reference overlaps it; the live tables
        // map it writable in the direct map; it is 4 KiB aligned.
        unsafe { word.write_volatile(value) };
    }

    /// Reads the first word of the test page at [`TEST_PAGE`]. `None` unless the page is mapped
    /// for user mode, readable, to the data frame.
    ///
    /// aarch64 only: riscv64 never sets `sstatus.SUM`, so S-mode cannot read a user page.
    #[cfg(target_arch = "aarch64")]
    pub(crate) fn read_test_page(&mut self) -> Option<u64> {
        let (frame, perms) = self.mapper.translate(TEST_PAGE)?;
        if frame != self.policy.image.data_frame || !perms.read || !perms.user {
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
        let virt = LAYOUT.phys_to_virt(DIRECT_MAP_PAGE);
        let read_write = Perms {
            read: true,
            write: true,
            execute: false,
            user: false,
        };
        if self.mapper.translate(virt) != Some((DIRECT_MAP_PAGE, read_write))
            || DIRECT_MAP_PAGE < self.policy.image.image.1
        {
            return None;
        }
        let word = virt as *mut u64;
        // SAFETY: the live tables map the page read-write (checked), and it is RAM above the
        // image (checked), so no Rust object is in it: the kernel uses no memory outside the
        // image, and nothing reads the device tree (`DIRECT_MAP_PAGE`). The address is 4 KiB
        // aligned.
        unsafe {
            word.write_volatile(value);
            Some((virt, word.read_volatile()))
        }
    }
}
