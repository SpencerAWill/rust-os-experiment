//! The Limine requests: the base-revision tag and the Executable Address request.

/// The Limine base-revision tag (`PROTOCOL.md`, "Base Revisions"): three 8-byte aligned
/// little-endian `u64`, the two magic numbers and the requested revision, 6. Limine finds it in
/// the loaded image and writes 0 over the third word when it supports the revision. When it
/// supports revision 3 or later but not the requested one, it also writes the revision it used
/// into the second word. It is written by something other than this program, so it lives in an
/// `UnsafeCell`.
#[repr(transparent)]
struct BaseRevision(core::cell::UnsafeCell<[u64; 3]>);

// SAFETY: the only access after the bootloader's write is one volatile read of the third word
// in `base_revision_supported`, on the single core; nothing writes it afterwards.
unsafe impl Sync for BaseRevision {}

/// The tag, kept by the linker script (`KEEP`) and by `#[used]`, in the writable segment.
#[used]
#[unsafe(link_section = ".limine_requests")]
static BASE_REVISION: BaseRevision = BaseRevision(core::cell::UnsafeCell::new([
    0xf956_2b2d_5c95_a6c8,
    0x6a7b_3849_4453_6bdc,
    6,
]));

/// Whether Limine accepted base revision 6: it sets the tag's third word to 0 when it did.
pub(crate) fn base_revision_supported() -> bool {
    // SAFETY: `BASE_REVISION` is a live static of three `u64`, so the third word is in bounds,
    // aligned and initialised; the volatile read is needed because the bootloader wrote it
    // before entry, which the compiler cannot see.
    let word = unsafe { BASE_REVISION.0.get().cast::<u64>().add(2).read_volatile() };
    word == 0
}

/// The Limine Executable Address request (`PROTOCOL.md`, "Executable Address Feature"): four id
/// words, the request revision (0), and a response pointer that Limine fills in before entry. It
/// is written by something other than this program, so it lives in an `UnsafeCell`.
#[repr(C)]
struct ExecutableAddressRequest {
    id: [u64; 4],
    revision: u64,
    response: core::cell::UnsafeCell<*const ExecutableAddressResponse>,
}

/// Limine's answer to the Executable Address request.
#[repr(C)]
struct ExecutableAddressResponse {
    revision: u64,
    physical_base: u64,
    virtual_base: u64,
}

// SAFETY: the only access after the bootloader's write is one volatile read of `response` in
// `executable_address`, on the single core; nothing writes it afterwards.
unsafe impl Sync for ExecutableAddressRequest {}

/// The request, kept by the linker script (`KEEP`) and by `#[used]`, in the writable segment.
#[used]
#[unsafe(link_section = ".limine_requests")]
static EXECUTABLE_ADDRESS_REQUEST: ExecutableAddressRequest = ExecutableAddressRequest {
    id: [
        0xc7b1_dd30_df4c_8b88,
        0x0a82_e883_a194_f07b,
        0x71ba_7686_3cc5_5f63,
        0xb264_4a48_c516_a487,
    ],
    revision: 0,
    response: core::cell::UnsafeCell::new(core::ptr::null()),
};

/// The image's physical and virtual base, `(physical_base, virtual_base)`, from Limine's
/// response; `None` if Limine gave no response. The response lives in memory the tables
/// `switch_tables` loads need not map, so the caller must not call this once they are loaded
/// (spec 033 section 4.2); `paging`'s `executable_address` checks that.
pub(super) fn executable_address() -> Option<(u64, u64)> {
    // SAFETY: `EXECUTABLE_ADDRESS_REQUEST` is a live static, so its `response` field is in
    // bounds, aligned and initialised; the volatile read is needed because the bootloader wrote
    // it before entry, which the compiler cannot see.
    let response = unsafe { EXECUTABLE_ADDRESS_REQUEST.response.get().read_volatile() };
    if response.is_null() {
        return None;
    }
    // SAFETY: a non-null response is a pointer Limine wrote to a response struct of this
    // layout that it keeps in memory mapped (in its page tables) for the life of the boot-time
    // mapping; the caller must have checked that those tables are still the active ones, as
    // `paging`'s `executable_address` does. Nothing writes it, and the fields are plain `u64`,
    // so the volatile reads see initialised values.
    unsafe {
        Some((
            (&raw const (*response).physical_base).read_volatile(),
            (&raw const (*response).virtual_base).read_volatile(),
        ))
    }
}
