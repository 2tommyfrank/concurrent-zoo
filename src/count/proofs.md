# `AtomicCounter`

Since the second line does not affect the residue of the counter, the ordering of the first line alone determines the outcome of this method. If a thread finds `value == usize::MAX / 2`, then the counter is still `usize::MAX / 2` away from overflowing; we assume that thread will execute the `fetch_sub` operation well before enough other threads have called `fetch_increment` to cause overflow.
