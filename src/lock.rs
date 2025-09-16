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

use super::{TimeoutResult, WaitfreeResult};

/// A locking algorithm.
//
// # Safety
//
// The algorithm must correctly implement mutual exclusion of threads. In particular, once a thread has returned from
// [`acquire`] with a particular [`Guard`], no other threads should be able to return from [`acquire`] until that
// thread has called [`release`] with the same [`Guard`]. Furthermore, if one thread returns from [`acquire`] after
// another thread calls [`release`], then the two function calls should form a release-acquire pair according to the
// [C++ memory model]. Lastly, [`release`] should be wait-free and should never panic.
//
// [`acquire`]: Lock::acquire
// [`Guard`]: Lock::Guard
// [`release`]: Lock::release
// [C++ memory model]: https://cppreference.com/w/cpp/atomic/memory_order.html
#[expect(private_bounds)]
pub unsafe trait Lock: Send + Sync + Sealed {
    #[doc(hidden)] type Guard: Sync;
    #[doc(hidden)] fn acquire(&self) -> Self::Guard;
    // Should only be called with a `Guard` returned by `acquire` on the same thread.
    #[doc(hidden)] fn release(&self, guard: Self::Guard);
}

/// A locking algorithm which allows threads to query the state of the lock without blocking.
//
// # Safety
//
// When [`try_acquire`] returns `Ok`, it should follow the same rules as [`Lock::acquire`]. In addition, [`is_locked`]
// and [`try_acquire`] should be wait-free.
//
// [`try_acquire`]: TryLock::try_acquire
pub unsafe trait TryLock: Lock {
    #[doc(hidden)] fn is_locked(&self) -> bool;
    #[doc(hidden)] fn try_acquire(&self) -> WaitfreeResult<Self::Guard>;
}

/// A locking algorithm which supports abandoning an in-progress lock operation after a specified duration.
//
// # Safety
//
// When [`timeout_acquire`] or [`duration_acquire`] return `Ok`, they should follow the same rules as
// [`Lock::acquire`]. There should be an upper bound on the excess runtime of [`timeout_acquire`] beyond the specified
// timeout instant, and of [`duration_acquire`] beyond the specified timeout duration (assuming a fair scheduler). On
// the other hand, calls to [`timeout_acquire`] and [`duration_acquire`] should not return `Err` before the timeout
// instant/duration.
//
// [`timeout_acquire`]: TimeoutLock::timeout_acquire
// [`duration_acquire`]: TimeoutLock::duration_acquire
pub unsafe trait TimeoutLock: TryLock {
    #[doc(hidden)] fn timeout_acquire(&self, timeout: Instant) -> TimeoutResult<Self::Guard>;
    // SAFETY: Since the calculation of `Instant::now() + timeout` completes in finite time, and since
    // `timeout_acquire` overruns the computed timeout by a finite amount, the specified timeout duration will be
    // exceeded by the sum of those amounts.
    #[doc(hidden)] fn duration_acquire(&self, duration: Duration) -> TimeoutResult<Self::Guard> {
        self.timeout_acquire(Instant::now() + duration)
    }
}

trait Sealed { }
impl Sealed for Tas { }
impl Sealed for Ttas { }
impl<const INIT: u64, const MAX: u64> Sealed for Ebo<INIT, MAX> { }
impl<const SLOTS: usize> Sealed for Arr<SLOTS> { }
