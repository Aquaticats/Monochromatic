//! Tests that changes to single files leave the private cache's time locks open.

/// Import the parent test module's fixture helpers and imports.
use super::*;

/// Changes while the app is open,
/// each looked at by a sweep of the changed file alone.
#[cfg(target_os = "linux")]
#[test]
fn single_changes_seen_while_open_leave_locks_that_open() {
    let root = relock_unique_root("whole-unit-open");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths = folder(&library_dir);
    start(&library_dir, &cache_dir, &paths).close();
    for round in 0..CHANGES {
        let cache = start(&library_dir, &cache_dir, &paths);
        set_time(&paths[round], 1_800_000_000 + round as u64);
        cache.refresh_listings(std::slice::from_ref(&paths[round]));
        run_sweep_and_wait(&cache, vec![paths[round].clone()]);
        cache.close();
    }
    assert!(
        opens_by_time_locks(&cache_dir, &paths),
        "no lock opens the folder after {CHANGES} single changes seen while open"
    );
}

/// Changes while the app is closed,
/// each followed by a start.
#[cfg(target_os = "linux")]
#[test]
fn single_changes_between_starts_leave_locks_that_open() {
    let root = relock_unique_root("whole-unit-closed");
    let library_dir = root.join("library");
    let cache_dir = root.join("cache");
    let paths = folder(&library_dir);
    start(&library_dir, &cache_dir, &paths).close();
    for round in 0..CHANGES {
        set_time(&paths[round], 1_800_000_000 + round as u64);
        start(&library_dir, &cache_dir, &paths).close();
    }
    assert!(
        opens_by_time_locks(&cache_dir, &paths),
        "no lock opens the folder after {CHANGES} single changes between starts"
    );
}
