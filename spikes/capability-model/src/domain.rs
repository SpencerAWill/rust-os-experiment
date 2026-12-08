//! Domains and fault routing (note D.6, D.8): a fault goes to the nearest ancestor that accepts
//! child events, within a depth limit; with none, the domain and its descendants are destroyed
//! and their memory returns to the supplier. Capability tables are not modelled here: deleting
//! a destroyed domain's capabilities is `CapTable`'s part and is not joined to a domain.

use crate::memory::{MemError, Memory, Object};

const NONE: u8 = u8::MAX;
/// Maximum domain nesting depth: bounds the routing walk (note D.6).
pub const MAX_DOMAIN_DEPTH: u32 = 4;
/// Units of supplied memory a domain object takes.
pub const DOMAIN_COST: u32 = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DomainId(pub u8);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DomainError {
    /// The domain does not exist.
    BadDomain,
    /// No empty domain slot.
    Full,
    /// The supplied memory cannot hold the domain object.
    Memory(MemError),
    /// The new domain would be deeper than `MAX_DOMAIN_DEPTH` (note D.6).
    TooDeep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Delivery {
    Handler(DomainId),
    Destroyed,
}

/// A domain: alive while it holds its object.
#[derive(Debug)]
pub struct Domain {
    parent: u8,
    accepts: bool,
    object: Option<Object>,
}

impl Domain {
    pub const EMPTY: Domain = Domain {
        parent: NONE,
        accepts: false,
        object: None,
    };
}

pub struct Domains<'a> {
    slots: &'a mut [Domain],
}

impl<'a> Domains<'a> {
    pub fn new(slots: &'a mut [Domain]) -> Self {
        for s in slots.iter_mut() {
            *s = Domain::EMPTY;
        }
        Self { slots }
    }

    fn get(&self, d: DomainId) -> Result<&Domain, DomainError> {
        match self.slots.get(d.0 as usize) {
            Some(s) if s.object.is_some() => Ok(s),
            _ => Err(DomainError::BadDomain),
        }
    }

    pub fn is_alive(&self, d: DomainId) -> bool {
        self.get(d).is_ok()
    }

    pub fn parent(&self, d: DomainId) -> Option<DomainId> {
        self.get(d)
            .ok()
            .filter(|s| s.parent != NONE)
            .map(|s| DomainId(s.parent))
    }

    /// Creates a domain, charging `DOMAIN_COST` to `mem`; it fails, changing nothing, without
    /// space or past `MAX_DOMAIN_DEPTH`, so routing always reaches the root. `accepts` says whether
    /// it takes its descendants' faults.
    pub fn create(
        &mut self,
        parent: Option<DomainId>,
        accepts: bool,
        mem: &mut Memory,
    ) -> Result<DomainId, DomainError> {
        if let Some(p) = parent {
            self.get(p)?;
            if self.depth(p) >= MAX_DOMAIN_DEPTH {
                return Err(DomainError::TooDeep);
            }
        }
        let i = self
            .slots
            .iter()
            .position(|s| s.object.is_none())
            .ok_or(DomainError::Full)?;
        if i >= NONE as usize {
            return Err(DomainError::Full);
        }
        let object = mem.create(DOMAIN_COST).map_err(DomainError::Memory)?;
        self.slots[i] = Domain {
            parent: parent.map_or(NONE, |p| p.0),
            accepts,
            object: Some(object),
        };
        Ok(DomainId(i as u8))
    }

    /// Ancestors above `d`; `create` keeps it within `MAX_DOMAIN_DEPTH`.
    fn depth(&self, d: DomainId) -> u32 {
        let mut n = 0;
        let mut cur = &self.slots[d.0 as usize];
        while cur.parent != NONE && n <= MAX_DOMAIN_DEPTH {
            cur = &self.slots[cur.parent as usize];
            n += 1;
        }
        n
    }

    /// The handler for a fault in `d`: the nearest ancestor that accepts child events, looking
    /// at most `MAX_DOMAIN_DEPTH` ancestors up. `None` when there is none.
    pub fn route(&self, d: DomainId) -> Option<DomainId> {
        let mut cur = self.get(d).ok()?;
        for _ in 0..MAX_DOMAIN_DEPTH {
            if cur.parent == NONE {
                return None;
            }
            let p = self.get(DomainId(cur.parent)).ok()?;
            if p.accepts {
                return Some(DomainId(cur.parent));
            }
            cur = p;
        }
        None
    }

    /// Delivers a fault in `d`: to its handler, or, with none, destroys `d` and its descendants,
    /// returning their memory to `mem`.
    pub fn fault(&mut self, d: DomainId, mem: &mut Memory) -> Result<Delivery, DomainError> {
        self.get(d)?;
        if let Some(h) = self.route(d) {
            return Ok(Delivery::Handler(h));
        }
        for i in 0..self.slots.len() {
            if self.is_below(i, d.0)
                && let Some(o) = self.slots[i].object.take()
            {
                mem.destroy(o);
            }
        }
        Ok(Delivery::Destroyed)
    }

    /// True when slot `i` is domain `d` or lies below it (at most one step per slot).
    fn is_below(&self, i: usize, d: u8) -> bool {
        let mut cur = i;
        for _ in 0..=self.slots.len() {
            if cur == d as usize {
                return self.slots[i].object.is_some();
            }
            match self.slots.get(cur) {
                Some(s) if s.parent != NONE => cur = s.parent as usize,
                _ => return false,
            }
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{vec, vec::Vec};

    type Route = fn(&Domains, DomainId) -> Option<DomainId>;
    type Create = for<'a, 'b, 'c> fn(
        &'a mut Domains<'b>,
        Option<DomainId>,
        bool,
        &'c mut Memory,
    ) -> Result<DomainId, DomainError>;

    /// Reference for P5, without the depth limit (`create` keeps every tree within it): the
    /// nearest strict ancestor that accepts.
    fn expected(par: &[Option<usize>], acc: &[bool], d: usize) -> Option<usize> {
        let mut cur = par[d];
        while let Some(p) = cur {
            if acc[p] {
                return Some(p);
            }
            cur = par[p];
        }
        None
    }

    /// `create` without the depth check: what the check is tested against.
    fn broken_create_without_depth_check(
        ds: &mut Domains,
        parent: Option<DomainId>,
        accepts: bool,
        mem: &mut Memory,
    ) -> Result<DomainId, DomainError> {
        let i = ds.slots.iter().position(|s| s.object.is_none()).unwrap();
        let object = mem.create(DOMAIN_COST).map_err(DomainError::Memory)?;
        ds.slots[i] = Domain {
            parent: parent.map_or(NONE, |p| p.0),
            accepts,
            object: Some(object),
        };
        Ok(DomainId(i as u8))
    }

    /// P5, for `route` and `create`, over every tree of up to 6 domains (deep enough to pass the
    /// limit) and every choice of which accept: each domain `create` allows is routed to the
    /// nearest accepting ancestor, so no fault destroys a domain whose ancestor accepts.
    fn p5_holds(route: Route, create: Create) -> bool {
        for n in 1..=MAX_DOMAIN_DEPTH as usize + 2 {
            let mut trees: Vec<Vec<Option<usize>>> = vec![vec![]];
            for i in 0..n {
                trees = trees
                    .into_iter()
                    .flat_map(|t| {
                        (0..=i).map(move |p| {
                            let mut t = t.clone();
                            t.push(if p == i { None } else { Some(p) });
                            t
                        })
                    })
                    .collect();
            }
            for par in &trees {
                for mask in 0..1u32 << n {
                    let acc: Vec<bool> = (0..n).map(|i| mask >> i & 1 == 1).collect();
                    let mut slots: Vec<Domain> = (0..n).map(|_| Domain::EMPTY).collect();
                    let mut ds = Domains::new(&mut slots);
                    let mut mem = Memory::new(64);
                    let mut ids: Vec<Option<DomainId>> = vec![];
                    for i in 0..n {
                        let id = match par[i] {
                            None => create(&mut ds, None, acc[i], &mut mem).ok(),
                            Some(p) => {
                                ids[p].and_then(|p| create(&mut ds, Some(p), acc[i], &mut mem).ok())
                            }
                        };
                        ids.push(id);
                    }
                    for d in 0..n {
                        let Some(id) = ids[d] else { continue };
                        let want = expected(par, &acc, d).map(|p| ids[p].unwrap());
                        if route(&ds, id) != want {
                            return false;
                        }
                    }
                }
            }
        }
        true
    }

    #[test]
    fn p5_fault_goes_to_the_nearest_accepting_ancestor() {
        assert!(p5_holds(
            |ds, d| ds.route(d),
            |ds, p, a, m| ds.create(p, a, m)
        ));
    }

    #[test]
    fn p5_broken_routing_that_skips_the_nearest_handler_is_rejected() {
        let broken: Route = |ds, d| ds.parent(d).and_then(|p| ds.route(p));
        assert!(!p5_holds(broken, |ds, p, a, m| ds.create(p, a, m)));
        std::println!("P5 broken variant (skips the nearest handler): rejected");
    }

    #[test]
    fn p5_create_without_the_depth_check_is_rejected() {
        assert!(!p5_holds(
            |ds, d| ds.route(d),
            broken_create_without_depth_check
        ));
        std::println!("P5 broken variant (create skips the depth check): rejected");
    }

    #[test]
    fn p5_no_handler_destroys_the_domain_and_its_subtree_and_returns_memory() {
        let mut slots: Vec<Domain> = (0..6).map(|_| Domain::EMPTY).collect();
        let mut ds = Domains::new(&mut slots);
        let mut mem = Memory::new(5 * DOMAIN_COST);
        let root = ds.create(None, false, &mut mem).unwrap();
        let a = ds.create(Some(root), false, &mut mem).unwrap();
        let b = ds.create(Some(a), false, &mut mem).unwrap();
        let c = ds.create(Some(root), true, &mut mem).unwrap();
        let _ = ds.create(Some(c), false, &mut mem).unwrap();
        assert_eq!(mem.free(), 0);
        assert_eq!(
            ds.create(None, false, &mut mem),
            Err(DomainError::Memory(MemError::NoSpace))
        );
        // a fault in b: a does not accept, root does not accept: destroyed alone
        assert_eq!(ds.fault(b, &mut mem), Ok(Delivery::Destroyed));
        assert_eq!(mem.free(), DOMAIN_COST);
        // a fault in a: no accepting ancestor: a is destroyed (b already is)
        assert_eq!(ds.fault(a, &mut mem), Ok(Delivery::Destroyed));
        assert!(ds.is_alive(root) && ds.is_alive(c));
        assert_eq!(mem.free(), 2 * DOMAIN_COST);
        // a fault below c goes to c and destroys nothing
        assert_eq!(ds.fault(DomainId(4), &mut mem), Ok(Delivery::Handler(c)));
        // a fault in the root: no ancestor: everything below it goes
        assert_eq!(ds.fault(root, &mut mem), Ok(Delivery::Destroyed));
        assert_eq!(mem.free(), 5 * DOMAIN_COST);
        assert_eq!(ds.fault(root, &mut mem), Err(DomainError::BadDomain));
    }

    #[test]
    fn p5_create_past_the_depth_limit_is_refused_so_routing_reaches_the_root() {
        let n = MAX_DOMAIN_DEPTH as usize + 2;
        let mut slots: Vec<Domain> = (0..n).map(|_| Domain::EMPTY).collect();
        let mut ds = Domains::new(&mut slots);
        let mut mem = Memory::new(64);
        let mut prev = ds.create(None, true, &mut mem).unwrap();
        let mut ids = vec![prev];
        for _ in 0..MAX_DOMAIN_DEPTH {
            prev = ds.create(Some(prev), false, &mut mem).unwrap();
            ids.push(prev);
        }
        let free = mem.free();
        assert_eq!(
            ds.create(Some(prev), false, &mut mem),
            Err(DomainError::TooDeep)
        );
        assert_eq!(mem.free(), free);
        assert_eq!(ds.route(prev), Some(ids[0]));
    }
}
