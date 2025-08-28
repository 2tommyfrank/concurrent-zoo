use std::hint;
use std::sync::atomic::{Atomic, Ordering};
use std::time::Instant;

use crate::error::{TimeoutResult, WaitfreeResult, WouldBlock};
use crate::timing;

use super::{Lock, TimeoutLock, TryLock};

/// A locking algorithm that uses atomic swaps on a boolean flag.
/// 
/// This algorithm is simple and requires minimal space, but it is very slow when the lock is contended. Even unlocking
/// can perform poorly due to repeated cache invalidations.
pub struct Tas { locked: Atomic<bool> }

#[doc(hidden)]
impl Default for Tas {
    fn default() -> Self {
        Self { locked: Atomic::<bool>::new(false) }
    }
}

// SAFETY:
// 1. Suppose two threads return from `acquire`. Both of them must have atomically observed `self.locked == false` and
//    set `self.locked == true`. This is only possible if `self.locked` was reset to `false` in between these two
//    atomic operations, which implies that the first thread called `release`.
// 2. When a thread returns from `acquire`, it must have called `self.locked.swap` with `Acquire` ordering at least
//    once. A thread that calls `release` performs a `Release` operation on the same atomic variable.
// 3. Since `release` consists of a single atomic store, it is wait-free and never panics.
unsafe impl Lock for Tas {
    type Guard = ();
    fn acquire(&self) -> Self::Guard {
        while self.locked.swap(true, Ordering::Acquire) { hint::spin_loop(); }
    }
    fn release(&self, (): Self::Guard) { self.locked.store(false, Ordering::Release); }
}

// SAFETY:
// 1. If `try_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked
//    == true`. This is done with an `Acquire` ordering.
// 2. Both methods use only a single atomic load/swap, so they are wait-free and never panic.
unsafe impl TryLock for Tas {
    fn is_locked(&self) -> bool { self.locked.load(Ordering::Relaxed) }
    fn try_acquire(&self) -> WaitfreeResult<Self::Guard> {
        if self.locked.swap(true, Ordering::Acquire) { Err(WouldBlock) } else { Ok(()) }
    }
}

// SAFETY:
// 1. If `timeout_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set
//    `self.locked == true`. This is done with an `Acquire` ordering.
// 2. Once the given timeout duration has elapsed since the start of the function call, at most one operation,
//    `Atomic::swap`, will happen until either the function returns or `check_timeout` is called. Both `Atomic::swap`
//    and `check_timeout` are wait-free, and the sum of these runtimes bound the excess runtime of `timeout_acquire`.
// 3. If `timeout_acquire` returns `Err`, then `check_timeout` must have returned `Err`, which means at least the given
//    duration has elapsed since the function was called.
unsafe impl TimeoutLock for Tas {
    fn timeout_acquire(&self, timeout: Instant) -> TimeoutResult<Self::Guard> {
        while self.locked.swap(true, Ordering::Acquire) {
            timing::check_timeout(timeout)?;
            hint::spin_loop();
        }
        Ok(())
    }
}
