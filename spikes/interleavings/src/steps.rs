//! Atomic steps. A call is split into steps at the points where a structure's serialisation can
//! be released (spec §4.2). Structure A has one lock over everything, so a call, or one iteration
//! of a re-issued call, is one step and no lock can be held between steps. The lock structures
//! B1 to B3 and the reclamation variants come in a later step.

use crate::model::{Error, Progress, State};
use crate::program::{Call, MAX_CORES, Programs};

/// The lock structure under test.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Structure {
    /// One lock over all tables: a call is one atomic step.
    A,
}

/// The state of a run: the model state and where each core is in its program. The programs are
/// fixed for a run and are not part of it.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Config {
    /// The model state.
    pub state: State,
    /// Each core's position: the index of the item it is on; a core with `pc == len` is done.
    pub pc: [u8; MAX_CORES],
}

impl Config {
    /// A run starting from `state`, every core at its first item.
    pub fn new(state: State) -> Self {
        Config {
            state,
            pc: [0; MAX_CORES],
        }
    }

    /// Whether core `c` has finished its program.
    pub fn finished(&self, progs: &Programs, c: usize) -> bool {
        self.pc[c] >= progs.progs[c].len
    }

    /// Whether every core has finished.
    pub fn all_finished(&self, progs: &Programs) -> bool {
        (0..progs.cores).all(|c| self.finished(progs, c))
    }
}

/// What a step did, for the explorer's report.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct StepInfo {
    /// The call failed with this error (and the core goes on to its next item).
    pub error: Option<Error>,
    /// A stepped call returned *not finished*: the core re-issues it.
    pub not_finished: bool,
}

/// Whether core `c` can take a step now. In A it can whenever it is unfinished: there is no lock
/// to wait on. (Q7 is checked against this by the explorer.)
pub fn enabled(_structure: Structure, cfg: &Config, progs: &Programs, c: usize) -> bool {
    !cfg.finished(progs, c)
}

/// Core `c` takes one step (it must be enabled).
pub fn step(structure: Structure, cfg: &mut Config, progs: &Programs, c: usize) -> StepInfo {
    match structure {
        Structure::A => step_a(cfg, progs, c),
    }
}

fn step_a(cfg: &mut Config, progs: &Programs, c: usize) -> StepInfo {
    let call = progs.progs[c].items[cfg.pc[c] as usize];
    let s = &mut cfg.state;
    let result: Result<Progress, Error> = match call {
        Call::Derive { src, dst, rights } => s
            .derive(src as usize, dst as usize, rights)
            .map(|()| Progress::Done),
        Call::Delete(i) => s.delete(i as usize).map(|()| Progress::Done),
        Call::Revoke { x, budget } => s.revoke_unit(x as usize, budget as usize),
        Call::Destroy { d, via } => s.destroy_unit(d as usize, via).and_then(|p| {
            if p == Progress::Done {
                // structure A, immediate reclamation: the free is the destroy's last unit
                s.free_object(d as usize)?;
            }
            Ok(p)
        }),
        Call::Map(i) => s.map(i as usize).map(|()| Progress::Done),
        Call::Unmap(r) => s.unmap(r as usize).map(|()| Progress::Done),
        Call::SetEventQueue(i) => s.set_event_queue(i as usize).map(|()| Progress::Done),
    };
    match result {
        Ok(Progress::NotFinished) => StepInfo {
            error: None,
            not_finished: true,
        },
        Ok(Progress::Done) => {
            cfg.pc[c] += 1;
            StepInfo {
                error: None,
                not_finished: false,
            }
        }
        Err(e) => {
            cfg.pc[c] += 1;
            StepInfo {
                error: Some(e),
                not_finished: false,
            }
        }
    }
}
