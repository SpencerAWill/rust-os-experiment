//! The `x86_64` entry format (Intel SDM vol 3A ch 5, Tables 5-15 to 5-20): one root, 48-bit
//! canonical addresses.

use super::{Entry, Format, Perms, sealed};

pub(super) const PRESENT: u64 = 1;
pub(super) const WRITABLE: u64 = 1 << 1;
pub(super) const USER: u64 = 1 << 2;
/// The page-size bit (bit 7): in levels 4 to 2 it makes the entry a large page, not a table.
pub(super) const HUGE: u64 = 1 << 7;
pub(super) const NO_EXECUTE: u64 = 1 << 63;
/// Bits 51:12, the physical address of the next table or the page.
pub(super) const ADDR_MASK: u64 = 0x000f_ffff_ffff_f000;
/// The first address of the upper half of a canonical address space.
pub(super) const UPPER_HALF: u64 = 0x0000_8000_0000_0000;

/// The `x86_64` 4-level format, the default of [`super::Mapper`].
#[derive(Clone, Copy, Debug)]
pub struct X86_64;

impl sealed::Sealed for X86_64 {}

impl Format for X86_64 {
    const ROOTS: usize = 1;
    const LEVELS: usize = 4;

    fn is_valid(virt: u64) -> bool {
        let top = virt >> 47; // 17 bits: all zero or all one
        top == 0 || top == 0x1_ffff
    }

    fn is_upper(virt: u64) -> bool {
        virt >= UPPER_HALF
    }

    fn phys_in_range(phys: u64) -> bool {
        phys >> 52 == 0
    }

    fn root_slot(_virt: u64) -> usize {
        0
    }

    // Permissive: the effective permission is the AND of the levels, so the leaf decides.
    fn table_entry(next: u64) -> u64 {
        next | PRESENT | WRITABLE | USER
    }

    fn leaf_entry(frame: u64, perms: Perms, _device: bool) -> u64 {
        let mut leaf = (frame & ADDR_MASK) | PRESENT;
        if perms.write {
            leaf |= WRITABLE;
        }
        if perms.user {
            leaf |= USER;
        }
        if !perms.execute {
            leaf |= NO_EXECUTE;
        }
        leaf
    }

    fn decode(entry: u64, level: usize) -> Entry {
        if entry & PRESENT == 0 {
            return Entry::Absent;
        }
        let write = entry & WRITABLE != 0;
        let user = entry & USER != 0;
        let execute = entry & NO_EXECUTE == 0;
        let addr = entry & ADDR_MASK;
        if level == 3 {
            // Bit 7 of a 4 KiB leaf is the PAT bit, not a size bit.
            Entry::Leaf {
                frame: addr,
                perms: Perms {
                    read: true,
                    write,
                    execute,
                    user,
                },
            }
        } else if entry & HUGE != 0 {
            Entry::Large
        } else {
            Entry::Table {
                next: addr,
                write,
                user,
                execute,
            }
        }
    }
}
