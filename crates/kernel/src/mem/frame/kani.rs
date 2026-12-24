//! Bounded Kani proofs over a 4-frame arena at a symbolic aligned base: a frame the allocator
//! returns is aligned and inside the arena, and `free` of an out-of-range address never
//! succeeds. Run with `cargo kani -p kernel`.

use super::{Allocator, FRAME_SIZE, FreeError};

const FRAMES: u64 = 4;

/// An allocator at a symbolic base that `new` accepts.
fn any_allocator() -> (Allocator<4>, u64) {
    let base: u64 = kani::any();
    let a = Allocator::<4>::new(base);
    kani::assume(a.is_ok());
    (a.unwrap_or_else(|_| unreachable!()), base)
}

#[kani::proof]
#[kani::unwind(6)]
fn returned_frames_lie_in_the_arena() {
    let (mut a, base) = any_allocator();
    for _ in 0..5 {
        if kani::any() {
            if let Ok(f) = a.alloc() {
                assert!(f >= base);
                assert!(f - base < FRAMES * FRAME_SIZE);
                assert!(f % FRAME_SIZE == 0);
            }
        } else {
            let phys: u64 = kani::any();
            let offset = phys.wrapping_sub(base);
            let inside = phys >= base && offset < FRAMES * FRAME_SIZE && offset % FRAME_SIZE == 0;
            let r = a.free(phys);
            kani::cover!(r.is_ok(), "a free succeeds");
            if !inside {
                assert!(r == Err(FreeError::OutOfRange));
            }
        }
    }
}

#[kani::proof]
#[kani::unwind(6)]
fn free_of_an_out_of_range_address_never_succeeds() {
    let (mut a, base) = any_allocator();
    // Any history first.
    for _ in 0..3 {
        if kani::any() {
            let _ = a.alloc();
        }
    }
    let phys: u64 = kani::any();
    kani::assume(
        phys < base || phys - base >= FRAMES * FRAME_SIZE || (phys - base) % FRAME_SIZE != 0,
    );
    let before = a.clone();
    assert!(a.free(phys).is_err());
    assert!(a == before);
}
