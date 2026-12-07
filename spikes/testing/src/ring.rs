//! Safe logic: a fixed-capacity byte ring and a hex formatter. No `unsafe` here.

#![forbid(unsafe_code)]

/// A fixed-capacity FIFO of bytes that refuses a push when full.
pub struct Ring<const N: usize> {
    buf: [u8; N],
    head: usize,
    len: usize,
}

impl<const N: usize> Ring<N> {
    pub const fn new() -> Self {
        Self {
            buf: [0; N],
            head: 0,
            len: 0,
        }
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Adds a byte at the tail; `Err(byte)` gives it back when the ring is full.
    pub fn push(&mut self, byte: u8) -> Result<(), u8> {
        if self.len == N {
            return Err(byte);
        }
        self.buf[(self.head + self.len) % N] = byte;
        self.len += 1;
        Ok(())
    }

    /// Removes the byte at the head.
    pub fn pop(&mut self) -> Option<u8> {
        if self.len == 0 {
            return None;
        }
        let byte = self.buf[self.head];
        self.head = (self.head + 1) % N;
        self.len -= 1;
        Some(byte)
    }
}

impl<const N: usize> Default for Ring<N> {
    fn default() -> Self {
        Self::new()
    }
}

/// The 16 lowercase hex digits of `value`, most significant first.
pub fn hex16(value: u64) -> [u8; 16] {
    const DIGITS: &[u8; 16] = b"0123456789abcdef";
    let mut out = [0u8; 16];
    for (i, slot) in out.iter_mut().enumerate() {
        let shift = 60 - 4 * i;
        *slot = DIGITS[((value >> shift) & 0xf) as usize];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn push_pop_is_fifo() {
        let mut r = Ring::<3>::new();
        assert!(r.is_empty());
        assert_eq!(r.push(1), Ok(()));
        assert_eq!(r.push(2), Ok(()));
        assert_eq!(r.pop(), Some(1));
        assert_eq!(r.push(3), Ok(()));
        assert_eq!(r.push(4), Ok(()));
        assert_eq!(r.len(), 3);
        assert_eq!(r.pop(), Some(2));
        assert_eq!(r.pop(), Some(3));
        assert_eq!(r.pop(), Some(4));
        assert_eq!(r.pop(), None);
    }

    #[test]
    fn full_ring_refuses_and_returns_the_byte() {
        let mut r = Ring::<2>::new();
        r.push(7).unwrap();
        r.push(8).unwrap();
        assert_eq!(r.push(9), Err(9));
        assert_eq!(r.len(), 2);
    }

    #[test]
    fn hex16_formats() {
        assert_eq!(&hex16(0), b"0000000000000000");
        assert_eq!(&hex16(0xdead_beef_0123_4567), b"deadbeef01234567");
    }
}
