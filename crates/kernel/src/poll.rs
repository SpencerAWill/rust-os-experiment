//! A bounded poll: wait for a condition for a limited number of tries.

/// Calls `f` up to `limit` times and returns true at the first call that returns true, without
/// calling it again. Returns false after exactly `limit` calls that all returned false; with
/// `limit == 0` it returns false and calls nothing.
pub fn poll_until(limit: u32, mut f: impl FnMut() -> bool) -> bool {
    for _ in 0..limit {
        if f() {
            return true;
        }
    }
    false
}

#[cfg(test)]
#[allow(clippy::missing_panics_doc)] // test functions assert; they are not API
mod tests {
    use super::*;

    #[test]
    fn true_on_third_call() {
        let mut calls = 0;
        let ok = poll_until(3, || {
            calls += 1;
            calls == 3
        });
        assert!(ok);
        assert_eq!(calls, 3);
    }

    #[test]
    fn true_on_first_call_stops() {
        let mut calls = 0;
        assert!(poll_until(5, || {
            calls += 1;
            true
        }));
        assert_eq!(calls, 1);
    }

    #[test]
    fn false_forever_makes_exactly_limit_calls() {
        let mut calls = 0;
        let ok = poll_until(4, || {
            calls += 1;
            false
        });
        assert!(!ok);
        assert_eq!(calls, 4);
    }

    #[test]
    fn limit_one_true_on_the_first_call() {
        // Mutation: an off-by-one that allows no call at the limit boundary.
        let mut calls = 0;
        assert!(poll_until(1, || {
            calls += 1;
            true
        }));
        assert_eq!(calls, 1);
    }

    #[test]
    fn limit_zero_calls_nothing() {
        let mut calls = 0;
        let ok = poll_until(0, || {
            calls += 1;
            true
        });
        assert!(!ok);
        assert_eq!(calls, 0);
    }
}
