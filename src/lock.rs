//! A unified interface for mutual exclusion implemented via thread blocking, test-and-set locks, and queue algorithms.

use std::time::Duration;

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
// When [`timeout_acquire`] returns `Ok`, it should follow the same rules as [`Lock::acquire`]. There should be an
// upper bound on the excess runtime of [`timeout_acquire`] beyond the specified timeout duration (assuming a fair
// scheduler). On the other hand, a call to [`timeout_acquire`] should not return `Err` in less than the timeout
// duration.
//
// [`timeout_acquire`]: TimeoutLock::timeout_acquire
pub unsafe trait TimeoutLock: TryLock {
    #[doc(hidden)] fn timeout_acquire(&self, timeout: Duration) -> TimeoutResult<Self::Guard>;
}

trait Sealed { }
