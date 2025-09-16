#![cfg(test)]

use std::sync::atomic::AtomicBool;
use std::sync::atomic::Ordering;
use std::hint;
use std::iter;
use std::panic;
use std::thread;

use crate::Ebo;
use crate::timing::{self, BUFFER};

use super::*;

type EboDefault = Ebo![Duration::from_micros(1), Duration::from_micros(100)];

/// Tests that each locking algorithm upholds mutual exclusion.
#[test] fn test_lock() {
    contention(&Tas::default(), 2, 4, true);
    contention(&Ttas::default(), 2, 4, true);
    contention(&EboDefault::default(), 2, 4, true);
    contention(&Arr::<1>::default(), 2, 4, true);
    contention(&Arr::<2>::default(), 3, 6, true);
}

/// Tests that [`TryLock`] implementations uphold mutual exclusion and correctly detect when a lock is acquired.
#[test] fn test_try_lock() {
    try_lock_demo(&Tas::default());
    try_lock_demo(&Ttas::default());
    try_lock_demo(&EboDefault::default());
    multi_lock_demo(&Tas::default(), &Tas::default());
    multi_lock_demo(&Ttas::default(), &Ttas::default());
    multi_lock_demo(&EboDefault::default(), &EboDefault::default());
}

/// Tests that [`TimeoutLock`] implementations uphold mutual exclusion and have correct time-sensitive behavior.
#[test] fn test_timeout_lock() {
    timeout_lock_demo(&Tas::default());
    timeout_lock_demo(&Ttas::default());
    timeout_lock_demo(&EboDefault::default());
}

/// Benchmarks the performance of each locking algorithm in scenarios with increasing levels of contention.
#[test] #[ignore = "benchmark"] pub fn bench_contention() {
    println!("Tas thread scaling (µs): {:?}", thread_scaling_micros(&Tas::default(), 10, 100000));
    println!("Ttas thread scaling (µs): {:?}", thread_scaling_micros(&Ttas::default(), 10, 100000));
    println!("Ebo thread scaling (µs): {:?}", thread_scaling_micros(&EboDefault::default(), 10, 100000));
    println!("Arr thread scaling (µs): {:?}", thread_scaling_micros(&Arr::<10>::default(), 10, 100000));
}

/// Benchmarks the performance of the [`Ebo`] locking algorithm in a high-contention scenario with various timing
/// parameters.
#[test] #[ignore = "benchmark"] pub fn bench_ebo() {
    macro_rules! bench_ebo {
        ($init:expr, $max:expr, $iters:expr) => {
            let durations = (0..$iters).map(|_| {
                contention(&<Ebo![$init, $max]>::default(), 10, 100000, false)
            });
            println!("Ebo![{:?}, {:?}]: {:?}", $init, $max, durations.sum::<Duration>() / $iters)
        };
    }
    bench_ebo!(Duration::from_nanos(10), Duration::from_nanos(10), 10);
    bench_ebo!(Duration::from_nanos(10), Duration::from_nanos(100), 10);
    bench_ebo!(Duration::from_nanos(10), Duration::from_nanos(1000), 10);
    bench_ebo!(Duration::from_nanos(100), Duration::from_nanos(100), 10);
    bench_ebo!(Duration::from_nanos(100), Duration::from_nanos(1000), 10);
    bench_ebo!(Duration::from_nanos(100), Duration::from_nanos(10000), 10);
    bench_ebo!(Duration::from_nanos(1000), Duration::from_nanos(1000), 10);
    bench_ebo!(Duration::from_nanos(1000), Duration::from_nanos(10000), 10);
    bench_ebo!(Duration::from_nanos(1000), Duration::from_nanos(100000), 10);
    bench_ebo!(Duration::from_nanos(10000), Duration::from_nanos(10000), 10);
    bench_ebo!(Duration::from_nanos(10000), Duration::from_nanos(100000), 10);
    bench_ebo!(Duration::from_nanos(10000), Duration::from_nanos(1000000), 10);
    bench_ebo!(Duration::from_nanos(100000), Duration::from_nanos(100000), 10);
    bench_ebo!(Duration::from_nanos(100000), Duration::from_nanos(1000000), 10);
    bench_ebo!(Duration::from_nanos(100000), Duration::from_nanos(10000000), 10);
}

/// Measures how the runtime of `contention` depends on the number of threads while keeping the total repeats constant
/// and without manually checking mutual exclusion.
fn thread_scaling_micros(lock: &impl Lock, max_threads: usize, repeats: u32) -> Vec<u128> {
    (1..=max_threads).map(|num_threads| contention(lock, num_threads, repeats, false).as_micros()).collect()
}

/// Has a given number of threads repeatedly acquire and release a shared lock; returns the longest time taken by any
/// of the threads.
/// 
/// Each thread acquires the lock `total_repeats / num_threads` times. If `test_mutual_exclusion` is `true`, then the
/// threads will also regularly check whether mutual exclusion is being upheld using a boolean array. Setting
/// `test_mutual_exclusion` to true increases the runtime significantly.
fn contention(lock: &impl Lock, num_threads: usize, total_repeats: u32, test_mutual_exclusion: bool) -> Duration {
    assert!(num_threads > 0, "cannot run contention test with zero threads");
    let repeats = total_repeats / num_threads as u32;
    // track whether each thread holds the lock (at most one entry should be true at any given time)
    let lock_status = if test_mutual_exclusion {
        Some(Vec::from_iter(iter::repeat_with(AtomicBool::default).take(num_threads)))
    } else { None };
    thread::scope(|scope| {
        let mut join_handles = Vec::with_capacity(num_threads);
        // try to make threads start at the same time
        let start = Instant::now() + BUFFER;
        for id in 0..num_threads {
            let lock_status = &lock_status;
            join_handles.push(scope.spawn(move || contention_thread(lock, id, repeats, start, lock_status)));
        }
        join_handles.into_iter().map(|handle| {
            match handle.join() {
                Ok(duration) => duration,
                Err(e) => panic::resume_unwind(e),
            }
        }).max().expect("num_threads should be positive")
    })
}

/// Repeatedly locks and unlocks a thread a given number of times; returns the time elapsed since `start`. If
/// `lock_status` is `Some`, it is used to track mutual exclusion, as described in [`contention`].
fn contention_thread(lock: &impl Lock, id: usize, repeats: u32, start: Instant, lock_status: &Option<Vec<AtomicBool>>)
-> Duration {
    while Instant::now() < start { hint::spin_loop(); }
    for _ in 0..repeats {
        let guard = lock.acquire();
        if let Some(status) = lock_status {
            status[id].store(true, Ordering::Relaxed);
            for other in 0..status.len() {
                if other != id && status[other].load(Ordering::Relaxed) {
                    panic!("mutual exclusion not upheld: threads {id} and {other} holding the lock simultaneously");
                }
            }
            timing::spin_until(Instant::now() + BUFFER);
            status[id].store(false, Ordering::Relaxed);
        }
        lock.release(guard);
    }
    start.elapsed()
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

/// Tests [`timeout_acquire`] and [`duration_acquire`] behavior with two threads on a shared lock, as well as their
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
