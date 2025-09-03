//! Generic atomic type.

mod builtin;
mod extension;
mod error;

use std::fmt::{self, Debug, Formatter, Pointer};
use std::mem;
use std::sync::atomic::{AtomicPtr, Ordering};

use self::builtin::BuiltinAtomic;
use self::error::{CompareExchangeError, CompareExchangeResult};
pub use self::extension::{Atom, Primitive};

/// A mutable memory location which can be safely shared between threads.
//
// # Safety
// 
// The builtin atomic must always logically contain a valid value of type `T`, which can be obtained by calling
// [`Atom::from_primitive`] on the contents of the [`BuiltinAtomic`].
pub struct Atomic<T: Atom>(T::Builtin);

impl<T: Atom> Atomic<T> {
    /// Creates a new `Atomic` containing the given value.
    pub fn new(value: T) -> Self {
        let primitive = T::as_primitive(&value);
        // ensures that `value` remains valid until it is constructed again via `Atom::from_primitive`
        mem::forget(value);
        Atomic(<T::Builtin>::new(primitive))
    }
    /// Consumes the `Atomic` and returns its contained value.
    #[allow(unused)] pub fn into_inner(self) -> T {
        let current = self.0.into_inner();
        // SAFETY: `current` must be the primitive representation of a valid `T` since it was contained by `self.0`.
        unsafe { T::from_primitive(current) }
    }
    /// Replaces the contained value with `new`, returning the old contained value. Enforces the given memory ordering,
    /// of which all values are possible.
    pub fn swap(&self, new: T, order: Ordering) -> T {
        let old = self.0.swap(T::as_primitive(&new), order);
        mem::forget(new); // ensures that `new` remains valid until it is constructed again
        unsafe { T::from_primitive(old) } // SAFETY: `old` was contained by `self.0`.
    }
    /// Performs a swap with the given `new` value, conditioned on whether the contained value's primitive
    /// representation is `current`. Enforces the given memory ordering, of which all values are possible. This
    /// operation does not have spurious failures.
    #[allow(unused)]
    pub fn compare_exchange(&self, current: Primitive<T>, new: T, success: Ordering, failure: Ordering)
    -> CompareExchangeResult<T> {
        match self.0.compare_exchange(current, T::as_primitive(&new), success, failure) {
            Ok(old) => {
                mem::forget(new); // ensures that `new` remains valid until it is constructed again
                let old = unsafe { T::from_primitive(old) }; // SAFETY: `old` was contained by `self.0`.
                Ok(old)
            },
            Err(actual) => {
                let error = CompareExchangeError { actual, recovered: new };
                Err(error)
            },
        }
    }
    /// Performs a swap with the given `new` value, conditioned on whether the contained value's primitive
    /// representation is `current`. Enforces the given memory ordering, of which all values are possible. This
    /// operation may spuriously fail and is better suited to use in loops.
    #[allow(unused)]
    pub fn compare_exchange_weak(&self, current: Primitive<T>, new: T, success: Ordering, failure: Ordering)
    -> CompareExchangeResult<T> {
        match self.0.compare_exchange_weak(current, T::as_primitive(&new), success, failure) {
            Ok(old) => {
                mem::forget(new); // ensures that `new` remains valid until it is constructed again
                let old = unsafe { T::from_primitive(old) }; // SAFETY: `old` was contained by `self.0`.
                Ok(old)
            },
            Err(actual) => {
                let error = CompareExchangeError { actual, recovered: new };
                Err(error)
            },
        }
    }
}

impl<T: Atom + Copy> Atomic<T> {
    /// Returns the contained value. Enforces the given memory ordering; possible values are `SeqCst`, `Acquire`, and
    /// `Relaxed`. Panics if `order` is `Release` or `AcqRel`.
    pub fn load(&self, order: Ordering) -> T {
        let current = self.0.load(order);
        // SAFETY: `current` must be the primitive representation of a valid `T` since it was contained by `self.0`. It
        // will remain valid even after this function call since `T` may be duplicated.
        unsafe { T::from_primitive(current) }
    }
    /// Sets the contained value to `new`. Enforces the given memory ordering; possible values are `SeqCst`, `Release`,
    /// and `Relaxed`. Panics if `order` is `Acquire` or `AcqRel`.
    pub fn store(&self, new: T, order: Ordering) { self.0.store(T::as_primitive(&new), order); }
    /// Returns the contained value.
    #[allow(unused)] pub fn get(&mut self) -> T {
        let current = self.0.get_mut();
        // SAFETY: `current` must be the primitive representation of a valid `T` since it was contained by `self.0`. It
        // will remain valid even after this function call since `T` may be duplicated.
        unsafe { T::from_primitive(*current) }
    }
    /// Sets the contained value to `new`.
    #[allow(unused)] pub fn set(&mut self, new: T) { *self.0.get_mut() = T::as_primitive(&new); }
}

impl<T: Atom + Copy + Debug> Debug for Atomic<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { Debug::fmt(&self.load(Ordering::Relaxed), f) }
}

impl<T: Atom + Default> Default for Atomic<T> {
    fn default() -> Self { Self::new(T::default()) }
}

impl<T: Atom> From<T> for Atomic<T> {
    fn from(value: T) -> Self { Self::new(value) }
}

impl<T, P: Atom<Builtin = AtomicPtr<T>>> Pointer for Atomic<P> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result { Pointer::fmt(&self.0.load(Ordering::Relaxed), f) }
}
