//! `evict_cache` empties the process-wide memoisation cache Typst compiles into.
//!
//! An integration test, so it runs in a process of its own: the unit tests compile in parallel and
//! evict the same global cache, which would race the "still cached" step below.

use std::sync::atomic::{AtomicUsize, Ordering};

static CALLS: AtomicUsize = AtomicUsize::new(0);

#[comemo::memoize]
fn counted(value: u32) -> u32 {
    CALLS.fetch_add(1, Ordering::SeqCst);
    value
}

#[test]
fn evicting_with_age_zero_forgets_every_memoised_result() {
    counted(7);
    counted(7);
    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        1,
        "the second call should come from the cache"
    );

    typst_kmp_core::evict_cache(0);
    counted(7);

    assert_eq!(
        CALLS.load(Ordering::SeqCst),
        2,
        "the cache should have been emptied"
    );
}
