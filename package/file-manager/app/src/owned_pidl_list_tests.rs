// Unit tests for `crate::owned_pidl_list`. Exempt from require-rustdoc/max-lines because the file
// name ends in `_tests.rs`.

use std::sync::atomic::{
    AtomicUsize,
    Ordering,
};

use super::OwnedPidlList;

/// What:
///  count of fake PIDLs the test cleanup function has released.
/// Why:
///  the guard receives a plain function pointer, so one static counter records
///  calls without a closure.
static FREED_COUNT: AtomicUsize = AtomicUsize::new(0);

/// What:
///  stand-in release function that only counts calls.
/// Why:
///  lets the cross-platform unit test observe that every pushed pointer is
///  released without needing the Windows `ILFree` symbol.
fn count_freed(_pidl: usize) {
    FREED_COUNT.fetch_add(1, Ordering::SeqCst);
}

/// What:
///  reset the test counter before one scenario.
/// Why:
///  both scenarios share the static counter.
fn reset_freed_count() {
    FREED_COUNT.store(0, Ordering::SeqCst);
}

/// What:
///  read the number of release calls since the last reset.
/// Why:
///  assertions compare the released count against the pushed count.
fn freed_count() -> usize {
    return FREED_COUNT.load(Ordering::SeqCst);
}

#[test]
fn frees_every_pidl_when_a_fallible_step_returns_early() {
    reset_freed_count();
    let result: Result<(), ()> = (|| {
        let mut owned = OwnedPidlList::new(count_freed as fn(usize));
        owned.push(11);
        owned.push(22);
        assert!(!owned.is_empty());
        assert_eq!(owned.owned().len(), 2);
        // What: `Err(())?` is the early `?` return a failed shell call takes
        // before the cleanup loop in the old drag code.
        // Why: the guard must still release both owned pointers when this
        // closure returns through `?`.
        Err(())?;
        return Ok(());
    })();
    assert!(result.is_err());
    assert_eq!(freed_count(), 2);
}

#[test]
fn frees_every_pidl_on_normal_return() {
    reset_freed_count();
    {
        let mut owned = OwnedPidlList::new(count_freed as fn(usize));
        owned.push(33);
        owned.push(44);
        owned.push(55);
    }
    assert_eq!(freed_count(), 3);
}
