//! The kernel's binary interface: the types and constants shared between the kernel and its
//! users. It holds the capability reference ([`CapRef`]) and the status words ([`Error`],
//! [`OK`]). The values are version 0 and may change before major version 1.
//! Role: the only surface shared by the kernel and its users; `no_std`, no `unsafe`.
//! See the book page "Exokernel interface" (book/src/exokernel-interface.md).
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

mod cap;
mod error;

pub use cap::CapRef;
pub use error::{Error, OK};
