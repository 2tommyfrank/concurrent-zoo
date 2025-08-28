use std::time::Instant;

use super::{TimedOut, TimeoutResult};

/// Returns `Err` if the given timeout has been reached, and `Ok` if not.
pub fn check_timeout(timeout: Instant) -> TimeoutResult<()> {
    if Instant::now() < timeout { Ok(()) }
    else { Err(TimedOut) }
}
