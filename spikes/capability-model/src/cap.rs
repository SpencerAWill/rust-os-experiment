//! A per-domain capability table and its derivation tree (note C.3, C.8). A slot records its
//! parent, its rights and the "revoke in progress" mark; children are found by scanning the
//! caller's fixed table, so every operation is bounded by its length.

/// Parent value of a root capability.
pub(crate) const NONE: u8 = u8::MAX;
/// Maximum derivation depth (note E.4): bounds the walk a derive makes to find a marked ancestor.
pub const MAX_DERIVE_DEPTH: u32 = 4;

/// A capability's slot index in its table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CapRef(pub u8);

/// Rights as a bit set; a derived capability's rights are a subset of its source's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rights(pub u8);

impl Rights {
    pub const ALL: Rights = Rights(u8::MAX);
    pub fn subset_of(self, other: Rights) -> bool {
        self.0 & !other.0 == 0
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CapError {
    /// The slot is empty or out of range.
    BadRef,
    /// The new rights are not a subset of the source's.
    Rights,
    /// No empty slot.
    Full,
    /// A revoke of the source or of an ancestor of it is unfinished (note E.4), or a delete named
    /// the target of an unfinished revoke (note E.3).
    Revoking,
    /// The derivation would be deeper than `MAX_DERIVE_DEPTH`.
    TooDeep,
    /// A revoke step with a budget of zero could never finish.
    ZeroBudget,
    /// The caller's storage has more slots than a `CapRef` can name.
    TooLarge,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub(crate) used: bool,
    pub(crate) parent: u8,
    pub(crate) rights: u8,
    pub(crate) revoking: bool,
}

impl Slot {
    pub const EMPTY: Slot = Slot {
        used: false,
        parent: NONE,
        rights: 0,
        revoking: false,
    };
}

/// A table over the caller's storage: the caller-supplied kernel memory under test.
pub struct CapTable<'a> {
    pub(crate) slots: &'a mut [Slot],
}

impl<'a> CapTable<'a> {
    /// Empties `slots` and uses them as the table.
    pub fn new(slots: &'a mut [Slot]) -> Result<Self, CapError> {
        if slots.len() >= NONE as usize {
            return Err(CapError::TooLarge);
        }
        slots.fill(Slot::EMPTY);
        Ok(Self { slots })
    }

    fn get(&self, c: CapRef) -> Result<&Slot, CapError> {
        match self.slots.get(c.0 as usize) {
            Some(s) if s.used => Ok(s),
            _ => Err(CapError::BadRef),
        }
    }

    fn free_slot(&self) -> Result<usize, CapError> {
        self.slots
            .iter()
            .position(|s| !s.used)
            .ok_or(CapError::Full)
    }

    /// Puts a capability with no parent in the first empty slot (authority at boot, note C.4).
    pub fn insert_root(&mut self, rights: Rights) -> Result<CapRef, CapError> {
        self.alloc(NONE, rights)
    }

    /// Fills the first empty slot with a capability of `parent` and `rights`.
    fn alloc(&mut self, parent: u8, rights: Rights) -> Result<CapRef, CapError> {
        let i = self.free_slot()?;
        self.slots[i] = Slot {
            used: true,
            parent,
            rights: rights.0,
            revoking: false,
        };
        Ok(CapRef(i as u8))
    }

    pub fn is_live(&self, c: CapRef) -> bool {
        self.get(c).is_ok()
    }

    pub fn live_count(&self) -> usize {
        self.slots.iter().filter(|s| s.used).count()
    }

    pub fn parent(&self, c: CapRef) -> Option<CapRef> {
        self.get(c)
            .ok()
            .filter(|s| s.parent != NONE)
            .map(|s| CapRef(s.parent))
    }

    pub fn is_revoking(&self, c: CapRef) -> bool {
        self.get(c).is_ok_and(|s| s.revoking)
    }

    /// Depth of `c` and whether it or an ancestor carries the revoke mark, walking at most
    /// `MAX_DERIVE_DEPTH` parent links.
    fn walk(&self, c: CapRef) -> Result<(u32, bool), CapError> {
        self.get(c)?;
        let (mut i, mut depth, mut marked) = (c.0, 0, false);
        loop {
            let s = &self.slots[i as usize];
            marked |= s.revoking;
            if s.parent == NONE {
                return Ok((depth, marked));
            }
            depth += 1;
            if depth > MAX_DERIVE_DEPTH {
                return Err(CapError::TooDeep);
            }
            i = s.parent;
        }
    }

    /// Makes a child of `from` with `rights` in the first empty slot. Refused, changing nothing,
    /// while a revoke of `from` or of an ancestor of it is unfinished (note E.4).
    pub fn derive(&mut self, from: CapRef, rights: Rights) -> Result<CapRef, CapError> {
        let (depth, marked) = self.walk(from)?;
        if marked {
            return Err(CapError::Revoking);
        }
        if !rights.subset_of(Rights(self.slots[from.0 as usize].rights)) {
            return Err(CapError::Rights);
        }
        if depth + 1 > MAX_DERIVE_DEPTH {
            return Err(CapError::TooDeep);
        }
        self.alloc(from.0, rights)
    }

    /// Removes one capability; its children move to its parent (note C.3). Refused for the
    /// target of an unfinished revoke.
    pub fn delete(&mut self, c: CapRef) -> Result<(), CapError> {
        if self.get(c)?.revoking {
            return Err(CapError::Revoking);
        }
        self.unlink(c.0 as usize);
        Ok(())
    }

    /// Frees slot `i`, re-attaching its children to its parent.
    pub(crate) fn unlink(&mut self, i: usize) {
        let parent = self.slots[i].parent;
        for s in self
            .slots
            .iter_mut()
            .filter(|s| s.used && s.parent == i as u8)
        {
            s.parent = parent;
        }
        self.slots[i] = Slot::EMPTY;
    }

    pub(crate) fn first_child(&self, x: usize) -> Option<usize> {
        self.slots
            .iter()
            .position(|s| s.used && s.parent == x as u8)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::vec;

    #[test]
    fn derive_checks_rights_slots_and_depth() {
        let mut s = vec![Slot::EMPTY; 8];
        let mut t = CapTable::new(&mut s).unwrap();
        let r = t.insert_root(Rights(0b11)).unwrap();
        assert_eq!(t.derive(r, Rights(0b111)), Err(CapError::Rights));
        assert_eq!(t.derive(CapRef(7), Rights(1)), Err(CapError::BadRef));
        assert_eq!(t.derive(CapRef(200), Rights(1)), Err(CapError::BadRef));
        let mut c = r;
        for _ in 0..MAX_DERIVE_DEPTH {
            c = t.derive(c, Rights(1)).unwrap();
        }
        assert_eq!(t.derive(c, Rights(1)), Err(CapError::TooDeep));
        assert_eq!(t.live_count(), 5);
        let mut s2 = vec![Slot::EMPTY; 1];
        let mut t2 = CapTable::new(&mut s2).unwrap();
        let r2 = t2.insert_root(Rights::ALL).unwrap();
        assert_eq!(t2.derive(r2, Rights(1)), Err(CapError::Full));
        let mut big = vec![Slot::EMPTY; 300];
        assert!(matches!(CapTable::new(&mut big), Err(CapError::TooLarge)));
    }

    #[test]
    fn delete_reattaches_children_to_the_parent() {
        let mut s = vec![Slot::EMPTY; 4];
        let mut t = CapTable::new(&mut s).unwrap();
        let a = t.insert_root(Rights::ALL).unwrap();
        let b = t.derive(a, Rights::ALL).unwrap();
        let c = t.derive(b, Rights::ALL).unwrap();
        t.delete(b).unwrap();
        assert_eq!(t.parent(c), Some(a));
        assert_eq!(t.delete(b), Err(CapError::BadRef));
        t.delete(a).unwrap();
        assert_eq!(t.parent(c), None);
    }
}
