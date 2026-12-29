//! Formatting of the H-extension probe report (spec 044 section 4.3), over any
//! `core::fmt::Write`.

use core::fmt::{self, Write};

/// What the riscv64 probe read: `hstatus`, the `hgatp` read-back after writing each of the MODE
/// values 8, 9 and 10, and a last `hgatp` read after the restore to 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HextProbe {
    /// The value of `hstatus`.
    pub hstatus: u64,
    /// `hgatp` read back after writing MODE 8 (Sv39x4).
    pub sv39x4: u64,
    /// `hgatp` read back after writing MODE 9 (Sv48x4).
    pub sv48x4: u64,
    /// `hgatp` read back after writing MODE 10 (Sv57x4).
    pub sv57x4: u64,
    /// `hgatp` read after the restore to 0 (Bare).
    pub last: u64,
}

/// The MODE field of `hgatp` (bits 63 to 60).
const fn mode_of(hgatp: u64) -> u64 {
    hgatp >> 60
}

const fn yes_no(b: bool) -> &'static str {
    if b { "yes" } else { "no" }
}

/// Writes `hext: probe at 0x<addr>\n`, the address in lowercase hex without padding.
///
/// # Errors
///
/// Returns `Err` if the writer does.
pub fn probe_line(addr: usize, w: &mut dyn Write) -> fmt::Result {
    writeln!(w, "hext: probe at {addr:#x}")
}

/// Writes the three report lines: `hext: hstatus=0x<hex>`, the `hext: hgatp` line (`yes` for a
/// mode when its read-back MODE equals the MODE written, `bare=yes` when the last read is 0) and
/// `hext: present`.
///
/// # Errors
///
/// Returns `Err` if the writer does; what was written before the failure stays written.
pub fn report(p: &HextProbe, w: &mut dyn Write) -> fmt::Result {
    writeln!(w, "hext: hstatus={:#x}", p.hstatus)?;
    writeln!(
        w,
        "hext: hgatp sv39x4={} sv48x4={} sv57x4={} bare={}",
        yes_no(mode_of(p.sv39x4) == 8),
        yes_no(mode_of(p.sv48x4) == 9),
        yes_no(mode_of(p.sv57x4) == 10),
        yes_no(p.last == 0),
    )?;
    writeln!(w, "hext: present")
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use std::string::String;

    struct Broken;

    impl Write for Broken {
        fn write_str(&mut self, _: &str) -> fmt::Result {
            Err(fmt::Error)
        }
    }

    const TYPICAL: HextProbe = HextProbe {
        hstatus: 0x2_0000_00a0,
        sv39x4: 8 << 60,
        sv48x4: 9 << 60,
        sv57x4: 10 << 60,
        last: 0,
    };

    #[test]
    fn probe_line_prints_the_address() {
        let mut s = String::new();
        probe_line(0x8020_1234, &mut s).unwrap();
        assert_eq!(s, "hext: probe at 0x80201234\n");
    }

    #[test]
    fn report_prints_the_three_lines_for_a_typical_set() {
        let mut s = String::new();
        report(&TYPICAL, &mut s).unwrap();
        assert_eq!(
            s,
            "hext: hstatus=0x2000000a0\n\
             hext: hgatp sv39x4=yes sv48x4=yes sv57x4=yes bare=yes\n\
             hext: present\n"
        );
    }

    #[test]
    fn a_mode_whose_read_back_differs_is_no() {
        let p = HextProbe {
            sv48x4: 0,
            sv57x4: 8 << 60,
            ..TYPICAL
        };
        let mut s = String::new();
        report(&p, &mut s).unwrap();
        assert!(
            s.contains("hext: hgatp sv39x4=yes sv48x4=no sv57x4=no bare=yes\n"),
            "{s}"
        );
    }

    #[test]
    fn bare_is_no_when_the_last_read_is_nonzero() {
        let p = HextProbe {
            last: 8 << 60,
            ..TYPICAL
        };
        let mut s = String::new();
        report(&p, &mut s).unwrap();
        assert!(s.contains("bare=no\n"), "{s}");
    }

    #[test]
    fn a_failing_writer_is_an_error() {
        assert_eq!(probe_line(1, &mut Broken), Err(fmt::Error));
        assert_eq!(report(&TYPICAL, &mut Broken), Err(fmt::Error));
    }
}
