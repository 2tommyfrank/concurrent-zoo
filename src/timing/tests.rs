#![cfg(test)]

use std::iter;

use super::*;

/// Tests that [`check_timeout`] has correct time-sensitive behavior.
#[test] #[ignore = "time-sensitive"] fn test_check_timeout() {
    let result = check_timeout(Instant::now() + BUFFER);
    assert!(result.is_ok(), "check_timeout should return Ok before the timeout");
    let result = check_timeout(Instant::now() - BUFFER);
    assert!(result.is_err(), "check_timeout should return Err after the timeout");
    let result = check_timeout(Instant::now());
    assert!(result.is_err(), "check_timeout should return Err immediately at the timeout");
}

/// Tests that [`Backoff::delay`] and [`Backoff::delay_until`] have correct time-sensitive behavior
/// and that they change the state of the given [`Backoff`] struct correctly.
#[test] #[ignore = "time-sensitive"] fn test_backoff() {
    let mut backoff = Backoff::new(BUFFER, 3 * BUFFER);
    let start = Instant::now();
    backoff.delay();
    assert!(Instant::now() < start + 2 * BUFFER, "first delay exceeded limit");
    assert_eq!(backoff.next, 2 * BUFFER, "limit did not double the first time");
    assert!(backoff.delay_until(start).is_err(), "second delay did not reach timeout");
    assert_eq!(backoff.next, 2 * BUFFER, "limit did not stay the same the second time");
    backoff.delay();
    assert!(Instant::now() < start + 4 * BUFFER, "third delay exceeded limit");
    assert_eq!(backoff.next, 3 * BUFFER, "limit did not reach maximum the third time");
}

/// Tests inputs and outputs to [`duration_as_nanos`].
#[test] fn test_duration_as_nanos() {
    assert_eq!(duration_as_nanos(Duration::from_nanos(0)), 0);
    assert_eq!(duration_as_nanos(Duration::from_nanos(10)), 10);
    assert_eq!(duration_as_nanos(Duration::from_nanos(u64::MAX)), u64::MAX);
}

/// Tests that [`random_duration`] produces durations within the given limit.
#[test] fn test_random_duration() {
    for _ in 0..10 {
        assert_eq!(random_duration(Duration::from_nanos(1)), Duration::ZERO);
        assert!(random_duration(Duration::from_nanos(3)) < Duration::from_nanos(3));
        assert!(random_duration(Duration::from_nanos(u64::MAX)) < Duration::from_nanos(u64::MAX));
    }
}

/// Benchmarks how far [`spin_until`] overshoots the given [`Instant`].
#[test] #[ignore = "benchmark"] fn bench_timing() {
    const REPEATS: u32 = 100;
    let mut latencies: Vec<u64> = iter::from_fn(|| {
        let end = Instant::now() + BUFFER;
        spin_until(end);
        Some(duration_as_nanos(end.elapsed()))
    }).take(REPEATS as usize).collect();
    latencies.sort();
    println!("Latencies (ns): {:?}", latencies);
}
