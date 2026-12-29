//! The image's entry point: the symbol the linker takes as the entry, and the first Rust call.
//!
//! The stubs and `rust_entry` are in `start`, the per-architecture glue in `arch`, the arena in
//! `arena`, the Limine requests in `limine` and the paging memory in `paging` (the last two on
//! `x86_64` only).

mod arch;
mod arena;
#[cfg(target_arch = "x86_64")]
mod limine;
#[cfg(target_arch = "x86_64")]
mod paging;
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
pub(crate) use start::image_start;
