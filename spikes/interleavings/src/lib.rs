//! The interleavings spike's model library: the capability table, the derivation tree and the
//! domain object (`model`), and the invariants of spec §4.1 that hold on one state
//! (`invariants`). The scheduler and explorer come in later steps.

#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

pub mod invariants;
pub mod model;
