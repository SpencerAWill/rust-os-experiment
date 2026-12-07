//! Spike (chunk 014, spec §4.5): a host-tested model of the exokernel interface's bookkeeping,
//! as the research note `docs/research/exokernel-interface.md` parts C, D and E decide it.
//! Tables live in storage the caller supplies; nothing allocates and nothing panics on a guest's
//! input (every bad argument is an error value).

#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

pub mod cap;
pub mod domain;
pub mod memory;
pub mod revoke;

pub use cap::{CapError, CapRef, CapTable, MAX_DERIVE_DEPTH, Rights, Slot};
pub use domain::{Delivery, Domain, DomainError, DomainId, Domains, MAX_DOMAIN_DEPTH};
pub use memory::{MemError, Memory, Object};
pub use revoke::Progress;
