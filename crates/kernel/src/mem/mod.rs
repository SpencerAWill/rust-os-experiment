//! Physical memory management: the frame allocator ([`frame`]), page tables ([`paging`], `x86_64`,
//! aarch64 and riscv64), the high-half kernel address layout of aarch64 and riscv64 ([`layout`])
//! and the policy for what may be mapped ([`image`]).
//! Role: the core owns address translation and hands out 4 KiB frames from one fixed arena.
//! Invariant: a frame the allocator returns is aligned and inside the arena (Kani-checked).
//! Safe code, no allocation, no lock. The book page "Memory" (book/src/memory.md) explains it.

pub mod frame;
pub mod image;
pub mod layout;
pub mod paging;
