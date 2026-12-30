//! The aarch64 VMSAv8-64 stage 1 format for the EL1&0 regime: 4 KiB granule, 48-bit addresses,
//! one root for each half (`TTBR0_EL1` low, `TTBR1_EL1` high). Section and table numbers are
//! from the Arm ARM, DDI 0487 M.d: descriptors D8.3.1 (Tables D8-50 and D8-52), data access
//! permissions D8.4.1.2.1 (Table D8-63), execute-never D8.4.1.2.3, the Access flag D8.5.1,
//! memory attributes D8.6.1, shareability D8.6.2 (Table D8-95).

use super::{Entry, Format, Perms, sealed};

/// Bit 0, a valid descriptor.
const VALID: u64 = 1;
/// Bit 1: a table (levels 0 to 2) or a page (level 3); clear is a block above level 3.
const TABLE_OR_PAGE: u64 = 1 << 1;
/// The attribute index, bits 4:2: which `MAIR_EL1` attribute applies.
const ATTR_DEVICE: u64 = 0;
const ATTR_NORMAL: u64 = 1 << 2;
/// `AP[1]`, bit 6: EL0 has access.
const AP_EL0: u64 = 1 << 6;
/// `AP[2]`, bit 7: read-only.
const AP_READ_ONLY: u64 = 1 << 7;
/// `SH[1:0]`, bits 9:8: Inner Shareable (Device memory ignores the field).
const INNER_SHAREABLE: u64 = 0b11 << 8;
/// The Access flag, bit 10: clear would fault on first use.
const ACCESS_FLAG: u64 = 1 << 10;
/// Privileged execute-never, bit 53.
const PXN: u64 = 1 << 53;
/// Unprivileged execute-never, bit 54.
const UXN: u64 = 1 << 54;
/// Bits 47:12, the physical address of the next table or the page.
const ADDR_MASK: u64 = 0x0000_ffff_ffff_f000;

/// The `MAIR_EL1` value the entries assume (D24.2.126): attribute 0 is Device-nGnRnE (`0x00`),
/// attribute 1 is Normal memory, Inner and Outer Write-Back, Read and Write-Allocate (`0xff`).
/// Whoever turns the MMU on writes it.
pub const MAIR_EL1: u64 = 0xff << 8;

/// The aarch64 4-level format.
#[derive(Clone, Copy, Debug)]
pub struct Aarch64;

impl sealed::Sealed for Aarch64 {}

impl Format for Aarch64 {
    const ROOTS: usize = 2;
    const LEVELS: usize = 4;

    // Bits 63..48 select the half and are not a sign extension of bit 47 (D8.2.4).
    fn is_valid(virt: u64) -> bool {
        let top = virt >> 48;
        top == 0 || top == 0xffff
    }

    fn is_upper(virt: u64) -> bool {
        virt >> 63 != 0
    }

    fn phys_in_range(phys: u64) -> bool {
        phys >> 48 == 0
    }

    fn root_slot(virt: u64) -> usize {
        usize::from(Self::is_upper(virt))
    }

    // APTable, UXNTable and PXNTable stay zero: no hierarchical restriction.
    fn table_entry(next: u64) -> u64 {
        (next & ADDR_MASK) | VALID | TABLE_OR_PAGE
    }

    // nG stays zero (global): there are no ASIDs.
    fn leaf_entry(frame: u64, perms: Perms, device: bool) -> u64 {
        let memory = if device {
            ATTR_DEVICE
        } else {
            ATTR_NORMAL | INNER_SHAREABLE
        };
        let mut leaf = (frame & ADDR_MASK) | VALID | TABLE_OR_PAGE | ACCESS_FLAG | memory;
        if !perms.write {
            leaf |= AP_READ_ONLY;
        }
        if perms.user {
            leaf |= AP_EL0;
        }
        // A page executes at its own level only: never at EL1 for a user page, never at EL0 for
        // a supervisor page.
        if perms.user || !perms.execute {
            leaf |= PXN;
        }
        if !(perms.user && perms.execute) {
            leaf |= UXN;
        }
        leaf
    }

    fn decode(entry: u64, level: usize) -> Entry {
        if entry & VALID == 0 {
            return Entry::Absent;
        }
        let addr = entry & ADDR_MASK;
        if level < 3 {
            if entry & TABLE_OR_PAGE == 0 {
                return Entry::Large;
            }
            return Entry::Table {
                next: addr,
                write: true,
                user: true,
                execute: true,
            };
        }
        // At level 3 a clear bit 1 is a reserved encoding, which the MMU treats as invalid.
        if entry & TABLE_OR_PAGE == 0 {
            return Entry::Absent;
        }
        let user = entry & AP_EL0 != 0;
        let never = if user { UXN } else { PXN };
        Entry::Leaf {
            frame: addr,
            perms: Perms {
                read: true,
                write: entry & AP_READ_ONLY == 0,
                execute: entry & never == 0,
                user,
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::super::{Aarch64, MapError, Mapper, Perms, TableMemory};
    use crate::mem::frame::{Allocator, FRAME_SIZE};
    use std::vec::Vec;

    const BASE: u64 = 0x4010_0000;
    const N: usize = 32;
    const HIGH: u64 = 0xffff_0000_4000_0000;
    const LOW: u64 = 0x4000_0000;
    const ADDR: u64 = 0x0000_ffff_ffff_f000;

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

    /// [`Mem`] that keeps a copy of every table as it was at each `publish` call.
    struct Recording {
        mem: Mem,
        published: Vec<Vec<[u64; 512]>>,
    }

    impl TableMemory for Recording {
        fn table(&mut self, phys: u64) -> Option<&mut [u64; 512]> {
            self.mem.table(phys)
        }

        fn publish(&mut self) {
            self.published.push(self.mem.0.clone());
        }
    }

    #[test]
    fn a_new_table_is_published_after_zeroing_and_before_it_is_linked() {
        let alloc = Allocator::<N>::new(BASE).unwrap();
        let mem = Recording {
            mem: Mem(std::vec![[0xdead; 512]; N]),
            published: Vec::new(),
        };
        let mut m = Mapper::<Recording, N, Aarch64>::new_aarch64(mem, alloc).unwrap();
        m.map(LOW, 0x2000, rw()).unwrap();
        // Three new tables under the low root (frame 0): frames 2, 3 and 4 (frame 1 is the
        // high root), each published once.
        let published = core::mem::take(&mut m.memory().published);
        assert_eq!(published.len(), 3);
        for ((at, parent), frame) in published.iter().zip([0, 2, 3]).zip([2, 3, 4]) {
            assert_eq!(at[frame], [0; 512], "frame {frame} is zeroed");
            assert_eq!(at[parent], [0; 512], "frame {frame} is not linked yet");
        }
        // No new table, no call.
        m.map(LOW + FRAME_SIZE, 0x3000, rw()).unwrap();
        assert_eq!(m.memory().published.len(), 0);
    }

    type M = Mapper<Mem, N, Aarch64>;

    fn mapper() -> M {
        let alloc = Allocator::<N>::new(BASE).unwrap();
        M::new_aarch64(Mem(std::vec![[0xdead; 512]; N]), alloc).unwrap()
    }

    #[allow(clippy::fn_params_excessive_bools)] // the four flags of `Perms`
    fn p(read: bool, write: bool, execute: bool, user: bool) -> Perms {
        Perms {
            read,
            write,
            execute,
            user,
        }
    }

    fn rw() -> Perms {
        p(true, true, false, false)
    }

    /// The raw entry for `virt` at `level`, walking from the root of `virt`'s half.
    fn entry(m: &mut M, virt: u64, level: usize) -> u64 {
        let mut table = if virt >> 63 == 0 {
            m.low_root()
        } else {
            m.high_root()
        };
        for l in 0..level {
            let i = (virt >> (39 - 9 * l)) & 0x1ff;
            table = m.memory().table(table).unwrap()[usize::try_from(i).unwrap()] & ADDR;
        }
        let i = (virt >> (39 - 9 * level)) & 0x1ff;
        m.memory().table(table).unwrap()[usize::try_from(i).unwrap()]
    }

    fn snapshot(m: &mut M) -> (Vec<[u64; 512]>, Allocator<N>) {
        (m.memory().0.clone(), m.allocator().clone())
    }

    fn refused_unchanged(virt: u64, phys: u64, perms: Perms, want: MapError) {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        m.map(HIGH, 0x2000, rw()).unwrap();
        let before = snapshot(&mut m);
        assert_eq!(m.map(virt, phys, perms), Err(want), "{virt:#x} {phys:#x}");
        assert!(snapshot(&mut m) == before, "a refused map changed state");
    }

    #[test]
    fn new_takes_two_zeroed_roots_from_the_allocator() {
        let mut m = mapper();
        assert_eq!(m.low_root(), BASE);
        assert_eq!(m.high_root(), BASE + FRAME_SIZE);
        assert_eq!(m.allocator().allocated(), 2);
        for root in [m.low_root(), m.high_root()] {
            assert_eq!(*m.memory().table(root).unwrap(), [0; 512]);
        }
        // One free frame is not enough.
        let mut full = Allocator::<N>::new(BASE).unwrap();
        for _ in 0..N - 1 {
            full.alloc().unwrap();
        }
        assert_eq!(
            M::new_aarch64(Mem(std::vec![[0; 512]; N]), full).err(),
            Some(MapError::OutOfFrames)
        );
        // Memory that holds only the first root.
        let alloc = Allocator::<N>::new(BASE).unwrap();
        assert_eq!(
            M::new_aarch64(Mem(std::vec![[0; 512]; 1]), alloc).err(),
            Some(MapError::BadTable)
        );
    }

    #[test]
    fn refuses_unreadable() {
        refused_unchanged(
            0x5000_0000,
            0x3000,
            p(false, false, false, false),
            MapError::Unreadable,
        );
    }

    #[test]
    fn refuses_write_execute() {
        refused_unchanged(
            0x5000_0000,
            0x3000,
            p(true, true, true, false),
            MapError::WriteExecute,
        );
    }

    #[test]
    fn refuses_misaligned() {
        refused_unchanged(0x5000_0800, 0x3000, rw(), MapError::Misaligned);
        refused_unchanged(0x5000_0000, 0x3010, rw(), MapError::Misaligned);
    }

    #[test]
    fn refuses_phys_at_bit_48_and_accepts_the_last_below() {
        for phys in [1 << 48, 1 << 52, 1 << 63] {
            refused_unchanged(0x5000_0000, phys, rw(), MapError::PhysOutOfRange);
        }
        let mut m = mapper();
        m.map(0x5000_0000, ADDR, rw()).unwrap();
        assert_eq!(m.translate(0x5000_0000), Some((ADDR, rw())));
    }

    #[test]
    fn refuses_addresses_whose_top_bits_are_mixed() {
        for virt in [
            0x0001_0000_0000_0000,
            0x8000_0000_0000_0000,
            0xfffe_0000_0000_0000,
        ] {
            refused_unchanged(virt, 0x3000, rw(), MapError::NonCanonical);
        }
        // Bit 47 is not copied upwards on AArch64: each half is 48 bits wide.
        let mut m = mapper();
        for (virt, phys) in [
            (0x0000_8000_0000_0000, 0x3000),
            (0x0000_ffff_ffff_f000, 0x4000),
            (0xffff_0000_0000_0000, 0x5000),
            (0xffff_ffff_ffff_f000, 0x6000),
        ] {
            m.map(virt, phys, rw()).unwrap();
            assert_eq!(m.translate(virt), Some((phys, rw())), "{virt:#x}");
        }
        assert_eq!(m.translate(0x0001_0000_0000_0000), None);
    }

    #[test]
    fn refuses_a_user_page_in_the_high_half() {
        refused_unchanged(
            0xffff_0000_5000_0000,
            0x3000,
            p(true, false, false, true),
            MapError::UpperHalf,
        );
    }

    #[test]
    fn refuses_already_mapped_in_each_half() {
        refused_unchanged(LOW, 0x3000, rw(), MapError::AlreadyMapped);
        refused_unchanged(HIGH, 0x3000, rw(), MapError::AlreadyMapped);
    }

    #[test]
    fn out_of_frames_mid_walk() {
        let mut m = mapper();
        for _ in 0..N - 3 {
            m.alloc_frame().unwrap();
        }
        assert_eq!(m.map(LOW, 0x2000, rw()), Err(MapError::OutOfFrames));
        assert_eq!(m.allocator().allocated(), N);
        assert_eq!(m.translate(LOW), None);
    }

    #[test]
    fn bad_table_when_the_accessor_refuses() {
        let mut m = mapper();
        let root = m.high_root();
        let outside = BASE + (N as u64 + 4) * FRAME_SIZE;
        m.memory().table(root).unwrap()[0] = outside | 0b11;
        assert_eq!(m.map(HIGH, 0x2000, rw()), Err(MapError::BadTable));
    }

    #[test]
    fn a_block_entry_is_refused() {
        for level in 1..3 {
            let mut m = mapper();
            m.map(LOW, 0x2000, rw()).unwrap();
            let mut table = m.low_root();
            for l in 0..level {
                let i = usize::try_from((LOW >> (39 - 9 * l)) & 0x1ff).unwrap();
                table = m.memory().table(table).unwrap()[i] & ADDR;
            }
            let i = usize::try_from((LOW >> (39 - 9 * level)) & 0x1ff).unwrap();
            m.memory().table(table).unwrap()[i] &= !0b10;
            assert_eq!(m.translate(LOW), None, "level {level}");
            assert_eq!(
                m.map(LOW + FRAME_SIZE, 0x3000, rw()),
                Err(MapError::BadTable),
                "level {level}"
            );
        }
    }

    #[test]
    fn each_check_beats_the_next_one() {
        const USER_HIGH: u64 = 0xffff_0000_4000_0000;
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
            (rw(), 0x5000_0800, 1 << 48, MapError::Misaligned),
            (
                rw(),
                0x0001_0000_0000_0000,
                1 << 48,
                MapError::PhysOutOfRange,
            ),
            (
                p(true, false, false, true),
                0x8000_0000_0000_0000,
                0x3000,
                MapError::NonCanonical,
            ),
            (
                p(true, false, false, true),
                USER_HIGH,
                0x3000,
                MapError::UpperHalf,
            ),
        ];
        for (perms, virt, phys, want) in cases {
            refused_unchanged(virt, phys, perms, want);
        }
    }

    #[test]
    fn map_then_translate_every_permission_set() {
        let mut m = mapper();
        for (base, users) in [(LOW, [false, true].as_slice()), (HIGH, &[false])] {
            let mut virt = base;
            for &user in users {
                for (write, execute) in [(false, false), (true, false), (false, true)] {
                    let perms = p(true, write, execute, user);
                    let phys = 0x8000_0000 + (virt & ADDR);
                    m.map(virt, phys, perms).unwrap();
                    assert_eq!(m.translate(virt), Some((phys, perms)));
                    assert_eq!(m.translate(virt + 0x123), Some((phys, perms)));
                    virt += FRAME_SIZE;
                }
            }
        }
    }

    /// Bit positions from Arm ARM DDI 0487 Table D8-52, written out here rather than taken from
    /// the code under test.
    #[test]
    fn descriptor_bits() {
        const AF: u64 = 1 << 10;
        const PXN: u64 = 1 << 53;
        const UXN: u64 = 1 << 54;
        const AP1_EL0: u64 = 1 << 6;
        const AP2_READ_ONLY: u64 = 1 << 7;
        const INNER_SHAREABLE: u64 = 0b11 << 8;
        const ATTR_NORMAL: u64 = 1 << 2;
        // (write, execute, user, expected AP, PXN and UXN)
        let cases = [
            (false, false, false, AP2_READ_ONLY | PXN | UXN),
            (true, false, false, PXN | UXN),
            (false, true, false, AP2_READ_ONLY | UXN),
            (false, false, true, AP2_READ_ONLY | AP1_EL0 | PXN | UXN),
            (true, false, true, AP1_EL0 | PXN | UXN),
            (false, true, true, AP2_READ_ONLY | AP1_EL0 | PXN),
        ];
        for (write, execute, user, bits) in cases {
            let mut m = mapper();
            m.map(LOW, 0x2000, p(true, write, execute, user)).unwrap();
            let want = 0x2000 | 0b11 | AF | INNER_SHAREABLE | ATTR_NORMAL | bits;
            assert_eq!(
                entry(&mut m, LOW, 3),
                want,
                "w={write} x={execute} u={user}"
            );
            // Table descriptors: the next table's address and nothing else (no APTable, no XN).
            for level in 0..3 {
                let e = entry(&mut m, LOW, level);
                assert_eq!(e & !ADDR, 0b11, "level {level}");
            }
        }
    }

    #[test]
    fn each_half_has_its_own_root() {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        // The same table indices in the other half are still free.
        assert_eq!(m.translate(HIGH), None);
        let high = m.high_root();
        assert_eq!(*m.memory().table(high).unwrap(), [0; 512]);
        m.map(HIGH, 0x3000, rw()).unwrap();
        assert_eq!(m.translate(LOW), Some((0x2000, rw())));
        assert_eq!(m.translate(HIGH), Some((0x3000, rw())));
        // Two roots and three tables under each, all from the one allocator.
        assert_eq!(m.allocator().allocated(), 8);
    }

    #[test]
    fn device_mapping() {
        const UART: u64 = 0x0900_0000;
        let virt = 0xffff_0000_0900_0000;
        let mut m = mapper();
        m.map_device(virt, UART, rw()).unwrap();
        assert_eq!(m.translate(virt), Some((UART, rw())));
        // Attribute index 0, no shareability, AF, never executable at either level.
        let want = UART | 0b11 | (1 << 10) | (1 << 53) | (1 << 54);
        assert_eq!(entry(&mut m, virt, 3), want);
        assert_eq!(super::super::MAIR_EL1 & 0xff, 0x00, "attribute 0 is Device");
        assert_eq!((super::super::MAIR_EL1 >> 8) & 0xff, 0xff, "1 is Normal WB");
    }

    #[test]
    fn device_mapping_refuses_user_and_execute_and_keeps_the_other_checks() {
        let mut m = mapper();
        let before = snapshot(&mut m);
        let virt = 0x5000_0000;
        for perms in [p(true, false, false, true), p(true, false, true, false)] {
            assert_eq!(
                m.map_device(virt, 0x3000, perms),
                Err(MapError::DeviceAccess)
            );
        }
        assert_eq!(
            m.map_device(virt + 1, 0x3000, rw()),
            Err(MapError::Misaligned)
        );
        assert!(snapshot(&mut m) == before, "a refused map changed state");
    }
}
