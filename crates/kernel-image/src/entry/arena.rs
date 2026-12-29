//! The arena: the `.arena` section's memory, in every image.

/// The size of the arena in bytes: 256 frames (spec 033 section 4.2).
pub(super) const ARENA_SIZE: usize = 0x10_0000;

/// The arena's memory: page-aligned, zero. Its table frames (all but the last) are reached only
/// through `hw::x86_64::ArenaTables` (made by `arena_tables`), the last frame only through
/// `write_data_word`; it is an `UnsafeCell` so those writes are allowed.
#[repr(C, align(4096))]
pub(super) struct Arena(
    #[allow(dead_code, reason = "reserves the section's bytes; never read")]
    pub(super)  core::cell::UnsafeCell<[u8; ARENA_SIZE]>,
);

// SAFETY: the static is accessed only through `hw::x86_64::ArenaTables` (the table frames,
// made once by `arena_tables`) and `write_data_word` (the last frame, which `ArenaTables`
// cannot reach), on the single boot core; no reference to the bytes is made anywhere else.
unsafe impl Sync for Arena {}

/// The arena, in the `.arena` section (`NOLOAD`, 1 MiB, from the link script).
#[used]
#[unsafe(link_section = ".arena")]
pub(super) static ARENA: Arena = Arena(core::cell::UnsafeCell::new([0; ARENA_SIZE]));
