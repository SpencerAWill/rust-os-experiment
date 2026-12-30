//! The policy for mapping frames of the kernel image (spec 033 section 4.6, spec 038 section 4.6):
//! no user, writable or executable alias of an image frame, with two exemptions. This is a pure
//! function so it has host tests; the image's `ActiveTables::map` calls it.

use super::frame::{FRAME_SIZE, range_contains};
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

/// Whether a mapping made after boot may use `perms` on aarch64, whatever the frame: only user
/// mappings may, because the kernel's own map is built once ([`super::layout::map_kernel`]) and
/// never changes (spec 049 section 4.5).
#[must_use]
pub fn user_only(perms: Perms) -> bool {
    perms.user
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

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
}
