//! The riscv64 Sv39 format: 4 KiB pages, 39-bit addresses, one root for both halves, three
//! levels. Sections are from the RISC-V Instruction Set Manual, Volume II (privileged): PTE
//! permission bits, U, G, A and D 4.3.1 (Table 119); translation 4.3.2; Sv39 addresses and the
//! PTE layout 4.4.1 (Figures 65 to 67). A new or changed entry is relied on only after
//! `sfence.vma x0, x0` (4.2.1), which is [`super::TableMemory::publish`] on this architecture.

use super::{Entry, Format, Perms, sealed};

/// Bit 0, a valid entry.
const VALID: u64 = 1;
/// Bit 1, readable.
const READ: u64 = 1 << 1;
/// Bit 2, writable. Without `READ` the encoding is reserved.
const WRITE: u64 = 1 << 2;
/// Bit 3, executable.
const EXECUTE: u64 = 1 << 3;
/// Bit 4, reachable from U-mode.
const USER: u64 = 1 << 4;
/// Bit 5, a global mapping (4.3.1).
const GLOBAL: u64 = 1 << 5;
/// Bit 6, accessed: set from the start, so a `Svade` implementation does not fault (4.3.1).
const ACCESSED: u64 = 1 << 6;
/// Bit 7, dirty: set on writable pages for the same reason.
const DIRTY: u64 = 1 << 7;
/// Bits 53:10, the physical page number of the next table or the page (Figure 67).
const PPN_MASK: u64 = 0x003f_ffff_ffff_fc00;

/// The physical page number field for the page-aligned `phys`.
fn to_ppn(phys: u64) -> u64 {
    (phys >> 2) & PPN_MASK
}

/// The physical address an entry's page number names.
fn address(entry: u64) -> u64 {
    (entry & PPN_MASK) << 2
}

/// The riscv64 Sv39 format.
#[derive(Clone, Copy, Debug)]
pub struct Riscv64;

impl sealed::Sealed for Riscv64 {}

impl Format for Riscv64 {
    const ROOTS: usize = 1;
    const LEVELS: usize = 3;

    // Bits 63..39 must all equal bit 38 (4.4.1).
    fn is_valid(virt: u64) -> bool {
        let top = virt >> 38; // 26 bits: all zero or all one
        top == 0 || top == 0x03ff_ffff
    }

    fn is_upper(virt: u64) -> bool {
        virt >> 63 != 0
    }

    fn phys_in_range(phys: u64) -> bool {
        phys >> 56 == 0
    }

    fn root_slot(_virt: u64) -> usize {
        0
    }

    // R, W and X clear make a pointer; U, A and D are reserved there (4.3.1).
    fn table_entry(next: u64) -> u64 {
        to_ppn(next) | VALID
    }

    // There is no device bit: the platform's memory attributes decide without `Svpbmt`.
    fn leaf_entry(frame: u64, perms: Perms, _device: bool) -> u64 {
        let mut leaf = to_ppn(frame) | VALID | READ | ACCESSED;
        if perms.write {
            leaf |= WRITE | DIRTY;
        }
        if perms.execute {
            leaf |= EXECUTE;
        }
        // Kernel mappings are the same in every address space (4.3.1).
        leaf |= if perms.user { USER } else { GLOBAL };
        leaf
    }

    fn decode(entry: u64, level: usize) -> Entry {
        // `V` clear, or the reserved `W` without `R`: a page fault (4.3.2 step 3).
        if entry & VALID == 0 || entry & (READ | WRITE) == WRITE {
            return Entry::Absent;
        }
        let last = level == Self::LEVELS - 1;
        if entry & (READ | EXECUTE) == 0 {
            // A pointer; in the last table that is a page fault (4.3.2 step 4).
            if last {
                return Entry::Absent;
            }
            return Entry::Table {
                next: address(entry),
                write: true,
                user: true,
                execute: true,
            };
        }
        if !last {
            return Entry::Large;
        }
        Entry::Leaf {
            frame: address(entry),
            perms: Perms {
                read: entry & READ != 0,
                write: entry & WRITE != 0,
                execute: entry & EXECUTE != 0,
                user: entry & USER != 0,
            },
        }
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::super::{MapError, Mapper, Perms, Riscv64, TableMemory};
    use crate::mem::frame::{Allocator, FRAME_SIZE};
    use std::vec::Vec;

    const BASE: u64 = 0x8020_0000;
    const N: usize = 32;
    const HIGH: u64 = 0xffff_ffc0_4000_0000;
    const LOW: u64 = 0x4000_0000;
    /// The last frame of the 56-bit physical address space.
    const LAST: u64 = 0x00ff_ffff_ffff_f000;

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

    type M = Mapper<Mem, N, Riscv64>;

    fn mapper() -> M {
        let alloc = Allocator::<N>::new(BASE).unwrap();
        M::new_riscv64(Mem(std::vec![[0xdead; 512]; N]), alloc).unwrap()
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

    /// The table index of `virt` at `level` of Sv39 (0 is the root, 2 the leaf table).
    fn slot(virt: u64, level: usize) -> usize {
        usize::try_from((virt >> (30 - 9 * level)) & 0x1ff).unwrap()
    }

    /// The physical address an entry's PPN (bits 53:10) names.
    fn address(pte: u64) -> u64 {
        ((pte >> 10) & ((1 << 44) - 1)) << 12
    }

    /// The raw entry for `virt` at `level`.
    fn entry(m: &mut M, virt: u64, level: usize) -> u64 {
        let mut table = m.root();
        for l in 0..level {
            table = address(m.memory().table(table).unwrap()[slot(virt, l)]);
        }
        m.memory().table(table).unwrap()[slot(virt, level)]
    }

    /// Replaces the entry for `virt` at `level` by `f`.
    fn edit(m: &mut M, virt: u64, level: usize, f: impl FnOnce(u64) -> u64) {
        let mut table = m.root();
        for l in 0..level {
            table = address(m.memory().table(table).unwrap()[slot(virt, l)]);
        }
        let e = &mut m.memory().table(table).unwrap()[slot(virt, level)];
        *e = f(*e);
    }

    fn snapshot(m: &mut M) -> (Vec<[u64; 512]>, Allocator<N>) {
        (m.memory().0.clone(), m.allocator().clone())
    }

    fn with_two_pages() -> M {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        m.map(HIGH, 0x2000, rw()).unwrap();
        m
    }

    fn refused_unchanged(virt: u64, phys: u64, perms: Perms, want: MapError) {
        let mut m = with_two_pages();
        let before = snapshot(&mut m);
        assert_eq!(m.map(virt, phys, perms), Err(want), "{virt:#x} {phys:#x}");
        assert!(snapshot(&mut m) == before, "a refused map changed state");
    }

    #[test]
    fn new_takes_one_zeroed_root_from_the_allocator() {
        let mut m = mapper();
        assert_eq!(m.root(), BASE);
        assert_eq!(m.allocator().allocated(), 1);
        let root = m.root();
        assert_eq!(*m.memory().table(root).unwrap(), [0; 512]);
        let mut full = Allocator::<N>::new(BASE).unwrap();
        for _ in 0..N {
            full.alloc().unwrap();
        }
        assert_eq!(
            M::new_riscv64(Mem(std::vec![[0; 512]; N]), full).err(),
            Some(MapError::OutOfFrames)
        );
        let alloc = Allocator::<N>::new(BASE).unwrap();
        assert_eq!(
            M::new_riscv64(Mem(Vec::new()), alloc).err(),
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
    fn device_mapping_refuses_user_and_execute() {
        let mut m = with_two_pages();
        let before = snapshot(&mut m);
        for perms in [p(true, false, false, true), p(true, false, true, false)] {
            assert_eq!(
                m.map_device(0x5000_0000, 0x3000, perms),
                Err(MapError::DeviceAccess)
            );
        }
        assert_eq!(
            m.map_device(0x5000_0001, 0x3000, rw()),
            Err(MapError::Misaligned)
        );
        assert!(snapshot(&mut m) == before, "a refused map changed state");
    }

    #[test]
    fn refuses_misaligned() {
        refused_unchanged(0x5000_0800, 0x3000, rw(), MapError::Misaligned);
        refused_unchanged(0x5000_0000, 0x3010, rw(), MapError::Misaligned);
    }

    #[test]
    fn refuses_phys_at_bit_56_and_accepts_the_last_below() {
        for phys in [1 << 56, 1 << 60, 1 << 63] {
            refused_unchanged(0x5000_0000, phys, rw(), MapError::PhysOutOfRange);
        }
        let mut m = mapper();
        m.map(0x5000_0000, LAST, rw()).unwrap();
        assert_eq!(m.translate(0x5000_0000), Some((LAST, rw())));
    }

    #[test]
    fn refuses_addresses_whose_bits_63_to_38_differ() {
        for virt in [
            0x0000_0040_0000_0000,
            0x8000_0000_0000_0000,
            0xffff_ff80_0000_0000,
        ] {
            refused_unchanged(virt, 0x3000, rw(), MapError::NonCanonical);
            assert_eq!(mapper().translate(virt), None);
        }
        let mut m = mapper();
        for (virt, phys) in [
            (0x0000_003f_ffff_f000, 0x3000),
            (0xffff_ffc0_0000_0000, 0x4000),
            (0xffff_ffff_ffff_f000, 0x5000),
        ] {
            m.map(virt, phys, rw()).unwrap();
            assert_eq!(m.translate(virt), Some((phys, rw())), "{virt:#x}");
        }
    }

    #[test]
    fn refuses_a_user_page_in_the_high_half() {
        refused_unchanged(
            0xffff_ffc0_5000_0000,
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
        for _ in 0..N - 2 {
            m.alloc_frame().unwrap();
        }
        assert_eq!(m.map(LOW, 0x2000, rw()), Err(MapError::OutOfFrames));
        assert_eq!(m.allocator().allocated(), N);
        assert_eq!(m.translate(LOW), None);
    }

    #[test]
    fn bad_table_when_the_accessor_refuses() {
        let mut m = mapper();
        let root = m.root();
        let outside = BASE + (N as u64 + 4) * FRAME_SIZE;
        m.memory().table(root).unwrap()[slot(HIGH, 0)] = ((outside >> 12) << 10) | 1;
        assert_eq!(m.map(HIGH, 0x2000, rw()), Err(MapError::BadTable));
    }

    #[test]
    fn each_check_beats_the_next_one() {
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
            (rw(), 0x5000_0800, 1 << 56, MapError::Misaligned),
            (
                rw(),
                0x0000_0040_0000_0000,
                1 << 56,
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
                HIGH,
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
                    let phys = 0x8000_0000 + (virt & 0xffff_f000);
                    m.map(virt, phys, perms).unwrap();
                    assert_eq!(m.translate(virt), Some((phys, perms)));
                    assert_eq!(m.translate(virt + 0x123), Some((phys, perms)));
                    virt += FRAME_SIZE;
                }
            }
        }
    }

    /// Bit positions from the RISC-V privileged manual, Figure 67 (Sv39 page table entry),
    /// written out here rather than taken from the code under test.
    #[test]
    fn pte_bits() {
        const V: u64 = 1;
        const R: u64 = 1 << 1;
        const W: u64 = 1 << 2;
        const X: u64 = 1 << 3;
        const U: u64 = 1 << 4;
        const G: u64 = 1 << 5;
        const A: u64 = 1 << 6;
        const D: u64 = 1 << 7;
        const PHYS: u64 = 0x00ab_cdef_1234_5000;
        // (write, execute, user, expected bits besides V, R and A)
        let cases = [
            (false, false, false, G),
            (true, false, false, W | G | D),
            (false, true, false, X | G),
            (false, false, true, U),
            (true, false, true, W | U | D),
            (false, true, true, X | U),
        ];
        for (write, execute, user, bits) in cases {
            let mut m = mapper();
            m.map(LOW, PHYS, p(true, write, execute, user)).unwrap();
            let want = ((PHYS >> 12) << 10) | V | R | A | bits;
            assert_eq!(
                entry(&mut m, LOW, 2),
                want,
                "w={write} x={execute} u={user}"
            );
            // Pointers: V and the next table's PPN only (no R, W, X, U, A, D or G).
            for level in 0..2 {
                let e = entry(&mut m, LOW, level);
                assert_eq!(e, ((address(e) >> 12) << 10) | V, "level {level}");
            }
        }
    }

    #[test]
    fn one_root_serves_both_halves() {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        assert_eq!(m.translate(HIGH), None);
        m.map(HIGH, 0x3000, rw()).unwrap();
        let root = m.root();
        let table = m.memory().table(root).unwrap();
        let used: Vec<usize> = (0..512).filter(|&i| table[i] != 0).collect();
        assert_eq!(used, [1, 257]);
        assert_eq!(m.translate(LOW), Some((0x2000, rw())));
        assert_eq!(m.translate(HIGH), Some((0x3000, rw())));
    }

    #[test]
    fn the_walk_has_three_levels() {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        // The root and two tables below it, the leaf in the second.
        assert_eq!(m.allocator().allocated(), 3);
        assert_eq!(address(entry(&mut m, LOW, 2)), 0x2000);
    }

    #[test]
    fn a_new_table_is_published_after_zeroing_and_before_it_is_linked() {
        let alloc = Allocator::<N>::new(BASE).unwrap();
        let mem = Recording {
            mem: Mem(std::vec![[0xdead; 512]; N]),
            published: Vec::new(),
        };
        let mut m = Mapper::<Recording, N, Riscv64>::new_riscv64(mem, alloc).unwrap();
        m.map(LOW, 0x2000, rw()).unwrap();
        // Two new tables under the root (frame 0): frames 1 and 2.
        let published = core::mem::take(&mut m.memory().published);
        assert_eq!(published.len(), 2);
        for ((at, parent), frame) in published.iter().zip([0, 1]).zip([1, 2]) {
            assert_eq!(at[frame], [0; 512], "frame {frame} is zeroed");
            assert_eq!(at[parent], [0; 512], "frame {frame} is not linked yet");
        }
        m.map(LOW + FRAME_SIZE, 0x3000, rw()).unwrap();
        assert_eq!(m.memory().published.len(), 0);
    }

    #[test]
    fn write_without_read_is_absent() {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        edit(&mut m, LOW, 2, |e| e & !0b10);
        assert_eq!(m.translate(LOW), None);
        for level in 0..2 {
            let mut m = mapper();
            m.map(LOW, 0x2000, rw()).unwrap();
            edit(&mut m, LOW, level, |e| e | 0b100);
            assert_eq!(m.translate(LOW), None, "level {level}");
        }
    }

    #[test]
    fn a_pointer_in_the_last_table_is_absent() {
        let mut m = mapper();
        m.map(LOW, 0x2000, rw()).unwrap();
        edit(&mut m, LOW, 2, |e| e & !0b1110);
        assert_eq!(m.translate(LOW), None);
    }

    #[test]
    fn a_large_leaf_is_refused() {
        // R alone, and X alone: either makes the entry a leaf.
        for bit in [0b10, 0b1000] {
            for level in 0..2 {
                let mut m = mapper();
                m.map(LOW, 0x2000, rw()).unwrap();
                edit(&mut m, LOW, level, |e| e | bit);
                assert_eq!(m.translate(LOW), None, "level {level}");
                assert_eq!(
                    m.map(LOW + FRAME_SIZE, 0x3000, rw()),
                    Err(MapError::BadTable),
                    "level {level}"
                );
            }
        }
    }

    #[test]
    fn device_mapping_has_the_bits_of_map() {
        const UART: u64 = 0x1000_0000;
        let virt = 0xffff_ffc0_1000_0000;
        let mut m = mapper();
        m.map_device(virt, UART, rw()).unwrap();
        assert_eq!(m.translate(virt), Some((UART, rw())));
        let mut plain = mapper();
        plain.map(virt, UART, rw()).unwrap();
        assert_eq!(entry(&mut m, virt, 2), entry(&mut plain, virt, 2));
    }
}
