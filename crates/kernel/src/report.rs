//! Formatting of the panic report and the boot banner, over any `core::fmt::Write`.

use core::fmt::{self, Display, Write};

/// Writes `panicked at <file>:<line>:<column>: <message>\n`, or `panicked at <unknown location>:
/// <message>\n` when `location` is `None`. This never panics.
///
/// # Errors
///
/// Returns `Err` if the writer does; what was written before the failure stays written.
pub fn panic_report(
    w: &mut dyn Write,
    location: Option<(&str, u32, u32)>,
    message: &dyn Display,
) -> fmt::Result {
    match location {
        Some((file, line, column)) => write!(w, "panicked at {file}:{line}:{column}: ")?,
        None => w.write_str("panicked at <unknown location>: ")?,
    }
    writeln!(w, "{message}")
}

/// Writes `kernel-image: <arch> booted, hart <hart>, image at 0x<addr>\n`; `arch` is the
/// architecture's name. The address is lowercase hex, zero-padded to eight digits and written in
/// full when it needs more (a higher-half address prints all sixteen).
///
/// # Errors
///
/// Returns `Err` if the writer does.
pub fn banner(arch: &str, hart: usize, image_start: usize, w: &mut dyn Write) -> fmt::Result {
    writeln!(
        w,
        "kernel-image: {arch} booted, hart {hart}, image from {image_start:#010x}"
    )
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    /// A writer with a fixed capacity: a write that does not fit is refused whole.
    struct Fixed<const N: usize> {
        buf: [u8; N],
        len: usize,
    }

    impl<const N: usize> Fixed<N> {
        fn new() -> Self {
            Fixed {
                buf: [0; N],
                len: 0,
            }
        }
        fn as_str(&self) -> &str {
            core::str::from_utf8(&self.buf[..self.len]).unwrap()
        }
    }

    impl<const N: usize> Write for Fixed<N> {
        fn write_str(&mut self, s: &str) -> fmt::Result {
            let b = s.as_bytes();
            if self.len + b.len() > N {
                return Err(fmt::Error);
            }
            self.buf[self.len..self.len + b.len()].copy_from_slice(b);
            self.len += b.len();
            Ok(())
        }
    }

    /// A writer that always fails.
    struct Broken;

    impl Write for Broken {
        fn write_str(&mut self, _: &str) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    #[test]
    fn report_with_location() {
        let mut w = Fixed::<128>::new();
        let r = panic_report(&mut w, Some(("crates/x.rs", 12, 5)), &"boom");
        assert_eq!(r, Ok(()));
        assert_eq!(w.as_str(), "panicked at crates/x.rs:12:5: boom\n");
    }

    #[test]
    fn report_without_location() {
        let mut w = Fixed::<128>::new();
        assert_eq!(panic_report(&mut w, None, &"boom"), Ok(()));
        assert_eq!(w.as_str(), "panicked at <unknown location>: boom\n");
    }

    #[test]
    fn report_into_broken_writer_is_err() {
        assert_eq!(
            panic_report(&mut Broken, Some(("a.rs", 1, 1)), &"m"),
            Err(fmt::Error)
        );
        assert_eq!(panic_report(&mut Broken, None, &"m"), Err(fmt::Error));
    }

    #[test]
    fn report_into_small_buffer_is_err_after_prefix() {
        let mut w = Fixed::<64>::new();
        let long = "x".repeat(100);
        let r = panic_report(&mut w, Some(("crates/x.rs", 12, 5)), &long.as_str());
        assert_eq!(r, Err(fmt::Error));
        assert!(w.len > 0);
        assert!("panicked at crates/x.rs:12:5: ".starts_with(&w.as_str()[..w.len.min(10)]));
    }

    #[test]
    fn banner_exact() {
        let mut w = Fixed::<128>::new();
        assert_eq!(banner("riscv64", 7, 0x8020_0000, &mut w), Ok(()));
        assert_eq!(
            w.as_str(),
            "kernel-image: riscv64 booted, hart 7, image at 0x80200000\n"
        );
    }

    #[test]
    #[cfg(target_pointer_width = "64")]
    fn banner_prints_a_higher_half_address_in_full() {
        let mut w = Fixed::<128>::new();
        assert_eq!(banner("x86_64", 0, 0xffff_ffff_8020_0000, &mut w), Ok(()));
        assert_eq!(
            w.as_str(),
            "kernel-image: x86_64 booted, hart 0, image at 0xffffffff80200000\n"
        );
    }

    #[test]
    fn banner_names_the_architecture_it_is_given() {
        // Mutation: the name hard-coded.
        let mut w = Fixed::<128>::new();
        assert_eq!(banner("aarch64", 1, 0x4008_0000, &mut w), Ok(()));
        assert_eq!(
            w.as_str(),
            "kernel-image: aarch64 booted, hart 1, image at 0x40080000\n"
        );
    }

    #[test]
    fn banner_into_broken_writer_is_err() {
        assert_eq!(banner("riscv64", 0, 0, &mut Broken), Err(fmt::Error));
    }
}
