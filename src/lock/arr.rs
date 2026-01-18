#![cfg(all(target_has_atomic = "8", target_has_atomic = "ptr"))]

use std::{array, hint};
use std::sync::atomic::{AtomicU8, Ordering::*};

use crate::atomic::{Atom, Atomic, Primitive};
use crate::count::{AtomicCounter, Counter};

use super::Lock;

/// A locking algorithm that uses a fixed-length array of atomic flags.
/// 
/// This algorithm is fair when used with a number of threads less than or equal to `SLOTS`. It also prevents cache
/// invalidations by spacing out the array entries, but it has a large space demand proportional to the number of array
/// slots.
// 
// # Invariants
// 
// At most one of the states is either `Ready` or `Held` at any given time; all other states are `Waiting`.
pub struct Arr<const SLOTS: usize> {
    states: Box<[Cacheline<Atomic<State>>; SLOTS]>,
    counter: AtomicCounter<SLOTS>,
}

/// A type with padding to prevent cache invalidations from adjacent elements. Cache line size is dependent on
/// architecture; 32 bytes is chosen because it's the smallest typical size.
#[repr(align(32))]
struct Cacheline<T>(pub T);

/// The state of all the threads spinning on a particular slot in the array.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// Threads spinning on this state should not attempt to acquire the lock.
    Waiting,
    /// Threads spinning on this state may attempt to acquire the lock via `compare_exchange`.
    Ready,
    /// A thread currently holds the lock and will reset this state to `Waiting` when it releases the lock.
    Held,
}

#[doc(hidden)]
impl<const SLOTS: usize> Default for Arr<SLOTS> {
    fn default() -> Self {
        assert!(SLOTS > 0, "number of slots must be positive");
        // INVARIANT: slot 0 is ready to be acquired; all other slots are waiting.
        let states = Box::new(array::from_fn(|slot| {
            if slot == 0 { Cacheline(Atomic::new(State::Ready)) }
            else { Cacheline(Atomic::new(State::Waiting)) }
        }));
        // the atomic counter is initialized to zero because slot 0 is ready
        Self { states, counter: AtomicCounter::new() }
    }
}

// SAFETY:
// 1. Suppose two threads return from `acquire`. Both threads must have observed their slot was `Ready` in order to
//    complete the `compare_exchange_weak`. In order to maintain the invariant, the first slot that was observed must
//    have been changed to `Waiting` in the intervening time. This is only possible if that thread called `release`.
// 2. When a thread returns from `acquire`, it successfully completes a `compare_exchange_weak` operation on a
//    particular slot with an `Acquire` ordering. If there was a thread that previously called `release`, it must have
//    set the same slot to `Ready`, since the invariant requires at most one slot to be `Ready`. This is done with a
//    `Release` ordering.
// 3. Since release consists of a constant number of atomic stores, it is wait-free and never panics.
unsafe impl<const SLOTS: usize> Lock for Arr<SLOTS> {
    type Guard = usize;
    fn acquire(&self) -> Self::Guard {
        let slot = self.counter.fetch_increment();
        loop {
            while self.states[slot].0.load(Relaxed) != State::Ready { hint::spin_loop(); }
            // INVARIANT: this slot is only changed from `Ready` to `Held`; all other slots are still `Waiting`.
            if self.states[slot].0.compare_exchange_weak(State::Ready.into(), State::Held, Acquire, Relaxed).is_ok() {
                return slot;
            }
        }
    }
    fn release(&self, slot: Self::Guard) {
        // INVARIANT: since this slot was returned from a call to `acquire`, it must have been set to `Held`. Threads
        // in `acquire` never change a slot in the state `Held`, so it must still be set to `Held`. Thus, we may set
        // this slot back to `Waiting` and then set the next slot to `Ready`.
        self.states[slot].0.store(State::Waiting, Relaxed);
        self.states[(slot + 1) % SLOTS].0.store(State::Ready, Release);
    }
}

impl Atom for State {
    type Builtin = AtomicU8;
    fn as_primitive(this: &Self) -> Primitive<Self> {
        match this { Self::Waiting => 0, Self::Ready => 1, Self::Held => 2 }
    }
    unsafe fn from_primitive(primitive: Primitive<Self>) -> Self {
        match primitive {
            0 => Self::Waiting, 1 => Self::Ready, 2 => Self::Held,
            _ => unreachable!("as_primitive should only return 0, 1, or 2")
        }
    }
}

impl From<State> for u8 {
    fn from(value: State) -> Self { State::as_primitive(&value) }
}
