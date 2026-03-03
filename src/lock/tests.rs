#![cfg(test)]

use std::sync::atomic::Ordering;
use std::hint;
use std::iter;
use std::panic;
use std::thread;

use crate::Ebo;
use crate::atomic::Atomic;
use crate::tests::{MAX_THREADS, parallel_test};
use crate::timing;

use super::*;

const REPEATS: u32 = 100000;

type EboDefault = Ebo![Duration::from_micros(100), Duration::from_millis(1)];

/// Tests that each locking algorithm upholds mutual exclusion.
#[test] fn test_lock() {
    contention_verify(&Tas::default(), 4, 2);
    contention_verify(&Ttas::default(), 4, 2);
    contention_verify(&EboDefault::default(), 4, 2);
    contention_verify(&Arr::<1>::default(), 4, 2);
    contention_verify(&Arr::<2>::default(), 6, 3);
}

/// Tests that [`TryLock`] implementations uphold mutual exclusion and correctly detect when a lock
/// is acquired.
#[test] fn test_try_lock() {
    try_lock_demo(&Tas::default());
    try_lock_demo(&Ttas::default());
    try_lock_demo(&EboDefault::default());
    multi_lock_demo(&Tas::default(), &Tas::default());
    multi_lock_demo(&Ttas::default(), &Ttas::default());
    multi_lock_demo(&EboDefault::default(), &EboDefault::default());
}

/// Tests that [`TimeoutLock`] implementations uphold mutual exclusion and have correct
/// time-sensitive behavior.
#[test] fn test_timeout_lock() {
    timeout_lock_demo(&Tas::default());
    timeout_lock_demo(&Ttas::default());
    timeout_lock_demo(&EboDefault::default());
}

/// Benchmarks the performance of each locking algorithm in scenarios with increasing levels of
/// contention.
#[test] #[ignore = "benchmark"] pub fn bench_contention() {
    println!("Tas thread scaling (µs): {:?}", thread_scaling_micros(&Tas::default(), REPEATS, MAX_THREADS));
    println!("Ttas thread scaling (µs): {:?}", thread_scaling_micros(&Ttas::default(), REPEATS, MAX_THREADS));
    println!("Ebo thread scaling (µs): {:?}", thread_scaling_micros(&EboDefault::default(), REPEATS, MAX_THREADS));
    println!("Arr thread scaling (µs): {:?}", thread_scaling_micros(&Arr::<10>::default(), REPEATS, MAX_THREADS));
}

/// Benchmarks the performance of the [`Ebo`] locking algorithm in a high-contention scenario with
/// various timing parameters.
#[test] #[ignore = "benchmark"] pub fn bench_ebo() {
    const ITERS: u32 = 10;
    const MAX_RATIO: f64 = 1000.0;
    macro_rules! bench_ebo {
        ($($limits:expr),* $(,)?) => {{
            let mut results = vec![];
            bench_ebo!(@1 results; $($limits),*; ($($limits),*));
            results
        }};
        (@1 $results:expr; $($init:expr),*; $max:tt) => {
            $( bench_ebo!(@2 $results; $init; $max) );*
        };
        (@2 $results:expr; $init:expr; ($($max:expr),*)) => {
            $( if $max >= $init && $max.div_duration_f64($init) <= MAX_RATIO {
                let lock = <Ebo![$init, $max]>::default();
                let runtimes = (0..ITERS).map(|_| contention(&lock, REPEATS, MAX_THREADS));
                let average_runtime = runtimes.sum::<Duration>() / ITERS;
                $results.push(($init, $max, average_runtime));
            } )*
        };
    }
    let mut results = bench_ebo!(
        Duration::from_micros(100), Duration::from_micros(200), Duration::from_micros(500),
        Duration::from_millis(1), Duration::from_millis(2), Duration::from_millis(5),
    );
    results.sort_by_key(|(_init, _max, average_runtime)| *average_runtime);
    for (init, max, average_runtime) in results.into_iter() {
        println!("Ebo![{:?}, {:?}]: {:?}", init, max, average_runtime);
    }
}

/// Measures how the runtime of `contention` depends on the number of threads while keeping the
/// total repeats constant and without manually checking mutual exclusion.
fn thread_scaling_micros(lock: &impl Lock, repeats: u32, max_threads: usize) -> Vec<u128> {
    (1..=max_threads).map(|threads| contention(lock, repeats, threads).as_micros()).collect()
}

/// Has a given number of threads repeatedly acquire and release a shared lock; returns the longest
/// time taken by any of the threads.
/// 
/// Each thread acquires the lock `total_repeats / num_threads` times. If `test_mutual_exclusion`
/// is `true`, then the threads will also regularly check whether mutual exclusion is being upheld
/// using a boolean array. Setting `test_mutual_exclusion` to true increases the runtime
/// significantly.
fn contention(lock: &impl Lock, repeats: u32, threads: usize) -> Duration {
    parallel_test(repeats, threads, |_| {
        let guard = lock.acquire();
        lock.release(guard);
    })
}

fn contention_verify(lock: &impl Lock, repeats: u32, threads: usize) {
    let status = Vec::from_iter(iter::repeat_with(Atomic::default).take(threads));
    parallel_test(repeats, threads, |id| {
        let guard = lock.acquire();
        status[id].store(true, Ordering::Relaxed);
        for other in 0..status.len() {
            if other != id && status[other].load(Ordering::Relaxed) {
                panic!("threads {id} and {other} holding the lock simultaneously");
            }
        }
        timing::spin_until(Instant::now() + timing::BUFFER);
        status[id].store(false, Ordering::Relaxed);
        lock.release(guard);
    });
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

/// Tests [`timeout_acquire`] and [`duration_acquire`] behavior with two threads on a shared lock,
/// as well as their interaction with [`is_locked`].
/// 
/// [`timeout_acquire`]: TimeoutLock::timeout_acquire
/// [`duration_acquire`]: TimeoutLock::duration_acquire
/// [`is_locked`]: TryLock::is_locked
fn timeout_lock_demo(lock: &impl TimeoutLock) {
    thread::scope(|scope| {
        let guard = lock.duration_acquire(timing::BUFFER).expect("duration_acquire should succeed when unlocked");
        assert!(lock.is_locked(), "is_locked should return true after duration_acquire has succeeded");
        let handle = scope.spawn(|| {
            assert!(lock.duration_acquire(timing::BUFFER).is_err(), "duration_acquire should fail when already locked");
            let guard = lock.duration_acquire(2 * timing::BUFFER);
            let guard = guard.expect("duration_acquire should succeed again once the lock is released");
            // sleep so that the parent thread is partway through its second attempt to acquire the lock
            thread::sleep(2 * timing::BUFFER);
            lock.release(guard);
        });
        // sleep so that the child thread is partway through its second attempt to acquire the lock
        thread::sleep(2 * timing::BUFFER);
        lock.release(guard);
        // spin until the child thread has acquired the lock
        while !lock.is_locked() { hint::spin_loop(); }
        let guard = lock.timeout_acquire(Instant::now() + timing::BUFFER);
        assert!(guard.is_err(), "timeout_acquire should fail when already locked");
        let guard = lock.timeout_acquire(Instant::now() + 2 * timing::BUFFER);
        let guard = guard.expect("timeout_acquire should succeed again once the lock is released");
        assert!(lock.is_locked(), "is_locked should return true after timeout_acquire has succeeded");
        lock.release(guard);
        if let Err(e) = handle.join() { panic::resume_unwind(e) };
    });
}

fn multi_lock_demo(first: &impl TryLock, second: &impl TryLock) {
    let guard1 = first.acquire();
    assert!(first.is_locked() && !second.is_locked(), "only the first lock should have been acquired");
    let guard2 = second.acquire();
    assert!(first.is_locked() && second.is_locked(), "both locks should have been acquired");
    first.release(guard1);
    assert!(!first.is_locked() && second.is_locked(), "only the first lock should have been released");
    second.release(guard2);
    assert!(!first.is_locked() && !second.is_locked(), "both locks should have been released");
}
