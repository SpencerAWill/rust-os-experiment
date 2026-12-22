//! The interleavings spike's model library: the capability table, the derivation tree and the
//! domain object (`model`), and the invariants of spec §4.1 that hold on one state
//! (`invariants`). The programs and atomic steps
//! (`program`, `steps`) and the schedule explorer (`explore`, test-only) run them.

#![no_std]
#![forbid(unsafe_code)]

#[cfg(test)]
extern crate std;

#[cfg(test)]
pub mod explore;
#[cfg(test)]
mod full;
pub mod invariants;
pub mod locks;
pub mod model;
pub mod notify;
pub mod program;
#[cfg(test)]
pub mod progress;
pub mod steps;
pub mod variants;
