//! Kernel objects are made only from memory a caller supplies (note C.5, C.8): creation fails
//! when the range has too little unused space and destroying the object returns its space.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MemError {
    /// The range has too little unused space.
    NoSpace,
    /// An object of no size could never be charged.
    ZeroSize,
}

/// A kernel object's claim on its supplier's memory. Not `Clone`: destroying consumes it.
#[derive(Debug, PartialEq, Eq)]
pub struct Object {
    pub(crate) size: u32,
}

/// A supplied memory range with its unused space.
#[derive(Debug)]
pub struct Memory {
    total: u32,
    free: u32,
}

impl Memory {
    pub fn new(total: u32) -> Self {
        Self { total, free: total }
    }

    pub fn free(&self) -> u32 {
        self.free
    }

    /// Creates an object of `size` units, charging them to this range.
    pub fn create(&mut self, size: u32) -> Result<Object, MemError> {
        if size == 0 {
            return Err(MemError::ZeroSize);
        }
        if size > self.free {
            return Err(MemError::NoSpace);
        }
        self.free -= size;
        Ok(Object { size })
    }

    /// Destroys `object`, returning its space to this range.
    pub fn destroy(&mut self, object: Object) {
        self.free = self.free.saturating_add(object.size).min(self.total);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    type Create = fn(&mut Memory, u32) -> Result<Object, MemError>;

    /// P4: creating without supplied memory fails, creation charges the supplier, and destroying
    /// returns the space. True when the property holds for `create`.
    fn p4_holds(create: Create) -> bool {
        let mut none = Memory::new(0);
        let mut m = Memory::new(8);
        let Ok(o) = create(&mut m, 3) else {
            return false;
        };
        let charged = m.free() == 5;
        m.destroy(o);
        create(&mut none, 4) == Err(MemError::NoSpace)
            && create(&mut m, 9) == Err(MemError::NoSpace)
            && create(&mut m, 0) == Err(MemError::ZeroSize)
            && charged
            && m.free() == 8
    }

    #[test]
    fn p4_creation_needs_supplied_memory_and_destroy_returns_it() {
        assert!(p4_holds(Memory::create));
    }

    #[test]
    fn p4_broken_creation_that_does_not_charge_is_rejected() {
        let broken: Create = |m, size| {
            if size == 0 {
                return Err(MemError::ZeroSize);
            }
            if size > m.free {
                return Err(MemError::NoSpace);
            }
            Ok(Object { size })
        };
        assert!(!p4_holds(broken));
        std::println!("P4 broken variant (creation does not charge): rejected");
    }
}
