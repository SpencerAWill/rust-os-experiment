//! Page tables with 4 KiB pages only: [`Mapper::map`] and [`Mapper::translate`] over a
//! [`TableMemory`]. The walk and the checks are shared; a [`Format`] ([`X86_64`], the default,
//! [`Aarch64`] or [`Riscv64`]) says which addresses are valid, how entries are encoded, how many
//! levels there are and which root each half of the address space uses.

mod aarch64;
mod riscv64;
mod x86_64;

use core::fmt;
use core::marker::PhantomData;

use super::frame::{AllocError, Allocator, FRAME_SIZE};

pub use aarch64::{Aarch64, MAIR_EL1};
pub use riscv64::Riscv64;
pub use x86_64::X86_64;
#[cfg(test)]
use x86_64::{ADDR_MASK, HUGE, NO_EXECUTE, PRESENT, UPPER_HALF, USER, WRITABLE};

/// Shifts of the table index at levels 4, 3, 2 and 1 (every format: 4 KiB pages, 512 entries).
/// A format with fewer levels uses the last ones.
const SHIFTS: [u32; 4] = [39, 30, 21, 12];

/// The permissions of a mapped page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[allow(clippy::struct_excessive_bools)] // four independent flags, as the hardware has them
pub struct Perms {
    /// Readable. No format here maps a page unreadable, so `false` is refused.
    pub read: bool,
    /// Writable.
    pub write: bool,
    /// Executable (at the page's own privilege level).
    pub execute: bool,
    /// Reachable from user mode.
    pub user: bool,
}

/// Access to the page-table frames.
pub trait TableMemory {
    /// The page table at `phys`, or `None` if `phys` is not a table frame this memory can reach.
    fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]>;

    /// Orders the writes made to tables so far before any later write, as the table walk sees
    /// them. [`Mapper`] calls it after zeroing a new table and before writing the entry that
    /// links it, since that entry may go into a table the hardware is walking. Empty where the
    /// architecture needs no barrier for that.
    fn publish(&mut self);
}

/// Why [`Mapper::new`] or [`Mapper::map`] refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MapError {
    /// The virtual or physical address is not 4 KiB aligned.
    Misaligned,
    /// The physical address does not fit an entry: a bit is set at 52 or above (`x86_64`), or at
    /// 48 or above (aarch64).
    PhysOutOfRange,
    /// Bits 63..48 of the virtual address are not a copy of bit 47 (`x86_64`), or are neither
    /// all 0 nor all 1 (aarch64), or bits 63..38 are not all equal (riscv64).
    NonCanonical,
    /// A user page at an upper-half address.
    UpperHalf,
    /// The leaf entry is already present.
    AlreadyMapped,
    /// `read` is false.
    Unreadable,
    /// `write` and `execute` are both true.
    WriteExecute,
    /// The frame allocator ran out while walking; tables already taken stay allocated.
    OutOfFrames,
    /// The table memory refused a table (or an entry is a large or block page).
    BadTable,
    /// A device page was asked for as a user or executable page.
    DeviceAccess,
}

impl fmt::Display for MapError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Misaligned => "address is not 4 KiB aligned",
            Self::PhysOutOfRange => "physical address is out of range",
            Self::NonCanonical => "virtual address is not canonical",
            Self::UpperHalf => "a user page cannot be mapped in the upper half",
            Self::AlreadyMapped => "the page is already mapped",
            Self::Unreadable => "a page cannot be unreadable",
            Self::WriteExecute => "a page cannot be both writable and executable",
            Self::OutOfFrames => "no free frame for a page table",
            Self::BadTable => "the table memory refused a table",
            Self::DeviceAccess => "a device page cannot be a user or executable page",
        })
    }
}

impl core::error::Error for MapError {}

/// The index into the table at level `level` of a 4-level walk (0 is the root, 3 the leaf table).
fn index(virt: u64, level: usize) -> usize {
    ((virt >> SHIFTS[level]) & 0x1ff) as usize
}

/// [`index`] for level `level` of `F`'s walk (0 is the root, `F::LEVELS - 1` the leaf table).
fn index_in<F: Format>(virt: u64, level: usize) -> usize {
    index(virt, SHIFTS.len() - F::LEVELS + level)
}

/// What one table entry means at its level, as a [`Format`] decodes it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Entry {
    /// Nothing is mapped through this entry.
    Absent,
    /// The next table, and what this entry still allows below it.
    Table {
        /// The next table's physical address.
        next: u64,
        /// Writable pages are possible below.
        write: bool,
        /// User pages are possible below.
        user: bool,
        /// Executable pages are possible below.
        execute: bool,
    },
    /// A large or block page above the last level, which this module does not build.
    Large,
    /// A 4 KiB page: the last level only.
    Leaf {
        /// The page's frame.
        frame: u64,
        /// The permissions the entry itself gives.
        perms: Perms,
    },
}

mod sealed {
    /// Only this module's formats implement [`super::Format`].
    pub trait Sealed {}
}

/// An architecture's page-table entry format and address rules.
pub trait Format: sealed::Sealed {
    /// The number of root tables (1, or 2 when each half has its own).
    const ROOTS: usize;
    /// The number of table levels walked, at most 4; the leaf is in the last.
    const LEVELS: usize;
    /// Whether `virt` is an address the MMU translates.
    fn is_valid(virt: u64) -> bool;
    /// Whether the valid address `virt` is in the upper half.
    fn is_upper(virt: u64) -> bool;
    /// Whether an entry can hold the page-aligned `phys`.
    fn phys_in_range(phys: u64) -> bool;
    /// Which root (below [`Self::ROOTS`]) translates the valid address `virt`.
    fn root_slot(virt: u64) -> usize;
    /// The entry that links to the table at `next`, restricting nothing below it.
    fn table_entry(next: u64) -> u64;
    /// The leaf entry for `frame` with `perms`; `device` asks for device memory, in a format that
    /// has it.
    fn leaf_entry(frame: u64, perms: Perms, device: bool) -> u64;
    /// What `entry` at `level` (0 root, `LEVELS - 1` leaf) means.
    fn decode(entry: u64, level: usize) -> Entry;
}

/// A page-table builder over `mem`, taking table frames from `alloc`, writing the format `F`.
#[derive(Debug)]
pub struct Mapper<M: TableMemory, const FRAMES: usize, F: Format = X86_64> {
    mem: M,
    alloc: Allocator<FRAMES>,
    /// The first [`Format::ROOTS`] are in use.
    roots: [u64; 2],
    format: PhantomData<F>,
}

impl<M: TableMemory, const FRAMES: usize> Mapper<M, FRAMES, X86_64> {
    /// A mapper over `mem` whose root table is a frame it takes from `alloc` (the lowest free
    /// one); the root is zeroed.
    ///
    /// # Errors
    ///
    /// `OutOfFrames` if `alloc` has no free frame; `BadTable` if `mem` cannot reach the root.
    // `x86_64` only, so that `Mapper::new` needs no type annotation for the format.
    pub fn new(mem: M, alloc: Allocator<FRAMES>) -> Result<Self, MapError> {
        Self::with_roots(mem, alloc)
    }

    /// The physical address of the root table (the value for CR3).
    pub fn root(&self) -> u64 {
        self.roots[0]
    }
}

impl<M: TableMemory, const FRAMES: usize> Mapper<M, FRAMES, Aarch64> {
    /// A mapper over `mem` with one root table for each half, both zeroed frames it takes from
    /// `alloc`.
    ///
    /// # Errors
    ///
    /// `OutOfFrames` if `alloc` has too few free frames; `BadTable` if `mem` cannot reach a root.
    pub fn new_aarch64(mem: M, alloc: Allocator<FRAMES>) -> Result<Self, MapError> {
        Self::with_roots(mem, alloc)
    }

    /// The physical address of the low half's root table (the value for `TTBR0_EL1`).
    pub fn low_root(&self) -> u64 {
        self.roots[0]
    }

    /// The physical address of the high half's root table (the value for `TTBR1_EL1`).
    pub fn high_root(&self) -> u64 {
        self.roots[1]
    }

    /// [`Self::map`] for a page of Device-nGnRnE memory, which only a supervisor, never
    /// executable page can be. The checks are `map`'s, with `DeviceAccess` (`user` or `execute`)
    /// after `WriteExecute`.
    ///
    /// # Errors
    ///
    /// The first failing check, as a [`MapError`].
    pub fn map_device(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), MapError> {
        self.map_page(virt, phys, perms, true)
    }
}

impl<M: TableMemory, const FRAMES: usize> Mapper<M, FRAMES, Riscv64> {
    /// A mapper over `mem` whose one root table, for both halves, is a zeroed frame it takes
    /// from `alloc`.
    ///
    /// # Errors
    ///
    /// `OutOfFrames` if `alloc` has no free frame; `BadTable` if `mem` cannot reach the root.
    pub fn new_riscv64(mem: M, alloc: Allocator<FRAMES>) -> Result<Self, MapError> {
        Self::with_roots(mem, alloc)
    }

    /// The physical address of the root table (the page number for `satp`).
    pub fn root(&self) -> u64 {
        self.roots[0]
    }

    /// [`Self::map`] for a device page, which only a supervisor, never executable page can be.
    /// The entry is the same as `map`'s: Sv39 has no device bit. The checks are `map`'s, with
    /// `DeviceAccess` (`user` or `execute`) after `WriteExecute`.
    ///
    /// # Errors
    ///
    /// The first failing check, as a [`MapError`].
    pub fn map_device(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), MapError> {
        self.map_page(virt, phys, perms, true)
    }
}

impl<M: TableMemory, const FRAMES: usize, F: Format> Mapper<M, FRAMES, F> {
    /// Takes and zeroes the format's root tables.
    ///
    /// # Errors
    ///
    /// `OutOfFrames` or `BadTable`, as for `new`.
    fn with_roots(mut mem: M, mut alloc: Allocator<FRAMES>) -> Result<Self, MapError> {
        let mut roots = [0; 2];
        for root in roots.iter_mut().take(F::ROOTS) {
            *root = alloc
                .alloc()
                .map_err(|AllocError::Exhausted| MapError::OutOfFrames)?;
            *mem.table(*root).ok_or(MapError::BadTable)? = [0; 512];
        }
        Ok(Self {
            mem,
            alloc,
            roots,
            format: PhantomData,
        })
    }

    /// The frame allocator, read only.
    pub fn allocator(&self) -> &Allocator<FRAMES> {
        &self.alloc
    }

    /// Takes one more frame from the allocator, for the caller's own use. The mapper keeps the
    /// allocator, so a table frame cannot be freed behind its back.
    ///
    /// # Errors
    ///
    /// [`AllocError::Exhausted`] when no frame is free.
    pub fn alloc_frame(&mut self) -> Result<u64, AllocError> {
        self.alloc.alloc()
    }

    /// The allocator, for tests that corrupt the state on purpose.
    #[cfg(test)]
    pub(crate) fn allocator_mut(&mut self) -> &mut Allocator<FRAMES> {
        &mut self.alloc
    }

    /// The table memory, for tests that corrupt the tables on purpose.
    #[cfg(test)]
    pub(crate) fn memory(&mut self) -> &mut M {
        &mut self.mem
    }

    /// Map the 4 KiB page at `virt` to the frame at `phys` with `perms`, as normal memory.
    /// Checks run in the order `Unreadable`, `WriteExecute`, `Misaligned`, `PhysOutOfRange`,
    /// `NonCanonical`, `UpperHalf`, `AlreadyMapped`, then `OutOfFrames` and `BadTable` while
    /// walking. Only the last two can leave new tables.
    ///
    /// # Errors
    ///
    /// The first failing check, as a [`MapError`].
    pub fn map(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), MapError> {
        self.map_page(virt, phys, perms, false)
    }

    /// The body of [`Self::map`] and, for `device`, of `map_device`.
    ///
    /// # Errors
    ///
    /// The first failing check.
    fn map_page(
        &mut self,
        virt: u64,
        phys: u64,
        perms: Perms,
        device: bool,
    ) -> Result<(), MapError> {
        if !perms.read {
            return Err(MapError::Unreadable);
        }
        if perms.write && perms.execute {
            return Err(MapError::WriteExecute);
        }
        if device && (perms.user || perms.execute) {
            return Err(MapError::DeviceAccess);
        }
        if !virt.is_multiple_of(FRAME_SIZE) || !phys.is_multiple_of(FRAME_SIZE) {
            return Err(MapError::Misaligned);
        }
        if !F::phys_in_range(phys) {
            return Err(MapError::PhysOutOfRange);
        }
        if !F::is_valid(virt) {
            return Err(MapError::NonCanonical);
        }
        if perms.user && F::is_upper(virt) {
            return Err(MapError::UpperHalf);
        }
        // A read-only walk first: allocate nothing until the leaf is known to be free.
        if self.leaf_present(virt)? {
            return Err(MapError::AlreadyMapped);
        }
        let mut table = self.roots[F::root_slot(virt)];
        for level in 0..F::LEVELS - 1 {
            let i = index_in::<F>(virt, level);
            let entry = self.mem.table(table).ok_or(MapError::BadTable)?[i];
            table = match F::decode(entry, level) {
                Entry::Absent => {
                    let frame = self
                        .alloc
                        .alloc()
                        .map_err(|AllocError::Exhausted| MapError::OutOfFrames)?;
                    *self.mem.table(frame).ok_or(MapError::BadTable)? = [0; 512];
                    // The walk must not see the link before the zeros.
                    self.mem.publish();
                    self.mem.table(table).ok_or(MapError::BadTable)?[i] = F::table_entry(frame);
                    frame
                }
                Entry::Table { next, .. } => next,
                // Unreachable: `leaf_present` above already refuses a large page, and no format
                // decodes a leaf above the last level. Kept as defence.
                Entry::Large | Entry::Leaf { .. } => return Err(MapError::BadTable),
            };
        }
        self.mem.table(table).ok_or(MapError::BadTable)?[index_in::<F>(virt, F::LEVELS - 1)] =
            F::leaf_entry(phys, perms, device);
        Ok(())
    }

    /// Whether the leaf for `virt` is present; `false` as soon as a level above is not present.
    ///
    /// # Errors
    ///
    /// `BadTable` if a table cannot be reached or an entry is a large page.
    fn leaf_present(&mut self, virt: u64) -> Result<bool, MapError> {
        let mut table = self.roots[F::root_slot(virt)];
        for level in 0..F::LEVELS {
            let i = index_in::<F>(virt, level);
            let entry = self.mem.table(table).ok_or(MapError::BadTable)?[i];
            match F::decode(entry, level) {
                Entry::Absent => return Ok(false),
                Entry::Leaf { .. } => return Ok(true),
                Entry::Large => return Err(MapError::BadTable),
                Entry::Table { next, .. } => table = next,
            }
        }
        Ok(false)
    }

    /// The frame and permissions `virt` maps to, or `None` if unmapped, not a valid address, or
    /// the walk cannot be read or meets a table frame the allocator does not hold allocated. The
    /// page offset of `virt` is ignored: the result is the page's frame.
    ///
    /// The permissions are the effective ones: the leaf's, less what a table entry above it
    /// takes away (`x86_64`'s writable, user and no-execute bits). The aarch64 and riscv64 formats
    /// write no hierarchical restriction and do not read one. The memory type is not reported.
    pub fn translate(&mut self, virt: u64) -> Option<(u64, Perms)> {
        if !F::is_valid(virt) {
            return None;
        }
        let mut table = self.roots[F::root_slot(virt)];
        let (mut may_write, mut may_user, mut may_execute) = (true, true, true);
        for level in 0..F::LEVELS {
            if !self.alloc.is_allocated(table) {
                return None;
            }
            let entry = self.mem.table(table)?[index_in::<F>(virt, level)];
            match F::decode(entry, level) {
                Entry::Absent | Entry::Large => return None,
                Entry::Table {
                    next,
                    write,
                    user,
                    execute,
                } => {
                    may_write &= write;
                    may_user &= user;
                    may_execute &= execute;
                    table = next;
                }
                Entry::Leaf { frame, perms } => {
                    return Some((
                        frame,
                        Perms {
                            read: perms.read,
                            write: perms.write && may_write,
                            execute: perms.execute && may_execute,
                            user: perms.user && may_user,
                        },
                    ));
                }
            }
        }
        None
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use std::vec::Vec;

    const BASE: u64 = 0x10_0000;
    const N: usize = 32;

    struct Mem(Vec<[u64; 512]>);

    impl TableMemory for Mem {
        fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]> {
            let i = phys.checked_sub(BASE)? / FRAME_SIZE;
            if !phys.is_multiple_of(FRAME_SIZE) {
                return None;
            }
            self.0.get_mut(usize::try_from(i).ok()?)
        }

        fn publish(&mut self) {}
    }

    fn mapper() -> Mapper<Mem, N> {
        let alloc = Allocator::<N>::new(BASE).unwrap();
        // Dirty memory, to show `new` zeroes the root.
        Mapper::new(Mem(std::vec![[0xdead; 512]; N]), alloc).unwrap()
    }

    #[test]
    fn new_allocates_its_own_root() {
        let mut m = mapper();
        assert_eq!(m.root(), BASE);
        assert_eq!(m.allocator().allocated(), 1);
        let root = m.root();
        assert_eq!(*m.memory().table(root).unwrap(), [0; 512]);
        // An allocator with no free frame gives no mapper.
        let mut full = Allocator::<N>::new(BASE).unwrap();
        for _ in 0..N {
            full.alloc().unwrap();
        }
        assert_eq!(
            Mapper::new(Mem(std::vec![[0; 512]; N]), full).err(),
            Some(MapError::OutOfFrames)
        );
        // Memory that cannot reach the root frame gives none either.
        let alloc = Allocator::<N>::new(BASE + 0x1000_0000).unwrap();
        assert_eq!(
            Mapper::new(Mem(std::vec![[0; 512]; N]), alloc).err(),
            Some(MapError::BadTable)
        );
    }

    /// The root entry for `virt`, replaced by `f`.
    fn edit_root_entry(m: &mut Mapper<Mem, N>, virt: u64, f: impl FnOnce(u64) -> u64) {
        edit_entry(m, virt, 0, f);
    }

    /// The entry for `virt` at `level` (0 root, 3 leaf), replaced by `f`.
    fn edit_entry(m: &mut Mapper<Mem, N>, virt: u64, level: usize, f: impl FnOnce(u64) -> u64) {
        let mut table = m.root();
        for l in 0..level {
            table = m.memory().table(table).unwrap()[index(virt, l)] & ADDR_MASK;
        }
        let e = &mut m.memory().table(table).unwrap()[index(virt, level)];
        *e = f(*e);
    }

    #[test]
    fn upper_level_entries_of_every_level_restrict_translate() {
        let virt = 0x4000_0000;
        for level in 0..3 {
            let mut m = mapper();
            // An executable leaf, so only the upper-level NX bit can make it non-executable.
            m.map(virt, 0x2000, perms(false, true, true)).unwrap();
            assert!(m.translate(virt).unwrap().1.execute, "level {level} before");
            edit_entry(&mut m, virt, level, |e| e | NO_EXECUTE);
            assert!(!m.translate(virt).unwrap().1.execute, "level {level} NX");
            let mut m = mapper();
            m.map(virt, 0x2000, perms(true, false, true)).unwrap();
            edit_entry(&mut m, virt, level, |e| e & !WRITABLE);
            assert!(!m.translate(virt).unwrap().1.write, "level {level} W");
            let mut m = mapper();
            m.map(virt, 0x2000, perms(true, false, true)).unwrap();
            edit_entry(&mut m, virt, level, |e| e & !USER);
            assert!(!m.translate(virt).unwrap().1.user, "level {level} U");
        }
    }

    #[test]
    fn a_large_page_bit_on_an_upper_entry_is_refused_and_on_the_leaf_is_not() {
        let virt = 0x4000_0000;
        for level in 0..3 {
            let mut m = mapper();
            m.map(virt, 0x2000, perms(true, false, true)).unwrap();
            edit_entry(&mut m, virt, level, |e| e | HUGE);
            assert_eq!(m.translate(virt), None, "level {level}");
            assert_eq!(
                m.map(virt + FRAME_SIZE, 0x3000, perms(true, false, true)),
                Err(MapError::BadTable),
                "level {level}"
            );
        }
        // In a 4 KiB leaf, bit 7 is the PAT bit, not a size bit.
        let mut m = mapper();
        m.map(virt, 0x2000, perms(true, false, true)).unwrap();
        edit_entry(&mut m, virt, 3, |e| e | HUGE);
        assert_eq!(m.translate(virt).map(|(f, _)| f), Some(0x2000));
    }

    #[test]
    fn translate_applies_the_upper_level_entries() {
        let virt = 0x4000_0000;
        // Leaf: user, executable, read-only.
        let leaf = perms(false, true, true);
        let mut m = mapper();
        m.map(virt, 0x2000, leaf).unwrap();
        assert_eq!(m.translate(virt), Some((0x2000, leaf)));
        edit_root_entry(&mut m, virt, |e| e | NO_EXECUTE);
        assert!(!m.translate(virt).unwrap().1.execute);
        let mut m = mapper();
        m.map(virt, 0x2000, perms(true, false, true)).unwrap();
        edit_root_entry(&mut m, virt, |e| e & !WRITABLE);
        assert!(!m.translate(virt).unwrap().1.write);
        let mut m = mapper();
        m.map(virt, 0x2000, perms(true, false, true)).unwrap();
        edit_root_entry(&mut m, virt, |e| e & !USER);
        assert!(!m.translate(virt).unwrap().1.user);
    }

    #[test]
    fn translate_refuses_a_table_frame_that_is_not_allocated() {
        let virt = 0x4000_0000;
        let mut m = mapper();
        m.map(virt, 0x2000, perms(true, false, false)).unwrap();
        let root = m.root();
        let level3 = m.memory().table(root).unwrap()[index(virt, 0)] & ADDR_MASK;
        m.allocator_mut().free(level3).unwrap();
        assert_eq!(m.translate(virt), None);
        // Once the frame is allocated again the same tables translate.
        assert_eq!(m.alloc_frame(), Ok(level3));
        assert!(m.translate(virt).is_some());
    }

    fn perms(write: bool, execute: bool, user: bool) -> Perms {
        Perms {
            read: true,
            write,
            execute,
            user,
        }
    }

    /// The leaf entry for `virt`, found by walking the raw tables.
    fn leaf_entry(m: &mut Mapper<Mem, N>, virt: u64) -> u64 {
        let mut table = m.root();
        for level in 0..3 {
            table = m.memory().table(table).unwrap()[index(virt, level)] & ADDR_MASK;
        }
        m.memory().table(table).unwrap()[index(virt, 3)]
    }

    #[test]
    fn map_then_translate_every_permission_combination() {
        let mut m = mapper();
        let mut virt = 0x4000_0000;
        for bits in 0..8u8 {
            let p = perms(bits & 1 != 0, bits & 2 != 0, bits & 4 != 0);
            if p.write && p.execute {
                continue;
            }
            let phys = 0x8000_0000 + virt;
            m.map(virt, phys, p).unwrap();
            assert_eq!(m.translate(virt), Some((phys, p)));
            assert_eq!(m.translate(virt + 0x123), Some((phys, p)));
            let e = leaf_entry(&mut m, virt);
            assert_eq!(e & NO_EXECUTE != 0, !p.execute);
            assert_eq!(e & USER != 0, p.user);
            assert_eq!(e & WRITABLE != 0, p.write);
            assert_eq!(e & ADDR_MASK, phys);
            virt += FRAME_SIZE;
        }
    }

    #[test]
    fn intermediate_entries_are_permissive() {
        let mut m = mapper();
        m.map(0x4000_0000, 0x2000, perms(false, false, false))
            .unwrap();
        let root = m.root();
        let e = m.memory().table(root).unwrap()[index(0x4000_0000, 0)];
        assert_eq!(e & (PRESENT | WRITABLE | USER), PRESENT | WRITABLE | USER);
        assert_eq!(e & NO_EXECUTE, 0);
    }

    #[test]
    fn unmapped_translates_to_none() {
        let mut m = mapper();
        assert_eq!(m.translate(0x4000_0000), None);
        m.map(0x4000_0000, 0x2000, perms(true, false, true))
            .unwrap();
        assert_eq!(m.translate(0x4000_1000), None);
        assert_eq!(m.translate(0x8000_0000), None);
    }

    #[test]
    fn same_2mib_shares_tables() {
        let mut m = mapper();
        assert_eq!(m.allocator().allocated(), 1);
        m.map(0x4000_0000, 0x2000, perms(true, false, true))
            .unwrap();
        assert_eq!(m.allocator().allocated(), 4); // root + three tables
        m.map(0x4000_1000, 0x3000, perms(true, false, true))
            .unwrap();
        assert_eq!(m.allocator().allocated(), 4);
        m.map(0x4020_0000, 0x4000, perms(true, false, true))
            .unwrap(); // next 2 MiB: one more
        assert_eq!(m.allocator().allocated(), 5);
    }

    /// The tables and the allocator, copied.
    fn snapshot(m: &mut Mapper<Mem, N>) -> (Vec<[u64; 512]>, Allocator<N>) {
        (m.memory().0.clone(), m.allocator().clone())
    }

    /// Map once to get a populated tree, then check `virt`/`phys`/`p` is refused with `want` and
    /// that neither the tables nor the allocator changed.
    fn refused_unchanged(virt: u64, phys: u64, p: Perms, want: MapError) {
        let mut m = mapper();
        m.map(0x4000_0000, 0x2000, perms(true, false, false))
            .unwrap();
        let before = snapshot(&mut m);
        assert_eq!(m.map(virt, phys, p), Err(want));
        assert!(snapshot(&mut m) == before, "a refused map changed state");
    }

    #[test]
    fn refuses_unreadable() {
        let p = Perms {
            read: false,
            ..perms(false, false, false)
        };
        refused_unchanged(0x5000_0000, 0x3000, p, MapError::Unreadable);
    }

    #[test]
    fn refuses_write_execute() {
        refused_unchanged(
            0x5000_0000,
            0x3000,
            perms(true, true, false),
            MapError::WriteExecute,
        );
    }

    #[test]
    fn refuses_misaligned_virt() {
        refused_unchanged(
            0x5000_0800,
            0x3000,
            perms(true, false, false),
            MapError::Misaligned,
        );
    }

    #[test]
    fn refuses_misaligned_phys() {
        refused_unchanged(
            0x5000_0000,
            0x3010,
            perms(true, false, false),
            MapError::Misaligned,
        );
    }

    #[test]
    fn refuses_non_canonical() {
        for virt in [
            0x0001_0000_0000_0000,
            0x8000_0000_0000_0000,
            0xffff_0000_0000_0000,
        ] {
            refused_unchanged(
                virt,
                0x3000,
                perms(true, false, false),
                MapError::NonCanonical,
            );
        }
    }

    #[test]
    fn refuses_user_upper_half_only() {
        let virt = 0xffff_8000_0000_0000;
        refused_unchanged(virt, 0x3000, perms(true, false, true), MapError::UpperHalf);
        // The same address as a supervisor page is allowed.
        let mut m = mapper();
        m.map(virt, 0x3000, perms(true, false, false)).unwrap();
        // The last user address of the lower half is allowed too.
        m.map(UPPER_HALF - FRAME_SIZE, 0x4000, perms(true, false, true))
            .unwrap();
    }

    #[test]
    fn refuses_already_mapped() {
        refused_unchanged(
            0x4000_0000,
            0x3000,
            perms(true, false, false),
            MapError::AlreadyMapped,
        );
    }

    #[test]
    fn out_of_frames_mid_walk_keeps_the_new_table() {
        let mut m = mapper();
        // Leave exactly one free frame: the walk takes it for level 3, then needs another.
        for _ in 0..N - 2 {
            m.allocator_mut().alloc().unwrap();
        }
        assert_eq!(m.allocator().allocated(), N - 1);
        assert_eq!(
            m.map(0x4000_0000, 0x2000, perms(true, false, false)),
            Err(MapError::OutOfFrames)
        );
        // Stated in the spec (§4.4): the table taken stays allocated, and is linked from the root.
        assert_eq!(m.allocator().allocated(), N);
        let root = m.root();
        let e = m.memory().table(root).unwrap()[index(0x4000_0000, 0)];
        assert_ne!(e & PRESENT, 0);
        assert_eq!(m.translate(0x4000_0000), None);
    }

    #[test]
    fn bad_table_when_the_accessor_refuses() {
        let mut m = mapper();
        // A present root entry pointing outside the memory the accessor can reach.
        let root = m.root();
        let outside = BASE + (N as u64 + 4) * FRAME_SIZE;
        m.memory().table(root).unwrap()[index(0x4000_0000, 0)] = outside | PRESENT;
        let before = m.allocator().clone();
        assert_eq!(
            m.map(0x4000_0000, 0x2000, perms(true, false, false)),
            Err(MapError::BadTable)
        );
        // The walk found no free frame to take, so nothing was allocated.
        assert_eq!(*m.allocator(), before);
    }

    #[test]
    fn refuses_phys_out_of_range() {
        refused_unchanged(
            0x5000_0000,
            (1 << 52) | 0x1000,
            perms(true, false, false),
            MapError::PhysOutOfRange,
        );
        refused_unchanged(
            0x5000_0000,
            0xffff_ffff_ffff_f000,
            perms(true, false, false),
            MapError::PhysOutOfRange,
        );
        // The last address below bit 52 is accepted.
        let mut m = mapper();
        let top = 0x000f_ffff_ffff_f000;
        m.map(0x5000_0000, top, perms(true, false, false)).unwrap();
        assert_eq!(m.translate(0x5000_0000).map(|t| t.0), Some(top));
    }

    #[test]
    fn translate_refuses_a_non_canonical_address() {
        let mut m = mapper();
        m.map(0x4000_0000, 0x2000, perms(true, false, false))
            .unwrap();
        // Bits 63..48 are not a copy of bit 47, so the index bits alias 0x4000_0000.
        assert_eq!(m.translate(0x0001_0000_4000_0000), None);
        assert_eq!(m.translate(0xffff_0000_4000_0000), None);
        assert!(m.translate(0x4000_0000).is_some());
    }

    #[test]
    fn each_check_beats_the_next_one() {
        const UPPER: u64 = 0xffff_8000_0000_0000;
        let p = |read, write, execute, user| Perms {
            read,
            write,
            execute,
            user,
        };
        // One input per adjacent pair in the order Unreadable, WriteExecute, Misaligned,
        // PhysOutOfRange, NonCanonical, UpperHalf, AlreadyMapped: it fails exactly those two.
        let cases = [
            (
                p(false, true, true, false),
                0x5000_0000,
                0x3000,
                MapError::Unreadable,
            ),
            (
                p(true, true, true, false),
                0x5000_0800,
                0x3000,
                MapError::WriteExecute,
            ),
            (
                p(true, false, false, false),
                0x5000_0800,
                1 << 52,
                MapError::Misaligned,
            ),
            (
                p(true, false, false, false),
                0x0001_0000_0000_0000,
                1 << 52,
                MapError::PhysOutOfRange,
            ),
            (
                p(true, false, false, true),
                0xffff_0000_0000_0000,
                0x3000,
                MapError::NonCanonical,
            ),
            (
                p(true, false, false, true),
                UPPER,
                0x3000,
                MapError::UpperHalf,
            ),
        ];
        for (perms, virt, phys, want) in cases {
            let mut m = mapper();
            // `UPPER` is mapped already, so the last case also fails `AlreadyMapped`.
            m.map(UPPER, 0x2000, p(true, false, false, false)).unwrap();
            let before = snapshot(&mut m);
            assert_eq!(m.map(virt, phys, perms), Err(want), "{virt:#x} {phys:#x}");
            assert!(snapshot(&mut m) == before, "a refused map changed state");
        }
    }

    #[test]
    fn supervisor_upper_half_maps_and_translates() {
        let mut m = mapper();
        let virt = 0xffff_ffff_8000_0000;
        m.map(virt, 0x5000, perms(false, true, false)).unwrap();
        assert_eq!(m.translate(virt), Some((0x5000, perms(false, true, false))));
    }
}
