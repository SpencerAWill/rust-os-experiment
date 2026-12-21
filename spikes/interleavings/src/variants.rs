//! The broken variants of spec §4.5 (R2): one switch per property, read by the steps. Each test
//! checks that the explorer, or the cycle search for progress, rejects its variant and prints
//! `rejected` with the schedule, and that the same program set under the real protocol is
//! accepted on that property (so the switch is what the check noticed).
//!
//! | variant | property | where the steps read it |
//! |---|---|---|
//! | [`Variant::MarkOutside`] | Q2 | `locks::need`: a destroy takes no lock |
//! | [`Variant::FreeEarly`] | Q1 | `steps::destroyed`: free at the last unit, quiescent or not |
//! | [`Variant::UnbindUnserialised`] | Q5 | `steps::enabled`: no wait for a delivery |
//! | [`Variant::GateRemoved`] | Q3 | `notify` C2: no outstanding-record test |
//! | [`Variant::UnboundedOr`] | Q3 | `notify` CAS: no attempt limit *N* |
//! | [`Variant::SweptDerive`] | Q4 clause 1 | `steps::derive_checked`: no refusal under a mark |
//! | [`Variant::TryRevoke`] | Q4 clause 2 | `steps::mode_for`: the revoke tries, others wait |
//! | [`Variant::ReattachDeleted`] | Q6 | `steps::split_delete`: parent read, locks dropped |
//! | [`Variant::OppositeOrder`] | Q7 | `locks::need`: derive takes the source table second |
//!
//! Q1 and Q5 needed an access outside the locks (the plan's step 4 note): `State::touch` marks a
//! derive's add into a freed table, and a delivery now remembers the frame its queue was bound to
//! and writes to it at the record and the producer index.

/// A broken variant switched on in [`crate::steps::Opts`], or none.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Variant {
    /// The real protocol.
    None,
    /// Q2: the destruction mark is set with no lock taken, so an add can fall between a derive's
    /// check and its add.
    MarkOutside,
    /// Q1: the free comes at the destroy's last unit though the reclamation point is quiescent.
    FreeEarly,
    /// Q5: an unbind does not wait for a delivery that holds the per-queue lock.
    UnbindUnserialised,
    /// Q3: a second notify record is written though one is outstanding.
    GateRemoved,
    /// Q3: the OR is retried without the limit *N*.
    UnboundedOr,
    /// Q4 clause 1: a derive under a revoke mark is accepted and swept, not refused.
    SweptDerive,
    /// Q4 clause 2: the revoke takes its locks with try-lock and retries, the derives block.
    TryRevoke,
    /// Q6: a delete re-attaches children to a parent it read before it dropped its locks.
    ReattachDeleted,
    /// Q7: a derive takes the destination's table lock and then the source's.
    OppositeOrder,
}

impl Variant {
    /// Every broken variant, in the order of spec §4.5.
    pub const BROKEN: [Variant; 9] = [
        Variant::MarkOutside,
        Variant::FreeEarly,
        Variant::UnbindUnserialised,
        Variant::GateRemoved,
        Variant::UnboundedOr,
        Variant::SweptDerive,
        Variant::TryRevoke,
        Variant::ReattachDeleted,
        Variant::OppositeOrder,
    ];

    /// The property the variant breaks.
    pub fn property(self) -> &'static str {
        match self {
            Variant::None => "none",
            Variant::MarkOutside => "Q2",
            Variant::FreeEarly => "Q1",
            Variant::UnbindUnserialised => "Q5",
            Variant::GateRemoved | Variant::UnboundedOr => "Q3",
            Variant::SweptDerive => "Q4 clause 1",
            Variant::TryRevoke => "Q4 clause 2",
            Variant::ReattachDeleted => "Q6",
            Variant::OppositeOrder => "Q7",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::explore::{Cx, Explorer, Failure, Found, Limits};
    use crate::model::{Kind, NIL, R_ALL, State};
    use crate::notify::NotifyOpts;
    use crate::program::{Call, Program, Programs};
    use crate::progress::{self, Fairness, Starved};
    use crate::steps::{LockMode, Opts, Reclaim, Structure};
    use std::prelude::rust_2024::*;
    use std::println;
    use std::time::Duration;

    fn limits() -> Limits {
        Limits::new(Duration::from_secs(60))
    }

    fn explore(o: Opts, init: State, progs: &Programs) -> Found {
        let mut ex = Explorer::new(o, limits()).collecting();
        let r: Result<_, Failure> = ex.run(init, progs);
        r.expect("the run is not cut");
        ex.found.clone()
    }

    fn print_rejected(v: Variant, o: Opts, progs: &Programs, what: &str, sched: &[u8]) {
        let cx = Cx {
            init: 0,
            progs: *progs,
            violation: None,
            sched: sched.to_vec(),
        };
        println!(
            "rejected {v:?} ({}) under {:?} {:?} {:?}: {what}; {cx}",
            v.property(),
            o.structure,
            o.mode,
            o.reclaim,
        );
    }

    /// The variant must break safety property `q` (an index of `explore::PROPS`) on `progs`, and
    /// the real protocol must not.
    fn rejects_safety(o: Opts, v: Variant, init: State, progs: &Programs, q: usize) {
        let real = explore(o, init, progs);
        assert!(
            real.q[q].is_none() && real.q7.is_none(),
            "the real protocol breaks {}: {real:?}",
            crate::explore::PROPS[q]
        );
        let broken = explore(o.with_variant(v), init, progs);
        let (viol, sched) = broken.q[q].as_ref().unwrap_or_else(|| {
            std::panic!("{v:?} accepted under {o:?}: {broken:?}");
        });
        print_rejected(v, o, progs, &format!("{viol:?}"), sched);
    }

    fn derive(src: u8, dst: u8) -> Call {
        Call::Derive {
            src,
            dst,
            rights: R_ALL,
        }
    }

    /// Slot 6 (the child's table) a frame under slot 2.
    fn with_child_frame() -> State {
        let mut s = State::base();
        s.raw_add(6, Kind::Frame, Some(2), R_ALL);
        s
    }

    fn two(a: &[Call], b: &[Call]) -> Programs {
        Programs::new(&[Program::new(a), Program::new(b)])
    }

    fn opts(st: Structure, rc: Reclaim) -> Opts {
        Opts::new(st, rc)
    }

    #[test]
    fn q2_mark_outside_the_serialisation() {
        // core 0 derives into the child's table, core 1 destroys the child: with the mark set
        // under no lock it falls between the derive's check and its add. The child's table holds
        // a frame, so the destroy takes two units and the add can come between them (with one
        // unit the free would show up as Q1 in the same state).
        let progs = two(&[derive(2, 7)], &[Call::Destroy { d: 1, via: NIL }]);
        for st in [Structure::B1, Structure::B2, Structure::B3] {
            let o = opts(st, Reclaim::Quiescent);
            rejects_safety(o, Variant::MarkOutside, with_child_frame(), &progs, 1);
        }
    }

    #[test]
    fn q1_free_before_the_quiescent_point() {
        // every call of the model is under its locks, so Q1 needs an access outside them: a
        // peek looks a slot up with no lock and reads its table a step later (I.2). The destroy
        // of the child frees its object between the two when the free does not wait.
        let progs = two(&[Call::Peek(6)], &[Call::Destroy { d: 1, via: NIL }]);
        for st in [Structure::B1, Structure::B2, Structure::B3] {
            let o = opts(st, Reclaim::Quiescent);
            rejects_safety(o, Variant::FreeEarly, with_child_frame(), &progs, 0);
        }
    }

    #[test]
    fn q5_unbind_not_serialised_with_a_delivery() {
        // a delivery to the child's queue; the delete of the frame it is bound to
        let mut init = with_child_frame();
        init.raw_bind(6);
        let progs = two(&[Call::Notify { bits: 1 }], &[Call::Delete(6)]);
        for st in [Structure::A, Structure::B2] {
            rejects_safety(
                opts(st, Reclaim::Quiescent),
                Variant::UnbindUnserialised,
                init,
                &progs,
                2,
            );
        }
    }

    #[test]
    fn q3_the_notify_gate_removed() {
        // notify, the guest swaps the word to zero but has not stored the consumer index, notify
        // again: the gate holds the second record back
        let progs = Programs::new(&[Program::new(&[
            Call::Notify { bits: 1 },
            Call::GuestSwap,
            Call::Notify { bits: 2 },
        ])]);
        rejects_safety(
            opts(Structure::A, Reclaim::Quiescent),
            Variant::GateRemoved,
            State::base(),
            &progs,
            4,
        );
    }

    #[test]
    fn q3_the_or_unbounded() {
        // the guest changes the word between the core's load and its compare-and-swap twice
        let progs = two(
            &[Call::Notify { bits: 1 }],
            &[Call::GuestOr { bits: 2 }, Call::GuestOr { bits: 4 }],
        );
        let o = opts(Structure::A, Reclaim::Quiescent).with_notify(NotifyOpts::new(1, 2));
        rejects_safety(o, Variant::UnboundedOr, State::base(), &progs, 4);
    }

    /// The revoker of slot 2 (budget `b`) against a derive stream that never ends, on the fan of
    /// six children (a revoke of one call per iteration needs several for either budget).
    fn endless(b: u8) -> Programs {
        two(
            &[Call::Revoke { x: 2, budget: b }],
            &[derive(2, 10), Call::Delete(10)],
        )
    }

    fn verdict(o: Opts, b: u8, f: Fairness) -> progress::Verdict {
        progress::check(o, State::fan(), &endless(b), 0b10, limits(), f).expect("not cut")
    }

    #[test]
    fn q4_a_swept_derive_with_a_stream_of_derives() {
        let o = opts(Structure::A, Reclaim::Quiescent);
        for b in [1, 2] {
            assert!(
                verdict(o, b, Fairness::Eventually).q4_holds(),
                "the real protocol refuses the derive: B={b}"
            );
            let v = verdict(
                o.with_variant(Variant::SweptDerive),
                b,
                Fairness::Eventually,
            );
            // a fair cycle in which the revoke re-issues without end, or the count of
            // iterations that delete a descendant passing ceil(D/B) on the way
            let (what, cx) = match (&v.q4_loop, &v.q4_count) {
                (Some(cx), _) => ("a fair cycle of the revoke", cx),
                (None, Some(cx)) => ("iterations past ceil(D/B)", cx),
                _ => std::panic!("SweptDerive accepted: B={b}: {}", progress::summary(&v)),
            };
            print_rejected(
                Variant::SweptDerive,
                o,
                &endless(b),
                &format!("{what}, B={b}, core 1 looped, {cx}"),
                &cx.sched,
            );
        }
    }

    #[test]
    fn q4_an_unfair_try_lock_revoke() {
        // blocking locks, the spec's fairness: the revoke waits and gets its turn; with the
        // revoke trying, it retries without end between the stream's calls
        let o = opts(Structure::B2, Reclaim::Quiescent).with_mode(LockMode::Blocking);
        for b in [1, 2] {
            assert!(
                verdict(o, b, Fairness::Eventually).q4_holds(),
                "a blocking revoke holds clause 2: B={b}"
            );
            let v = verdict(o.with_variant(Variant::TryRevoke), b, Fairness::Eventually);
            let Some(Starved::Retry(cx)) = &v.q4_starved else {
                std::panic!("TryRevoke accepted: B={b}: {}", progress::summary(&v));
            };
            print_rejected(
                Variant::TryRevoke,
                o,
                &endless(b),
                &format!("a fair cycle of retries, B={b}, core 1 looped, {cx}"),
                &cx.sched,
            );
        }
    }

    #[test]
    fn q6_a_delete_re_attaching_to_a_deleted_parent() {
        // chain 2 -> 3 -> 4: core 0 deletes 3 (reads parent 2), core 1 deletes 2 meanwhile
        let progs = two(&[Call::Delete(3)], &[Call::Delete(2)]);
        for st in [Structure::B1, Structure::B2, Structure::B3] {
            rejects_safety(
                opts(st, Reclaim::Quiescent),
                Variant::ReattachDeleted,
                State::chain(),
                &progs,
                3,
            );
        }
    }

    #[test]
    fn q7_two_locks_in_opposite_orders() {
        // owner to child and child to owner: each holds the destination's table and wants the
        // source's
        let progs = two(&[derive(2, 7)], &[derive(6, 3)]);
        let o = opts(Structure::B1, Reclaim::Quiescent);
        let init = with_child_frame();
        assert!(explore(o, init, &progs).q7.is_none(), "real B1 deadlocks");
        let found = explore(o.with_variant(Variant::OppositeOrder), init, &progs);
        let sched = found.q7.as_ref().expect("OppositeOrder accepted");
        print_rejected(Variant::OppositeOrder, o, &progs, "no core can step", sched);
    }
}
