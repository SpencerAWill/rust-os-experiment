//! The bootable kernel image: the entry point and the panic handler, linking the core crates.
#![no_std]
#![no_main]
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::missing_safety_doc)]

#[allow(unsafe_code)]
mod entry;
mod panic;
