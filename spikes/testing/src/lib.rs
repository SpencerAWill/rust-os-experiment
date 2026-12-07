//! Spike: a small `no_std` library with safe logic and one confined `unsafe` module,
//! used to see which of the unsafe policy's host checks run on this machine.
//! The lint shape is ADR 0006 rule 2: `deny(unsafe_code)` at the root, `allow` only on the
//! modules that hold `unsafe`, `forbid` on safe-logic modules.

#![no_std]
#![deny(unsafe_code)]
// Every `unsafe` block anywhere in the crate needs a `// SAFETY:` comment.
#![deny(clippy::undocumented_unsafe_blocks)]

#[allow(unsafe_code)]
pub mod mmio;
pub mod ring;
