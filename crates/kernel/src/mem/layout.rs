//! The aarch64 address layout (spec 049 sections 4.1 and 4.3, ADR 0013): the kernel runs in the
//! high half inside a direct map of all RAM, where a kernel virtual address is
//! [`KERNEL_OFFSET`] plus the physical address. [`map_kernel`] builds that map and the UART page.
//! [`phys_to_virt`] and [`virt_to_phys`] are the only conversions: no other code adds or
//! subtracts `KERNEL_OFFSET`.

use super::frame::{FRAME_SIZE, range_contains};
use super::paging::{Aarch64, MapError, Mapper, Perms, TableMemory};

/// The lowest `TTBR1_EL1` address, where the direct map starts.
pub const KERNEL_OFFSET: u64 = 0xffff_0000_0000_0000;
/// The physical address of RAM on QEMU `virt`.
pub const RAM_BASE: u64 = 0x4000_0000;
/// The RAM size every boot gets (`-m 256M`).
pub const RAM_SIZE: u64 = 0x1000_0000;
/// The physical address of the UART's page on QEMU `virt`.
pub const UART_PHYS: u64 = 0x0900_0000;

/// The kernel virtual address of `phys`, which is below 2^48.
///
/// # Panics
///
/// If the sum overflows, which needs a `phys` at or above 2^48.
#[must_use]
pub const fn phys_to_virt(phys: u64) -> u64 {
    KERNEL_OFFSET + phys
}

/// The physical address behind the kernel virtual address `virt`.
///
/// # Panics
///
/// If `virt` is below [`KERNEL_OFFSET`].
#[must_use]
pub const fn virt_to_phys(virt: u64) -> u64 {
    virt - KERNEL_OFFSET
}

/// Whether the physical address `phys` is in RAM. This is an allowlist: the UART, every other
/// device page and every address with nothing behind it are outside it (spec 049 section 4.5).
#[must_use]
pub fn in_ram(phys: u64) -> bool {
    range_contains(RAM_BASE, RAM_BASE + RAM_SIZE, phys)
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

/// Maps all of RAM, page by page, and the UART page into the high half of `mapper`, with the
/// permissions of spec 049 section 4.3: `.text` read-execute; `.rodata` and `.user_text`
/// read-only; the guard page not mapped; all other RAM read-write; the UART read-write Device
/// memory. No page is for user mode, none is writable and executable, and the low root is not
/// touched.
///
/// # Errors
///
/// The first virtual address that could not be mapped, and why.
pub fn map_kernel<M: TableMemory, const FRAMES: usize>(
    mapper: &mut Mapper<M, FRAMES, Aarch64>,
    spans: &ImageSpans,
) -> Result<(), (u64, MapError)> {
    let within = |(start, end): (u64, u64), phys| range_contains(start, end, phys);
    let kernel = |write, execute| Perms {
        read: true,
        write,
        execute,
        user: false,
    };
    for phys in (0..RAM_SIZE / FRAME_SIZE).map(|n| RAM_BASE + n * FRAME_SIZE) {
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
        let virt = phys_to_virt(phys);
        mapper.map(virt, phys, perms).map_err(|e| (virt, e))?;
    }
    let virt = phys_to_virt(UART_PHYS);
    mapper
        .map_device(virt, UART_PHYS, kernel(true, false))
        .map_err(|e| (virt, e))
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
        map_kernel(&mut m, &SPANS).unwrap();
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
            assert!(in_ram(phys), "{phys:#x}");
        }
        for phys in [0, UART, RAM - PAGE, RAM - 1, END, END + PAGE, u64::MAX] {
            assert!(!in_ram(phys), "{phys:#x}");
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
            map_kernel(&mut m, &SPANS),
            Err((HIGH + RAM + 0x20_0000, MapError::OutOfFrames))
        );
        let mut m = mapper::<N>();
        m.map(HIGH + UART, UART, supervisor(true, false)).unwrap();
        assert_eq!(
            map_kernel(&mut m, &SPANS),
            Err((HIGH + UART, MapError::AlreadyMapped))
        );
    }
}
