//! The architecture-independent kernel logic, in safe code: the panic report and boot banner
//! formatting ([`report`]), the bounded poll ([`poll`]), the capability table ([`cap`]) and the
//! five empty hook functions ([`hook`]).
#![no_std]
#![forbid(unsafe_code)]
#![doc(test(attr(forbid(unsafe_code))))]

pub mod boot_scenario;
pub mod call;
pub mod cap;
pub mod hext;
pub mod hook;
pub mod mem;
pub mod poll;
pub mod report;
pub mod trap;

#[cfg(test)]
extern crate std;

#[cfg(test)]
mod tests {
    /// Overflow checks are on in both profiles (047-R4), so this runs under `test` and
    /// `test --release` alike.
    #[test]
    #[should_panic(expected = "attempt to add with overflow")]
    fn unchecked_add_overflow_panics() {
        // Mutation: `overflow-checks` off in the profile. `black_box` keeps the addition from
        // being rejected at compile time.
        let max = core::hint::black_box(u8::MAX);
        core::hint::black_box(max + 1);
    }
}
