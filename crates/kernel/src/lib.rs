//! The architecture-independent kernel logic, in safe code: the panic report and boot banner
//! formatting ([`report`]), the bounded poll ([`poll`]) and the capability table ([`cap`]).
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

pub mod cap;
pub mod mem;
pub mod poll;
pub mod report;
pub mod trap;

#[cfg(test)]
extern crate std;
