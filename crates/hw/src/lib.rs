//! Hardware access: one module per architecture, each the only place `unsafe` may appear,
//! and a safe host module for tests. Invariant: `unsafe` stays in those modules, with `SAFETY` comments.
//! Role: the core's only path to privileged instructions. See the book page "Privilege"
//! (book/src/privilege.md).
#![no_std]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::missing_safety_doc)]
#![doc(test(attr(forbid(unsafe_code))))]

// The edge to `abi` and `kernel` is declared before any code uses it.
use abi as _;
use kernel as _;

#[cfg(all(target_os = "none", target_arch = "x86_64"))]
#[allow(unsafe_code)]
pub mod x86_64;

#[cfg(all(target_os = "none", target_arch = "aarch64"))]
#[allow(unsafe_code)]
pub mod aarch64;

#[cfg(all(target_os = "none", target_arch = "riscv64"))]
#[allow(unsafe_code)]
pub mod riscv64;

#[cfg(not(target_os = "none"))]
pub mod host;
