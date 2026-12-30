//! The high-half address layout shared by aarch64 and riscv64 (spec 049 sections 4.1 and 4.3,
//! ADR 0013; spec 050 sections 4.1, 4.3 and 4.5, ADR 0014): the kernel runs in the high half
//! inside a direct map of RAM, where a kernel virtual address is a fixed offset plus the physical
//! address. A [`Layout`] value per architecture holds the numbers. [`Layout::map_kernel`] builds
//! the map and the device pages, and [`Layout::check_kernel_map`] checks what was built.
//! [`Layout::phys_to_virt`] and [`Layout::virt_to_phys`] are the only conversions: no other code
//! adds or subtracts the offset.

use super::frame::{FRAME_SIZE, range_contains};
use super::paging::{Aarch64, MapError, Mapper, Perms, Riscv64, TableMemory};

/// The lowest `TTBR1_EL1` address, where the aarch64 direct map starts.
pub const KERNEL_OFFSET: u64 = 0xffff_0000_0000_0000;
/// The physical address of RAM on the aarch64 QEMU `virt`.
pub const RAM_BASE: u64 = 0x4000_0000;
/// The RAM size every boot gets (`-m 256M`).
pub const RAM_SIZE: u64 = 0x1000_0000;
/// The physical address of the UART's page on the aarch64 QEMU `virt`.
pub const UART_PHYS: u64 = 0x0900_0000;

/// One architecture's direct-map layout.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Layout {
    /// A kernel virtual address is this plus the physical address.
    pub offset: u64,
    /// The first physical address of RAM.
    pub ram_start: u64,
    /// The end of RAM (exclusive).
    pub ram_end: u64,
    /// The first RAM address the core maps and hands out; below it (riscv64: the firmware) is
    /// not RAM to the core.
    pub mapped_from: u64,
    /// The physical addresses of the device pages the core maps.
    pub devices: &'static [u64],
}

/// The aarch64 layout (ADR 0013).
pub const AARCH64: Layout = Layout {
    offset: KERNEL_OFFSET,
    ram_start: RAM_BASE,
    ram_end: RAM_BASE + RAM_SIZE,
    mapped_from: RAM_BASE,
    devices: &[UART_PHYS],
};

/// The riscv64 Sv39 layout (ADR 0014): the first 2 MiB of RAM hold `OpenSBI`.
pub const RISCV64: Layout = Layout {
    offset: 0xffff_ffc0_0000_0000,
    ram_start: 0x8000_0000,
    ram_end: 0x8000_0000 + RAM_SIZE,
    mapped_from: 0x8020_0000,
    devices: &[0x1000_0000],
};

/// The aarch64 [`Layout::phys_to_virt`], for code that exists on aarch64 only.
#[must_use]
pub const fn phys_to_virt(phys: u64) -> u64 {
    AARCH64.phys_to_virt(phys)
}

/// The aarch64 [`Layout::virt_to_phys`], for code that exists on aarch64 only.
#[must_use]
pub const fn virt_to_phys(virt: u64) -> u64 {
    AARCH64.virt_to_phys(virt)
}

/// The physical ranges of the image that are not plain read-write memory, and the data range.
/// Each is `[start, end)`, page-aligned at both ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageSpans {
    /// `.text`: read and execute.
    pub text: (u64, u64),
    /// `.rodata`: read only.
    pub rodata: (u64, u64),
    /// `.user_text`: read only for the kernel.
    pub user_text: (u64, u64),
    /// `.data`, `.bss`, the stack and the arena: read and write, like all RAM not named above.
    pub data: (u64, u64),
    /// The page below the kernel stack: not mapped.
    pub guard: (u64, u64),
}

/// The mappers [`Layout::map_kernel`] can fill: those of the formats that have a direct map.
pub trait KernelMapper {
    /// [`Mapper::map`].
    ///
    /// # Errors
    ///
    /// As [`Mapper::map`].
    fn map_memory(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), MapError>;

    /// The format's `map_device`.
    ///
    /// # Errors
    ///
    /// As [`Mapper::map`].
    fn map_device_page(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), MapError>;

    /// [`Mapper::translate`].
    fn lookup(&mut self, virt: u64) -> Option<(u64, Perms)>;
}

macro_rules! kernel_mapper {
    ($format:ty) => {
        impl<M: TableMemory, const FRAMES: usize> KernelMapper for Mapper<M, FRAMES, $format> {
            fn map_memory(&mut self, virt: u64, phys: u64, perms: Perms) -> Result<(), MapError> {
                self.map(virt, phys, perms)
            }

            fn map_device_page(
                &mut self,
                virt: u64,
                phys: u64,
                perms: Perms,
            ) -> Result<(), MapError> {
                self.map_device(virt, phys, perms)
            }

            fn lookup(&mut self, virt: u64) -> Option<(u64, Perms)> {
                self.translate(virt)
            }
        }
    };
}

kernel_mapper!(Aarch64);
kernel_mapper!(Riscv64);

/// A supervisor permission set, readable.
fn kernel(write: bool, execute: bool) -> Perms {
    Perms {
        read: true,
        write,
        execute,
        user: false,
    }
}

impl Layout {
    /// The kernel virtual address of `phys`.
    ///
    /// # Panics
    ///
    /// If the sum overflows.
    #[must_use]
    pub const fn phys_to_virt(&self, phys: u64) -> u64 {
        self.offset + phys
    }

    /// The physical address behind the kernel virtual address `virt`.
    ///
    /// # Panics
    ///
    /// If `virt` is below the offset.
    #[must_use]
    pub const fn virt_to_phys(&self, virt: u64) -> u64 {
        virt - self.offset
    }

    /// Whether the physical address `phys` is RAM the core uses. This is an allowlist: the
    /// firmware, the UART, every other device page and every address with nothing behind it are
    /// outside it (spec 049 section 4.5, spec 050 section 4.1).
    #[must_use]
    pub fn in_ram(&self, phys: u64) -> bool {
        range_contains(self.mapped_from, self.ram_end, phys)
    }

    /// Maps all RAM from `mapped_from`, page by page, and the device pages into the high half of
    /// `mapper`: `.text` read-execute; `.rodata` and `.user_text` read-only; the guard page not
    /// mapped; all other RAM read-write; the devices read-write, as device memory where the
    /// format has such a bit. No page is for user mode, none is writable and executable, and
    /// nothing is mapped in the low half.
    ///
    /// # Errors
    ///
    /// The first virtual address that could not be mapped, and why.
    pub fn map_kernel<T: KernelMapper>(
        &self,
        mapper: &mut T,
        spans: &ImageSpans,
    ) -> Result<(), (u64, MapError)> {
        let within = |(start, end): (u64, u64), phys| range_contains(start, end, phys);
        let pages = (self.ram_end - self.mapped_from) / FRAME_SIZE;
        for phys in (0..pages).map(|n| self.mapped_from + n * FRAME_SIZE) {
            if within(spans.guard, phys) {
                continue;
            }
            let perms = if within(spans.text, phys) {
                kernel(false, true)
            } else if within(spans.rodata, phys) || within(spans.user_text, phys) {
                kernel(false, false)
            } else {
                kernel(true, false)
            };
            let virt = self.phys_to_virt(phys);
            mapper
                .map_memory(virt, phys, perms)
                .map_err(|e| (virt, e))?;
        }
        for &phys in self.devices {
            let virt = self.phys_to_virt(phys);
            mapper
                .map_device_page(virt, phys, kernel(true, false))
                .map_err(|e| (virt, e))?;
        }
        Ok(())
    }

    /// Checks that `mapper` maps every page of the image at [`Self::phys_to_virt`] of itself with
    /// the permissions of its range, the guard page not at all, and the device pages.
    ///
    /// # Errors
    ///
    /// The first wrong virtual address.
    pub fn check_kernel_map<T: KernelMapper>(
        &self,
        mapper: &mut T,
        spans: &ImageSpans,
    ) -> Result<(), u64> {
        let image = [
            (spans.text, kernel(false, true)),
            (spans.rodata, kernel(false, false)),
            (spans.user_text, kernel(false, false)),
            ((spans.data.0, spans.guard.0), kernel(true, false)),
            ((spans.guard.1, spans.data.1), kernel(true, false)),
        ];
        let devices = self
            .devices
            .iter()
            .map(|&d| ((d, d + FRAME_SIZE), kernel(true, false)));
        for ((start, end), perms) in image.into_iter().chain(devices) {
            let mut phys = start;
            while phys < end {
                let virt = self.phys_to_virt(phys);
                if mapper.lookup(virt) != Some((phys, perms)) {
                    return Err(virt);
                }
                phys += FRAME_SIZE;
            }
        }
        let guard = self.phys_to_virt(spans.guard.0);
        if mapper.lookup(guard).is_some() {
            return Err(guard);
        }
        Ok(())
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use crate::mem::frame::{Allocator, FRAME_SIZE};
    use crate::mem::paging::{Aarch64, MapError, Mapper, Perms, TableMemory};
    use std::vec::Vec;

    /// Where the sample arena starts, and its size in frames (the image's arena has 256, of which
    /// the last holds the test data).
    const BASE: u64 = 0x4030_0000;
    const N: usize = 255;
    /// The RAM and UART of QEMU `virt` as the spec gives them, written out rather than taken
    /// from the constants under test.
    const RAM: u64 = 0x4000_0000;
    const RAM_PAGES: u64 = 256 * 1024 * 1024 / 4096;
    const UART: u64 = 0x0900_0000;
    const HIGH: u64 = 0xffff_0000_0000_0000;
    const PAGE: u64 = 4096;

    const SPANS: ImageSpans = ImageSpans {
        text: (0x4020_0000, 0x4020_3000),
        rodata: (0x4020_3000, 0x4020_5000),
        user_text: (0x4020_5000, 0x4020_6000),
        data: (0x4020_6000, 0x4040_0000),
        guard: (0x4020_8000, 0x4020_9000),
    };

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

    fn mapper<const F: usize>() -> Mapper<Mem, F, Aarch64> {
        let alloc = Allocator::<F>::new(BASE).unwrap();
        Mapper::new_aarch64(Mem(std::vec![[0xdead; 512]; F]), alloc).unwrap()
    }

    fn built() -> Mapper<Mem, N, Aarch64> {
        let mut m = mapper::<N>();
        AARCH64.map_kernel(&mut m, &SPANS).unwrap();
        m
    }

    /// The raw level 3 descriptor for the high address `virt`.
    fn leaf(m: &mut Mapper<Mem, N, Aarch64>, virt: u64) -> u64 {
        let mut table = m.high_root();
        for level in 0..3 {
            let i = usize::try_from((virt >> (39 - 9 * level)) & 0x1ff).unwrap();
            table = m.memory().table(table).unwrap()[i] & 0x0000_ffff_ffff_f000;
        }
        let i = usize::try_from((virt >> 12) & 0x1ff).unwrap();
        m.memory().table(table).unwrap()[i]
    }

    fn supervisor(write: bool, execute: bool) -> Perms {
        Perms {
            read: true,
            write,
            execute,
            user: false,
        }
    }

    #[test]
    fn constants_match_the_spec() {
        assert_eq!(KERNEL_OFFSET, HIGH);
        assert_eq!(RAM_BASE, RAM);
        assert_eq!(RAM_SIZE, 256 * 1024 * 1024);
        assert_eq!(UART_PHYS, UART);
    }

    /// 049-R11: an allowlist of RAM, so every device page is outside it.
    #[test]
    fn in_ram_is_exactly_the_ram_range() {
        const END: u64 = RAM + RAM_PAGES * PAGE;
        for phys in [RAM, RAM + 1, END - PAGE, END - 1] {
            assert!(AARCH64.in_ram(phys), "{phys:#x}");
        }
        for phys in [0, UART, RAM - PAGE, RAM - 1, END, END + PAGE, u64::MAX] {
            assert!(!AARCH64.in_ram(phys), "{phys:#x}");
        }
    }

    #[test]
    fn conversions_are_inverse() {
        for phys in [0, UART, RAM, RAM + 0x0fff_ffff, 0x0000_ffff_ffff_ffff] {
            assert_eq!(phys_to_virt(phys), HIGH + phys);
            assert_eq!(virt_to_phys(phys_to_virt(phys)), phys);
        }
    }

    /// 049-R2, R9: every page of RAM, by the RAM size and not by what the builder walked.
    #[test]
    fn every_ram_page_has_the_permissions_of_the_table() {
        const PXN: u64 = 1 << 53;
        const UXN: u64 = 1 << 54;
        let mut m = built();
        for n in 0..RAM_PAGES {
            let phys = RAM + n * PAGE;
            let virt = HIGH + phys;
            let want = match phys {
                0x4020_8000 => {
                    assert_eq!(m.translate(virt), None, "the guard page");
                    continue;
                }
                0x4020_0000..0x4020_3000 => supervisor(false, true),
                0x4020_3000..0x4020_6000 => supervisor(false, false),
                _ => supervisor(true, false),
            };
            assert_eq!(m.translate(virt), Some((phys, want)), "{phys:#x}");
            assert!(!(want.write && want.execute));
            let raw = leaf(&mut m, virt);
            assert_eq!(raw & UXN, UXN, "{phys:#x}");
            assert_eq!(raw & PXN == 0, want.execute, "{phys:#x}");
            // Normal memory, attribute 1.
            assert_eq!((raw >> 2) & 0b111, 1, "{phys:#x}");
        }
    }

    #[test]
    fn the_uart_page_is_device_memory_read_write_never_executable() {
        let mut m = built();
        let virt = HIGH + UART;
        assert_eq!(m.translate(virt), Some((UART, supervisor(true, false))));
        let raw = leaf(&mut m, virt);
        // Attribute 0 (Device), PXN and UXN.
        assert_eq!((raw >> 2) & 0b111, 0);
        assert_eq!(raw & (0b11 << 53), 0b11 << 53);
        assert_eq!(m.translate(virt - PAGE), None);
        assert_eq!(m.translate(virt + PAGE), None);
    }

    /// Counts the leaves in the whole high tree: the RAM less the guard, and the UART.
    #[test]
    fn nothing_else_is_mapped() {
        fn leaves(m: &mut Mapper<Mem, N, Aarch64>, table: u64, level: usize) -> u64 {
            let entries = *m.memory().table(table).unwrap();
            let mut n = 0;
            for e in entries.into_iter().filter(|e| e & 1 != 0) {
                n += if level == 3 {
                    1
                } else {
                    leaves(m, e & 0x0000_ffff_ffff_f000, level + 1)
                };
            }
            n
        }
        let mut m = built();
        let high = m.high_root();
        assert_eq!(leaves(&mut m, high, 0), RAM_PAGES - 1 + 1);
        for virt in [HIGH + RAM - PAGE, HIGH + RAM + RAM_PAGES * PAGE, HIGH] {
            assert_eq!(m.translate(virt), None, "{virt:#x}");
        }
    }

    /// 049-R3: the identity map is gone.
    #[test]
    fn the_low_root_is_empty() {
        let mut m = built();
        let low = m.low_root();
        assert_eq!(*m.memory().table(low).unwrap(), [0; 512]);
        for virt in [UART, RAM, 0x4020_0000] {
            assert_eq!(m.translate(virt), None, "{virt:#x}");
        }
    }

    #[test]
    fn a_failure_names_the_address() {
        // Two roots and three tables: the first page maps, the first page of the next 2 MiB
        // cannot.
        let mut m = mapper::<5>();
        assert_eq!(
            AARCH64.map_kernel(&mut m, &SPANS),
            Err((HIGH + RAM + 0x20_0000, MapError::OutOfFrames))
        );
        let mut m = mapper::<N>();
        m.map(HIGH + UART, UART, supervisor(true, false)).unwrap();
        assert_eq!(
            AARCH64.map_kernel(&mut m, &SPANS),
            Err((HIGH + UART, MapError::AlreadyMapped))
        );
    }

    mod riscv64 {
        use super::*;
        use crate::mem::paging::Riscv64;

        /// The RAM, firmware and UART of QEMU `virt` as spec 050 gives them, written out rather
        /// than taken from the value under test.
        const RAM: u64 = 0x8000_0000;
        const FIRMWARE_END: u64 = 0x8020_0000;
        const UART: u64 = 0x1000_0000;
        const HIGH: u64 = 0xffff_ffc0_0000_0000;

        const SPANS: ImageSpans = ImageSpans {
            text: (0x8020_0000, 0x8020_3000),
            rodata: (0x8020_3000, 0x8020_5000),
            user_text: (0x8020_5000, 0x8020_6000),
            data: (0x8020_6000, 0x8040_0000),
            guard: (0x8020_8000, 0x8020_9000),
        };

        type M = Mapper<Mem, N, Riscv64>;

        fn built() -> M {
            let alloc = Allocator::<N>::new(BASE).unwrap();
            let mut m = Mapper::new_riscv64(Mem(std::vec![[0xdead; 512]; N]), alloc).unwrap();
            RISCV64.map_kernel(&mut m, &SPANS).unwrap();
            m
        }

        /// The last-level table and index for `virt`.
        fn slot(m: &mut M, virt: u64) -> (u64, usize) {
            let mut table = m.root();
            for shift in [30, 21] {
                let i = usize::try_from((virt >> shift) & 0x1ff).unwrap();
                table = (m.memory().table(table).unwrap()[i] >> 10) << 12;
            }
            (table, usize::try_from((virt >> 12) & 0x1ff).unwrap())
        }

        fn leaf(m: &mut M, virt: u64) -> u64 {
            let (table, i) = slot(m, virt);
            m.memory().table(table).unwrap()[i]
        }

        #[test]
        fn the_layout_matches_the_spec() {
            assert_eq!(RISCV64.offset, HIGH);
            assert_eq!(RISCV64.ram_start, RAM);
            assert_eq!(RISCV64.ram_end, RAM + 256 * 1024 * 1024);
            assert_eq!(RISCV64.mapped_from, FIRMWARE_END);
            assert_eq!(RISCV64.devices, [UART]);
        }

        #[test]
        fn conversions_are_inverse() {
            for phys in [0, UART, RAM, RAM + 0x0fff_ffff] {
                assert_eq!(RISCV64.phys_to_virt(phys), HIGH + phys);
                assert_eq!(RISCV64.virt_to_phys(HIGH + phys), phys);
            }
        }

        /// 050-R5: the firmware's 2 MiB are not RAM to the core.
        #[test]
        fn in_ram_starts_above_the_firmware() {
            const END: u64 = RAM + RAM_PAGES * PAGE;
            for phys in [FIRMWARE_END, END - PAGE, END - 1] {
                assert!(RISCV64.in_ram(phys), "{phys:#x}");
            }
            for phys in [0, UART, RAM - 1, RAM, FIRMWARE_END - 1, END, u64::MAX] {
                assert!(!RISCV64.in_ram(phys), "{phys:#x}");
            }
        }

        /// 050-R2, R5: every page of RAM, by the RAM size and not by what the builder walked.
        #[test]
        fn every_ram_page_has_the_permissions_of_the_table() {
            const GLOBAL: u64 = 1 << 5;
            let mut m = built();
            for n in 0..RAM_PAGES {
                let phys = RAM + n * PAGE;
                let virt = HIGH + phys;
                let want = match phys {
                    0x8000_0000..0x8020_0000 => {
                        assert_eq!(m.translate(virt), None, "firmware {phys:#x}");
                        continue;
                    }
                    0x8020_8000 => {
                        assert_eq!(m.translate(virt), None, "the guard page");
                        continue;
                    }
                    0x8020_0000..0x8020_3000 => supervisor(false, true),
                    0x8020_3000..0x8020_6000 => supervisor(false, false),
                    _ => supervisor(true, false),
                };
                assert_eq!(m.translate(virt), Some((phys, want)), "{phys:#x}");
                assert!(!(want.write && want.execute));
                assert_eq!(leaf(&mut m, virt) & GLOBAL, GLOBAL, "{phys:#x}");
            }
        }

        #[test]
        fn the_uart_page_is_read_write() {
            let mut m = built();
            let virt = HIGH + UART;
            assert_eq!(m.translate(virt), Some((UART, supervisor(true, false))));
            assert_eq!(m.translate(virt - PAGE), None);
            assert_eq!(m.translate(virt + PAGE), None);
        }

        /// Counts the leaves of the whole tree: the mapped RAM less the guard, and the UART.
        /// None is in the low half.
        #[test]
        fn nothing_else_is_mapped_and_nothing_low() {
            fn leaves(m: &mut M, table: u64, level: usize) -> u64 {
                let entries = *m.memory().table(table).unwrap();
                let mut n = 0;
                for e in entries.into_iter().filter(|e| e & 1 != 0) {
                    n += if level == 2 {
                        1
                    } else {
                        assert_eq!(e & 0b1110, 0, "a large leaf");
                        leaves(m, (e >> 10) << 12, level + 1)
                    };
                }
                n
            }
            let mut m = built();
            let root = m.root();
            let firmware = (FIRMWARE_END - RAM) / PAGE;
            assert_eq!(leaves(&mut m, root, 0), RAM_PAGES - firmware - 1 + 1);
            // The lower half of the root table is the low half of the address space.
            assert_eq!(m.memory().table(root).unwrap()[..256], [0; 256]);
            for virt in [UART, RAM, FIRMWARE_END, HIGH, HIGH + RAM + RAM_PAGES * PAGE] {
                assert_eq!(m.translate(virt), None, "{virt:#x}");
            }
        }

        #[test]
        fn the_built_tables_pass_the_check() {
            assert_eq!(RISCV64.check_kernel_map(&mut built(), &SPANS), Ok(()));
        }

        /// The self-check refuses each single wrong page, and names it.
        #[test]
        fn the_check_names_a_wrong_page() {
            const WRITE: u64 = 1 << 2;
            const EXECUTE: u64 = 1 << 3;
            const USER: u64 = 1 << 4;
            type Edit = fn(u64) -> u64;
            let cases: [(u64, Edit); 9] = [
                // The first and last page of the ranges.
                (0x8020_0000, |e| e | WRITE),
                (0x8020_2000, |e| e & !EXECUTE),
                (0x8020_3000, |e| e | WRITE),
                (0x8020_5000, |e| e | USER),
                (0x8020_7000, |e| e & !WRITE),
                (0x8020_9000, |_| 0),
                (0x803f_f000, |e| e | EXECUTE),
                // Another frame.
                (0x8020_6000, |e| e + (1 << 10)),
                (UART, |e| e | EXECUTE),
            ];
            for (phys, edit) in cases {
                let mut m = built();
                let virt = HIGH + phys;
                let (table, i) = slot(&mut m, virt);
                let entry = &mut m.memory().table(table).unwrap()[i];
                *entry = edit(*entry);
                assert_eq!(
                    RISCV64.check_kernel_map(&mut m, &SPANS),
                    Err(virt),
                    "{phys:#x}"
                );
            }
        }

        #[test]
        fn the_check_refuses_a_mapped_guard_page() {
            let mut m = built();
            let guard = HIGH + SPANS.guard.0;
            m.map(guard, SPANS.guard.0, supervisor(true, false))
                .unwrap();
            assert_eq!(RISCV64.check_kernel_map(&mut m, &SPANS), Err(guard));
        }
    }
}
