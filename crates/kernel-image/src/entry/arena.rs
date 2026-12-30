//! The arena: the `.arena` section's memory, in every image.

/// The size of the arena in bytes: 256 frames (spec 033 section 4.2).
pub(super) const ARENA_SIZE: usize = 0x10_0000;

/// The arena's memory: page-aligned, zero. Its table frames (all but the last) are reached only
/// through the architecture's `hw` `ArenaTables`, the last frame only through `write_data_word`
/// and the user program's stack mapping; it is an `UnsafeCell` so those writes are allowed.
#[repr(C, align(4096))]
pub(super) struct Arena(
    #[allow(dead_code, reason = "reserves the section's bytes; never read")]
    pub(super)  core::cell::UnsafeCell<[u8; ARENA_SIZE]>,
);

// SAFETY: the kernel reaches the static only through `ArenaTables` for the table frames
// (x86_64: `hw::x86_64::ArenaTables`, made once by `arena_tables` in `entry/paging.rs`; aarch64:
// `hw::aarch64::ArenaTables`, made once by `final_tables` in `entry/paging_aarch64.rs`) and
// through `write_data_word` for the last frame, which `ArenaTables` cannot reach, on the single
// boot core; no reference to the bytes is made anywhere else. The user program's stack is that
// last frame, written while no kernel code holds a reference to it. riscv64 does not access it.
unsafe impl Sync for Arena {}

/// The arena, in the `.arena` section (`NOLOAD`, 1 MiB, from the link script).
#[used]
#[unsafe(link_section = ".arena")]
pub(super) static ARENA: Arena = Arena(core::cell::UnsafeCell::new([0; ARENA_SIZE]));
