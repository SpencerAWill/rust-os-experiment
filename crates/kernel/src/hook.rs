//! The five hook functions of the entry path (ADR 0009). Every body is empty for now; M5 fills
//! them in. The call path calls three of them (spec 036-R7).

/// The places on the entry path where later milestones attach work.
pub trait Hooks {
    /// ADR 0009 place 1: a domain made a call; `number` and `args` are as the domain passed them.
    /// Called once per call, before the call is handled.
    fn call_made(&mut self, number: u64, args: &[u64; 6]);

    /// ADR 0009 place 2: the call finished with `status` and `value`. Called once per call, after
    /// `call_made`.
    fn call_result(&mut self, number: u64, status: u64, value: u64);

    /// ADR 0009 place 3: an event was written. No call site yet.
    fn event_written(&mut self);

    /// ADR 0009 place 4: control returns to the domain. Called once per resumed call, after
    /// `call_result`.
    fn return_to_domain(&mut self);

    /// ADR 0009 place 5: an asynchronous entry with the given `cause`. No call site yet.
    fn async_entry(&mut self, cause: u64);
}

/// The hooks with empty bodies: zero-sized, and every call compiles away.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoHooks;

impl Hooks for NoHooks {
    #[inline]
    fn call_made(&mut self, _number: u64, _args: &[u64; 6]) {}
    #[inline]
    fn call_result(&mut self, _number: u64, _status: u64, _value: u64) {}
    #[inline]
    fn event_written(&mut self) {}
    #[inline]
    fn return_to_domain(&mut self) {}
    #[inline]
    fn async_entry(&mut self, _cause: u64) {}
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;
    use std::vec::Vec;

    struct Recorder(Vec<&'static str>);

    impl Hooks for Recorder {
        fn call_made(&mut self, _number: u64, _args: &[u64; 6]) {
            self.0.push("call_made");
        }
        fn call_result(&mut self, _number: u64, _status: u64, _value: u64) {
            self.0.push("call_result");
        }
        fn event_written(&mut self) {
            self.0.push("event_written");
        }
        fn return_to_domain(&mut self) {
            self.0.push("return_to_domain");
        }
        fn async_entry(&mut self, _cause: u64) {
            self.0.push("async_entry");
        }
    }

    #[test]
    fn recorder_sees_each_method_by_name() {
        let mut r = Recorder(Vec::new());
        r.call_made(1, &[0; 6]);
        r.call_result(1, 0, 0);
        r.event_written();
        r.return_to_domain();
        r.async_entry(0);
        assert_eq!(
            r.0,
            [
                "call_made",
                "call_result",
                "event_written",
                "return_to_domain",
                "async_entry"
            ]
        );
    }

    #[test]
    fn no_hooks_implements_all_five_and_is_zero_sized() {
        let mut h = NoHooks;
        h.call_made(1, &[0; 6]);
        h.call_result(1, 0, 0);
        h.event_written();
        h.return_to_domain();
        h.async_entry(0);
        assert_eq!(core::mem::size_of::<NoHooks>(), 0);
    }
}
