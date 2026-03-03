#![cfg(test)]

use std::iter;
use std::sync::atomic::Ordering;

use crate::atomic::Atomic;
use crate::duration_as_nanos;
use crate::tests::{MAX_THREADS, parallel_test};

use super::*;

const DEFAULT_MOD: usize = 10;
const INCREMENTS: u32 = 100000;

/// Tests that [`AtomicCounter`] produces correct sequences of values.
#[test] fn test_atomic_counter() {
    const ITERS: u32 = 5;
    let counter = AtomicCounter::<1>::new();
    parallel_increment_verify(&counter, 10, 1);
    let counter = AtomicCounter::<7>::new();
    parallel_increment_verify(&counter, 10000, 1);
    for _ in 0..ITERS { parallel_increment_verify(&counter, 10000, 10); }
    for _ in 0..ITERS {
        counter.0.store(usize::MAX / 2 - 1000, Ordering::Relaxed);
        parallel_increment_verify(&counter, 10000, 10);
    }
}

/// Benchmarks the performance of each modular counter algorithm with increasing levels of
/// contention.
#[test] #[ignore = "benchmark"] fn bench_increment() {
    let counter = AtomicCounter::<DEFAULT_MOD>::new();
    println!("AtomicCounter: {:?}", increment_thread_scaling(&counter));
}

/// Tests inputs and outputs to [`atomic::large_multiple`].
#[test] fn test_large_multiple() {
    assert_eq!(atomic::large_multiple(usize::MAX / 2), usize::MAX / 2);
    assert_eq!(atomic::large_multiple(1), usize::MAX / 2);
    assert_eq!(atomic::large_multiple(usize::MAX), 0);
    assert_eq!(atomic::large_multiple(usize::MAX / 4), usize::MAX / 2);
    assert_eq!(atomic::large_multiple(usize::MAX / 4 + 1), usize::MAX / 4 + 1);
    assert_eq!(atomic::large_multiple(usize::MAX / 4 - 1), usize::MAX / 2 - 2);
    assert_eq!(atomic::large_multiple(usize::MAX / 5), usize::MAX / 5 * 2);
}

/// Returns the duration in nanoseconds of a parallel [`fetch_increment`][Counter::fetch_increment]
/// test for increasing numbers of threads, keeping the number of repeats constant.
fn increment_thread_scaling<const MOD: usize>(counter: &impl Counter<MOD>) -> Vec<u64> {
    (1..=MAX_THREADS).map(|threads| {
        let max_runtime = parallel_test(INCREMENTS, threads, |_| { counter.fetch_increment(); });
        duration_as_nanos(max_runtime)
    }).collect()
}

/// Has a given number of threads repeatedly fetch and increment a shared counter; verifies that
/// the counter produces a correct distribution of values.
fn parallel_increment_verify<const MOD: usize, C>(counter: &C, increments: u32, threads: usize)
where C: Counter<MOD>{
    let histogram = Vec::from_iter(iter::repeat_with(Atomic::default).take(MOD));
    parallel_test(increments, threads, |_| {
        let value = counter.fetch_increment();
        histogram[value].fetch_add(1, Ordering::Relaxed);
    });
    let histogram: Vec<u32> = histogram.iter().map(|bin| bin.load(Ordering::Relaxed)).collect();
    assert!(
        verify_counter_histogram(&histogram, increments),
        "counter produced an incorrect distribution of values: {histogram:?}, {increments}",
    );
}

/// Returns `true` if the histogram divides the total into bins as evenly as possible and the
/// remainder is spread between contiguous bins. The remainder may also wrap around the edges of
/// the histogram.
/// 
/// # Panics
/// 
/// May panic due to integer overflow if the provided numbers sum to [`usize::MAX`] or greater.
fn verify_counter_histogram(histogram: &[u32], total: u32) -> bool {
    /// A state machine that transitions whenever the value of the histogram changes from one bin
    /// to the next. The upper and lower values are the ceiling and floor of the quotient `total /
    /// histogram.len()`, respectively. The state may change at most three times before this
    /// function returns `false`.
    enum State { Start, Lower1, Lower2, Lower3, Upper1, Upper2, Upper3 }

    let mut state = State::Start;
    let mut running_total = 0;
    let lower = total / histogram.len() as u32;
    let upper = lower + 1;
    for bin in histogram {
        if *bin != lower && *bin != upper { return false; }
        running_total += *bin;
        state = match state {
            State::Start => if *bin == upper { State::Upper1 } else { State::Lower1 },
            State::Lower1 => if *bin == upper { State::Upper2 } else { State::Lower1 },
            State::Lower2 => if *bin == upper { State::Upper3 } else { State::Lower2 },
            State::Lower3 => if *bin == upper { return false; } else { State::Lower3 },
            State::Upper1 => if *bin == upper { State::Upper1 } else { State::Lower2 },
            State::Upper2 => if *bin == upper { State::Upper2 } else { State::Lower3 },
            State::Upper3 => if *bin == upper { State::Upper3 } else { return false; },
        };
    }
    running_total == total
}

/// Tests inputs and outputs to [`verify_counter_histogram`].
#[test] fn test_counter_histograms() {
    assert!(verify_counter_histogram(&[0], 0));
    assert!(verify_counter_histogram(&[1], 1));
    assert!(!verify_counter_histogram(&[1], 0));
    assert!(!verify_counter_histogram(&[1], 10000));
    assert!(verify_counter_histogram(&[10000], 10000));
    assert!(verify_counter_histogram(&[1, 0, 0, 0, 0], 1));
    assert!(verify_counter_histogram(&[0, 0, 1, 0, 0], 1));
    assert!(verify_counter_histogram(&[0, 0, 0, 0, 1], 1));
    assert!(!verify_counter_histogram(&[1, 0, 0, 0, 0], 0));
    assert!(!verify_counter_histogram(&[1, 0, 0, 0, 0], 5));
    assert!(verify_counter_histogram(&[1, 1, 1, 0, 0], 3));
    assert!(verify_counter_histogram(&[0, 1, 1, 1, 0], 3));
    assert!(verify_counter_histogram(&[0, 0, 1, 1, 1], 3));
    assert!(verify_counter_histogram(&[1, 0, 0, 1, 1], 3));
    assert!(verify_counter_histogram(&[1, 1, 0, 0, 1], 3));
    assert!(!verify_counter_histogram(&[1, 0, 1, 0, 1], 3));
    assert!(!verify_counter_histogram(&[1, 1, 0, 1, 0], 3));
    assert!(!verify_counter_histogram(&[2, 1, 0, 0, 0], 3));
    assert!(verify_counter_histogram(&[5, 4, 4, 5, 5], 23));
    assert!(!verify_counter_histogram(&[6, 6, 6, 5, 0], 23));
}
