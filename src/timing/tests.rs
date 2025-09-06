#![cfg(test)]

use super::*;

/// Tests that [`check_timeout`] has correct time-sensitive behavior.
#[test] fn test_check_timeout() {
    let result = check_timeout(Instant::now() + BUFFER);
    assert!(result.is_ok(), "check_timeout should return Ok before the timeout is reached");
    let result = check_timeout(Instant::now() - BUFFER);
    assert!(result.is_err(), "check_timeout should return Err after the timeout is reached");
    let result = check_timeout(Instant::now());
    assert!(result.is_err(), "check_timeout should return Err immediately when the timeout is reached");
}

/// Tests that [`Backoff::delay`] and [`Backoff::delay_until`] have correct time-sensitive behavior and that they
/// change the state of the given [`Backoff`] struct correctly.
#[test] fn test_backoff() {
    let mut backoff = Backoff::new(BUFFER, 3 * BUFFER);
    let start = Instant::now();
    backoff.delay();
    assert!(Instant::now() < start + 2 * BUFFER, "first delay exceeded limit");
    assert_eq!(backoff.limit, 2 * BUFFER, "limit did not double the first time");
    assert!(backoff.delay_until(start).is_err(), "second delay did not reach timeout");
    assert_eq!(backoff.limit, 2 * BUFFER, "limit did not stay the same the second time");
    backoff.delay();
    assert!(Instant::now() < start + 4 * BUFFER, "third delay exceeded limit");
    assert_eq!(backoff.limit, 3 * BUFFER, "limit did not reach maximum the third time");
}
