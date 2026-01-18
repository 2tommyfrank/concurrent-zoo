//! A nonpoisoning mutex with a `Lock` type parameter.

use std::cell::UnsafeCell;
use std::fmt::{self, Debug, Display, Formatter};
use std::mem::{self, ManuallyDrop};
use std::ops::{Deref, DerefMut};
use std::time::{Duration, Instant};

use crate::{TimeoutResult, WaitfreeResult, WouldBlock};

use super::{Lock, TimeoutLock, TryLock};

/// A mutual exclusion primitive modeled after [`std::sync::Mutex`], with its locking algorithm determined by a type
/// parameter.
/// 
/// Internal data is protected with a scoped [`MutexGuard`] returned by the [`lock`] method. Additional methods
/// [`try_lock`], [`try_lock_until`], and [`try_lock_for`] are provided to conditionally return a scoped guard without
/// indefinitely blocking, if they are supported by the locking algorithm. 
/// 
/// This mutex does not use poisoning; thus, it is not unwind-safe.
/// 
/// [`lock`]: Self::lock
/// [`try_lock`]: Self::try_lock
/// [`try_lock_until`]: Self::try_lock_until
/// [`try_lock_for`]: Self::try_lock_for
#[derive(Default)]
pub struct Mutex<T: ?Sized, L: Lock> {
    lock: L,
    data: UnsafeCell<T>,
}

/// A scoped guard which may access the data inside a [`Mutex`].
/// 
/// For the lifetime of this guard, it may be dereferenced to `T`. When the guard is dropped, the lock is released.
pub struct MutexGuard<'a, T: ?Sized, L: Lock> {
    lock: &'a L,
    inner: ManuallyDrop<L::Guard>,
    data: &'a mut T,
}

impl<T, L: Lock> Mutex<T, L> {
    /// Creates a new mutex in an unlocked state.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// ```
    pub fn new(value: T) -> Self where L: Default {
        Mutex { lock: L::default(), data: UnsafeCell::new(value) }
    }

    /// Consumes this mutex, returning the underlying data.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// assert_eq!(mutex.into_inner(), 0);
    /// ```
    pub fn into_inner(self) -> T { self.data.into_inner() }

    /// Returns the contained value by cloning it.
    /// 
    /// This method is blocking in case another thread holds the mutex.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(7);
    /// assert_eq!(mutex.get_cloned(), 7);
    /// ```
    pub fn get_cloned(&self) -> T where T: Clone { self.lock().clone() }

    /// Sets the contained value.
    /// 
    /// This method is blocking in case another thread holds the mutex.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(7);
    /// assert_eq!(mutex.get_cloned(), 7);
    /// mutex.set(11);
    /// assert_eq!(mutex.get_cloned(), 11);
    /// ```
    pub fn set(&self, value: T) {
        // If the contained value has a non-trivial destructor, call it after the lock has been released.
        if mem::needs_drop::<T>() { drop(self.replace(value)) }
        else { *self.lock() = value; }
    }

    /// Replaces the contained data with `value`, and returns the old contained value.
    /// 
    /// This method is blocking in case another thread holds the mutex.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(7);
    /// assert_eq!(mutex.replace(11), 7);
    /// assert_eq!(mutex.get_cloned(), 11);
    /// ```
    pub fn replace(&self, value: T) -> T { mem::replace(&mut *self.lock(), value) }
}

impl<T: ?Sized, L: Lock> Mutex<T, L> {
    /// Acquires the mutex, blocking the current thread indefinitely if necessary.
    /// 
    /// Upon returning, no other thread will have access to the mutex's data until the guard is dropped. Calling this
    /// method when the current thread already owns a guard is safe, but the method call will not return (it might
    /// panic or deadlock, for example).
    /// 
    /// # Panics
    /// 
    /// This function might panic if the lock is already held by the current thread.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use std::thread;
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// thread::scope(|scope| {
    ///     scope.spawn(|| *mutex.lock() = 10).join().expect("thread panicked");
    /// });
    /// assert_eq!(*mutex.lock(), 10);
    /// ```
    pub fn lock(&self) -> MutexGuard<'_, T, L> {
        let guard = self.lock.acquire();
        // SAFETY: `self.lock` is acquired on the previous line.
        unsafe { MutexGuard::new(self, guard) }
    }

    /// Returns a mutable reference to the underlying data.
    /// 
    /// Rust's borrow rules guarantee that no other threads may access this mutex for the duration of the mutable
    /// borrow; consequently, this method is non-blocking.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mut mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// *mutex.get_mut() = 10;
    /// assert_eq!(*mutex.lock(), 10);
    /// ```
    pub fn get_mut(&mut self) -> &mut T { self.data.get_mut() }

    /// Returns a raw pointer to the underlying data.
    /// 
    /// The returned pointer is always non-null and properly aligned, but it is the user’s responsibility to ensure
    /// that any reads and writes through it are properly synchronized to avoid data races, and that it is not read or
    /// written through after the mutex is dropped.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mut mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// // SAFETY: the mutex is valid until the assert statement, and no other thread is using it.
    /// unsafe { *mutex.data_ptr() = 10 };
    /// assert_eq!(*mutex.lock(), 10);
    /// ```
    pub const fn data_ptr(&self) -> *mut T { self.data.get() }
}

impl<T: ?Sized, L: TryLock> Mutex<T, L> {
    /// Returns whether the mutex is currently held by some thread.
    /// 
    /// This method is non-blocking.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// let guard = mutex.lock();
    /// assert!(mutex.is_locked());
    /// drop(guard);
    /// assert!(!mutex.is_locked());
    /// ```
    pub fn is_locked(&self) -> bool { self.lock.is_locked() }

    /// Attempts to acquire the mutex, returning a scoped guard if successful.
    /// 
    /// This method is non-blocking.
    /// 
    /// # Errors
    /// 
    /// If a thread already holds the mutex when this method is called, then the [`WouldBlock`] error is returned.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// let guard = mutex.try_lock();
    /// assert!(guard.is_ok());
    /// assert!(mutex.try_lock().is_err());
    /// ```
    pub fn try_lock(&self) -> WaitfreeResult<MutexGuard<'_, T, L>> {
        // SAFETY: `MutexGuard::new` is only called if `self.lock` is successfully acquired.
        self.lock.try_acquire().map(|guard| unsafe { MutexGuard::new(self, guard) })
    }
}

impl<T: ?Sized, L: TimeoutLock> Mutex<T, L> {
    /// Attempts to acquire the mutex until the `timeout`, returning a scoped guard if successful.
    /// 
    /// This method is guaranteed to return a bounded amount of time past the given timeout.
    /// 
    /// # Errors
    /// 
    /// If this thread cannot acquire the mutex until after the timeout, then the [`WouldBlock`] error is returned.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use std::time::{Duration, Instant};
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// let timeout = Instant::now() + Duration::from_millis(10);
    /// let guard = mutex.try_lock_until(timeout);
    /// assert!(guard.is_ok());
    /// assert!(mutex.try_lock_until(timeout).is_err());
    /// ```
    pub fn try_lock_until(&self, timeout: Instant) -> TimeoutResult<MutexGuard<'_, T, L>> {
        // SAFETY: `MutexGuard::new` is only called if `self.lock` is successfully acquired.
        self.lock.timeout_acquire(timeout).map(|guard| unsafe { MutexGuard::new(self, guard) })
    }

    /// Attempts to acquire the mutex for the `duration`, returning a scoped guard if successful.
    /// 
    /// This method is guaranteed to return in a bounded amount of time more than the given duration.
    /// 
    /// # Errors
    /// 
    /// If this thread is blocked from acquiring the mutex for the given duration, then the [`WouldBlock`] error is
    /// returned.
    /// 
    /// # Examples
    /// 
    /// ```
    /// use std::time::Duration;
    /// use menagerie::lock::{Mutex, Tas};
    /// 
    /// let mutex: Mutex<i32, Tas> = Mutex::new(0);
    /// let guard = mutex.try_lock_for(Duration::from_millis(10));
    /// assert!(guard.is_ok());
    /// assert!(mutex.try_lock_for(Duration::from_millis(10)).is_err());
    /// ```
    pub fn try_lock_for(&self, duration: Duration) -> TimeoutResult<MutexGuard<'_, T, L>> {
        // SAFETY: `MutexGuard::new` is only called if `self.lock` is successfully acquired.
        self.lock.duration_acquire(duration).map(|guard| unsafe { MutexGuard::new(self, guard) })
    }
}

impl<T: ?Sized + Debug, L: TryLock> Debug for Mutex<T, L> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let mut d = f.debug_struct("Mutex");
        match self.try_lock() {
            Ok(guard) => d.field("data", &guard.deref()),
            Err(WouldBlock) => d.field("data", &format_args!("<locked>")),
        };
        d.finish_non_exhaustive()
    }
}

impl<T, L: Default + Lock> From<T> for Mutex<T, L> {
    fn from(value: T) -> Self { Self::new(value) }
}

// SAFETY: access to the unsafe cell is synchronized by the inner lock.
unsafe impl<T: ?Sized + Send, L: Lock> Sync for Mutex<T, L> { }

impl<'a, T: ?Sized, L: Lock> MutexGuard<'a, T, L> {
    /// Constructs a scoped guard from a mutex whose inner lock has already been acquired.
    /// 
    /// # Safety
    ///
    /// The `inner` guard must have been returned by a call to [`Lock::acquire`] or other similar method on the mutex's
    /// inner lock.
    const unsafe fn new(mutex: &'a Mutex<T, L>, inner: L::Guard) -> Self {
        // SAFETY: no operation on this mutex can alias `self.data` until `self.lock` is acquired again. Due to the
        // mutual exclusion property of `Lock`, this can only happen once this `MutexGuard`, which bounds the lifetime
        // of the mutable reference, is dropped. The data also remains valid for the lifetime of the guard.
        let data = unsafe { mutex.data.as_mut_unchecked() };
        MutexGuard { lock: &mutex.lock, inner: ManuallyDrop::new(inner), data }
    }
}

impl<T: ?Sized + Debug, L: Lock> Debug for MutexGuard<'_, T, L> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Debug::fmt(self.deref(), f)
    }
}

impl<T: ?Sized, L: Lock> Deref for MutexGuard<'_, T, L> {
    type Target = T;
    fn deref(&self) -> &Self::Target { &self.data }
}

impl<T: ?Sized, L: Lock> DerefMut for MutexGuard<'_, T, L> {
    fn deref_mut(&mut self) -> &mut Self::Target { &mut self.data }
}

impl<T: ?Sized + Display, L: Lock> Display for MutexGuard<'_, T, L> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        Display::fmt(self.deref(), f)
    }
}

impl<T: ?Sized, L: Lock> Drop for MutexGuard<'_, T, L> {
    fn drop(&mut self) {
        // SAFETY: `self.inner` is not referenced again after this statement.
        let guard = unsafe { ManuallyDrop::take(&mut self.inner) };
        self.lock.release(guard); // `Lock::release` is guaranteed not to block or panic.
    }
}
