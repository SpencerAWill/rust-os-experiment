//! The fallback loader's slot: depends on the interface crate only.

#![no_std]
#![forbid(unsafe_code)]

/// The interface version the loader hands to the core.
pub fn handoff_version() -> u32 {
    iface::VERSION
}
