//! Spike: a small `no_std` library with safe logic and one confined `unsafe` module,
//! used to see which of the unsafe policy's host checks run on this machine.

#![no_std]
// Every `unsafe` block anywhere in the crate needs a `// SAFETY:` comment.
#![deny(clippy::undocumented_unsafe_blocks)]

pub mod mmio;
pub mod ring;
