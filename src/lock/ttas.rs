#![cfg(target_has_atomic = "8")]

use std::hint;
use std::sync::atomic::Ordering;
use std::time::Instant;

use crate::atomic::Atomic;
use crate::error::{TimeoutResult, WaitfreeResult, WouldBlock};
use crate::timing;

use super::{Lock, TimeoutLock, TryLock};

/// A locking algorithm that uses atomic loads and swaps on a boolean flag.
/// 
/// This algorithm is simple and requires minimal space, but it is very slow when the lock is contended. Unlike
/// [`Tas`], though, it avoids cache invalidations from threads spinning while the lock is held by another thread.
/// 
/// [`Tas`]: super::Tas
pub struct Ttas { locked: Atomic<bool> }

#[doc(hidden)]
impl Default for Ttas {
    fn default() -> Self {
        Self { locked: Atomic::new(false) }
    }
}

// SAFETY:
// 1. Suppose two threads return from `acquire`. Both of them must have atomically observed `self.locked == false` and
//    set `self.locked == true`. This is only possible if `self.locked` was reset to `false` in between these two
//    atomic operations, which implies that the first thread called `release`.
// 2. When a thread returns from `acquire`, it must have called `self.locked.swap` with `Acquire` ordering at least
//    once. A thread that calls `release` performs a `Release` operation on the same atomic variable.
// 3. Since `release` consists of a single atomic store, it is wait-free and never panics.
unsafe impl Lock for Ttas {
    type Guard = ();
    fn acquire(&self) -> Self::Guard {
        loop {
            while self.locked.load(Ordering::Relaxed) { hint::spin_loop(); }
            if !self.locked.swap(true, Ordering::Acquire) { return; }
        }
    }
    fn release(&self, (): Self::Guard) { self.locked.store(false, Ordering::Release); }
}

// SAFETY:
// 1. If `try_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked
//    == true`. This is done with an `Acquire` ordering.
// 2. Both methods use a constant number of wait-free atomic operations, so they are wait-free.
unsafe impl TryLock for Ttas {
    fn is_locked(&self) -> bool { self.locked.load(Ordering::Relaxed) }
    fn try_acquire(&self) -> WaitfreeResult<Self::Guard> {
        if self.locked.load(Ordering::Relaxed) { return Err(WouldBlock); }
        if self.locked.swap(true, Ordering::Acquire) { Err(WouldBlock) } else { Ok(()) }
    }
}

// SAFETY:
// 1. If `timeout_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set
//    `self.locked == true`. This is done with an `Acquire` ordering.
// 2. Once the given timeout instant has been reached, at most one operation, either `Atomic::swap` or `Atomic::load`,
//    will happen until either the function returns `Ok` or `check_timeout` is called. These three operations are all
//    wait-free, and the sum of their runtimes bound the excess runtime of `timeout_acquire`.
// 3. If `timeout_acquire` returns `Err`, then `check_timeout` must have returned `Err`, which means the timeout has
//    been reached.
unsafe impl TimeoutLock for Ttas {
    fn timeout_acquire(&self, timeout: Instant) -> TimeoutResult<Self::Guard> {
        loop {
            while self.locked.load(Ordering::Relaxed) {
                timing::check_timeout(timeout)?;
                hint::spin_loop();
            }
            if !self.locked.swap(true, Ordering::Acquire) { return Ok(()); }
        }
    }
}
