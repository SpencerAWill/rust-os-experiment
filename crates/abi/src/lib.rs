//! The kernel's binary interface: the types and constants shared between the kernel and its
//! users. It holds the capability reference ([`CapRef`]) and the status words ([`Error`],
//! [`OK`]). The values are version 0 and may change before major version 1.
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

mod cap;
mod error;

pub use cap::CapRef;
pub use error::{Error, OK};
