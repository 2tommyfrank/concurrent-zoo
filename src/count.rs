//! Parallelizable modular counters used in other concurrent algorithms.

mod atomic;
mod tests;

pub use self::atomic::AtomicCounter;

/// A [`usize`] which may be atomically retrieved and incremented, with wrapping behavior from the
/// given modulus back to zero.
pub trait Counter<const MOD: usize>: Send + Sync {
    /// Increments the counter, or resets it to zero if its current value is `MOD - 1`; returns the
    /// value of the counter before the increment.
    fn fetch_increment(&self) -> usize;
}
