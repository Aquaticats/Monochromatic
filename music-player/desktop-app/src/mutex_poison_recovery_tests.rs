//! Tests for `mutex_poison_recovery`:
//! a poisoned lock is logged and its guarded state stays usable.

use super::*;

/// What:
/// `poison` locks `mutex` and panics while holding it,
/// leaving the mutex poisoned.
/// Why:
/// the recovery helper is only reached after a real panic marks the lock poisoned.
fn poison<T>(mutex: &Mutex<T>) {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let _guard = mutex.lock().expect("the fresh mutex is not poisoned");
        panic!("poison the test mutex");
    }));
    assert!(result.is_err(), "the poisoning thread panicked");
}

#[test]
fn a_poisoned_lock_is_recovered_with_its_state_and_logged() {
    let mutex = Mutex::new(vec![7_u8]);
    poison(&mutex);
    let records = crate::logging::log_capture::capture_records(None, || {
        let mut guard = lock_recovering_from_poison(&mutex);
        guard.push(9);
    });
    assert!(
        records.contains("mutex lock was poisoned"),
        "the poison is logged; got {records:?}"
    );
    let guard = lock_recovering_from_poison(&mutex);
    assert_eq!(
        *guard,
        vec![7_u8, 9_u8],
        "the guarded state survived the panic"
    );
}
