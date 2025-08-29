#![cfg(test)]

use std::{hint, iter, panic, thread};
use std::sync::atomic::{Atomic, Ordering};

use super::*;

const BUFFER: Duration = Duration::from_millis(10);

#[test]
fn test_lock() {
    contention(&Tas::default(), 2, 4, BUFFER);
    contention(&Ttas::default(), 2, 4, BUFFER);
}

#[test]
fn test_try_lock() {
    try_lock_demo(&Tas::default());
    try_lock_demo(&Ttas::default());
}

#[test]
fn test_timeout_lock() {
    timeout_lock_demo(&Tas::default());
    timeout_lock_demo(&Ttas::default());
}

#[test] #[ignore = "benchmark"]
fn benchmark_contention() {
    println!("Tas thread scaling (µs): {:?}", thread_scaling_micros(&Tas::default(), 100, 10000));
    println!("Ttas thread scaling (µs): {:?}", thread_scaling_micros(&Ttas::default(), 100, 10000));
}

/// Measures how the runtime of `contention` depends on the number of threads while keeping the total repeats constant
/// and with no artificial delay.
fn thread_scaling_micros(lock: &impl Lock, max_threads: usize, repeats: u32) -> Vec<u128> {
    (1..=max_threads).map(|num_threads| contention(lock, num_threads, repeats, Duration::ZERO).as_micros()).collect()
}

/// Has a given number of threads repeatedly acquire and release a shared lock, with a total number of times given by
/// `repeats`. This function tests mutual exclusion against a manually-tracked boolean array indicating whether each
/// thread holds the lock. It returns the longest runtime of any of the worker threads. If the `delay` parameter is
/// nonzero, each thread sleeps for that duration whenever it acquires the lock.
fn contention(lock: &impl Lock, num_threads: usize, repeats: u32, delay: Duration) -> Duration {
    assert!(num_threads > 0, "cannot run contention test with zero threads");
    let lock_status = iter::repeat_with(Atomic::<bool>::default).take(num_threads);
    // track whether each thread holds the lock (at most one entry should be true at any given time)
    let lock_status: Vec<Atomic<bool>> = Vec::from_iter(lock_status);
    let mut end_times: Vec<Option<Duration>> = vec![None; num_threads];
    thread::scope(|scope| {
        let mut join_handles = Vec::with_capacity(num_threads);
        // try to make threads start at the same time
        let start = Instant::now() + BUFFER;
        for (id, end_time) in end_times.iter_mut().enumerate() {
            let (lock, lock_status) = (&lock, &lock_status);
            join_handles.push(scope.spawn(move || {
                while Instant::now() < start { hint::spin_loop(); }
                for _ in 0..repeats / num_threads as u32 {
                    let guard = lock.acquire();
                    lock_status[id].store(true, Ordering::Relaxed);
                    for other in 0..num_threads {
                        if other != id {
                            assert!(!lock_status[other].load(Ordering::Relaxed), "mutual exclusion not upheld: \
                                threads {id} and {other} holding the lock simultaneously")
                        }
                    }
                    if delay > Duration::ZERO { thread::sleep(delay); }
                    lock_status[id].store(false, Ordering::Relaxed);
                    lock.release(guard);
                }
                *end_time = Some(start.elapsed());
            }));
        }
        for handle in join_handles {
            if let Err(e) = handle.join() { panic::resume_unwind(e); }
        }
    });
    // unwrap shouldn't fail because each end time should have been set by a worker thread
    end_times.into_iter().map(Option::unwrap).max().expect("num_threads should be positive")
}

/// Tests [`try_acquire`] and [`is_locked`] behavior with two threads on a shared lock.
/// 
/// [`try_acquire`]: TryLock::try_acquire
/// [`is_locked`]: TryLock::is_locked
fn try_lock_demo(lock: &impl TryLock) {
    thread::scope(|scope| {
        assert!(!lock.is_locked(), "is_locked should return false initially");
        let guard = lock.try_acquire().expect("try_acquire should succeed when unlocked");
        assert!(lock.is_locked(), "is_locked should return true after try_acquire has succeeded");
        let handle = scope.spawn(|| {
            assert!(lock.try_acquire().is_err(), "try_acquire should fail when already locked");
        });
        if let Err(e) = handle.join() { panic::resume_unwind(e) };
        lock.release(guard);
        assert!(!lock.is_locked(), "is_locked should return false after the lock is released the last time");
    });
}

/// Tests [`timeout_acquire`] and [`duration_acquire`] behavior with two threads on a shared lock, as well as its
/// interaction with [`is_locked`].
/// 
/// [`timeout_acquire`]: TimeoutLock::timeout_acquire
/// [`duration_acquire`]: TimeoutLock::duration_acquire
/// [`is_locked`]: TryLock::is_locked
fn timeout_lock_demo(lock: &impl TimeoutLock) {
    thread::scope(|scope| {
        let guard = lock.duration_acquire(BUFFER).expect("duration_acquire should succeed when unlocked");
        assert!(lock.is_locked(), "is_locked should return true after duration_acquire has succeeded");
        let handle = scope.spawn(|| {
            assert!(lock.duration_acquire(BUFFER).is_err(), "duration_acquire should fail when already locked");
            let guard = lock.duration_acquire(2 * BUFFER);
            let guard = guard.expect("duration_acquire should succeed again once the lock is released");
            // sleep so that the parent thread is partway through its second attempt to acquire the lock
            thread::sleep(2 * BUFFER);
            lock.release(guard);
        });
        // sleep so that the child thread is partway through its second attempt to acquire the lock
        thread::sleep(2 * BUFFER);
        lock.release(guard);
        // spin until the child thread has acquired the lock
        while !lock.is_locked() { hint::spin_loop(); }
        let guard = lock.timeout_acquire(Instant::now() + BUFFER);
        assert!(guard.is_err(), "timeout_acquire should fail when already locked");
        let guard = lock.timeout_acquire(Instant::now() + 2 * BUFFER);
        let guard = guard.expect("timeout_acquire should succeed again once the lock is released");
        assert!(lock.is_locked(), "is_locked should return true after timeout_acquire has succeeded");
        lock.release(guard);
        if let Err(e) = handle.join() { panic::resume_unwind(e) };
    });
}
