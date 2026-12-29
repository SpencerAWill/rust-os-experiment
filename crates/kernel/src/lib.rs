//! The architecture-independent kernel logic, in safe code: the panic report and boot banner
//! formatting ([`report`]), the bounded poll ([`poll`]), the capability table ([`cap`]) and the
//! five empty hook functions ([`hook`]).
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

pub mod boot_scenario;
pub mod call;
pub mod cap;
pub mod hext;
pub mod hook;
pub mod mem;
pub mod poll;
pub mod report;
pub mod trap;

#[cfg(test)]
extern crate std;
