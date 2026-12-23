//! The status words: the refusals a capability operation can return.

use core::fmt;

/// The wire status for success. [`Error`] holds the refusals only, so `Err(Error::Ok)` cannot
/// be written.
pub const OK: u64 = 0;

/// A refusal. The values are version 0 and may change before major version 1; 3 is free for a
/// wrong-kind refusal when a second kind of capability exists.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
pub enum Error {
    /// The word could never name a slot: generation 0, `u64::MAX`, or an index past the table.
    BadReference = 1,
    /// The slot is empty or retired, or its generation differs.
    StaleReference = 2,
    /// The capability lacks a right the operation needs.
    MissingRight = 4,
    /// An argument is malformed: a zero or wrapping range, unknown rights bits, a slot past the
    /// table.
    InvalidArgument = 5,
    /// The requested rights are not a subset of the source's.
    RightsExceedSource = 6,
    /// The range is outside the source's unused space.
    OutsideSource = 7,
    /// The destination slot is full or retired.
    SlotOccupied = 8,
    /// The derivation chain is already at the depth limit.
    TooDeep = 9,
    /// The capability has children.
    HasChildren = 10,
    /// Reserved: try again. Assigned now and never returned yet.
    Retry = 11,
}

impl Error {
    const fn text(self) -> &'static str {
        match self {
            Self::BadReference => "bad reference",
            Self::StaleReference => "stale reference",
            Self::MissingRight => "missing right",
            Self::InvalidArgument => "invalid argument",
            Self::RightsExceedSource => "rights exceed source",
            Self::OutsideSource => "range outside the source",
            Self::SlotOccupied => "slot occupied",
            Self::TooDeep => "derivation too deep",
            Self::HasChildren => "capability has children",
            Self::Retry => "retry",
        }
    }
}

impl From<Error> for u64 {
    fn from(e: Error) -> Self {
        e as Self
    }
}

impl TryFrom<u64> for Error {
    /// The rejected word: 0 (success), an unassigned number, or anything else.
    type Error = u64;

    fn try_from(n: u64) -> Result<Self, u64> {
        Ok(match n {
            1 => Self::BadReference,
            2 => Self::StaleReference,
            4 => Self::MissingRight,
            5 => Self::InvalidArgument,
            6 => Self::RightsExceedSource,
            7 => Self::OutsideSource,
            8 => Self::SlotOccupied,
            9 => Self::TooDeep,
            10 => Self::HasChildren,
            11 => Self::Retry,
            _ => return Err(n),
        })
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.text())
    }
}

impl core::error::Error for Error {}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    extern crate std;
    use std::string::ToString;

    const ALL: [(Error, u64); 10] = [
        (Error::BadReference, 1),
        (Error::StaleReference, 2),
        (Error::MissingRight, 4),
        (Error::InvalidArgument, 5),
        (Error::RightsExceedSource, 6),
        (Error::OutsideSource, 7),
        (Error::SlotOccupied, 8),
        (Error::TooDeep, 9),
        (Error::HasChildren, 10),
        (Error::Retry, 11),
    ];

    #[test]
    fn ok_is_zero_and_not_an_error() {
        assert_eq!(OK, 0);
        assert_eq!(Error::try_from(0), Err(0));
    }

    #[test]
    fn numbers_and_round_trip() {
        for (e, n) in ALL {
            assert_eq!(e as u64, n);
            assert_eq!(u64::from(e), n);
            assert_eq!(Error::try_from(n), Ok(e));
        }
    }

    #[test]
    fn unassigned_numbers_fail() {
        for n in [0, 3, 12, 13, u64::MAX] {
            assert_eq!(Error::try_from(n), Err(n));
        }
    }

    #[test]
    fn display_is_nonempty_and_distinct() {
        let texts: std::vec::Vec<_> = ALL.iter().map(|(e, _)| e.to_string()).collect();
        for (i, t) in texts.iter().enumerate() {
            assert_ne!(t, "");
            assert!(!texts[..i].contains(t));
        }
    }
}
