//! Programs: what each core runs (spec §4.2, §4.4). A program is at most [`MAX_ITEMS`] items, each
//! a call from the set below; a stepped call (revoke, destroy) is a re-issue loop, so it is one
//! item. The generator is allocation-free: it hands each program or program set to a closure.
//!
//! The call set of §4.4 is derive (into the own or the other domain), delete, revoke step,
//! destroy step, map, unmap and set event queue; notify, consume and the guest's own steps are in
//! [`crate::notify`]; [`Pool::full`] leaves them out and [`Pool::run`] has them.

use crate::model::{NIL, R_ALL, R_MAP, R_READ};

/// The most items in a program (§4.4).
pub const MAX_ITEMS: usize = 3;
/// The most cores in a run (§4.4).
pub const MAX_CORES: usize = 3;
/// The most calls in a pool.
pub const POOL_MAX: usize = 32;

/// One call of the set of §4.4, with its arguments fixed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Call {
    /// Derive slot `dst` from slot `src` with `rights`; `dst` in the other domain goes through
    /// that domain's insert window.
    Derive {
        /// Source slot.
        src: u8,
        /// Destination slot.
        dst: u8,
        /// Rights asked for.
        rights: u8,
    },
    /// Delete the capability in a slot.
    Delete(u8),
    /// Revoke step on a slot, up to `budget` descendants per call, re-issued until done.
    Revoke {
        /// The slot revoked.
        x: u8,
        /// The revoke budget *B*.
        budget: u8,
    },
    /// Destroy step on domain `d`, through the slot `via` (`NIL`: the original), re-issued until
    /// done.
    Destroy {
        /// The domain.
        d: u8,
        /// The slot of the capability the call goes through, or `NIL`.
        via: u8,
    },
    /// Map the frame in a slot.
    Map(u8),
    /// Remove a mapping record.
    Unmap(u8),
    /// Bind the event queue to the frame in a slot.
    SetEventQueue(u8),
    /// Look up slot `i` with no lock held, then read its table: the access outside the locks
    /// that a free before the quiescent point breaks (Q1). Not in [`Pool::full`].
    Peek(u8),
    /// Notify the guest's own queue with `bits` (the core's side, G.3 item 3).
    Notify {
        /// The badge OR-ed into the word.
        bits: u8,
    },
    /// The guest takes events: G3's load of the producer index, read of the records, store of
    /// the consumer index, then swap of the word (one step each).
    Consume,
    /// Guest step: swap the notify word to zero.
    GuestSwap,
    /// Guest step: read the records up to the producer index and store the consumer index there.
    GuestStoreCons,
    /// Guest step: store `bits` into the word (a context notifying its own word).
    GuestOr {
        /// The bits.
        bits: u8,
    },
}

/// A program of up to [`MAX_ITEMS`] calls.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Program {
    /// The calls; only the first `len` count.
    pub items: [Call; MAX_ITEMS],
    /// How many items.
    pub len: u8,
}

impl Program {
    /// A program from a slice of at most [`MAX_ITEMS`] calls.
    pub fn new(calls: &[Call]) -> Self {
        assert!(calls.len() <= MAX_ITEMS);
        let mut items = [Call::Delete(0); MAX_ITEMS];
        items[..calls.len()].copy_from_slice(calls);
        Program {
            items,
            len: calls.len() as u8,
        }
    }
}

/// One program per core.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Programs {
    /// How many cores run.
    pub cores: usize,
    /// Each core's program (the first `cores` count).
    pub progs: [Program; MAX_CORES],
}

impl Programs {
    /// The programs of the given cores.
    pub fn new(progs: &[Program]) -> Self {
        assert!(progs.len() <= MAX_CORES);
        let mut all = [Program::new(&[]); MAX_CORES];
        all[..progs.len()].copy_from_slice(progs);
        Programs {
            cores: progs.len(),
            progs: all,
        }
    }
}

/// The calls programs are built from.
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    /// The calls; only the first `n` count.
    pub calls: [Call; POOL_MAX],
    /// How many calls.
    pub n: usize,
}

impl Pool {
    /// A pool from a slice of calls.
    pub fn new(calls: &[Call]) -> Self {
        assert!(calls.len() <= POOL_MAX);
        let mut all = [Call::Delete(0); POOL_MAX];
        all[..calls.len()].copy_from_slice(calls);
        Pool {
            calls: all,
            n: calls.len(),
        }
    }

    /// The full pool, over the slots every initial state of `State` has in common: the owner's
    /// slots 0 to 2 (a memory range, the child's domain capability, a frame) and the child's
    /// table from slot 6. `budget` is the revoke budget *B*.
    pub fn full(budget: u8) -> Self {
        Pool::new(&[
            Call::Derive {
                src: 2,
                dst: 5,
                rights: R_ALL,
            },
            Call::Derive {
                src: 2,
                dst: 9,
                rights: R_READ | R_MAP,
            },
            Call::Derive {
                src: 2,
                dst: 10,
                rights: R_ALL,
            },
            Call::Delete(2),
            Call::Delete(3),
            Call::Revoke { x: 2, budget },
            Call::Revoke { x: 0, budget },
            Call::Destroy { d: 1, via: NIL },
            Call::Destroy { d: 1, via: 4 },
            Call::Map(2),
            Call::Unmap(0),
            Call::SetEventQueue(2),
        ])
    }

    /// The pool of the full runs: [`Pool::full`] and the notify side of §4.4, notify with two
    /// badges, consume, and the guest's own steps (swap the word, store the consumer index, store
    /// bits into the word). [`Call::Peek`] stays out (it is for the broken variants).
    pub fn run(budget: u8) -> Self {
        let mut calls = [Call::Delete(0); POOL_MAX];
        let full = Pool::full(budget);
        calls[..full.n].copy_from_slice(&full.calls[..full.n]);
        let extra = [
            Call::Notify { bits: 1 },
            Call::Notify { bits: 2 },
            Call::Consume,
            Call::GuestSwap,
            Call::GuestStoreCons,
            Call::GuestOr { bits: 4 },
        ];
        calls[full.n..full.n + extra.len()].copy_from_slice(&extra);
        Pool {
            calls,
            n: full.n + extra.len(),
        }
    }
}

/// Call `f` with each program of 1 to `max_len` calls from `pool`, in order; `f` returns whether
/// to go on.
pub fn for_each_program(pool: &Pool, max_len: usize, f: &mut dyn FnMut(&Program) -> bool) -> bool {
    fn rec(
        pool: &Pool,
        max_len: usize,
        cur: &mut [Call; MAX_ITEMS],
        len: usize,
        f: &mut dyn FnMut(&Program) -> bool,
    ) -> bool {
        if len > 0 {
            let p = Program {
                items: *cur,
                len: len as u8,
            };
            if !f(&p) {
                return false;
            }
        }
        if len == max_len {
            return true;
        }
        for c in &pool.calls[..pool.n] {
            cur[len] = *c;
            if !rec(pool, max_len, cur, len + 1, f) {
                return false;
            }
        }
        true
    }
    assert!(max_len <= MAX_ITEMS);
    let mut cur = [Call::Delete(0); MAX_ITEMS];
    rec(pool, max_len, &mut cur, 0, f)
}

/// Call `f` with every tuple of `cores` programs from `pool` (every order of the cores, no
/// symmetry reduction); `f` returns whether to go on.
pub fn for_each_set(
    pool: &Pool,
    max_len: usize,
    cores: usize,
    f: &mut dyn FnMut(&Programs) -> bool,
) -> bool {
    fn rec(
        pool: &Pool,
        max_len: usize,
        cores: usize,
        cur: &mut Programs,
        k: usize,
        f: &mut dyn FnMut(&Programs) -> bool,
    ) -> bool {
        if k == cores {
            return f(cur);
        }
        for_each_program(pool, max_len, &mut |p| {
            cur.progs[k] = *p;
            rec(pool, max_len, cores, cur, k + 1, f)
        })
    }
    assert!(cores <= MAX_CORES);
    let mut cur = Programs::new(&[]);
    cur.cores = cores;
    rec(pool, max_len, cores, &mut cur, 0, f)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn program_counts() {
        let pool = Pool::new(&[Call::Delete(1), Call::Map(2), Call::Unmap(0)]);
        let mut n = 0;
        for_each_program(&pool, 3, &mut |_| {
            n += 1;
            true
        });
        assert_eq!(n, 3 + 9 + 27);
        let mut sets = 0;
        for_each_set(&pool, 2, 2, &mut |_| {
            sets += 1;
            true
        });
        assert_eq!(sets, 12 * 12);
    }

    #[test]
    fn the_generator_stops_when_asked() {
        let pool = Pool::full(1);
        let mut n = 0;
        let finished = for_each_program(&pool, 3, &mut |_| {
            n += 1;
            n < 5
        });
        assert!(!finished);
        assert_eq!(n, 5);
    }
}
