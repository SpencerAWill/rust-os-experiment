//! Host-side use of the libraries: what a host test or tool reaches.

#![forbid(unsafe_code)]

/// Runs the logic the way the host sees it.
pub fn host_sum() -> u32 {
    logic::add_saturating(iface::VERSION, 1)
}

#[cfg(test)]
mod tests {
    #[test]
    fn sum_without_interposition() {
        assert_eq!(super::host_sum(), 2);
    }
}
