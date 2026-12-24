//! Physical memory management: the frame allocator ([`frame`]) and `x86_64` page tables ([`paging`]). Safe code, no allocation, no lock.

pub mod frame;
pub mod paging;
