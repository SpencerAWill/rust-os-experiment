//! A bounded Kani proof: over a 3-slot table, a symbolic root and up to three symbolic derive
//! or delete operations keep [`Table::check`] true. Run with `cargo kani -p kernel`.

use super::{Rights, Slot, Table};
use abi::CapRef;

/// A symbolic rights set of the five defined bits.
fn any_rights() -> Rights {
    Rights::from_bits(kani::any()).unwrap_or_else(|| {
        kani::assume(false);
        Rights::EMPTY
    })
}

/// A symbolic reference to one of the three slots, at generation 1 or 2.
fn any_ref() -> CapRef {
    let index: u32 = kani::any();
    let generation: u32 = kani::any();
    kani::assume(index < 3 && generation >= 1 && generation <= 2);
    CapRef::new(index, generation).unwrap_or(CapRef::SELF)
}

#[kani::proof]
#[kani::unwind(6)]
fn table_invariants_hold() {
    let mut slots = [Slot::EMPTY; 3];
    let mut table = Table::new(&mut slots).unwrap();

    let (base, length): (u64, u64) = (kani::any(), kani::any());
    kani::assume(base <= 64 && length >= 1 && length <= 64);
    let _ = table.insert_root(0, base, length, any_rights());
    assert!(table.check().is_ok());

    for _ in 0..3 {
        if kani::any() {
            let dest: u32 = kani::any();
            kani::assume(dest < 4);
            let (b, l): (u64, u64) = (kani::any(), kani::any());
            // `b` is an offset into the source's range.
            kani::assume(b <= 128 && l <= 64);
            let r = table.derive(any_ref(), dest, b, l, any_rights());
            kani::cover!(r.is_ok(), "a derive succeeds");
        } else {
            let r = table.delete(any_ref());
            kani::cover!(r.is_ok(), "a delete succeeds");
        }
        assert!(table.check().is_ok());
    }
}
