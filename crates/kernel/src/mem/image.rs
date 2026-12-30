//! The policy for mapping frames of the kernel image (spec 033 section 4.6, spec 038 section 4.6):
//! no user, writable or executable alias of an image frame, with two exemptions. [`UserMapPolicy`]
//! is the whole refusal order for the live tables of an architecture with a direct map (spec 049
//! section 4.5, spec 050 section 4.5). These are pure functions so they have host tests; the
//! image's `ActiveTables::map` calls them.

use super::frame::{FRAME_SIZE, arena_contains, range_contains};
use super::layout::Layout;
use super::paging::Perms;

/// The physical ranges the policy needs; each is `[start, end)`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ImageRanges {
    /// The whole kernel image (it includes the other two ranges).
    pub image: (u64, u64),
    /// The first byte of the one test data frame (one page).
    pub data_frame: u64,
    /// The `.user_text` section's frames (page-aligned at both ends).
    pub user_text: (u64, u64),
}

/// Whether mapping the frame at `phys` with `perms` is allowed. A frame outside the image, and a
/// read-only supervisor mapping of any image frame, are allowed. Every other mapping of an image
/// frame is refused (it would be a user, writable or executable alias of the kernel), except:
///
/// - the data frame, which is allowed unless the mapping is executable;
/// - a `.user_text` frame, which is allowed only when the mapping is user, read and execute and
///   not write.
#[must_use]
pub fn image_frame_allowed(ranges: &ImageRanges, phys: u64, perms: Perms) -> bool {
    if !(perms.user || perms.write || perms.execute) {
        return true;
    }
    if !range_contains(ranges.image.0, ranges.image.1, phys) {
        return true;
    }
    let Some(data_end) = ranges.data_frame.checked_add(FRAME_SIZE) else {
        return false;
    };
    if range_contains(ranges.data_frame, data_end, phys) {
        return !perms.execute;
    }
    if range_contains(ranges.user_text.0, ranges.user_text.1, phys) {
        return perms.user && perms.read && perms.execute && !perms.write;
    }
    false
}

/// Whether a mapping made after boot may use `perms` on aarch64 and riscv64, whatever the frame:
/// only user mappings may, because the kernel's own map is built once
/// ([`Layout::map_kernel`]) and never changes (spec 049 section 4.5).
#[must_use]
pub fn user_only(perms: Perms) -> bool {
    perms.user
}

/// Why [`UserMapPolicy`] refuses a mapping.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    /// Not a user mapping: the kernel's own map is built once and never changes.
    NotUser,
    /// The frame is not RAM the core uses: a device page, the firmware, or nothing.
    NotRam,
    /// The frame is one of the live table frames.
    TableFrame,
    /// A frame of the kernel image, other than as [`image_frame_allowed`] permits.
    ImageFrame,
}

/// What may be added to the live tables after boot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct UserMapPolicy {
    /// The architecture's layout, for what counts as RAM.
    pub layout: Layout,
    /// The image's ranges.
    pub image: ImageRanges,
    /// The first byte of the table frames.
    pub tables_base: u64,
    /// The number of table frames.
    pub table_frames: usize,
}

impl UserMapPolicy {
    /// The first reason, in the order of [`Refusal`]'s variants, not to map the frame at `phys`
    /// with `perms`; `None` if the policy allows it (`Mapper::map` may still refuse).
    #[must_use]
    pub fn refusal(&self, phys: u64, perms: Perms) -> Option<Refusal> {
        if !user_only(perms) {
            Some(Refusal::NotUser)
        } else if !self.layout.in_ram(phys) {
            Some(Refusal::NotRam)
        } else if arena_contains(self.tables_base, self.table_frames, phys) {
            Some(Refusal::TableFrame)
        } else if !image_frame_allowed(&self.image, phys, perms) {
            Some(Refusal::ImageFrame)
        } else {
            None
        }
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use crate::mem::layout::{AARCH64, RISCV64};

    const R: ImageRanges = ImageRanges {
        image: (0x10_0000, 0x40_0000),
        data_frame: 0x3f_f000,
        user_text: (0x12_0000, 0x12_1000),
    };
    const ORDINARY: u64 = 0x20_0000;
    const USER_TEXT: u64 = 0x12_0000;
    const DATA: u64 = 0x3f_f000;
    const OUTSIDE: u64 = 0x80_0000;

    fn p(user: bool, write: bool, execute: bool) -> Perms {
        Perms {
            read: true,
            write,
            execute,
            user,
        }
    }

    fn ok(phys: u64, user: bool, write: bool, execute: bool) -> bool {
        image_frame_allowed(&R, phys, p(user, write, execute))
    }

    #[test]
    fn a_frame_outside_the_image_is_always_allowed() {
        for bits in 0..8u8 {
            assert!(ok(OUTSIDE, bits & 1 != 0, bits & 2 != 0, bits & 4 != 0));
        }
    }

    #[test]
    fn an_ordinary_image_frame_allows_only_read_only_supervisor() {
        assert!(ok(ORDINARY, false, false, false));
        // One bit at a time, then the user-executable combination.
        assert!(!ok(ORDINARY, true, false, false));
        assert!(!ok(ORDINARY, false, true, false));
        assert!(!ok(ORDINARY, false, false, true));
        assert!(!ok(ORDINARY, true, false, true));
        assert!(!ok(ORDINARY, true, true, false));
        assert!(!ok(ORDINARY, true, true, true));
    }

    #[test]
    fn user_text_allows_user_read_execute() {
        assert!(ok(USER_TEXT, true, false, true));
        assert!(ok(USER_TEXT + 0xfff, true, false, true));
    }

    #[test]
    fn user_text_refuses_each_other_bit_pattern() {
        // write set
        assert!(!ok(USER_TEXT, true, true, true));
        assert!(!ok(USER_TEXT, false, true, false));
        assert!(!ok(USER_TEXT, true, true, false));
        assert!(!ok(USER_TEXT, false, true, true));
        // user clear with execute (a second executable alias is not needed)
        assert!(!ok(USER_TEXT, false, false, true));
        // execute clear
        assert!(!ok(USER_TEXT, true, false, false));
        // read clear
        let no_read = Perms {
            read: false,
            write: false,
            execute: true,
            user: true,
        };
        assert!(!image_frame_allowed(&R, USER_TEXT, no_read));
        // a read-only supervisor mapping stays allowed
        assert!(ok(USER_TEXT, false, false, false));
    }

    #[test]
    fn the_exemption_ends_at_the_section() {
        assert!(!ok(0x12_1000, true, false, true));
        assert!(!ok(USER_TEXT - 1, true, false, true));
    }

    #[test]
    fn the_data_frame_allows_user_read_write_but_never_execute() {
        assert!(ok(DATA, true, true, false));
        assert!(ok(DATA, false, true, false));
        assert!(ok(DATA, true, false, false));
        assert!(!ok(DATA, false, false, true));
        assert!(!ok(DATA, true, false, true));
        assert!(!ok(DATA, true, true, true));
    }

    #[test]
    fn user_only_refuses_each_non_user_bit_pattern() {
        // All sixteen patterns of the four bits.
        for bits in 0..16u8 {
            let perms = Perms {
                read: bits & 1 != 0,
                write: bits & 2 != 0,
                execute: bits & 4 != 0,
                user: bits & 8 != 0,
            };
            assert_eq!(user_only(perms), bits >= 8, "{perms:?}");
        }
    }

    #[test]
    fn a_frame_next_to_the_data_frame_is_ordinary() {
        assert!(!ok(DATA - 1, true, true, false));
    }

    /// The policy over an aarch64-like and a riscv64 layout: the image starts the mapped RAM, and
    /// the table frames (inside the image, as the arena is) end one page before the data frame.
    fn policies() -> [UserMapPolicy; 2] {
        [AARCH64, RISCV64].map(|layout| {
            let base = layout.mapped_from;
            UserMapPolicy {
                layout,
                image: ImageRanges {
                    image: (base, base + 0x40_0000),
                    data_frame: base + 0x3f_f000,
                    user_text: (base + 0x2_0000, base + 0x2_1000),
                },
                tables_base: base + 0x30_0000,
                table_frames: 255,
            }
        })
    }

    fn all_perms() -> impl Iterator<Item = Perms> {
        (0..16u8).map(|bits| Perms {
            read: bits & 1 != 0,
            write: bits & 2 != 0,
            execute: bits & 4 != 0,
            user: bits & 8 != 0,
        })
    }

    #[test]
    fn the_policy_refuses_a_non_user_mapping_first() {
        for policy in policies() {
            let base = policy.layout.mapped_from;
            for phys in [
                0,
                base,
                base + 0x30_0000,
                base + 0x3f_f000,
                base + 0x80_0000,
            ] {
                for perms in all_perms().filter(|p| !p.user) {
                    assert_eq!(policy.refusal(phys, perms), Some(Refusal::NotUser));
                }
            }
        }
    }

    /// 050-R5: with the table range and the image stretched over the frame, `NotRam` still wins.
    #[test]
    fn the_policy_refuses_a_frame_outside_ram_before_the_later_checks() {
        for mut policy in policies() {
            let layout = policy.layout;
            let outside = [
                layout.devices[0],
                layout.mapped_from - 0x1000,
                layout.ram_end,
            ];
            for phys in outside {
                policy.tables_base = phys;
                policy.image.image = (phys, phys + 0x1000);
                for perms in all_perms().filter(|p| p.user) {
                    assert_eq!(
                        policy.refusal(phys, perms),
                        Some(Refusal::NotRam),
                        "{phys:#x}"
                    );
                }
            }
        }
        // The firmware's frame, which is RAM of the machine.
        let [_, riscv] = policies();
        assert_eq!(
            riscv.refusal(0x8000_0000, p(true, false, false)),
            Some(Refusal::NotRam)
        );
    }

    #[test]
    fn the_policy_refuses_a_table_frame_before_the_image_check() {
        for policy in policies() {
            let base = policy.tables_base;
            for phys in [base, base + 254 * 0x1000] {
                for perms in all_perms().filter(|p| p.user) {
                    assert_eq!(policy.refusal(phys, perms), Some(Refusal::TableFrame));
                }
            }
        }
    }

    /// Every permission pattern on each kind of frame (lesson kernel-7).
    #[test]
    fn the_policy_applies_the_image_rule_per_pattern() {
        for policy in policies() {
            let base = policy.layout.mapped_from;
            for perms in all_perms().filter(|p| p.user) {
                let refused = Some(Refusal::ImageFrame);
                assert_eq!(policy.refusal(base + 0x1000, perms), refused, "{perms:?}");
                let text = perms.read && perms.execute && !perms.write;
                assert_eq!(
                    policy.refusal(base + 0x2_0000, perms),
                    if text { None } else { refused },
                    "{perms:?}"
                );
                assert_eq!(
                    policy.refusal(base + 0x3f_f000, perms),
                    if perms.execute { refused } else { None },
                    "{perms:?}"
                );
                // RAM outside the image.
                assert_eq!(policy.refusal(base + 0x80_0000, perms), None, "{perms:?}");
            }
        }
    }
}
