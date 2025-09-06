use std::sync::atomic::{AtomicUsize, Ordering::*};

use super::Counter;

/// A modular counter implemented using an atomic integer.
#[derive(Default)]
pub struct AtomicCounter<const MOD: usize>(AtomicUsize);

impl<const MOD: usize> AtomicCounter<MOD> {
    /// Constructs a new modular counter initialized to zero.
    pub const fn new() -> Self {
        assert!(MOD > 0, "cannot use zero modulus");
        assert!(MOD <= usize::MAX / 2, "modulus too large");
        AtomicCounter(AtomicUsize::new(0))
    }
}

impl<const MOD: usize> Counter<MOD> for AtomicCounter<MOD> {
    // Since the second line does not affect the residue of the counter, the ordering of the first line alone
    // determines the outcome of this method. If a thread finds `value == large_multiple(MOD)`, then the counter is
    // still at least `usize::MAX / 2` away from overflowing; we assume that thread will execute the `fetch_sub`
    // operation well before enough other threads have called `fetch_increment` to cause overflow.
    fn fetch_increment(&self) -> usize {
        let value = self.0.fetch_add(1, Relaxed);
        if value == large_multiple(MOD) { self.0.fetch_sub(large_multiple(MOD), Relaxed); }
        value % MOD
    }
}

/// The largest multiple of `n` less than or equal to `usize::MAX / 2`.
const fn large_multiple(n: usize) -> usize { (usize::MAX / 2) / n * n }
