//! Generic atomic type.

mod builtin;
mod extension;
mod tests;

pub use self::extension::{Atom, Primitive};

use std::fmt::{self, Debug, Formatter, Pointer};
use std::mem;
use std::sync::atomic::{AtomicPtr, Ordering};

use self::builtin::{BuiltinAtomic, BuiltinBitwiseAtomic, BuiltinNumericAtomic};
use self::extension::{BitwiseAtom, NumericAtom};

use super::error::CompareExchangeError;

/// A mutable memory location which can be safely shared between threads.
pub struct Atomic<T: Atom>(T::Builtin);

impl<T: Atom> Atomic<T> {
    /// Creates a new `Atomic` containing the given value.
    pub fn new(value: T) -> Self {
        let primitive = T::as_primitive(&value);
        mem::forget(value);
        Atomic(<T::Builtin>::new(primitive))
    }

    /// Consumes the `Atomic` and returns its contained value.
    #[allow(unused)] pub fn into_inner(mut self) -> T {
        let current = *self.0.get_mut();
        mem::forget(self);
        // SAFETY: The invariant ensures `current` represents a valid `T`, which cannot be aliased
        // since the atomic has been forgotten.
        unsafe { T::from_primitive(current) }
    }

    /// Replaces the contained value with `new`, returning the old contained value. Enforces the
    /// given memory ordering, of which all values are possible.
    #[allow(unused)] pub fn swap(&self, new: T, order: Ordering) -> T {
        let old = self.0.swap(T::as_primitive(&new), order);
        mem::forget(new);
        // SAFETY: The invariant ensures `old` represents a valid `T`, which cannot be aliased
        // since its value in the atomic has been replaced.
        unsafe { T::from_primitive(old) }
    }

    /// Performs a swap with the given `new` value, conditioned on whether the contained value's
    /// primitive representation is `current`. Enforces the given memory ordering, of which all
    /// values are possible. This operation does not have spurious failures.
    #[allow(unused)] pub fn compare_exchange(
        &self, current: Primitive<T>, new: T, success: Ordering, failure: Ordering,
    ) -> Result<T, CompareExchangeError<T>> {
        match self.0.compare_exchange(current, T::as_primitive(&new), success, failure) {
            Ok(old) => {
                mem::forget(new);
                // SAFETY: The invariant ensures `old` represents a valid `T`, which cannot be
                // aliased since its value in the atomic has been replaced.
                let old = unsafe { T::from_primitive(old) };
                Ok(old)
            },
            Err(actual) => {
                let error = CompareExchangeError { actual, recovered: new };
                Err(error)
            },
        }
    }

    /// Performs a swap with the given `new` value, conditioned on whether the contained value's
    /// primitive representation is `current`. Enforces the given memory ordering, of which all
    /// values are possible. This operation may spuriously fail and is better suited to use in
    /// loops.
    pub fn compare_exchange_weak(
        &self, current: Primitive<T>, new: T, success: Ordering, failure: Ordering,
    ) -> Result<T, CompareExchangeError<T>> {
        match self.0.compare_exchange_weak(current, T::as_primitive(&new), success, failure) {
            Ok(old) => {
                mem::forget(new);
                // SAFETY: The invariant ensures `old` represents a valid `T`, which cannot be
                // aliased since its value in the atomic has been replaced.
                let old = unsafe { T::from_primitive(old) };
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
    /// Returns the contained value. Enforces the given memory ordering; possible values are
    /// `SeqCst`, `Acquire`, and `Relaxed`. Panics if `order` is `Release` or `AcqRel`.
    pub fn load(&self, order: Ordering) -> T {
        let current = self.0.load(order);
        // SAFETY: The invariant ensures `current` represents a valid `T`, and `T` may be
        // duplicated.
        unsafe { T::from_primitive(current) }
    }

    /// Sets the contained value to `new`. Enforces the given memory ordering; possible values are
    /// `SeqCst`, `Release`, and `Relaxed`. Panics if `order` is `Acquire` or `AcqRel`.
    pub fn store(&self, new: T, order: Ordering) {
        self.0.store(T::as_primitive(&new), order);
    }

    /// Returns the contained value.
    #[allow(unused)] pub fn get(&mut self) -> T {
        let current = self.0.get_mut();
        // SAFETY: The invariant ensures `current` represents a valid `T`, and `T` may be
        // duplicated.
        unsafe { T::from_primitive(*current) }
    }

    /// Sets the contained value to `new`.
    #[allow(unused)] pub fn set(&mut self, new: T) {
        *self.0.get_mut() = T::as_primitive(&new);
    }
}

impl<T: Atom + Copy + Debug> Debug for Atomic<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(&self.load(Ordering::Relaxed), f)
    }
}

impl<T: Atom + Default> Default for Atomic<T> {
    fn default() -> Self { Self::new(T::default()) }
}

impl<T: Atom> Drop for Atomic<T> {
    fn drop(&mut self) {
        let current = *self.0.get_mut();
        // SAFETY: The invariant ensures `current` represents a valid `T`, which cannot be aliased
        // once the atomic is dropped.
        let current = unsafe { T::from_primitive(current) };
        drop(current);
    }
}

impl<T: Atom> From<T> for Atomic<T> {
    fn from(value: T) -> Self { Self::new(value) }
}

impl<T: BitwiseAtom> Atomic<T> where T::Builtin: BuiltinBitwiseAtomic {
    /// Replaces the contained value with the bitwise "and" of the contained value and `value`,
    /// returning the old contained value. Enforces the given memory ordering, of which all values
    /// are possible.
    pub fn fetch_and(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_and(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }

    /// Replaces the contained value with the bitwise "nand" of the contained value and `value`,
    /// returning the old contained value. Enforces the given memory ordering, of which all values
    /// are possible.
    pub fn fetch_nand(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_nand(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }

    /// Replaces the contained value with the bitwise "or" of the contained value and `value`,
    /// returning the old contained value. Enforces the given memory ordering, of which all values
    /// are possible.
    pub fn fetch_or(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_or(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }

    /// Replaces the contained value with the bitwise "xor" of the contained value and `value`,
    /// returning the old contained value. Enforces the given memory ordering, of which all values
    /// are possible.
    pub fn fetch_xor(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_xor(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }
}

impl<T: NumericAtom> Atomic<T> where T::Builtin: BuiltinNumericAtomic {
    /// Replaces the contained value with the sum of the contained value and `value`, returning
    /// the old contained value. Enforces the given memory ordering, of which all values are
    /// possible.
    pub fn fetch_add(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_add(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }

    /// Replaces the contained value with the difference of the contained value and `value`,
    /// returning the old contained value. Enforces the given memory ordering, of which all values
    /// are possible.
    pub fn fetch_sub(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_sub(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }

    /// Replaces the contained value with the maximum of the contained value and `value`, returning
    /// the old contained value. Enforces the given memory ordering, of which all values are
    /// possible.
    pub fn fetch_max(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_max(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }

    /// Replaces the contained value with the minimum of the contained value and `value`, returning
    /// the old contained value. Enforces the given memory ordering, of which all values are
    /// possible.
    pub fn fetch_min(&self, value: T, order: Ordering) -> T {
        let old = self.0.fetch_min(T::as_primitive(&value), order);
        // SAFETY: The invariant ensures `old` represents a valid `T`, and `T` may be duplicated.
        unsafe { T::from_primitive(old) }
    }
}

#[cfg(target_has_atomic = "ptr")] impl<T, P: Atom<Builtin = AtomicPtr<T>>> Pointer for Atomic<P> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Pointer::fmt(&self.0.load(Ordering::Relaxed), f)
    }
}

#[cfg(target_has_atomic = "8")] impl Atomic<bool> {
    /// Replaces the contained value with the bitwise "not" of the contained value, returning the
    /// old contained value. Enforces the given memory ordering, of which all values are possible.
    pub fn fetch_not(&self, order: Ordering) -> bool {
        let old = self.0.fetch_not(order);
        // SAFETY: The invariant ensures `old` represents a valid `bool`, which cannot be aliased
        // since its value in the atomic has been replaced.
        unsafe { bool::from_primitive(old) }
    }
}
