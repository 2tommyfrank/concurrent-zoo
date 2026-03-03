//! Utilities used by tests in other modules.

#![cfg(test)]

use std::iter;
use std::panic;
use std::sync::atomic::{AtomicU32, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use super::timing;

/// The maximum number of threads to use in parallel tests.
pub const MAX_THREADS: usize = 24;

/// Has a given number of threads repeatedly call a function that takes the thread ID as input;
/// returns the longest time taken by any of the threads.
/// 
/// The given number of repeats will be divided as evenly as possible between threads. Thread IDs
/// are assigned consecutively starting at 0; they do not correspond to the standard library's
/// [`ThreadId`][thread::ThreadId] struct or the underlying platform's thread identifiers.
/// 
/// This function is used to execute parallel tests in other modules.
pub fn parallel_test<F: Sync + Fn(usize)>(repeats: u32, threads: usize, f: F) -> Duration {
    assert!(threads > 0, "cannot run parallel test with zero threads");
    let repeats_quotient = repeats as usize / threads;
    let repeats_remainder = repeats as usize % threads;
    let f = &f;
    thread::scope(|scope| {
        let mut join_handles = Vec::with_capacity(threads);
        let start = Instant::now() + timing::BUFFER;
        for id in 0..repeats_remainder {
            join_handles.push(scope.spawn(move || {
                timing::spin_until(start);
                for _ in 0..repeats_quotient + 1 { f(id); }
                start.elapsed()
            }));
        }
        for id in repeats_remainder..threads {
            join_handles.push(scope.spawn(move || {
                timing::spin_until(start);
                for _ in 0..repeats_quotient { f(id); }
                start.elapsed()
            }));
        }
        join_handles.into_iter().map(|handle| {
            match handle.join() {
                Ok(runtime) => runtime,
                Err(e) => panic::resume_unwind(e),
            }
        }).max().expect("num_threads should be positive")
    })
}

/// Tests that [`parallel_test`] calls the given function the correct number of times from each
/// thread and that it reports a reasonable runtime.
#[test] fn parallel_example() {
    const THREADS: usize = 10;
    const CALLS_PER_THREAD: u32 = 10;
    let calls = Vec::from_iter(iter::repeat_with(AtomicU32::default).take(THREADS));
    let start = Instant::now();
    let max_runtime = parallel_test(CALLS_PER_THREAD * THREADS as u32, THREADS, |id| {
        calls[id].fetch_add(1, Ordering::Relaxed);
    });
    assert!(max_runtime <= start.elapsed(), "parallel_test returned an incorrect runtime");
    for thread_calls in calls.into_iter() {
        let thread_calls = thread_calls.into_inner();
        assert_eq!(thread_calls, CALLS_PER_THREAD, "function called the wrong number of times");
    }
}

/// Tests that [`parallel_test`] escalates panics from the threads it spawns.
#[test] #[should_panic = "test thread panicking"] fn test_thread_panic() {
    parallel_test(1, 1, |_| { panic!("test thread panicking") });
}

/// Tests that [`parallel_test`] delays threads from calling the given function until they have all
/// been spawned.
#[test] #[ignore = "time-sensitive"] fn test_start_timing() {
    const THREADS: usize = 100;
    let start = Instant::now();
    parallel_test(THREADS as u32, THREADS, |_| {
        assert!(start.elapsed() < 2 * timing::BUFFER, "thread took too long to start");
    });
}
