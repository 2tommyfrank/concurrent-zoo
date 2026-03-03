# `Arr` invariants

At most one of the states is either `Ready` or `Held` at any given time; all other states are `Waiting`.

## `default`

Slot 0 is ready to be acquired; all other slots are waiting.

## `acquire`

When the compare-exchange is successful, the current slot is only changed from `Ready` to `Held`; all other slots are still `Waiting`.

## `release`

Since `slot` was returned from a call to `acquire`, it must have been set to `Held`. Threads in `acquire` never change a slot in the state `Held`, so it must still be set to `Held`. Thus, we may set this slot back to `Waiting` and then set the next slot to `Ready`.

# `Lock` correctness conditions

1. The algorithm must correctly implement mutual exclusion of threads. In particular, once a thread has returned from `acquire` with a particular `Guard`, no other threads should be able to return from `acquire` until that thread has called `release` with the same `Guard`.
2. Furthermore, if one thread returns from `acquire` after another thread calls `release`, then the two function calls should form a release-acquire pair according to the [C++ memory model](https://cppreference.com/w/cpp/atomic/memory_order.html).
3. Lastly, `release` should be wait-free and should never panic.

## `Tas`

1. Suppose two threads return from `acquire`. Both of them must have atomically observed `self.locked == false` and set `self.locked == true`. This is only possible if `self.locked` was reset to `false` in between these two atomic operations, which implies that the first thread called `release`.
2. When a thread returns from `acquire`, it must have called `self.locked.swap` with `Acquire` ordering at least once. A thread that calls `release` performs a `Release` operation on the same atomic variable.
3. Since `release` consists of a single atomic store, it is wait-free and never panics.

## `Ttas`

1. Suppose two threads return from `acquire`. Both of them must have atomically observed `self.locked == false` and set `self.locked == true`. This is only possible if `self.locked` was reset to `false` in between these two atomic operations, which implies that the first thread called `release`.
2. When a thread returns from `acquire`, it must have called `self.locked.swap` with `Acquire` ordering at least once. A thread that calls `release` performs a `Release` operation on the same atomic variable.
3. Since `release` consists of a single atomic store, it is wait-free and never panics.

## `Ebo`

1. Suppose two threads return from `acquire`. Both of them must have atomically observed `self.locked == false` and set `self.locked == true`. This is only possible if `self.locked` was reset to `false` in between these two atomic operations, which implies that the first thread called `release`.
2. When a thread returns from `acquire`, it must have called `self.locked.swap` with `Acquire` ordering at least once. A thread that calls `release` performs a `Release` operation on the same atomic variable.
3. Since `release` consists of a single atomic store, it is wait-free and never panics.

## `Arr`

1. Suppose two threads return from `acquire`. Both threads must have observed their slot was `Ready` in order to complete the `compare_exchange_weak`. In order to maintain the invariant, the first slot that was observed must have been changed to `Waiting` in the intervening time. This is only possible if that thread called `release`.
2. When a thread returns from `acquire`, it successfully completes a `compare_exchange_weak` operation on a particular slot with an `Acquire` ordering. If there was a thread that previously called `release`, it must have set the same slot to `Ready`, since the invariant requires at most one slot to be `Ready`. This is done with a `Release` ordering.
3. Since release consists of a constant number of atomic stores, it is wait-free and never panics.

# `TryLock` correctness conditions

1. When `try_acquire` returns `Ok`, it should follow the same rules as `Lock::acquire`.
2. In addition, `is_locked` and `try_acquire` should be wait-free.

## `Tas`

1. If `try_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked == true`. This is done with an `Acquire` ordering.
2. Both methods use only a single atomic load/swap, so they are wait-free.

## `Ttas`

1. If `try_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked == true`. This is done with an `Acquire` ordering.
2. Both methods use a constant number of wait-free atomic operations, so they are wait-free.

## `Ebo`

1. If `try_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked == true`. This is done with an `Acquire` ordering.
2. Both methods use a constant number of wait-free atomic operations, so they are wait-free.

# `TimeoutLock` correctness conditions

1. When `timeout_acquire` or `duration_acquire` return `Ok`, they should follow the same rules as `Lock::acquire`.
2. There should be an upper bound on the excess runtime of `timeout_acquire` beyond the specified timeout instant, and of `duration_acquire` beyond the specified timeout duration (assuming a fair scheduler).
3. On the other hand, calls to `timeout_acquire` and `duration_acquire` should not return `Err` before the timeout instant/duration.

## `duration_acquire` default implementation

Since the calculation of `Instant::now() + timeout` completes in finite time, and since `timeout_acquire` overruns the computed timeout by a finite amount, the specified timeout duration will be exceeded by the sum of those amounts.

## `Tas`

1. If `timeout_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked == true`. This is done with an `Acquire` ordering.
2. Once the given timeout instant has been reached, at most one operation, `Atomic::swap`, will happen until either the function returns `Ok` or `check_timeout` is called. Both `Atomic::swap` and `check_timeout` are wait-free, and the sum of these runtimes bound the excess runtime of `timeout_acquire`.
3. If `timeout_acquire` returns `Err`, then `check_timeout` must have returned `Err`, which means the timeout has been reached.

## `Ttas`

1. If `timeout_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked == true`. This is done with an `Acquire` ordering.
2. Once the given timeout instant has been reached, at most one operation, either `Atomic::swap` or `Atomic::load`, will happen until either the function returns `Ok` or `check_timeout` is called. These three operations are all wait-free, and the sum of their runtimes bound the excess runtime of `timeout_acquire`.
3. If `timeout_acquire` returns `Err`, then `check_timeout` must have returned `Err`, which means the timeout has been reached.

## `Ebo`

1. If `timeout_acquire` returns `Ok`, then it must have atomically observed `self.locked == false` and set `self.locked == true`. This is done with an `Acquire` ordering.
2. Once the given timeout instant has been reached, at most one operation, either `Atomic::swap` or `Atomic::load`, will happen until either the function returns `Ok`, `check_timeout` is called, or `delay_until` is called. All these operations are wait-free except `delay_until`, which itself has a bounded excess runtime past the provided parameter `timeout`. The sum of these excess runtimes bounds the excess runtime of `timeout_acquire`.
3. If `timeout_acquire` returns `Err`, then either `check_timeout` or `delay_until` must have returned `Err`, which means the timeout has been reached.
