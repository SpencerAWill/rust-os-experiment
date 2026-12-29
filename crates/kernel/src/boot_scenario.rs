//! The boot scenario: which test or demonstration the kernel image runs after its common boot.
//!
//! The image reads `BOOT_SCENARIO` at build time with `option_env!` and passes it to
//! [`BootScenario::parse`] in a `const`, so an unknown name is a compile error.

/// What the kernel image does after the common boot.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BootScenario {
    /// The ordinary boot, the default.
    Normal,
    /// A deliberate kernel panic.
    Panic,
    /// A deliberate fault.
    Fault,
    /// The paging check.
    Paging,
    /// The user-mode entry check.
    Entry,
    /// The H-extension check.
    Hext,
}

/// The accepted scenario names, one lowercase name per variant.
pub const NAMES: [&str; 6] = ["normal", "panic", "fault", "paging", "entry", "hext"];

/// Byte-wise string equality; `==` on `&str` is not callable in a `const fn`.
const fn eq(a: &str, b: &str) -> bool {
    let (a, b) = (a.as_bytes(), b.as_bytes());
    if a.len() != b.len() {
        return false;
    }
    let mut i = 0;
    while i < a.len() {
        if a[i] != b[i] {
            return false;
        }
        i += 1;
    }
    true
}

impl BootScenario {
    /// The scenario named by `name`, or `None` when the name is not listed.
    ///
    /// `None` input is [`BootScenario::Normal`].
    pub const fn try_parse(name: Option<&str>) -> Option<Self> {
        let Some(name) = name else {
            return Some(Self::Normal);
        };
        if eq(name, "normal") {
            Some(Self::Normal)
        } else if eq(name, "panic") {
            Some(Self::Panic)
        } else if eq(name, "fault") {
            Some(Self::Fault)
        } else if eq(name, "paging") {
            Some(Self::Paging)
        } else if eq(name, "entry") {
            Some(Self::Entry)
        } else if eq(name, "hext") {
            Some(Self::Hext)
        } else {
            None
        }
    }

    /// The scenario named by `name`; `None` is [`BootScenario::Normal`].
    ///
    /// # Panics
    ///
    /// Panics on an unlisted name; in a `const` that is a compile error. The message lists the
    /// accepted names but not the bad value, because a const `panic!` takes only a literal.
    pub const fn parse(name: Option<&str>) -> Self {
        match Self::try_parse(name) {
            Some(s) => s,
            None => {
                panic!("unknown BOOT_SCENARIO; accepted: normal, panic, fault, paging, entry, hext")
            }
        }
    }
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    /// A `match` with no wildcard: adding a variant stops this compiling until it has an index.
    fn index(s: BootScenario) -> usize {
        match s {
            BootScenario::Normal => 0,
            BootScenario::Panic => 1,
            BootScenario::Fault => 2,
            BootScenario::Paging => 3,
            BootScenario::Entry => 4,
            BootScenario::Hext => 5,
        }
    }

    const VARIANTS: usize = 6;

    #[test]
    fn none_is_normal() {
        assert_eq!(BootScenario::parse(None), BootScenario::Normal);
    }

    #[test]
    fn normal_parses() {
        assert_eq!(BootScenario::parse(Some("normal")), BootScenario::Normal);
    }

    #[test]
    fn panic_parses() {
        assert_eq!(BootScenario::parse(Some("panic")), BootScenario::Panic);
    }

    #[test]
    fn fault_parses() {
        assert_eq!(BootScenario::parse(Some("fault")), BootScenario::Fault);
    }

    #[test]
    fn paging_parses() {
        assert_eq!(BootScenario::parse(Some("paging")), BootScenario::Paging);
    }

    #[test]
    fn entry_parses() {
        assert_eq!(BootScenario::parse(Some("entry")), BootScenario::Entry);
    }

    #[test]
    fn hext_parses() {
        assert_eq!(BootScenario::parse(Some("hext")), BootScenario::Hext);
    }

    #[test]
    fn unknown_names_are_rejected() {
        assert_eq!(BootScenario::try_parse(Some("Panic")), None);
        assert_eq!(BootScenario::try_parse(Some("")), None);
        assert_eq!(BootScenario::try_parse(Some("panic ")), None);
        assert_eq!(BootScenario::try_parse(Some("pani")), None);
    }

    #[test]
    fn names_cover_every_variant_once() {
        assert_eq!(NAMES.len(), VARIANTS);
        let mut seen = [false; VARIANTS];
        for name in NAMES {
            let v = BootScenario::try_parse(Some(name)).expect("every listed name parses");
            let i = index(v);
            assert!(!seen[i], "{name} repeats a variant");
            seen[i] = true;
        }
        assert!(seen.iter().all(|s| *s));
    }

    /// A const `panic!` cannot format `NAMES`, so its message repeats them; catch the panic.
    #[test]
    fn the_panic_message_lists_every_name() {
        let payload = std::panic::catch_unwind(|| BootScenario::parse(Some("x")))
            .expect_err("an unknown name panics");
        let message = payload
            .downcast_ref::<&str>()
            .copied()
            .or_else(|| {
                payload
                    .downcast_ref::<std::string::String>()
                    .map(std::string::String::as_str)
            })
            .expect("the payload is text");
        let (_, list) = message
            .split_once("accepted: ")
            .expect("the message has an accepted list");
        let listed: std::vec::Vec<&str> = list.split(", ").collect();
        assert_eq!(listed, NAMES, "the message differs from NAMES: {message}");
    }
}
