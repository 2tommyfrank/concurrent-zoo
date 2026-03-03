//! A unified interface for mutual exclusion implemented via thread blocking, test-and-set locks, and queue algorithms.

mod tas;
mod ttas;
mod ebo;
mod arr;
mod mutex;
mod tests;

#[cfg(target_has_atomic = "8")] pub use self::tas::Tas;
#[cfg(target_has_atomic = "8")] pub use self::ttas::Ttas;
#[cfg(target_has_atomic = "8")] pub use self::ebo::Ebo;
#[cfg(all(target_has_atomic = "8", target_has_atomic = "ptr"))] pub use self::arr::Arr;
pub use mutex::{Mutex, MutexGuard};

use std::time::{Duration, Instant};

use super::{TimedOut, WouldBlock};

/// A locking algorithm.
#[expect(private_bounds)]
pub trait Lock: Send + Sync + Sealed {
    #[doc(hidden)] type Guard: Sync;
    #[doc(hidden)] fn acquire(&self) -> Self::Guard;
    /// Should only be called with a `Guard` returned by `acquire` on the same thread.
    #[doc(hidden)] fn release(&self, guard: Self::Guard);
}

/// A locking algorithm which allows threads to query the state of the lock without blocking.
pub trait TryLock: Lock {
    #[doc(hidden)] fn is_locked(&self) -> bool;
    #[doc(hidden)] fn try_acquire(&self) -> Result<Self::Guard, WouldBlock>;
}

/// A locking algorithm which supports abandoning an in-progress lock operation after a specified duration.
pub trait TimeoutLock: TryLock {
    #[doc(hidden)] fn timeout_acquire(&self, timeout: Instant) -> Result<Self::Guard, TimedOut>;
    #[doc(hidden)]
    fn duration_acquire(&self, duration: Duration) -> Result<Self::Guard, TimedOut> {
        self.timeout_acquire(Instant::now() + duration)
    }
}

trait Sealed { }
impl Sealed for Tas { }
impl Sealed for Ttas { }
impl<const INIT: u64, const MAX: u64> Sealed for Ebo<INIT, MAX> { }
impl<const SLOTS: usize> Sealed for Arr<SLOTS> { }
