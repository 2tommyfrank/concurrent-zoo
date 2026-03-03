#![cfg(all(target_has_atomic = "8", target_has_atomic = "ptr"))]

use std::{array, hint};
use std::sync::atomic::{AtomicU8, Ordering};

use crate::atomic::{Atom, Atomic, Primitive};
use crate::count::{AtomicCounter, Counter};

use super::Lock;

/// A locking algorithm that uses a fixed-length array of atomic flags.
/// 
/// This algorithm is fair when used with a number of threads less than or equal to `SLOTS`. It
/// also prevents cache invalidations by spacing out the array entries, but it has a large space
/// demand proportional to the number of array slots.
pub struct Arr<const SLOTS: usize> {
    states: Box<[Cacheline<Atomic<State>>; SLOTS]>,
    counter: AtomicCounter<SLOTS>,
}

/// A type with padding to prevent cache invalidations from adjacent elements. Cache line size is
/// dependent on architecture; 32 bytes is chosen because it's the smallest typical size.
#[repr(align(32))]
struct Cacheline<T>(pub T);

/// The state of all the threads spinning on a particular slot in the array.
#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    /// Threads spinning on this state should not attempt to acquire the lock.
    Waiting,
    /// Threads spinning on this state may attempt to acquire the lock via `compare_exchange`.
    Ready,
    /// A thread currently holds the lock and will reset this state to `Waiting` when it releases
    /// the lock.
    Held,
}

#[doc(hidden)]
impl<const SLOTS: usize> Default for Arr<SLOTS> {
    fn default() -> Self {
        assert!(SLOTS > 0, "number of slots must be positive");
        let states = Box::new(array::from_fn(|slot| {
            if slot == 0 { Cacheline(Atomic::new(State::Ready)) }
            else { Cacheline(Atomic::new(State::Waiting)) }
        }));
        // the atomic counter is initialized to zero because slot 0 is ready
        Self { states, counter: AtomicCounter::new() }
    }
}

impl<const SLOTS: usize> Lock for Arr<SLOTS> {
    type Guard = usize;
    fn acquire(&self) -> Self::Guard {
        let slot = self.counter.fetch_increment();
        loop {
            while self.states[slot].0.load(Ordering::Relaxed) != State::Ready {
                hint::spin_loop();
            }
            if self.states[slot].0.compare_exchange_weak(
                State::Ready.into(), State::Held, Ordering::Acquire, Ordering::Relaxed
            ).is_ok() {
                return slot;
            }
        }
    }
    fn release(&self, slot: Self::Guard) {
        self.states[slot].0.store(State::Waiting, Ordering::Relaxed);
        self.states[(slot + 1) % SLOTS].0.store(State::Ready, Ordering::Release);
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
