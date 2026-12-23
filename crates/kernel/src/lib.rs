//! The architecture-independent kernel logic, in safe code: the panic report and boot banner
//! formatting ([`report`]), the bounded poll ([`poll`]) and the capability table ([`cap`]).
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

// The edge to `abi` is declared before any code uses it.
use abi as _;

pub mod cap;
pub mod poll;
pub mod report;

#[cfg(test)]
extern crate std;
