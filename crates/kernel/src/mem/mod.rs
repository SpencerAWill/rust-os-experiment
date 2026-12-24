//! Physical memory management: the frame allocator ([`frame`]) and `x86_64` page tables ([`paging`]).
//! Role: the core owns address translation and hands out 4 KiB frames from one fixed arena.
//! Invariant: a frame the allocator returns is aligned and inside the arena (Kani-checked).
//! Safe code, no allocation, no lock. The book page "Memory" (book/src/memory.md) explains it.

pub mod frame;
pub mod image;
pub mod paging;
