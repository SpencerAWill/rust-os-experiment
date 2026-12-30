//! The image's entry point: the symbol the linker takes as the entry, and the first Rust call.
//!
//! The stubs and `rust_entry` are in `start`, the per-architecture glue in `arch`, the arena in
//! `arena`, the Limine requests in `limine` and the `x86_64` paging memory in `paging` (both on
//! `x86_64` only) and the aarch64 and riscv64 one in `paging_high`.

mod arch;
mod arena;
#[cfg(target_arch = "x86_64")]
mod limine;
#[cfg(target_arch = "x86_64")]
mod paging;
#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
mod paging_high;
mod start;

#[cfg(target_arch = "riscv64")]
pub(crate) use arch::hext_probe;
pub(crate) use arch::{ARCH, console, enter_user, install_traps, park};
#[cfg(target_arch = "x86_64")]
pub(crate) use limine::base_revision_supported;
#[cfg(target_arch = "x86_64")]
pub(crate) use paging::{
    ActiveMapError, ActiveTables, DATA_FRAME_OFFSET, FRAMES, TEST_PAGE, data_frame_phys,
    image_layout, image_tables, switch_tables, user_text_phys, write_data_word,
};
#[cfg(any(target_arch = "aarch64", target_arch = "riscv64"))]
pub(crate) use paging_high::{
    ActiveMapError, ActiveTables, FRAMES, LAYOUT, TEST_PAGE, final_tables, guard_page,
    image_probe_pages, user_text_page,
};
pub(crate) use start::image_start;
