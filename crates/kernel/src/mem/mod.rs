//! Physical memory management: the frame allocator ([`frame`]), page tables ([`paging`], `x86_64`
//! and aarch64), the aarch64 kernel address layout ([`layout`]) and the image-frame policy
//! ([`image`]).
//! Role: the core owns address translation and hands out 4 KiB frames from one fixed arena.
//! Invariant: a frame the allocator returns is aligned and inside the arena (Kani-checked).
//! Safe code, no allocation, no lock. The book page "Memory" (book/src/memory.md) explains it.

pub mod frame;
pub mod image;
pub mod layout;
pub mod paging;
