use std::sync::atomic::Ordering::*;

use crate::atomic::Atomic;

use super::Counter;

/// A modular counter implemented using an atomic integer.
pub struct AtomicCounter<const MOD: usize>(pub(super) Atomic<usize>);

impl<const MOD: usize> AtomicCounter<MOD> {
    /// Constructs a new modular counter initialized to zero.
    /// 
    /// # Panics
    /// 
    /// Panics if `MOD` either equals zero or is greater than `usize::MAX / 2`.
    pub fn new() -> Self {
        assert!(MOD > 0, "cannot use zero modulus");
        assert!(MOD <= usize::MAX / 2, "modulus too large");
        AtomicCounter(Atomic::new(0))
    }
}

impl<const MOD: usize> Counter<MOD> for AtomicCounter<MOD> {
    fn fetch_increment(&self) -> usize {
        let value = self.0.fetch_add(1, Relaxed);
        if value == usize::MAX / 2 { self.0.fetch_sub(large_multiple(MOD), Relaxed); }
        value % MOD
    }
}

impl<const MOD: usize> Default for AtomicCounter<MOD> {
    fn default() -> Self { Self::new() }
}

/// The largest multiple of `n` less than or equal to `usize::MAX / 2`.
/// 
/// # Panics
/// 
/// Panics if `n == 0`.
pub(super) const fn large_multiple(n: usize) -> usize { (usize::MAX / 2) / n * n }
